// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::{Agent, DefinitionOutcome};
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{
    ApprovedField, ApprovedSettings, DefinitionApproval, DefinitionWrite, KeepAwakeRow, Objective,
    OwnChange, PendingValue, Persona, SystemPrompt, TaskText,
};
use kernel::AgentId;

use crate::common::errors::PortError;

/// What a write of the custom system prompt did (0079 D7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SystemPromptWrite {
    /// The write took effect; `previous` is the custom text that it replaced
    /// or cleared.
    Written { previous: Option<SystemPrompt> },
    /// A custom text was refused because Expert mode is off.
    ExpertModeOff,
    /// A clear found no custom text to drop.
    NothingToClear,
}

/// The stored agents.
pub trait AgentStore: Send + Sync {
    /// # Errors
    /// `Duplicate` when another agent has the name, ignoring case.
    fn insert(&self, agent: &Agent) -> Result<(), PortError>;

    /// # Errors
    /// `Storage`.
    fn find(&self, id: AgentId) -> Result<Option<Agent>, PortError>;

    /// # Errors
    /// `Storage`.
    fn list(&self) -> Result<Vec<Agent>, PortError>;

    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn update_status(&self, id: AgentId, status: AgentStatus) -> Result<(), PortError>;

    /// Sets the status only while the stored definition version is still
    /// `version`, so a start that read the definition before a save never
    /// runs on the old values. Returns false, changing nothing, when the
    /// version moved or the agent does not exist.
    ///
    /// # Errors
    /// `Storage`.
    fn update_status_at_version(
        &self,
        id: AgentId,
        status: AgentStatus,
        version: u32,
    ) -> Result<bool, PortError> {
        // Optional capability, as `update_definition`.
        let _ = (id, status, version);
        Err(PortError::Storage {
            message: "this store cannot write a status at a definition version".to_owned(),
            is_disk_failure: false,
        })
    }

    /// Stores the task text, or clears it for `None`.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn update_task(&self, id: AgentId, task: Option<&TaskText>) -> Result<(), PortError>;

    /// Replaces the objective of a temp agent, which the person edited while
    /// it waited to be typed (0058/D8).
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist or is no temp.
    fn update_temp_objective(&self, id: AgentId, objective: &Objective) -> Result<(), PortError>;

    /// Writes the definition of `next` over `current` in one step, only when
    /// the stored version is still the one of `current`, and, for a change of
    /// command, working folder, or project, only while the status does not
    /// lock the definition. Before such a change, the agent's sessions from
    /// before the origin was stored get the program and folder of `current`.
    ///
    /// # Errors
    /// `Storage`. Every other result is an outcome.
    fn update_definition(
        &self,
        current: &Agent,
        next: &Agent,
    ) -> Result<DefinitionOutcome, PortError> {
        // Optional capability: a store that does not keep definition versions
        // refuses the write instead of ignoring the version guard.
        let _ = (current, next);
        Err(PortError::Storage {
            message: "this store cannot update a definition".to_owned(),
            is_disk_failure: false,
        })
    }

    /// As [`Self::update_definition`], and in the same step writes the
    /// approved columns of the changed command and working folder as
    /// `approval` says (0074 D10), dropping a pending change of a field that
    /// the person's save changed.
    ///
    /// # Errors
    /// `Storage`. Every other result is an outcome.
    fn update_definition_approved(
        &self,
        current: &Agent,
        next: &Agent,
        approval: &DefinitionApproval,
    ) -> Result<DefinitionWrite, PortError> {
        // A store without approved columns serves only a save that writes none.
        if !approval.is_empty() {
            return Err(unsupported("write approved settings"));
        }
        Ok(DefinitionWrite {
            outcome: self.update_definition(current, next)?,
            dropped_pending: Vec::new(),
        })
    }

    /// Copies the stored command and working folder to the approved ones and
    /// clears both agent-change marks: the agent was created by the person or
    /// the person accepted it as shown.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn approve_current(&self, id: AgentId) -> Result<(), PortError> {
        let _ = id;
        Err(unsupported("approve settings"))
    }

    /// Stores an accepted own change that waits for the agent to stop, all
    /// its fields or none. A newer value of the same field replaces it; a
    /// field that is not part of `change` keeps its own.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn set_pending(
        &self,
        id: AgentId,
        change: OwnChange<'_>,
        item_id: &str,
    ) -> Result<(), PortError> {
        let _ = (id, change, item_id);
        Err(unsupported("keep a pending change"))
    }

    /// Returns the pending value of a field and clears it.
    ///
    /// # Errors
    /// `Storage`.
    fn take_pending(
        &self,
        id: AgentId,
        field: ApprovedField,
    ) -> Result<Option<PendingValue>, PortError> {
        let _ = (id, field);
        Err(unsupported("keep a pending change"))
    }

    /// Clears the pending value of a field and returns whether there was one.
    ///
    /// # Errors
    /// `Storage`.
    fn clear_pending(&self, id: AgentId, field: ApprovedField) -> Result<bool, PortError> {
        let _ = (id, field);
        Err(unsupported("keep a pending change"))
    }

    /// The approved values, the agent-change marks, and the pending values of
    /// an agent; `None` when the agent does not exist.
    ///
    /// # Errors
    /// `Storage`.
    fn approved_settings(&self, id: AgentId) -> Result<Option<ApprovedSettings>, PortError> {
        let _ = id;
        Err(unsupported("read approved settings"))
    }

    /// Replaces the persona of an agent; `None` clears it (0068 D6).
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn write_persona(&self, id: AgentId, persona: Option<&Persona>) -> Result<(), PortError> {
        // Optional capability, as `update_definition` is.
        let _ = (id, persona);
        Err(PortError::Storage {
            message: "this store cannot write a persona".to_owned(),
            is_disk_failure: false,
        })
    }

    /// Replaces the custom system prompt of an agent; `None` clears it and
    /// needs no Expert mode (0079 D7). The custom text that it replaces is
    /// read in the same step, so a record of the change names the text that
    /// was really replaced.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn write_system_prompt(
        &self,
        id: AgentId,
        system_prompt: Option<&SystemPrompt>,
    ) -> Result<SystemPromptWrite, PortError> {
        // Optional capability, as `update_definition` is.
        let _ = (id, system_prompt);
        Err(PortError::Storage {
            message: "this store cannot write a system prompt".to_owned(),
            is_disk_failure: false,
        })
    }

    /// Turns Expert mode on or off for an agent; its custom text stays (0079).
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn write_expert_mode(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        // Optional capability, as `update_definition` is.
        let _ = (id, is_on);
        Err(PortError::Storage {
            message: "this store cannot write Expert mode".to_owned(),
            is_disk_failure: false,
        })
    }

    /// Replaces the keep-awake switch of an agent (0088).
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn write_keep_awake(&self, id: AgentId, is_on: bool) -> Result<(), PortError> {
        let _ = (id, is_on);
        Err(unsupported("write the keep-awake switch"))
    }

    /// The keep-awake state of a CEO; `None` when the office never started
    /// it by keep-awake.
    ///
    /// # Errors
    /// `Storage`.
    fn keep_awake_row(&self, id: AgentId) -> Result<Option<KeepAwakeRow>, PortError> {
        let _ = id;
        Err(unsupported("read the keep-awake state"))
    }

    /// Stores the keep-awake state of a CEO, replacing an earlier one.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn save_keep_awake_row(&self, id: AgentId, row: &KeepAwakeRow) -> Result<(), PortError> {
        let _ = (id, row);
        Err(unsupported("save the keep-awake state"))
    }

    /// # Errors
    /// `NotFound` when the agent does not exist.
    fn delete(&self, id: AgentId) -> Result<(), PortError>;
}

/// The error of an optional capability that a store does not have.
fn unsupported(what: &str) -> PortError {
    PortError::Storage {
        message: format!("this store cannot {what}"),
        is_disk_failure: false,
    }
}
