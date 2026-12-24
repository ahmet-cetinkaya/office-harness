// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};

use crate::entities::{DefinitionField, DefinitionOutcome};

/// The two fields of an agent that the person approves and that an agent may
/// change only with the person's accept (0074 FR-004, FR-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovedField {
    Command,
    WorkingFolder,
}

impl ApprovedField {
    /// The definition field that this one names, or `None` for a field that
    /// the person does not approve.
    #[must_use]
    pub const fn from_definition(field: DefinitionField) -> Option<Self> {
        match field {
            DefinitionField::Command => Some(Self::Command),
            DefinitionField::WorkingFolder => Some(Self::WorkingFolder),
            DefinitionField::Name | DefinitionField::Project => None,
        }
    }
}

/// The agent that last changed a field and when. Absent when the last change
/// was the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgentChangeMark {
    pub agent_id: AgentId,
    pub at: Timestamp,
}

/// An accepted own change that waits for the agent to stop, and the
/// confirmation item that accepted it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingValue {
    pub value: String,
    pub item_id: Option<String>,
}

/// The fields of one own change that the person accepted together. A field
/// that is `None` is not part of it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OwnChange<'a> {
    pub command: Option<&'a str>,
    pub folder: Option<&'a str>,
}

/// What the person approved for an agent, who changed it since, and the own
/// change that waits. A folder is text: empty means the person approved an
/// agent with no working folder, and `None` means never approved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovedSettings {
    pub command: Option<String>,
    pub folder: Option<String>,
    pub command_changed_by_agent: Option<AgentChangeMark>,
    pub folder_changed_by_agent: Option<AgentChangeMark>,
    pub pending_command: Option<PendingValue>,
    pub pending_folder: Option<PendingValue>,
}

/// What a definition save does to the approved columns of the fields it
/// changes. Never inferred from the actor: only a caller that passes the
/// person's flag writes approved values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DefinitionApproval {
    /// The save is the person's: the changed field becomes the approved value,
    /// its agent-change mark clears, and a pending change of it drops.
    pub is_person_approved: bool,
    /// The agent that makes the save, so the changed field carries its mark.
    pub agent_change: Option<AgentChangeMark>,
}

impl DefinitionApproval {
    /// True when the save writes no approved column.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        !self.is_person_approved && self.agent_change.is_none()
    }
}

/// The result of a definition write with the pending changes that the
/// approval dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionWrite {
    pub outcome: DefinitionOutcome,
    pub dropped_pending: Vec<ApprovedField>,
}
