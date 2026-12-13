// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{Actor, AgentId, Timestamp};

/// The actions of this module that the action record keeps (FR-011).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentAction {
    Create,
    Start,
    Stop,
    Delete,
    NewTask,
    Continue,
    TeamCreate,
    TeamDelete,
    Directive,
    Refused,
    /// The user set, edited, or cleared the task text (0011).
    TaskText,
    /// The office stopped storing the helper processes of a session (0017).
    HelperLimit,
    /// An agent sent a report upward (0015).
    Report,
    /// The office put an idle agent to sleep (0018).
    Sleep,
    /// The user woke an asleep agent (0018).
    Wake,
    /// The office ended a temp agent and removed it (0020).
    End,
    /// The person dismissed the finished entry of an ended temp (0020).
    Dismiss,
    /// An agent changed a schedule of its subtree (0035).
    ScheduleChange,
    /// The person, or a CEO or team lead agent for its subtree, changed the
    /// name, command, folder, or project of an agent (0037).
    DefinitionChange,
    /// The office opened a task session for a task directive (0052 D12).
    TaskSessionOpened,
    /// The office named a task session in its CLI (0052 D12).
    TaskSessionNamed,
    /// The office kept a task session's name in the office only, not in its CLI (0052 D12).
    TaskNameInOffice,
    /// The office reopened the CLI session of an earlier task (0052 D12).
    TaskSessionReopened,
    /// A crash cut off the steps of a task before they ended (0052 D12).
    TaskCutOff,
    /// The person withdrew a waiting entry of an agent's queue (0058/FR-003).
    EntryWithdrawn,
    /// The person edited the text of a waiting entry (0058/FR-004).
    EntryEdited,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentActionEntry {
    pub actor: Actor,
    pub agent_id: AgentId,
    pub action: AgentAction,
    /// The error text, or `None` when the action worked.
    pub failure: Option<String>,
    /// Why the action happened, when the action alone does not say it.
    pub detail: Option<String>,
    /// The label of the current actor scope, such as a schedule's name (0025 D7).
    pub actor_label: Option<String>,
    pub at: Timestamp,
}
