// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::{ArchiveSet, KeptHold, Role, TeamId, archive_kept_holds, archive_set};
use kernel::{AgentId, ArchiveSetId};
use thiserror::Error;

use super::archiving_list::ArchivingList;
use crate::commands::hold::HoldService;
use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{ArchiveStore, ArchiveWrite, HierarchyStore, TreeSnapshot};
use crate::common::ports::ArchivePorts;

/// What the window asks for: the agent, and the set that its question named
/// (0044 contract, stale checks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveRequest {
    pub agent_id: AgentId,
    pub expected: ArchiveSet,
}

/// What an archive did, for its answer and its records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveOutcome {
    pub set_id: ArchiveSetId,
    pub archived: Vec<AgentId>,
    /// The temps that the stop ended instead of archiving.
    pub ended_temps: Vec<AgentId>,
    pub teams: Vec<TeamId>,
    pub kept_holds: Vec<KeptHold>,
}

/// One agent of the set whose stop failed, with the failure text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopFailure {
    pub agent_id: AgentId,
    pub name: String,
    pub message: String,
}

/// Why an archive changed nothing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ArchiveError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    /// The set that the office computes differs from the one the question
    /// named; it carries the current set so the window asks again.
    #[error("conflict: the agents to archive changed since the question; ask again")]
    Stale(ArchiveSet),
    #[error("refused: {0}")]
    IsTemp(String),
    #[error("refused: {}", describe_stop_failures(.0))]
    StopFailed(Vec<StopFailure>),
    #[error("storage failed: {0}")]
    Storage(String),
}

impl From<HierarchyApplicationError> for ArchiveError {
    fn from(error: HierarchyApplicationError) -> Self {
        Self::Storage(error.to_string())
    }
}

fn describe_stop_failures(failures: &[StopFailure]) -> String {
    let each: Vec<String> = failures
        .iter()
        .map(|failure| format!("{} ({})", failure.name, failure.message))
        .collect();
    format!("the archive stopped no agent for good: {}", each.join("; "))
}

/// The use case behind `agent.archive` (0044 D5): it checks the set against
/// the stored tree, stops every agent of the set, and only then writes the
/// marks and the kept holds in one transaction, all under the tree exclusion.
pub struct ArchiveService {
    store: Arc<dyn HierarchyStore>,
    archived: Arc<dyn ArchiveStore>,
    holds: Arc<HoldService>,
    ports: ArchivePorts,
    archiving: ArchivingList,
}

impl ArchiveService {
    #[must_use]
    pub fn new(
        store: Arc<dyn HierarchyStore>,
        archived: Arc<dyn ArchiveStore>,
        holds: Arc<HoldService>,
        ports: ArchivePorts,
    ) -> Self {
        Self {
            store,
            archived,
            holds,
            ports,
            archiving: ArchivingList::default(),
        }
    }

    /// The agents of an archive that runs now. Every clone shares the list.
    #[must_use]
    pub fn archiving(&self) -> ArchivingList {
        self.archiving.clone()
    }

    /// # Errors
    /// `NotFound` when the agent is gone; `Conflict` when it is archived
    /// already; `Stale` with the current set when the set differs from the
    /// expected one; `IsTemp` for a temp; `StopFailed` naming each agent whose
    /// stop failed, in which case nothing is archived; `Storage` when a read
    /// or the write fails, in which case nothing changed.
    pub fn handle(&self, request: &ArchiveRequest) -> Result<ArchiveOutcome, ArchiveError> {
        let tree = self.store.tree_exclusion();
        let (snapshot, set) = self.checked_set(request)?;
        let mut everyone = set.agent_ids.clone();
        everyone.extend(&set.temp_ids);
        let _archiving = self.archiving.begin(&everyone);
        self.stop_all(&set)?;
        let write_outcome = self.holds.change_place(|holds, now| {
            let kept = archive_kept_holds(&snapshot.rows, &set.agent_ids, holds, now);
            let write = ArchiveWrite {
                agent_ids: set.agent_ids.clone(),
                archived_at: now,
                set_id: ArchiveSetId::generate(),
                kept_holds: kept.iter().map(KeptHold::as_hold).collect(),
            };
            self.archived.write_archive_held(&tree, &write)?;
            let holds_written = write.kept_holds.clone();
            Ok(((write.set_id, kept), holds_written))
        })?;
        let outcome = outcome_of(&set, write_outcome);
        self.journal(&snapshot, &outcome);
        Ok(outcome)
    }

    /// The stored tree and the set of the request, after every refusal that
    /// comes before a stop.
    fn checked_set(
        &self,
        request: &ArchiveRequest,
    ) -> Result<(TreeSnapshot, ArchiveSet), ArchiveError> {
        let name = self.name_of(request.agent_id)?;
        let temps = self.ports.temps.temp_ids().map_err(ArchiveError::Storage)?;
        if temps.contains(&request.agent_id) {
            return Err(ArchiveError::IsTemp(format!(
                "{name} is a temp; end it instead of archiving it"
            )));
        }
        let archived = self.archived.archived()?;
        if archived
            .agents
            .iter()
            .any(|row| row.row.agent_id == request.agent_id)
        {
            return Err(ArchiveError::Conflict(format!(
                "{name} is archived already"
            )));
        }
        let snapshot = self.store.snapshot()?;
        let set = archive_set(&snapshot.rows, &snapshot.teams, &temps, request.agent_id);
        if !set.is_same_as(&request.expected) {
            return Err(ArchiveError::Stale(set));
        }
        Ok((snapshot, set))
    }

    fn name_of(&self, agent_id: AgentId) -> Result<String, ArchiveError> {
        self.ports
            .agents
            .name_of(agent_id)
            .map_err(ArchiveError::Storage)?
            .ok_or_else(|| ArchiveError::NotFound("the agent does not exist".to_owned()))
    }

    /// Stops every running agent of the set and every temp below it, deepest
    /// first. Every stop is tried, so the answer names each one that failed.
    fn stop_all(&self, set: &ArchiveSet) -> Result<(), ArchiveError> {
        let failures: Vec<StopFailure> = set
            .temp_ids
            .iter()
            .rev()
            .chain(set.agent_ids.iter().rev())
            .filter_map(|agent_id| self.stop_failure(*agent_id))
            .collect();
        if failures.is_empty() {
            Ok(())
        } else {
            Err(ArchiveError::StopFailed(failures))
        }
    }

    fn stop_failure(&self, agent_id: AgentId) -> Option<StopFailure> {
        let failure = self.ports.agents.stop_if_active(agent_id).err()?;
        Some(StopFailure {
            agent_id,
            name: self
                .name_of(agent_id)
                .unwrap_or_else(|_| agent_id.to_string()),
            message: failure.0,
        })
    }

    /// One entry per agent of the set, naming the set, the team of a lead,
    /// and the hold the agent kept (0044 D12).
    fn journal(&self, snapshot: &TreeSnapshot, outcome: &ArchiveOutcome) {
        let count = outcome.archived.len();
        let agents = if count == 1 { "agent" } else { "agents" };
        for agent_id in &outcome.archived {
            let mut parts = vec![format!("set: {count} {agents}")];
            if let Some(team) = led_team_name(snapshot, *agent_id) {
                parts.push(format!("team: {team}"));
            }
            if let Some(kept) = outcome
                .kept_holds
                .iter()
                .find(|kept| kept.agent_id == *agent_id)
            {
                let reason = kept.reason.as_deref().unwrap_or_default();
                parts.push(format!("hold kept: {reason}"));
            }
            self.ports.journal.archived(*agent_id, &parts.join("; "));
        }
    }
}

fn outcome_of(set: &ArchiveSet, written: (ArchiveSetId, Vec<KeptHold>)) -> ArchiveOutcome {
    let (set_id, kept_holds) = written;
    ArchiveOutcome {
        set_id,
        archived: set.agent_ids.clone(),
        ended_temps: set.temp_ids.clone(),
        teams: set.team_ids.clone(),
        kept_holds,
    }
}

/// The name of the team that the agent leads, when it leads one.
fn led_team_name(snapshot: &TreeSnapshot, agent_id: AgentId) -> Option<String> {
    let team_id = snapshot
        .rows
        .iter()
        .find(|row| row.agent_id == agent_id && row.role == Some(Role::Lead))?
        .team_id?;
    snapshot
        .teams
        .iter()
        .find(|team| team.id() == team_id)
        .map(|team| team.name().display().to_owned())
}

#[cfg(test)]
#[path = "archive_service.tests.rs"]
mod tests;
