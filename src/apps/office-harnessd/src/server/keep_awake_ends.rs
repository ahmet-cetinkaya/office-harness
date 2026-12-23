// SPDX-License-Identifier: AGPL-3.0-or-later

//! Which ends of a kept-awake CEO the office repairs by itself (0088/FR-005):
//! they join the notification list, and the person hears only when the office
//! gives up.

use std::sync::Arc;
use std::time::Duration;

use agent_application::common::interfaces::{AgentStore, SessionStore};
use agent_domain::entities::Session;
use hierarchy_application::HoldService;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::{HoldScope, Role};
use kernel::{AgentId, Timestamp};

use super::resume_run::{OfficeStarts, ResumeContext};
use crate::bootstrap::ServerLog;
use crate::bridges::RetriedEnds;

/// Reads what decides whether the keep-awake loop starts a CEO again.
pub(super) struct KeepAwakeEnds {
    agents: Arc<dyn AgentStore>,
    sessions: Arc<dyn SessionStore>,
    tree: Arc<TreeQuery>,
    holds: Arc<HoldService>,
    office_starts: OfficeStarts,
    check_period: Duration,
    log: ServerLog,
}

/// The last run of a kept-awake CEO.
#[derive(Debug, Clone, Copy)]
struct EndedRun {
    started_at: Timestamp,
    ended_at: Timestamp,
    /// The office made this start by itself.
    is_office_start: bool,
    /// The first moment from which a hold covers the CEO.
    held_since: Option<Timestamp>,
}

impl EndedRun {
    /// The office tries again after every end, except that a start of someone
    /// else that failed belongs to them, and a hold that was there at the end
    /// keeps the office from a start.
    fn is_retried(self, check_period: Duration) -> bool {
        let is_failed_start_of_others =
            !self.is_office_start && self.ran_for() < check_period.as_millis();
        let is_held_at_end = self.held_since.is_some_and(|since| since < self.ended_at);
        !is_failed_start_of_others && !is_held_at_end
    }

    fn ran_for(self) -> u128 {
        let millis = self.ended_at.as_unix_millis() - self.started_at.as_unix_millis();
        u128::try_from(millis).unwrap_or(0)
    }
}

impl KeepAwakeEnds {
    pub(super) fn new(context: &ResumeContext, tree: Arc<TreeQuery>, log: ServerLog) -> Self {
        Self {
            agents: Arc::clone(&context.store),
            sessions: Arc::clone(&context.sessions),
            tree,
            holds: Arc::clone(&context.holds),
            office_starts: context.office_starts.clone(),
            check_period: context.check_period,
            log,
        }
    }

    fn is_kept_awake_ceo(&self, agent_id: AgentId) -> Result<bool, String> {
        let agent = self
            .agents
            .find(agent_id)
            .map_err(|error| error.to_string())?;
        if !agent.is_some_and(|agent| agent.keep_awake && !agent.is_archived()) {
            return Ok(false);
        }
        let rows = self
            .tree
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        Ok(rows
            .iter()
            .any(|row| row.agent_id == agent_id && row.role == Some(Role::Ceo)))
    }

    fn last_run(&self, agent_id: AgentId) -> Result<Option<EndedRun>, String> {
        let sessions = self
            .sessions
            .list_for_agent(agent_id)
            .map_err(|error| error.to_string())?;
        let last_run = newest_ended(&sessions).map(|(started_at, ended_at)| EndedRun {
            started_at,
            ended_at,
            is_office_start: self.office_starts.holds(agent_id, started_at),
            held_since: self.held_since(agent_id),
        });
        Ok(last_run)
    }

    fn held_since(&self, agent_id: AgentId) -> Option<Timestamp> {
        let view = self.holds.list();
        view.office
            .into_iter()
            .chain(view.agents)
            .filter(|hold| {
                matches!(hold.scope, HoldScope::Office) || hold.scope == HoldScope::Agent(agent_id)
            })
            .map(|hold| hold.since)
            .min()
    }
}

/// The start and the end of the newest session that has ended; `sessions` come
/// newest first. The end of a continue is told while its fallback may already
/// run (0013/FR-004), so the newest session can be the wrong one.
fn newest_ended(sessions: &[Session]) -> Option<(Timestamp, Timestamp)> {
    sessions
        .iter()
        .find_map(|session| Some((session.started_at, session.ended_at?)))
}

impl RetriedEnds for KeepAwakeEnds {
    /// A failed read answers no, so the person hears of an end rather than not.
    fn is_retried(&self, agent_id: AgentId) -> bool {
        let last_run = self.is_kept_awake_ceo(agent_id).and_then(|is_kept| {
            if is_kept {
                self.last_run(agent_id)
            } else {
                Ok(None)
            }
        });
        match last_run {
            Ok(run) => run.is_some_and(|run| run.is_retried(self.check_period)),
            Err(error) => {
                self.log.error(&format!(
                    "an end of an agent notifies, because its keep-awake state cannot be read: {error}"
                ));
                false
            }
        }
    }
}

#[cfg(test)]
#[path = "keep_awake_ends.tests.rs"]
mod tests;
