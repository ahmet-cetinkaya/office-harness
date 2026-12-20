// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::AgentStore;
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;

const SWITCHED_ON: &str = "on";
const SWITCHED_OFF: &str = "off";

/// The agent after a switch save, and whether the switch changed.
#[derive(Debug, PartialEq, Eq)]
pub struct KeepAwakeSaved {
    pub agent: Agent,
    pub is_changed: bool,
}

/// Sets the keep-awake switch of an agent (`agent.keep_awake.set`, 0088). The
/// switch is not a definition field: no status locks it and the definition
/// version stays. Whether the agent is a CEO is the host's check, because the
/// role lives in the hierarchy module.
#[derive(Clone)]
pub struct SetKeepAwakeHandler {
    agents: Arc<dyn AgentStore>,
    journal: ActionJournal,
}

impl SetKeepAwakeHandler {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, journal: ActionJournal) -> Self {
        Self { agents, journal }
    }

    /// Stores the switch. A save that changes nothing writes and records
    /// nothing.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent and `Archived` for an archived one, so
    /// nothing is stored.
    pub fn handle(
        &self,
        agent_id: AgentId,
        is_on: bool,
    ) -> Result<KeepAwakeSaved, ApplicationError> {
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        if is_on == agent.keep_awake {
            return Ok(KeepAwakeSaved {
                agent,
                is_changed: false,
            });
        }
        self.agents.write_keep_awake(agent_id, is_on)?;
        agent.keep_awake = is_on;
        let detail = if is_on { SWITCHED_ON } else { SWITCHED_OFF };
        self.journal
            .record_detailed(agent_id, AgentAction::KeepAwakeChange, None, Some(detail))?;
        Ok(KeepAwakeSaved {
            agent,
            is_changed: true,
        })
    }
}

#[cfg(test)]
#[path = "set_keep_awake_handler.tests.rs"]
mod tests;
