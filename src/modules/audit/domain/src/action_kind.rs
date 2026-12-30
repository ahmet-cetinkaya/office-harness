// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use crate::ActionError;

/// What a user or an agent did to an agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionKind {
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
    Hold,
    Release,
    TaskText,
    HelperLimit,
    /// The sweep after an unclean stop ended, or left, a stored process (0017).
    EndLeftover,
    Report,
    Sleep,
    Wake,
    End,
    Dismiss,
    /// An agent read a secret, or was refused (0026).
    SecretRead,
    /// The person changed a secret or a grant (0026).
    SecretChange,
    /// A board agent deleted a card of the board; the detail holds the
    /// card's title (0030).
    BoardCardDelete,
    /// A CEO or team lead agent made, edited, switched, or deleted a
    /// schedule; the detail names the schedule, the kind, and the fields
    /// (0035).
    ScheduleChange,
    /// The person, or a CEO or team lead agent for its subtree, changed the
    /// name, command, working folder, or project of an agent; the detail
    /// names the fields, never a command (0037).
    DefinitionChange,
    /// A CEO or team lead agent changed the office structure; the detail
    /// names the change by names, never a command (0074).
    StructureChange,
    /// An agent asked the person to confirm an action it may not run on its
    /// own word; the detail names the action and the target (0074).
    ConfirmationRequested,
    /// The person accepted or declined a confirmation item, or it was found
    /// stale or refused; the detail names the asker and the outcome (0074).
    ConfirmationDecided,
    /// A pending own change of an agent was dropped; the detail names the
    /// field and the reason (0074).
    PendingChangeDropped,
    /// The person moved an agent, a team, or a team's lead; the detail names
    /// the old and the new place and any hold the agent kept (0040 D7).
    PlaceChange,
    /// The office opened a task session for a task directive (0052).
    TaskSessionOpened,
    /// The office named a task session in its CLI (0052).
    TaskSessionNamed,
    /// The office kept a task session's name in the office only (0052).
    TaskNameInOffice,
    /// The office reopened the CLI session of an earlier task (0052).
    TaskSessionReopened,
    /// A task's steps were cut off by a crash before they ended (0052).
    TaskCutOff,
    /// The person withdrew a waiting entry of an agent's queue (0058).
    EntryWithdrawn,
    /// The person edited the text of a waiting entry (0058).
    EntryEdited,
    /// The person exported the office to a file (0061); the detail holds the
    /// counts of each kind, never a value.
    Export,
    /// The person imported a file into an empty office, or the office refused
    /// the file (0061); the detail holds the counts or the reason name.
    Import,
    /// Waiting entries were kept across a server restart (0063).
    EntriesKept,
    /// Waiting entries could not be read at a server start (0063).
    EntriesLost,
    /// The person answered a report from Needs you, or the answer was
    /// refused, typed, or taken back; the detail says which (0055).
    Answer,
    /// The person archived an agent, alone or with its set; the detail names
    /// the set, the team of a lead, and the hold the agent kept (0044 D12).
    Archive,
    /// The person restored an archived agent; the detail names the place it
    /// came back to (0044 D12).
    Restore,
    /// The office gave an agent its briefing at a session start; the detail
    /// names the way, and the reason for a later way or `none` (0068 D13).
    BriefingGiven,
    /// The office typed a changed briefing into a running agent (0068 D13).
    BriefingUpdateGiven,
    /// The person or an agent changed the persona of an agent; the detail
    /// holds the old and the new persona in visible form (0068 D13).
    PersonaChange,
    /// The person changed the custom system prompt of an agent; the detail
    /// holds the text in use before and after, in visible form (0079 D8).
    SystemPromptChange,
    /// The person restored the default system prompt of an agent; the detail
    /// holds the text in use before and after (0079 D8).
    SystemPromptRestore,
    /// The person turned Expert mode on for an agent (0079 D8).
    ExpertModeOn,
    /// The person turned Expert mode off for an agent (0079 D8).
    ExpertModeOff,
    /// A session started while agents on this machine can read the private
    /// files; the detail names the cause (0080/FR-009).
    PrivateFilesNotHidden,
    /// The person switched the keep-awake switch of a CEO; the detail is `on`
    /// or `off` (0088).
    KeepAwakeChange,
    /// The project of an agent that starts in the folder of its project got
    /// another folder; the detail holds the old and the new one (0097).
    ProjectFolderChange,
    /// The person saved or reset the CEO guide of the office; the detail
    /// holds the old and the new text in visible form (0073/FR-007).
    GuideChange,
    /// The person sent the references of a tray to an agent, or the message
    /// was refused, typed, or taken back; the detail says which (0091).
    References,
    /// The current session of an agent got another name (0102/FR-002).
    SessionRename,
    /// An agent or the person added an entry to a memory; the detail holds
    /// the scope and the title, never the text (0100).
    MemoryEntryAdd,
    /// An agent or the person replaced an entry of a memory (0100, 0101).
    MemoryEntryReplace,
    /// An agent proposed a new entry; it waits for the person (0100).
    MemoryEntryPropose,
    /// An agent proposed a change of an entry; it waits for the person (0100).
    MemoryChangePropose,
    /// The person pinned an entry of a memory (0101).
    MemoryEntryPin,
    /// The person took a pin away (0101).
    MemoryEntryUnpin,
    /// The person said that an entry is still right (0101).
    MemoryEntryConfirm,
    /// The person archived an entry (0101).
    MemoryEntryArchive,
    /// The person made an archived or a rejected entry active (0101).
    MemoryEntryRestore,
    /// The person deleted an entry for good (0101).
    MemoryEntryDelete,
    /// The person approved a proposal of an agent (0101).
    MemoryProposalApprove,
    /// The person changed a proposal and approved it (0101).
    MemoryProposalApproveEdited,
    /// The person rejected a proposal of an agent (0101).
    MemoryProposalReject,
    /// The person took back what one agent wrote in a memory (0101).
    MemoryUndo,
    /// An agent asked the person to remove an entry (0101/FR-007).
    MemoryRemovalPropose,
    /// The person switched the search by meaning on; the detail holds the
    /// model and its address (0120).
    MemoryMeaningOn,
    /// The person switched the search by meaning off (0120).
    MemoryMeaningOff,
    /// The person changed the model or its address, or confirmed it again
    /// (0120).
    MemoryMeaningChange,
}

impl ActionKind {
    pub const ALL: [Self; 75] = [
        Self::Create,
        Self::Start,
        Self::Stop,
        Self::Delete,
        Self::NewTask,
        Self::Continue,
        Self::TeamCreate,
        Self::TeamDelete,
        Self::Directive,
        Self::Refused,
        Self::Hold,
        Self::Release,
        Self::TaskText,
        Self::HelperLimit,
        Self::EndLeftover,
        Self::Report,
        Self::Sleep,
        Self::Wake,
        Self::End,
        Self::Dismiss,
        Self::SecretRead,
        Self::SecretChange,
        Self::BoardCardDelete,
        Self::ScheduleChange,
        Self::DefinitionChange,
        Self::StructureChange,
        Self::ConfirmationRequested,
        Self::ConfirmationDecided,
        Self::PendingChangeDropped,
        Self::PlaceChange,
        Self::TaskSessionOpened,
        Self::TaskSessionNamed,
        Self::TaskNameInOffice,
        Self::TaskSessionReopened,
        Self::TaskCutOff,
        Self::EntryWithdrawn,
        Self::EntryEdited,
        Self::Export,
        Self::Import,
        Self::EntriesKept,
        Self::EntriesLost,
        Self::Answer,
        Self::Archive,
        Self::Restore,
        Self::BriefingGiven,
        Self::BriefingUpdateGiven,
        Self::PersonaChange,
        Self::SystemPromptChange,
        Self::SystemPromptRestore,
        Self::ExpertModeOn,
        Self::ExpertModeOff,
        Self::PrivateFilesNotHidden,
        Self::KeepAwakeChange,
        Self::ProjectFolderChange,
        Self::GuideChange,
        Self::References,
        Self::SessionRename,
        Self::MemoryEntryAdd,
        Self::MemoryEntryReplace,
        Self::MemoryEntryPropose,
        Self::MemoryChangePropose,
        Self::MemoryEntryPin,
        Self::MemoryEntryUnpin,
        Self::MemoryEntryConfirm,
        Self::MemoryEntryArchive,
        Self::MemoryEntryRestore,
        Self::MemoryEntryDelete,
        Self::MemoryProposalApprove,
        Self::MemoryProposalApproveEdited,
        Self::MemoryProposalReject,
        Self::MemoryUndo,
        Self::MemoryRemovalPropose,
        Self::MemoryMeaningOn,
        Self::MemoryMeaningOff,
        Self::MemoryMeaningChange,
    ];

    /// The stored and wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Delete => "delete",
            Self::NewTask => "new_task",
            Self::Continue => "continue",
            Self::TeamCreate => "team_create",
            Self::TeamDelete => "team_delete",
            Self::Directive => "directive",
            Self::Refused => "refused",
            Self::Hold => "hold",
            Self::Release => "release",
            Self::TaskText => "task_text",
            Self::HelperLimit => "helper_limit",
            Self::EndLeftover => "end_leftover",
            Self::Report => "report",
            Self::Sleep => "sleep",
            Self::Wake => "wake",
            Self::End => "end",
            Self::Dismiss => "dismiss",
            Self::SecretRead => "secret_read",
            Self::SecretChange => "secret_change",
            Self::BoardCardDelete => "board_card_delete",
            Self::ScheduleChange => "schedule_change",
            Self::DefinitionChange => "definition_change",
            Self::StructureChange => "structure_change",
            Self::ConfirmationRequested => "confirmation_requested",
            Self::ConfirmationDecided => "confirmation_decided",
            Self::PendingChangeDropped => "pending_change_dropped",
            Self::PlaceChange => "place_change",
            Self::TaskSessionOpened => "task_session_opened",
            Self::TaskSessionNamed => "task_session_named",
            Self::TaskNameInOffice => "task_name_in_office",
            Self::TaskSessionReopened => "task_session_reopened",
            Self::TaskCutOff => "task_cut_off",
            Self::EntryWithdrawn => "entry_withdrawn",
            Self::EntryEdited => "entry_edited",
            Self::Export => "export",
            Self::Import => "import",
            Self::EntriesKept => "entries_kept",
            Self::EntriesLost => "entries_lost",
            Self::Answer => "answer",
            Self::Archive => "archive",
            Self::Restore => "restore",
            Self::BriefingGiven => "briefing_given",
            Self::BriefingUpdateGiven => "briefing_update_given",
            Self::PersonaChange => "persona_change",
            Self::SystemPromptChange => "system_prompt_change",
            Self::SystemPromptRestore => "system_prompt_restore",
            Self::ExpertModeOn => "expert_mode_on",
            Self::ExpertModeOff => "expert_mode_off",
            Self::PrivateFilesNotHidden => "private_files_not_hidden",
            Self::KeepAwakeChange => "keep_awake_change",
            Self::ProjectFolderChange => "project_folder_change",
            Self::GuideChange => "guide_change",
            Self::References => "references",
            Self::SessionRename => "session_rename",
            Self::MemoryEntryAdd => "memory_entry_add",
            Self::MemoryEntryReplace => "memory_entry_replace",
            Self::MemoryEntryPropose => "memory_entry_propose",
            Self::MemoryChangePropose => "memory_change_propose",
            Self::MemoryEntryPin => "memory_entry_pin",
            Self::MemoryEntryUnpin => "memory_entry_unpin",
            Self::MemoryEntryConfirm => "memory_entry_confirm",
            Self::MemoryEntryArchive => "memory_entry_archive",
            Self::MemoryEntryRestore => "memory_entry_restore",
            Self::MemoryEntryDelete => "memory_entry_delete",
            Self::MemoryProposalApprove => "memory_proposal_approve",
            Self::MemoryProposalApproveEdited => "memory_proposal_approve_edited",
            Self::MemoryProposalReject => "memory_proposal_reject",
            Self::MemoryUndo => "memory_undo",
            Self::MemoryRemovalPropose => "memory_removal_propose",
            Self::MemoryMeaningOn => "memory_meaning_on",
            Self::MemoryMeaningOff => "memory_meaning_off",
            Self::MemoryMeaningChange => "memory_meaning_change",
        }
    }
}

impl fmt::Display for ActionKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ActionKind {
    type Err = ActionError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| ActionError {
                field: "action",
                text: text.to_owned(),
            })
    }
}
