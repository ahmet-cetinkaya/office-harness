// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::{Agent, Session, TaskSession};
use agent_domain::errors::AgentError;
use agent_domain::value_objects::{GivenSessionName, SessionId, SessionName};
use kernel::{Actor, AgentId, visible_text};

use crate::common::action_journal::ActionJournal;
use crate::common::briefing_text_gate::{BriefingTextGate, HeldBriefingTexts};
use crate::common::continuation::adapter_of;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    AgentStore, CliAdapters, ProjectStore, SessionNameStore, SessionStore, TaskStore,
};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::{AgentAction, SessionNameChange, SessionNameWrite, StoredSessionName};

const NO_NAME: &str = "none";
const NO_SESSION: &str = "the agent has no session yet";
const NAMED_BY_PERSON: &str = "the person named this session";

/// The current session of an agent after a rename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRenamed {
    /// The latest run of the renamed session.
    pub run_id: SessionId,
    pub name: StoredSessionName,
}

/// The stores that a rename reads.
#[derive(Clone)]
pub struct RenameSessionStores {
    pub agents: Arc<dyn AgentStore>,
    pub projects: Arc<dyn ProjectStore>,
    pub sessions: Arc<dyn SessionStore>,
    pub tasks: Arc<dyn TaskStore>,
    pub names: Arc<dyn SessionNameStore>,
}

/// Renames the current session of an agent in the office (`session.rename`,
/// 0102 D2). It starts, stops, and types nothing; the caller has checked that
/// the actor may rename a session of this agent.
#[derive(Clone)]
pub struct RenameSessionHandler {
    stores: RenameSessionStores,
    adapters: Arc<dyn CliAdapters>,
    journal: ActionJournal,
    gate: BriefingTextGate,
}

impl RenameSessionHandler {
    #[must_use]
    pub fn new(
        stores: RenameSessionStores,
        adapters: Arc<dyn CliAdapters>,
        journal: ActionJournal,
        gate: BriefingTextGate,
    ) -> Self {
        Self {
            stores,
            adapters,
            journal,
            gate,
        }
    }

    /// Stores `text` as the name, each stored secret value in it replaced.
    /// `None` clears the name of the person, which only the person can ask.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Archived` for an archived one,
    /// `Invalid` for a text that breaks a rule of a name and for an agent
    /// with no session, and `Refused` for an agent that asks while the
    /// session has a name of the person. Nothing changes then.
    pub fn handle(
        &self,
        agent_id: AgentId,
        text: Option<&str>,
        actor: &Actor,
    ) -> Result<SessionRenamed, ApplicationError> {
        let held = self.gate.hold();
        let agent = require_agent(&*self.stores.agents, agent_id)?;
        refuse_archived(&agent)?;
        let run = self.current_run(agent_id)?;
        let change = match (text, actor) {
            (None, Actor::User) => {
                SessionNameChange::Cleared(self.formed_name(&agent, &run, &held)?)
            }
            // An agent that gives no name breaks the rule of an empty one.
            (text, actor) => given_change(&storable_name(text.unwrap_or_default(), &held)?, actor),
        };
        match self.stores.names.rename(run.id, &change)? {
            SessionNameWrite::NamedByPerson => {
                Err(ApplicationError::Refused(NAMED_BY_PERSON.to_owned()))
            }
            SessionNameWrite::Written { before, after } => {
                let detail = format!("from {} to {}", shown(&before, &held), shown(&after, &held));
                self.journal.record_detailed(
                    agent_id,
                    AgentAction::SessionRename,
                    None,
                    Some(&detail),
                )?;
                Ok(SessionRenamed {
                    run_id: run.id,
                    name: after,
                })
            }
        }
    }

    /// The latest run whose CLI started: a failed start holds no session.
    fn current_run(&self, agent_id: AgentId) -> Result<Session, ApplicationError> {
        self.stores
            .sessions
            .list_for_agent(agent_id)?
            .into_iter()
            .find(Session::has_started)
            .ok_or_else(|| ApplicationError::Invalid(NO_SESSION.to_owned()))
    }

    /// The name that the office gives a task session itself (0052/FR-003);
    /// `None` for a run that holds no task.
    fn formed_name(
        &self,
        agent: &Agent,
        run: &Session,
        held: &HeldBriefingTexts<'_>,
    ) -> Result<Option<String>, ApplicationError> {
        let Some(task_session) = self.task_session_of(run)? else {
            return Ok(None);
        };
        let task_name = self
            .stores
            .tasks
            .find_task(&task_session.task_id)?
            .map_or_else(String::new, |task| task.name);
        let project = match agent.project_id {
            Some(project_id) => self.stores.projects.find(project_id)?,
            None => None,
        };
        let limit = adapter_of(&*self.adapters, &agent.command)?
            .session_naming()
            .max_chars();
        let formed = SessionName::form(
            project.as_ref().map(|project| project.name.as_str()),
            &task_name,
            &task_session.task_id,
            limit,
        );
        Ok(Some(held.replaced(formed.as_str())))
    }

    fn task_session_of(&self, run: &Session) -> Result<Option<TaskSession>, ApplicationError> {
        match run.task_session_id {
            Some(id) => Ok(self.stores.tasks.find_task_session(id)?),
            None => Ok(None),
        }
    }
}

fn given_change(name: &GivenSessionName, actor: &Actor) -> SessionNameChange {
    let name = name.as_str().to_owned();
    match actor {
        Actor::User => SessionNameChange::ByPerson(name),
        Actor::Agent(_) | Actor::Office | Actor::Schedule(_) => SessionNameChange::ByAgent(name),
    }
}

/// The name as the office stores it: the rules hold for the text as given and
/// again for the text with its values replaced.
fn storable_name(text: &str, held: &HeldBriefingTexts<'_>) -> Result<GivenSessionName, AgentError> {
    let given = GivenSessionName::parse(text)?;
    GivenSessionName::parse(&held.replaced(given.as_str()))
}

/// A name for the action record: no secret value and no control character of
/// an older name reaches its reader.
fn shown(name: &StoredSessionName, held: &HeldBriefingTexts<'_>) -> String {
    name.name.as_deref().map_or_else(
        || NO_NAME.to_owned(),
        |name| format!("\"{}\"", visible_text(&held.replaced(name))),
    )
}

#[cfg(test)]
#[path = "rename_session_handler.tests.rs"]
mod tests;
