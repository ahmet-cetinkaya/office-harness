// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use hierarchy_domain::{
    ArchiveSet, RestoreRefusal, RestoredPlace, Role, Team, TeamId, restore_places, restore_set,
};
use kernel::AgentId;
use thiserror::Error;

use crate::common::errors::HierarchyApplicationError;
use crate::common::interfaces::{
    ArchiveStore, ArchivedSnapshot, HierarchyStore, RestoreWrite, TreeSnapshot,
};
use crate::common::ports::{ArchiveAgents, ArchiveJournal};

/// What the window asks for: the agent, and the set that its question named
/// (0044 contract, stale checks). `expected.team_ids` holds the team of a
/// lead, or nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreRequest {
    pub agent_id: AgentId,
    pub expected: ArchiveSet,
}

/// What a restore did, for its answer and its records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreOutcome {
    pub restored: Vec<RestoredPlace>,
    /// The team of the agent that the person picked, when it led one.
    pub team_id: Option<TeamId>,
}

/// Why a restore changed nothing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RestoreError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    /// The set that the office computes differs from the one the question
    /// named; it carries the current set so the window asks again.
    #[error("conflict: the agents to restore changed since the question; ask again")]
    Stale(ArchiveSet),
    #[error("refused: the office has a CEO already")]
    CeoExists,
    #[error("storage failed: {0}")]
    Storage(String),
}

impl From<HierarchyApplicationError> for RestoreError {
    fn from(error: HierarchyApplicationError) -> Self {
        Self::Storage(error.to_string())
    }
}

/// The use case behind `agent.restore` (0044 D8): it checks the set against
/// the stored archive, decides the place of each agent, and writes the clear
/// marks and the places in one transaction, under the tree exclusion. It
/// starts no agent, wakes none, and changes no hold and no schedule.
pub struct RestoreService {
    store: Arc<dyn HierarchyStore>,
    archived: Arc<dyn ArchiveStore>,
    agents: Arc<dyn ArchiveAgents>,
    journal: Arc<dyn ArchiveJournal>,
}

impl RestoreService {
    #[must_use]
    pub fn new(
        store: Arc<dyn HierarchyStore>,
        archived: Arc<dyn ArchiveStore>,
        agents: Arc<dyn ArchiveAgents>,
        journal: Arc<dyn ArchiveJournal>,
    ) -> Self {
        Self {
            store,
            archived,
            agents,
            journal,
        }
    }

    /// # Errors
    /// `NotFound` when the agent is gone; `Conflict` when it is active;
    /// `Stale` with the current set when the set differs from the expected
    /// one; `CeoExists` when a CEO would join an active CEO; `Storage` when a
    /// read or the write fails, in which case nothing changed.
    pub fn handle(&self, request: &RestoreRequest) -> Result<RestoreOutcome, RestoreError> {
        let tree = self.store.tree_exclusion();
        let active = self.store.snapshot()?;
        let archived = self.archived.archived()?;
        let set = self.checked_set(request, &archived)?;
        let places = restore_places(
            &active.rows,
            &active.teams,
            &archived.agents,
            &archived.teams,
            &set,
        )
        .map_err(|RestoreRefusal::CeoExists| RestoreError::CeoExists)?;
        let write = RestoreWrite { places };
        self.archived.write_restore_held(&tree, &write)?;
        let outcome = RestoreOutcome {
            restored: write.places,
            team_id: set.team_ids.first().copied(),
        };
        self.record(&active, &archived, &outcome);
        Ok(outcome)
    }

    fn checked_set(
        &self,
        request: &RestoreRequest,
        archived: &ArchivedSnapshot,
    ) -> Result<ArchiveSet, RestoreError> {
        let Some(set) = restore_set(&archived.agents, &archived.teams, request.agent_id) else {
            return Err(self.not_archived(request.agent_id));
        };
        if set.is_same_as(&request.expected) {
            Ok(set)
        } else {
            Err(RestoreError::Stale(set))
        }
    }

    /// The agent is not among the archived ones: gone, or active.
    fn not_archived(&self, agent_id: AgentId) -> RestoreError {
        match self.agents.name_of(agent_id) {
            Ok(Some(name)) => RestoreError::Conflict(format!("{name} is not archived")),
            Ok(None) => RestoreError::NotFound("the agent does not exist".to_owned()),
            Err(message) => RestoreError::Storage(message),
        }
    }

    /// One entry per restored agent, naming its place (0044 D12).
    fn record(&self, active: &TreeSnapshot, archived: &ArchivedSnapshot, outcome: &RestoreOutcome) {
        let teams: Vec<&Team> = active.teams.iter().chain(&archived.teams).collect();
        for place in &outcome.restored {
            self.journal
                .restored(place.agent_id, &place_detail(place, &teams));
        }
    }
}

/// `place: <last place>` or `place: no team (<reason>)`.
fn place_detail(place: &RestoredPlace, teams: &[&Team]) -> String {
    if let Some(reason) = place.reason {
        return format!("place: no team ({})", reason.text());
    }
    let team_name = place
        .team_id
        .and_then(|team_id| teams.iter().find(|team| team.id() == team_id))
        .map(|team| team.name().display().to_owned());
    match (place.role, team_name) {
        (Some(Role::Ceo), _) => "place: CEO".to_owned(),
        (Some(Role::Lead), Some(team)) => format!("place: lead of team {team}"),
        (Some(Role::Member), Some(team)) => format!("place: member of team {team}"),
        _ => "place: no team".to_owned(),
    }
}

#[cfg(test)]
#[path = "restore_service.tests.rs"]
mod tests;
