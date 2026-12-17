// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::value_objects::Persona;
use kernel::{AgentId, visible_text};

use crate::common::action_journal::ActionJournal;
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
}

impl SetPersonaHandler {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>, journal: ActionJournal) -> Self {
        Self { agents, journal }
    }

    /// Stores the persona that `text` holds; `None` or a blank text clears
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
        let mut agent = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&agent)?;
        let persona = text.map(Persona::parse).transpose()?.flatten();
        if persona == agent.persona {
            return Ok(PersonaSaved {
                agent,
                is_changed: false,
            });
        }
        self.agents.write_persona(agent_id, persona.as_ref())?;
        let detail = change_detail(agent.persona.as_ref(), persona.as_ref());
        agent.persona = persona;
        self.journal
            .record_detailed(agent_id, AgentAction::PersonaChange, None, Some(&detail))?;
        Ok(PersonaSaved {
            agent,
            is_changed: true,
        })
    }
}

/// The old and the new persona in visible form, so no character of either
/// acts on a reader of the action record (0068 D13).
fn change_detail(old: Option<&Persona>, new: Option<&Persona>) -> String {
    format!("from {} to {}", shown(old), shown(new))
}

fn shown(persona: Option<&Persona>) -> String {
    persona.map_or_else(
        || NO_PERSONA.to_owned(),
        |persona| format!("\"{}\"", visible_text(persona.as_str())),
    )
}

#[cfg(test)]
#[path = "set_persona_handler.tests.rs"]
mod tests;
