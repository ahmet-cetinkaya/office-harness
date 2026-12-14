// SPDX-License-Identifier: AGPL-3.0-or-later

use std::fmt;
use std::str::FromStr;

use kernel::Timestamp;

use crate::errors::NotificationError;

/// Why an answer that reached the agent only maybe was not delivered.
pub const REASON_CUT_OFF: &str = "cut off, it may have reached the agent";
/// Why an answer that the office kept never started.
pub const REASON_LOST_AT_START: &str = "lost at the start";

/// Where the last answer from an item stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerState {
    /// No answer waits: none was given, or it was submitted.
    Settled,
    Waits,
    TypedNotSent,
    NotDelivered,
}

impl AnswerState {
    const ALL: [Self; 4] = [
        Self::Settled,
        Self::Waits,
        Self::TypedNotSent,
        Self::NotDelivered,
    ];

    /// The stored and wire word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Settled => "none",
            Self::Waits => "waits",
            Self::TypedNotSent => "typed_not_sent",
            Self::NotDelivered => "not_delivered",
        }
    }
}

impl fmt::Display for AnswerState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for AnswerState {
    type Err = NotificationError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|state| state.as_str() == text)
            .ok_or_else(|| {
                NotificationError(format!(
                    "answer state is not one of none, waits, typed_not_sent, not_delivered: {text}"
                ))
            })
    }
}

/// The last answer given from an item (0055 D9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemAnswer {
    /// The queue entry of the answer; an outcome changes the item only when
    /// it names this entry.
    pub entry: String,
    pub state: AnswerState,
    pub reason: Option<String>,
    /// The person's own text, kept when the answer was not delivered.
    pub text: Option<String>,
    /// The report id of the item state that the answer was sent from.
    pub report_id: Option<String>,
    pub quoted_kind: Option<String>,
    pub quoted_at: Option<Timestamp>,
}

/// What a submitted answer did to its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterSubmit {
    /// The item has no answer with that entry.
    Unchanged,
    /// The item still shows the answered state: the caller removes it.
    Removed,
    /// A report came after the answer was sent: the item stays.
    Kept,
}
