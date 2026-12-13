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
    /// The person archived an agent, alone or with its set; the detail names
    /// the set, the team of a lead, and the hold the agent kept (0044 D12).
    Archive,
    /// The person restored an archived agent; the detail names the place it
    /// came back to (0044 D12).
    Restore,
}

impl ActionKind {
    pub const ALL: [Self; 33] = [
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
        Self::PlaceChange,
        Self::TaskSessionOpened,
        Self::TaskSessionNamed,
        Self::TaskNameInOffice,
        Self::TaskSessionReopened,
        Self::TaskCutOff,
        Self::Archive,
        Self::Restore,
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
            Self::PlaceChange => "place_change",
            Self::TaskSessionOpened => "task_session_opened",
            Self::TaskSessionNamed => "task_session_named",
            Self::TaskNameInOffice => "task_name_in_office",
            Self::TaskSessionReopened => "task_session_reopened",
            Self::TaskCutOff => "task_cut_off",
            Self::Archive => "archive",
            Self::Restore => "restore",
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
