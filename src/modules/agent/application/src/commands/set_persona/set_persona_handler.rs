// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::errors::AgentError;
use agent_domain::value_objects::Persona;
use kernel::{AgentId, visible_text};

use crate::common::action_journal::ActionJournal;
use crate::common::briefing_text_gate::{BriefingTextGate, HeldBriefingTexts};
use crate::common::errors::ApplicationError;
use crate::common::interfaces::AgentStore;
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;

const NO_PERSONA: &str = "none";

/// The agent after a persona save, and whether the persona changed.
#[derive(Debug, PartialEq, Eq)]
pub struct PersonaSaved {
    pub agent: Agent,
    pub is_changed: bool,
}

/// Sets, edits, or clears the persona of an agent (`agent.persona.set`,
/// 0068 D6). A persona is not a definition field: no status locks it and the
/// definition version stays.
#[derive(Clone)]
pub struct SetPersonaHandler {
    agents: Arc<dyn AgentStore>,
    journal: ActionJournal,
    gate: BriefingTextGate,
}

impl SetPersonaHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        journal: ActionJournal,
        gate: BriefingTextGate,
    ) -> Self {
        Self {
            agents,
            journal,
            gate,
        }
    }

    /// Stores the persona that `text` holds, each stored secret value in it
    /// replaced (0096/FR-001); `None` or a blank text clears
    /// it. A save that changes nothing writes and records nothing.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one, and
    /// `Invalid` with the persona rule that the text breaks, so nothing is
    /// stored.
    pub fn handle(
        &self,
        agent_id: AgentId,
        text: Option<&str>,
    ) -> Result<PersonaSaved, ApplicationError> {
        let held = self.gate.hold();
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        let persona = text
            .map(|text| storable_persona(text, &held))
            .transpose()?
            .flatten();
        if persona == agent.persona {
            return Ok(PersonaSaved {
                agent,
                is_changed: false,
            });
        }
        self.agents.write_persona(agent_id, persona.as_ref())?;
        let detail = change_detail(agent.persona.as_ref(), persona.as_ref(), &held);
        agent.persona = persona;
        self.journal
            .record_detailed(agent_id, AgentAction::PersonaChange, None, Some(&detail))?;
        Ok(PersonaSaved {
            agent,
            is_changed: true,
        })
    }
}

/// The persona of a typed text as the office stores it: the rules hold for
/// the text as typed and again for the text with its values replaced.
pub(crate) fn storable_persona(
    text: &str,
    held: &HeldBriefingTexts<'_>,
) -> Result<Option<Persona>, AgentError> {
    let Some(typed) = Persona::parse(text)? else {
        return Ok(None);
    };
    Persona::parse(&held.replaced(typed.as_str()))
}

/// The old and the new persona with each stored secret value replaced and in
/// visible form, so neither a value nor a control character of either reaches
/// a reader of the action record (0068 D13, 0096/FR-001).
fn change_detail(
    old: Option<&Persona>,
    new: Option<&Persona>,
    held: &HeldBriefingTexts<'_>,
) -> String {
    format!("from {} to {}", shown(old, held), shown(new, held))
}

fn shown(persona: Option<&Persona>, held: &HeldBriefingTexts<'_>) -> String {
    persona.map_or_else(
        || NO_PERSONA.to_owned(),
        |persona| format!("\"{}\"", visible_text(&held.replaced(persona.as_str()))),
    )
}

#[cfg(test)]
#[path = "set_persona_handler.tests.rs"]
mod tests;
