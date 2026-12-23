// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::services::SystemPromptFacts;
use agent_domain::value_objects::SYSTEM_PROMPT_MAX_CHARS;
use kernel::{AgentId, TextRedactor, redactor_of_now};

use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, Briefings};
use crate::common::lookup::require_agent;

/// Where the text in use comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemPromptSource {
    Default,
    Custom,
}

/// The system prompt field group of an agent (0079 D9): the text in use with
/// each stored secret value replaced, its source and length, the Expert mode
/// flag, and whether a restore has anything to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemPromptView {
    pub agent_id: AgentId,
    /// Empty for a CEO that has no default text and no custom text.
    pub text: String,
    pub source: SystemPromptSource,
    pub length: usize,
    pub max_length: usize,
    pub is_expert_mode: bool,
    /// True while a custom text exists, whatever Expert mode says (FR-007).
    pub can_restore: bool,
}

/// Reads the system prompt of an agent (`agent.system_prompt.get`, 0079 D9).
/// The text in use is read in one place with the briefing, so what the window
/// shows is what the agent is given.
#[derive(Clone)]
pub struct GetSystemPromptHandler {
    agents: Arc<dyn AgentStore>,
    briefings: Arc<dyn Briefings>,
    redactor: Arc<dyn TextRedactor>,
}

impl GetSystemPromptHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        briefings: Arc<dyn Briefings>,
        redactor: Arc<dyn TextRedactor>,
    ) -> Self {
        Self {
            agents,
            briefings,
            redactor,
        }
    }

    /// # Errors
    /// `NotFound` for an unknown agent, or `Storage`.
    pub fn handle(&self, agent_id: AgentId) -> Result<SystemPromptView, ApplicationError> {
        // Taken before the read, so a secret that is deleted in between does
        // not show its old value (0096 D10).
        let redactor = redactor_of_now(&self.redactor);
        let agent = require_agent(&*self.agents, agent_id)?;
        let facts = SystemPromptFacts {
            default_text: self.briefings.default_system_prompt(agent_id)?,
            custom_text: agent
                .system_prompt
                .as_ref()
                .map(|text| text.as_str().to_owned()),
        };
        let text = redactor.redact_text(facts.in_use().unwrap_or_default());
        let can_restore = facts.custom_text.is_some();
        Ok(SystemPromptView {
            agent_id,
            length: text.chars().count(),
            text,
            source: if can_restore {
                SystemPromptSource::Custom
            } else {
                SystemPromptSource::Default
            },
            max_length: SYSTEM_PROMPT_MAX_CHARS,
            is_expert_mode: agent.is_expert_mode,
            can_restore,
        })
    }
}

#[cfg(test)]
#[path = "get_system_prompt_handler.tests.rs"]
mod tests;
