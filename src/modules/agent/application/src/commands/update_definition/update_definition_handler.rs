// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::{
    Agent, DefinitionChange, DefinitionField, DefinitionOutcome, DefinitionRule, FieldFailure,
};
use agent_domain::value_objects::{
    AgentChangeMark, ApprovedField, ApprovedSettings, DefinitionApproval, DefinitionWrite,
    DisplayName, PendingValue,
};
use kernel::{Actor, AgentId};

use crate::common::action_journal::ActionJournal;
use crate::common::actor_scope::ActorScope;
use crate::common::approval_scope::ApprovalScope;
use crate::common::errors::{ApplicationError, PortError};
use crate::common::interfaces::{AgentStore, ProjectStore};
use crate::common::lookup::{refuse_archived, require_agent};
use crate::common::models::AgentAction;

const NO_FIELD_MESSAGE: &str = "name, command, working_folder, or project_id is required";
const LOCKED_BY_STATUS_MESSAGE: &str = "an agent that is running or asleep keeps this field";
const MOVED_TWICE_MESSAGE: &str = "the agent was changed by another save; try again";
const STATUS_LOCKED_FIELDS: [DefinitionField; 3] = [
    DefinitionField::Command,
    DefinitionField::WorkingFolder,
    DefinitionField::Project,
];
const FIELD_SEPARATOR: &str = ", ";
const PERSON_SAVE_DROPPED_REASON: &str = "the person saved the field";
const STALE_NAME_MESSAGE: &str = "the agent is now named";

/// Why a definition save did not happen.
#[derive(Debug, PartialEq, Eq)]
pub enum DefinitionError {
    /// Fields that break a rule; nothing is changed.
    Invalid(Vec<FieldFailure>),
    /// Fields that the agent keeps now (status or worktree); nothing is
    /// changed.
    Refused(Vec<FieldFailure>),
    /// A request without a field, a missing agent, a second version clash,
    /// or a storage failure.
    Failed(ApplicationError),
}

impl From<ApplicationError> for DefinitionError {
    fn from(error: ApplicationError) -> Self {
        Self::Failed(error)
    }
}

impl From<PortError> for DefinitionError {
    fn from(error: PortError) -> Self {
        Self::Failed(error.into())
    }
}

/// The agent after a save and the fields it changed, by name only. No
/// field changed when the request held only values the agent already has.
/// `dropped_pending` names the pending own changes that the person's save
/// dropped, so the host can record a note (0074 FR-004).
#[derive(Debug, PartialEq, Eq)]
pub struct DefinitionSaved {
    pub agent: Agent,
    pub changed: Vec<DefinitionField>,
    pub dropped_pending: Vec<ApprovedField>,
}

/// Changes the name, command, working folder, or project of an agent for the
/// person or for an agent of its subtree (`agent.update`, 0037); the actor
/// scope names who asked. One kept save writes one action record
/// entry; a save that changes nothing writes none.
#[derive(Clone)]
pub struct UpdateDefinitionHandler {
    agents: Arc<dyn AgentStore>,
    projects: Arc<dyn ProjectStore>,
    journal: ActionJournal,
}

impl UpdateDefinitionHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        projects: Arc<dyn ProjectStore>,
        journal: ActionJournal,
    ) -> Self {
        Self {
            agents,
            projects,
            journal,
        }
    }

    /// Checks the change against the agent as stored and writes it. When
    /// another save moved the version meanwhile, the agent is read again and
    /// the change is checked once more; a second clash is a conflict. No lock
    /// is held between the read and the write.
    ///
    /// # Errors
    /// `Invalid` for every field that breaks a rule, `Refused` for every
    /// field that the status or the worktree keeps, and `Failed` with
    /// `Invalid` for a request without a field, or with `NotFound`,
    /// `Archived` for an archived agent, `Conflict`, or the storage failure.
    pub fn handle(
        &self,
        agent_id: AgentId,
        change: &DefinitionChange,
    ) -> Result<DefinitionSaved, DefinitionError> {
        self.handle_if_named(agent_id, change, None)
    }

    /// As [`Self::handle`], but only while the stored name is
    /// `expected_name`, the name the window showed when its rename field
    /// opened (0040 FR-005). `None` skips the check.
    ///
    /// # Errors
    /// As [`Self::handle`], and `Failed` with `Conflict` naming the current
    /// name when the stored name is not `expected_name`.
    pub fn handle_if_named(
        &self,
        agent_id: AgentId,
        change: &DefinitionChange,
        expected_name: Option<&str>,
    ) -> Result<DefinitionSaved, DefinitionError> {
        self.save(agent_id, change, expected_name, ApprovalScope::is_entered())
    }

    /// As [`Self::handle_if_named`] for the person's own save: a kept change
    /// of the command or the working folder writes the approved value of that
    /// field, clears its agent-change mark, and drops a pending change of it
    /// (0074 D10). The accept of a confirmation item calls it; the window's
    /// own saves get the same through [`ApprovalScope`]. The actor never
    /// implies this approval.
    ///
    /// # Errors
    /// As [`Self::handle_if_named`].
    pub fn handle_approved_if_named(
        &self,
        agent_id: AgentId,
        change: &DefinitionChange,
        expected_name: Option<&str>,
    ) -> Result<DefinitionSaved, DefinitionError> {
        self.save(agent_id, change, expected_name, true)
    }

    /// The person-approved command and folder of `agent_id`, its agent-change
    /// marks, and its pending own change, or `None` when the agent is gone
    /// (0074 FR-010).
    ///
    /// # Errors
    /// The storage failure.
    pub fn approved_settings(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<ApprovedSettings>, PortError> {
        self.agents.approved_settings(agent_id)
    }

    /// Saves the current command and folder of `agent_id` as approved by the
    /// person: an accepted grant item approves the values it showed (0074
    /// FR-010).
    ///
    /// # Errors
    /// The storage failure.
    pub fn approve_current(&self, agent_id: AgentId) -> Result<(), PortError> {
        self.agents.approve_current(agent_id)
    }

    /// Checks `change` against the stored agent as a save would, and writes
    /// nothing: the agent as the change would leave it, so a request that
    /// breaks a rule is refused before anyone is asked about it (0074 D8).
    ///
    /// # Errors
    /// As [`Self::handle`] for the rules, and `Failed` with `NotFound` or
    /// `Archived` for a missing or archived agent.
    pub fn check(
        &self,
        agent_id: AgentId,
        change: &DefinitionChange,
    ) -> Result<Agent, DefinitionError> {
        let current = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&current)?;
        self.checked(&current, change)
    }

    /// Whether the agent's status keeps its command and folder now.
    ///
    /// # Errors
    /// `Failed` with `NotFound` for a missing agent.
    pub fn locks_definition(&self, agent_id: AgentId) -> Result<bool, DefinitionError> {
        let current = require_agent(&*self.agents, agent_id)?;
        Ok(current.status.locks_definition())
    }

    /// Keeps an accepted own change of `field` until the agent stops.
    ///
    /// # Errors
    /// The storage failure, or `NotFound`.
    pub fn set_pending(
        &self,
        agent_id: AgentId,
        field: ApprovedField,
        value: &str,
        item_id: &str,
    ) -> Result<(), PortError> {
        self.agents.set_pending(agent_id, field, value, item_id)
    }

    /// Takes the pending value of `field`, which clears it.
    ///
    /// # Errors
    /// The storage failure.
    pub fn take_pending(
        &self,
        agent_id: AgentId,
        field: ApprovedField,
    ) -> Result<Option<PendingValue>, PortError> {
        self.agents.take_pending(agent_id, field)
    }

    /// Clears both pending values and writes one record entry with `reason`
    /// when there was one. Returns whether any was cleared.
    ///
    /// # Errors
    /// The storage failure.
    pub fn drop_pending(&self, agent_id: AgentId, reason: &str) -> Result<bool, ApplicationError> {
        let command = self
            .agents
            .clear_pending(agent_id, ApprovedField::Command)?;
        let folder = self
            .agents
            .clear_pending(agent_id, ApprovedField::WorkingFolder)?;
        let was_pending = command || folder;
        if was_pending {
            self.note_pending_dropped(agent_id, reason)?;
        }
        Ok(was_pending)
    }

    /// Writes the record entry of a pending change that was dropped.
    ///
    /// # Errors
    /// `Storage` when the entry cannot be written.
    pub fn note_pending_dropped(
        &self,
        agent_id: AgentId,
        reason: &str,
    ) -> Result<(), ApplicationError> {
        self.journal.record_detailed(
            agent_id,
            AgentAction::PendingChangeDropped,
            None,
            Some(reason),
        )
    }

    fn save(
        &self,
        agent_id: AgentId,
        change: &DefinitionChange,
        expected_name: Option<&str>,
        is_person_approved: bool,
    ) -> Result<DefinitionSaved, DefinitionError> {
        if change == &DefinitionChange::default() {
            return Err(DefinitionError::Failed(ApplicationError::Invalid(
                NO_FIELD_MESSAGE.to_owned(),
            )));
        }
        let current = require_agent(&*self.agents, agent_id)?;
        refuse_archived(&current)?;
        let approval = self.approval(is_person_approved);
        if let Some(saved) = self.attempt(&current, change, expected_name, &approval)? {
            return Ok(saved);
        }
        let reread = require_agent(&*self.agents, agent_id)?;
        match self.attempt(&reread, change, expected_name, &approval)? {
            Some(saved) => Ok(saved),
            None => Err(DefinitionError::Failed(ApplicationError::Conflict(
                MOVED_TWICE_MESSAGE.to_owned(),
            ))),
        }
    }

    /// The approved columns a save writes: the person's flag wins; otherwise
    /// an agent actor leaves its mark, and any other actor writes none.
    fn approval(&self, is_person_approved: bool) -> DefinitionApproval {
        let agent_change = match ActorScope::current() {
            Actor::Agent(agent_id) if !is_person_approved => Some(AgentChangeMark {
                agent_id,
                at: self.journal.now(),
            }),
            _ => None,
        };
        DefinitionApproval {
            is_person_approved,
            agent_change,
        }
    }

    /// `None` when another save or a start moved the definition version
    /// first.
    fn attempt(
        &self,
        current: &Agent,
        change: &DefinitionChange,
        expected_name: Option<&str>,
        approval: &DefinitionApproval,
    ) -> Result<Option<DefinitionSaved>, DefinitionError> {
        if let Some(expected) = expected_name
            && current.name.as_str() != expected
        {
            return Err(DefinitionError::Failed(ApplicationError::Conflict(
                format!("{STALE_NAME_MESSAGE} {}", current.name),
            )));
        }
        let next = self.checked(current, change)?;
        let changed = current.changed_fields(&next);
        if changed.is_empty() {
            return Ok(Some(DefinitionSaved {
                agent: current.clone(),
                changed,
                dropped_pending: Vec::new(),
            }));
        }
        let DefinitionWrite {
            outcome,
            dropped_pending,
        } = self
            .agents
            .update_definition_approved(current, &next, approval)?;
        match outcome {
            DefinitionOutcome::Kept(agent) => {
                self.record(current, &agent, &changed)?;
                if !dropped_pending.is_empty() {
                    self.note_pending_dropped(agent.id, PERSON_SAVE_DROPPED_REASON)?;
                }
                Ok(Some(DefinitionSaved {
                    agent: *agent,
                    changed,
                    dropped_pending,
                }))
            }
            DefinitionOutcome::VersionMoved => Ok(None),
            DefinitionOutcome::Locked(fields) => Err(DefinitionError::Refused(
                fields.into_iter().map(locked_by_status).collect(),
            )),
            DefinitionOutcome::NotFound => Err(DefinitionError::Failed(
                ApplicationError::NotFound(format!("agent {} was not found", current.id)),
            )),
            DefinitionOutcome::Taken => {
                Err(DefinitionError::Invalid(vec![FieldFailure::taken_name()]))
            }
            DefinitionOutcome::UnknownProject => Err(DefinitionError::Invalid(vec![
                FieldFailure::unknown_project(),
            ])),
        }
    }

    /// The agent as the change would leave it, or every field that fails.
    fn checked(
        &self,
        current: &Agent,
        change: &DefinitionChange,
    ) -> Result<Agent, DefinitionError> {
        let taken_name = self.taken_name(current, change)?;
        let unknown_project = self.unknown_project(current, change)?;
        let failures = match current.redefine(change) {
            Ok(next) if taken_name.is_none() && unknown_project.is_none() => return Ok(next),
            Ok(_) => Vec::new(),
            Err(failures) => failures,
        };
        let all = taken_name
            .into_iter()
            .chain(failures)
            .chain(unknown_project)
            .collect();
        Err(classify(current, change, all))
    }

    /// The store decides `taken` at the write; looking first lets one answer
    /// name it beside the other failing fields. The store keeps the last word
    /// for a name taken in between.
    fn taken_name(
        &self,
        current: &Agent,
        change: &DefinitionChange,
    ) -> Result<Option<FieldFailure>, DefinitionError> {
        let Some(Ok(name)) = change
            .name
            .as_deref()
            .map(|text| DisplayName::parse("name", text))
        else {
            return Ok(None);
        };
        let key = name.uniqueness_key();
        if key == current.name.uniqueness_key() {
            return Ok(None);
        }
        let agents = self.agents.list()?;
        let holder = agents
            .iter()
            .find(|other| other.id != current.id && other.name.uniqueness_key() == key);
        Ok(holder.map(|holder| {
            if holder.is_archived() {
                FieldFailure::name_taken_by_archived()
            } else {
                FieldFailure::taken_name()
            }
        }))
    }

    fn unknown_project(
        &self,
        current: &Agent,
        change: &DefinitionChange,
    ) -> Result<Option<FieldFailure>, DefinitionError> {
        let Some(Some(project_id)) = change.project_id else {
            return Ok(None);
        };
        if Some(project_id) == current.project_id {
            return Ok(None);
        }
        let is_missing = self.projects.find(project_id)?.is_none();
        Ok(is_missing.then(FieldFailure::unknown_project))
    }

    fn record(
        &self,
        before: &Agent,
        kept: &Agent,
        changed: &[DefinitionField],
    ) -> Result<(), ApplicationError> {
        self.journal.record_detailed(
            kept.id,
            AgentAction::DefinitionChange,
            None,
            Some(&definition_detail(before, kept, changed)),
        )
    }
}

/// Rule failures win over locks: the person fixes the values first.
fn classify(
    current: &Agent,
    change: &DefinitionChange,
    failures: Vec<FieldFailure>,
) -> DefinitionError {
    let (locked, invalid): (Vec<_>, Vec<_>) = failures
        .into_iter()
        .partition(|failure| failure.rule == DefinitionRule::Locked);
    if invalid.is_empty() {
        DefinitionError::Refused(with_status_locks(current, change, locked))
    } else {
        DefinitionError::Invalid(invalid)
    }
}

/// Every field that the status keeps and the request changes is listed, also
/// when the worktree already locked another one, so the person sees all of
/// them at once.
fn with_status_locks(
    current: &Agent,
    change: &DefinitionChange,
    locked: Vec<FieldFailure>,
) -> Vec<FieldFailure> {
    if !current.status.locks_definition() {
        return locked;
    }
    let named = named_status_locked_fields(current, change);
    STATUS_LOCKED_FIELDS
        .into_iter()
        .filter_map(|field| {
            let existing = locked.iter().find(|failure| failure.field == field);
            match existing {
                Some(failure) => Some(failure.clone()),
                None => named.contains(&field).then(|| locked_by_status(field)),
            }
        })
        .collect()
}

/// The fields a running agent keeps that the request would change.
fn named_status_locked_fields(current: &Agent, change: &DefinitionChange) -> Vec<DefinitionField> {
    let command = change
        .command
        .as_deref()
        .is_some_and(|text| text.trim() != current.command.as_str());
    let folder = change.working_folder.as_ref().is_some_and(|folder| {
        let folder = (!folder.as_os_str().is_empty()).then(|| folder.clone());
        folder != current.working_folder
    });
    let project = change
        .project_id
        .is_some_and(|project| project != current.project_id);
    [
        (DefinitionField::Command, command),
        (DefinitionField::WorkingFolder, folder),
        (DefinitionField::Project, project),
    ]
    .into_iter()
    .filter_map(|(field, is_named)| is_named.then_some(field))
    .collect()
}

fn locked_by_status(field: DefinitionField) -> FieldFailure {
    FieldFailure::new(field, DefinitionRule::Locked, LOCKED_BY_STATUS_MESSAGE)
}

/// Names the fields, and for a rename both names. It never holds a command.
fn definition_detail(before: &Agent, after: &Agent, changed: &[DefinitionField]) -> String {
    let names = changed
        .iter()
        .map(|field| field.label())
        .collect::<Vec<_>>()
        .join(FIELD_SEPARATOR);
    if changed.contains(&DefinitionField::Name) {
        format!("fields: {names}; name: {} -> {}", before.name, after.name)
    } else {
        format!("fields: {names}")
    }
}

#[cfg(test)]
#[path = "update_definition_handler.tests.rs"]
mod tests;
