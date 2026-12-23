// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::value_objects::SystemPrompt;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::briefing_text_gate::BriefingTextGate;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, Briefings, SystemPromptWrite};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;
use crate::common::system_prompt_detail::change_detail;

const EXPERT_MODE_OFF: &str = "Expert mode is off for this agent";

/// The agent after a system prompt save.
#[derive(Debug, PartialEq, Eq)]
pub struct SystemPromptSaved {
    pub agent: Agent,
}

/// Saves a custom system prompt for one agent (0079 D7). It refuses a save
/// while Expert mode is off. A system prompt is not a definition field: no
/// status locks it and the definition version stays.
#[derive(Clone)]
pub struct SetSystemPromptHandler {
    agents: Arc<dyn AgentStore>,
    briefings: Arc<dyn Briefings>,
    journal: ActionJournal,
    gate: BriefingTextGate,
}

impl SetSystemPromptHandler {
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

    /// Stores `text` as the custom system prompt, each stored secret value in
    /// it replaced (0096/FR-001). A text equal to the text in
    /// use is kept and recorded, like any other save.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one,
    /// `Invalid` with the rule that the text breaks, and `Refused` while
    /// Expert mode is off, so nothing is stored or recorded.
    pub fn handle(
        &self,
        agent_id: AgentId,
        text: &str,
    ) -> Result<SystemPromptSaved, ApplicationError> {
        let held = self.gate.hold();
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        let typed = SystemPrompt::parse(text)?;
        let system_prompt = SystemPrompt::parse(&held.replaced(typed.as_str()))?;
        // Read before the write: once the custom text is stored, the default
        // of a CEO is no longer read from the guide.
        let default_text = self.briefings.default_system_prompt(agent_id)?;
        // The flag is checked by the write itself, in one statement, so a
        // switch turned off after the load still refuses this save.
        let previous = match self
            .agents
            .write_system_prompt(agent_id, Some(&system_prompt))?
        {
            SystemPromptWrite::Written { previous } => previous,
            SystemPromptWrite::ExpertModeOff | SystemPromptWrite::NothingToClear => {
                return Err(ApplicationError::Refused(EXPERT_MODE_OFF.to_owned()));
            }
        };
        let before = previous
            .as_ref()
            .map(SystemPrompt::as_str)
            .or(default_text.as_deref());
        let detail = change_detail(before, Some(system_prompt.as_str()), held.redactor());
        agent.system_prompt = Some(system_prompt);
        self.journal.record_detailed(
            agent_id,
            AgentAction::SystemPromptChange,
            None,
            Some(&detail),
        )?;
        Ok(SystemPromptSaved { agent })
    }
}

#[cfg(test)]
#[path = "set_system_prompt_handler.tests.rs"]
mod tests;
