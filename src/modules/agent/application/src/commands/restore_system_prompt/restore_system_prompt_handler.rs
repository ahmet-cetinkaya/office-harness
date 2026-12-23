// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::briefing_text_gate::BriefingTextGate;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, Briefings, SystemPromptWrite};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;
use crate::common::system_prompt_detail::change_detail;

/// The agent after a restore, and whether it had a custom text to drop.
#[derive(Debug, PartialEq, Eq)]
pub struct SystemPromptRestored {
    pub agent: Agent,
    pub is_changed: bool,
}

/// Gives an agent the default system prompt of its role back (0079 D7). It
/// needs no Expert mode: the person may always return to the default.
#[derive(Clone)]
pub struct RestoreSystemPromptHandler {
    agents: Arc<dyn AgentStore>,
    briefings: Arc<dyn Briefings>,
    journal: ActionJournal,
    gate: BriefingTextGate,
}

impl RestoreSystemPromptHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        briefings: Arc<dyn Briefings>,
        journal: ActionJournal,
        gate: BriefingTextGate,
    ) -> Self {
        Self {
            agents,
            briefings,
            journal,
            gate,
        }
    }

    /// Clears the custom text. An agent with none writes and records nothing.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent and `Archived` for an archived one.
    pub fn handle(&self, agent_id: AgentId) -> Result<SystemPromptRestored, ApplicationError> {
        let held = self.gate.hold();
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        let SystemPromptWrite::Written {
            previous: Some(custom),
        } = self.agents.write_system_prompt(agent_id, None)?
        else {
            return Ok(SystemPromptRestored {
                agent,
                is_changed: false,
            });
        };
        // Read after the write: the default of a CEO is read from the guide
        // only while the agent has no custom text.
        let default_text = self.briefings.default_system_prompt(agent_id)?;
        let detail = change_detail(
            Some(custom.as_str()),
            default_text.as_deref(),
            held.redactor(),
        );
        agent.system_prompt = None;
        self.journal.record_detailed(
            agent_id,
            AgentAction::SystemPromptRestore,
            None,
            Some(&detail),
        )?;
        Ok(SystemPromptRestored {
            agent,
            is_changed: true,
        })
    }
}

#[cfg(test)]
#[path = "restore_system_prompt_handler.tests.rs"]
mod tests;
