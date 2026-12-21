// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::errors::NotificationError;

/// The event that a notification tells the user about (D4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationEvent {
    Exited,
    Failed,
    WaitingForInput,
    Bell,
    AutoHold,
    /// A resume that failed twice put the agent on hold (0013).
    ResumeHold,
    /// The sweep after an unclean stop could not end a process of the agent
    /// (0017).
    LeftoverKept,
    /// The agent sent a report for the person (0015/FR-007).
    Report,
    /// A temp ended for the idle limit and no parent heard of it (0020/FR-007).
    TempEnded,
    /// An exact `claude` session asked for permission (0024/FR-013).
    PermissionAsked,
    /// A schedule failed, was skipped, or missed runs (0025/FR-011).
    Schedule,
    /// An agent changed the definition of an agent of its subtree
    /// (0037/FR-008).
    DefinitionChanged,
    /// Waiting entries could not be read at a server start (0063/FR-003).
    WaitingEntriesLost,
    /// An agent changed the office structure: a project, a team, a lead, or
    /// the place of an agent (0074/FR-007).
    StructureChanged,
    /// An agent asked the person to confirm an action that the agent may not
    /// run on its own word (0074/FR-005).
    ConfirmationRequested,
    /// A kept-awake CEO waits for the person, because a process of its last
    /// session may still run (0088/FR-002).
    KeepAwakeWaiting,
}

impl NotificationEvent {
    pub const ALL: [Self; 16] = [
        Self::Exited,
        Self::Failed,
        Self::WaitingForInput,
        Self::Bell,
        Self::AutoHold,
        Self::ResumeHold,
        Self::LeftoverKept,
        Self::Report,
        Self::TempEnded,
        Self::PermissionAsked,
        Self::Schedule,
        Self::DefinitionChanged,
        Self::WaitingEntriesLost,
        Self::StructureChanged,
        Self::ConfirmationRequested,
        Self::KeepAwakeWaiting,
    ];

    /// The stored and wire name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Exited => "exited",
            Self::Failed => "failed",
            Self::WaitingForInput => "waiting_for_input",
            Self::Bell => "bell",
            Self::AutoHold => "auto_hold",
            Self::ResumeHold => "resume_hold",
            Self::LeftoverKept => "leftover_kept",
            Self::Report => "report",
            Self::TempEnded => "temp_ended",
            Self::PermissionAsked => "permission_asked",
            Self::Schedule => "schedule",
            Self::DefinitionChanged => "definition_changed",
            Self::WaitingEntriesLost => "waiting_entries_lost",
            Self::StructureChanged => "structure_changed",
            Self::ConfirmationRequested => "confirmation_requested",
            Self::KeepAwakeWaiting => "keep_awake_waiting",
        }
    }
}

impl fmt::Display for NotificationEvent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for NotificationEvent {
    type Err = NotificationError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|event| event.as_str() == text)
            .ok_or_else(|| NotificationError(format!(
                "notification event is not one of exited, failed, waiting_for_input, bell, auto_hold, resume_hold, leftover_kept, report, temp_ended, permission_asked, schedule, definition_changed, waiting_entries_lost, structure_changed, confirmation_requested, keep_awake_waiting: {text}"
            )))
    }
}
