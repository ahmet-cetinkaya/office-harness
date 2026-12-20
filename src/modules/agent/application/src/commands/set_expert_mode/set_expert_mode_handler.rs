// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::AgentStore;
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;

/// The agent after Expert mode was turned on or off, and whether the flag
/// changed.
#[derive(Debug, PartialEq, Eq)]
pub struct ExpertModeSet {
    pub agent: Agent,
    pub is_changed: bool,
}

/// Turns Expert mode on or off for one agent (0079 D7). Turning it off keeps
/// the custom text. Only the person's connection reaches this handler (D11).
#[derive(Clone)]
pub struct SetExpertModeHandler {
    agents: Arc<dyn AgentStore>,
    journal: ActionJournal,
}

impl SetExpertModeHandler {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, journal: ActionJournal) -> Self {
        Self { agents, journal }
    }

    /// Sets the flag. A call that changes nothing writes and records nothing.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent and `Archived` for an archived one.
    pub fn handle(
        &self,
        agent_id: AgentId,
        is_on: bool,
    ) -> Result<ExpertModeSet, ApplicationError> {
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        if agent.is_expert_mode == is_on {
            return Ok(ExpertModeSet {
                agent,
                is_changed: false,
            });
        }
        self.agents.write_expert_mode(agent_id, is_on)?;
        agent.is_expert_mode = is_on;
        let action = if is_on {
            AgentAction::ExpertModeOn
        } else {
            AgentAction::ExpertModeOff
        };
        self.journal.record(agent_id, action, None)?;
        Ok(ExpertModeSet {
            agent,
            is_changed: true,
        })
    }
}

#[cfg(test)]
#[path = "set_expert_mode_handler.tests.rs"]
mod tests;
