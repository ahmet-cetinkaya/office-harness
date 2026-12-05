// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{ScheduleId, Timestamp};

use crate::Changer;

/// What a kept change did to a schedule. A delete is not one: it removes the
/// schedule and the list of its changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Made,
    Edited,
    SwitchedOn,
    SwitchedOff,
}

impl ChangeKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Made => "made",
            Self::Edited => "edited",
            Self::SwitchedOn => "switched_on",
            Self::SwitchedOff => "switched_off",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Made,
            Self::Edited,
            Self::SwitchedOn,
            Self::SwitchedOff,
        ]
        .into_iter()
        .find(|kind| kind.as_str() == text)
    }
}

/// One kept change of a schedule, as the history lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleChange {
    pub schedule_id: ScheduleId,
    pub at: Timestamp,
    pub changer: Changer,
    pub kind: ChangeKind,
    /// The names of the fields that the change changed; empty for a make.
    pub fields: Vec<String>,
}
