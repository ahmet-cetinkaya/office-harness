// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, PoisonError};

use agent_application::common::errors::ApplicationError;
use agent_application::common::interfaces::AgentStore;
use agent_application::queries::file_view::FileViewHandler;
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::services::{
    FileReference, ReferenceForm, ReferenceSide, ReferenceSource, references_message, split_command,
};
use agent_domain::value_objects::is_commit_id;
use hierarchy_application::commands::send_directive::{QueuedAnswer, SendDirectiveHandler};
use hierarchy_application::common::errors::HierarchyApplicationError;
use hierarchy_domain::EntryId;
use kernel::AgentId;

use super::answer_bridge::shown_place;
use super::reference_outcomes::ReferenceOutcomesBridge;
use super::{AcceptedAnswer, AnswerWake, SleepingAgents, StatusOrder};
use crate::bootstrap::ServerLog;

/// The refusal texts that the tray shows as given (0091/D10).
pub const REASON_NOT_RUNNING: &str = "The agent does not run.";
pub const REASON_AGENT_GONE: &str = "The agent is gone.";
/// The words of a store failure; the store's own message goes to the log
/// only.
pub const COULD_NOT_KEEP: &str = "The office could not keep the message.";

/// What `agent.references.send` carries.
pub struct ReferencesRequest {
    pub agent_id: AgentId,
    pub message: Option<String>,
    pub references: Vec<FileReference>,
}

/// A references message that the office took: its entry id, which the
/// `agent.references.settled` event names, and where it waits and why.
pub struct AcceptedReferences {
    pub entry_id: EntryId,
    pub shown: AcceptedAnswer,
}

/// Why a send was not taken: the wire error code follows from the kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferencesFailure {
    /// The request itself breaks a rule of its fields.
    Invalid(String),
    /// The office's state says no: the agent, a path, or the queue.
    Refused(String),
    Internal(String),
}

impl ReferencesFailure {
    fn could_not_keep() -> Self {
        Self::Internal(COULD_NOT_KEEP.to_owned())
    }

    /// The text of the refusal record.
    fn reason(&self) -> &str {
        match self {
            Self::Invalid(reason) | Self::Refused(reason) | Self::Internal(reason) => reason,
        }
    }
}

/// A message that the queue holds, and whether its agent needs a wake first.
struct Accepted {
    queued: QueuedAnswer,
    wakes: bool,
}

/// Accepts the person's references message (0091/D13): checks the agent, the
/// paths, and the text, puts the message in the agent's queue, and starts the
/// wake of an agent that sleeps, all under `StatusOrder`, so no status change
/// comes between the check and the queue. Each send leaves one record: the
/// accept, or the refusal.
#[derive(Clone)]
pub struct ReferencesBridge {
    handler: Arc<SendDirectiveHandler>,
    agents: Arc<dyn AgentStore>,
    file_view: FileViewHandler,
    status_order: StatusOrder,
    outcomes: ReferenceOutcomesBridge,
    wake: AnswerWake,
    sleeping: SleepingAgents,
    log: ServerLog,
}

/// The services that a references send joins.
pub struct ReferencesServices {
    pub handler: Arc<SendDirectiveHandler>,
    pub agents: Arc<dyn AgentStore>,
    pub file_view: FileViewHandler,
    pub status_order: StatusOrder,
    pub outcomes: ReferenceOutcomesBridge,
    pub wake: AnswerWake,
    pub sleeping: SleepingAgents,
    pub log: ServerLog,
}

impl ReferencesBridge {
    #[must_use]
    pub fn new(services: ReferencesServices) -> Self {
        Self {
            handler: services.handler,
            agents: services.agents,
            file_view: services.file_view,
            status_order: services.status_order,
            outcomes: services.outcomes,
            wake: services.wake,
            sleeping: services.sleeping,
            log: services.log,
        }
    }

    /// Takes the message or refuses it, and records which.
    ///
    /// # Errors
    /// `Invalid` or `Refused` with the text that the tray shows, or
    /// `Internal` with the fixed words when a store could not keep the
    /// message.
    pub fn send(
        &self,
        request: &ReferencesRequest,
    ) -> Result<AcceptedReferences, ReferencesFailure> {
        match self.check_and_queue(request) {
            Ok(Accepted { queued, wakes }) => {
                self.outcomes.accepted(&queued.entry);
                let shown = shown_place(&self.handler, request.agent_id, &queued);
                if wakes {
                    self.wake.start(queued.entry.target, queued.entry.entry_id);
                }
                Ok(AcceptedReferences {
                    entry_id: queued.entry.entry_id,
                    shown,
                })
            }
            Err(failure) => {
                self.record_refusal(request.agent_id, &failure);
                Err(failure)
            }
        }
    }

    fn check_and_queue(&self, request: &ReferencesRequest) -> Result<Accepted, ReferencesFailure> {
        let _status = self
            .status_order
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let agent = self.live_agent(request.agent_id)?;
        self.check_references(request)?;
        let text = message_of(&agent, request)?;
        let wakes = agent.status == AgentStatus::Asleep || self.sleeping.contains(agent.id);
        let queued = self.queue(request.agent_id, &text)?;
        Ok(Accepted { queued, wakes })
    }

    /// The agent, when a CLI runs or can be woken to take the message.
    fn live_agent(&self, agent_id: AgentId) -> Result<Agent, ReferencesFailure> {
        let agent = self
            .agents
            .find(agent_id)
            .map_err(|error| self.store_failure(&error.to_string()))?
            .ok_or_else(|| ReferencesFailure::Refused(REASON_AGENT_GONE.to_owned()))?;
        if agent.status.is_running() || agent.status == AgentStatus::Asleep {
            return Ok(agent);
        }
        Err(ReferencesFailure::Refused(REASON_NOT_RUNNING.to_owned()))
    }

    fn check_references(&self, request: &ReferencesRequest) -> Result<(), ReferencesFailure> {
        for (index, reference) in request.references.iter().enumerate() {
            check_commit(index, reference)?;
            self.file_view
                .check_reference_path(request.agent_id, &reference.path)
                .map_err(|error| path_failure(index, error))?;
        }
        Ok(())
    }

    fn queue(&self, agent_id: AgentId, text: &str) -> Result<QueuedAnswer, ReferencesFailure> {
        match self.handler.queue_references(agent_id, text) {
            Ok(queued) => Ok(queued),
            Err(HierarchyApplicationError::Refused(reason)) => {
                Err(ReferencesFailure::Refused(reason))
            }
            // The queue raised the storage alert of the failed push itself.
            Err(error) => {
                self.log
                    .error(&format!("a references message was not kept: {error}"));
                Err(ReferencesFailure::could_not_keep())
            }
        }
    }

    fn store_failure(&self, cause: &str) -> ReferencesFailure {
        self.log.error(&format!(
            "a references message could not be checked: {cause}"
        ));
        ReferencesFailure::could_not_keep()
    }

    /// A refusal of an agent that exists is recorded in its action record; a
    /// deleted agent has none.
    fn record_refusal(&self, agent_id: AgentId, failure: &ReferencesFailure) {
        let agent_exists = matches!(self.agents.find(agent_id), Ok(Some(_)));
        if agent_exists {
            self.outcomes.refused(agent_id, failure.reason());
        }
    }
}

/// The one line that the office types, in the form that the CLI of the agent
/// reads (0091/A5) and with the base of its worktree for an old side.
fn message_of(agent: &Agent, request: &ReferencesRequest) -> Result<String, ReferencesFailure> {
    let program = split_command(&agent.command).map_or_default(|(program, _)| program);
    let base = agent
        .worktree
        .as_ref()
        .map_or_default(|worktree| worktree.base.as_str());
    for (index, reference) in request.references.iter().enumerate() {
        check_diff_source(index, reference, base)?;
    }
    references_message(
        ReferenceForm::for_program(&program),
        request.message.as_deref(),
        &request.references,
        base,
    )
    .map_err(|refusal| ReferencesFailure::Invalid(refusal.to_string()))
}

/// The old side of a reference names a commit, and only a full commit id may
/// reach the typed text.
fn check_commit(index: usize, reference: &FileReference) -> Result<(), ReferencesFailure> {
    let is_named = reference.commit.as_deref().is_some_and(is_commit_id);
    if reference.side == ReferenceSide::Old && !is_named {
        return Err(ReferencesFailure::Invalid(format!(
            "Reference {} needs the full id of a commit.",
            index + 1
        )));
    }
    Ok(())
}

/// An old side against the base names the merge base of the agent's
/// worktree; an agent without one has no diff source to name.
fn check_diff_source(
    index: usize,
    reference: &FileReference,
    base: &str,
) -> Result<(), ReferencesFailure> {
    let needs_base =
        reference.side == ReferenceSide::Old && reference.source == ReferenceSource::AgainstBase;
    if needs_base && base.is_empty() {
        return Err(ReferencesFailure::Invalid(format!(
            "Reference {} has no lines or no commit to name.",
            index + 1
        )));
    }
    Ok(())
}

/// A path failure names the reference, counted from 1, because the tray
/// shows the text beside no one reference.
fn path_failure(index: usize, error: ApplicationError) -> ReferencesFailure {
    let place = index + 1;
    match error {
        ApplicationError::Invalid(reason) => {
            ReferencesFailure::Invalid(format!("Reference {place}: {reason}"))
        }
        ApplicationError::Internal(reason) => {
            ReferencesFailure::Internal(format!("Reference {place}: {reason}"))
        }
        other => ReferencesFailure::Refused(format!("Reference {place}: {other}")),
    }
}

#[cfg(test)]
#[path = "references_bridge.tests.rs"]
mod tests;
