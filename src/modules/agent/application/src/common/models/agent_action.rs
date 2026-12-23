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
    /// The person, a CEO, or a team lead renamed the current session (0102).
    SessionRename,
    /// The person dismissed the finished entry of an ended temp (0020).
    Dismiss,
    /// An agent changed a schedule of its subtree (0035).
    ScheduleChange,
    /// The person, or a CEO or team lead agent for its subtree, changed the
    /// name, command, folder, or project of an agent (0037).
    DefinitionChange,
    /// A CEO or team lead agent changed the office structure: a project, a
    /// team, a lead, or the place of an agent (0074/FR-007).
    StructureChange,
    /// An agent asked the person to confirm an action it may not run on its
    /// own word (0074/FR-005).
    ConfirmationRequested,
    /// The person accepted or declined a confirmation item, or the office
    /// found it stale or refused it (0074/FR-005).
    ConfirmationDecided,
    /// A pending own change of an agent was dropped, with the reason
    /// (0074/FR-004).
    PendingChangeDropped,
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
    /// The start kept `count` waiting entries of the target across the
    /// server restart (0063/FR-001).
    EntriesKept {
        count: usize,
    },
    /// The start could not read `count` waiting entries of the target
    /// (0063/FR-003).
    EntriesLost {
        count: usize,
    },
    /// The person's answer to a report from Needs you (0055/FR-007); the
    /// detail text says which event.
    Answer(AnswerEvent),
    /// The office gave the agent its briefing at a session start (0068 D13).
    BriefingGiven,
    /// The office typed a changed briefing into the agent (0068 D13).
    BriefingUpdateGiven,
    /// The person or an agent changed the persona (0068 D13).
    PersonaChange,
    /// The person changed the custom system prompt (0079 D8).
    SystemPromptChange,
    /// The person restored the default system prompt (0079 D8).
    SystemPromptRestore,
    /// The person turned Expert mode on (0079 D8).
    ExpertModeOn,
    /// The person turned Expert mode off (0079 D8).
    ExpertModeOff,
    /// The person switched the keep-awake switch of a CEO (0088).
    KeepAwakeChange,
    /// The project of an agent that starts in the folder of its project got
    /// another folder (0097/FR-001).
    ProjectFolderChange,
    /// The person saved or reset the CEO guide of the office; the detail
    /// holds the old and the new text in visible form (0073/FR-007).
    GuideChange,
    /// The person's references message to an agent (0091/FR-008); the detail
    /// text says which event.
    References,
}

/// What became of an answer from Needs you, one entry of the action record
/// each (0055 contracts section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerEvent {
    Accepted,
    Refused,
    Submitted,
    Unsubmitted,
    Withdrawn,
    CutOff,
    Lost,
}

impl AgentAction {
    /// The detail that the entry shows when its writer gave none: what the
    /// counted entries of a restart say (0063 contracts section 3).
    #[must_use]
    pub fn standing_detail(self) -> Option<String> {
        match self {
            Self::EntriesKept { count } => Some(format!(
                "kept across the server restart: {}",
                waiting_entries(count)
            )),
            Self::EntriesLost { count } => Some(entries_lost_detail(Some(count))),
            _ => None,
        }
    }
}

/// The detail of an `EntriesLost` entry; `None` is an unknown count, for a
/// table that could not be read at all (0063 contracts section 3).
#[must_use]
pub fn entries_lost_detail(count: Option<usize>) -> String {
    let subject = count.map_or_else(
        || "an unknown number of waiting entries".to_owned(),
        waiting_entries,
    );
    format!("lost at the server start: {subject} could not be read")
}

fn waiting_entries(count: usize) -> String {
    match count {
        1 => "1 waiting entry".to_owned(),
        count => format!("{count} waiting entries"),
    }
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
