// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

use crate::{RunResult, ShareLevel, reasons};

/// What last ended a due level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastResult {
    Run(RunResult),
    /// The CLI reported that a compaction ended, with no run of the office.
    Reported,
}

/// The share level state of one agent (data-model section 2). Each input is
/// one method that gives the next state; the caller keeps the state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShareLevelState {
    /// The rule has no share level.
    Off,
    /// The share level cannot be offered, so nothing is asked.
    NotOffered,
    /// A reading at or above the level makes it due.
    Armed,
    /// A run is to be asked for.
    Due {
        since: Timestamp,
        reading: f64,
        may_ask: bool,
        /// A hold or pause covered the agent while the level was due.
        held: bool,
    },
    /// A compaction ended while due; a reading below the level arms it again.
    Waits { last_result: LastResult },
}

impl ShareLevelState {
    /// The state of a rule that was saved: armed with a share level, else off.
    #[must_use]
    pub const fn for_rule(share_level: Option<ShareLevel>) -> Self {
        if share_level.is_some() {
            Self::Armed
        } else {
            Self::Off
        }
    }

    /// A session started, or a task session opened or reopened. A level that
    /// is off stays off.
    #[must_use]
    pub const fn session_started(self) -> Self {
        match self {
            Self::Off => Self::Off,
            _ => Self::Armed,
        }
    }

    /// The session of the agent shows no share for a reason that the rule
    /// cannot work with.
    #[must_use]
    pub const fn share_blocked(self) -> Self {
        match self {
            Self::Off => Self::Off,
            _ => Self::NotOffered,
        }
    }

    /// A share reading. `is_current_session` is false for a reading of
    /// another session than the agent's current one, which changes nothing. A
    /// share after `NotOffered` arms the level, and the same reading then
    /// applies to it.
    #[must_use]
    pub fn reading(
        self,
        level: ShareLevel,
        reading: f64,
        is_current_session: bool,
        now: Timestamp,
    ) -> Self {
        if !is_current_session {
            return self;
        }
        let state = if self == Self::NotOffered {
            Self::Armed
        } else {
            self
        };
        match state {
            Self::Armed if level.is_reached_by(reading) => Self::Due {
                since: now,
                reading,
                may_ask: true,
                held: false,
            },
            Self::Due { .. } | Self::Waits { .. } if !level.is_reached_by(reading) => Self::Armed,
            other => other,
        }
    }

    /// The CLI reported that a compaction ended.
    #[must_use]
    pub const fn compaction_reported(self) -> Self {
        self.waits(LastResult::Reported)
    }

    /// A run of any trigger ended. `reason` is the stored reason, if any.
    #[must_use]
    pub fn run_ended(self, result: RunResult, reason: Option<&str>) -> Self {
        let compacted = match result {
            RunResult::Done | RunResult::Sent | RunResult::Failed => true,
            RunResult::Skipped => reason == Some(reasons::ALREADY_COMPACTED),
            RunResult::Unsubmitted | RunResult::Withdrawn => false,
        };
        if compacted {
            return self.waits(LastResult::Run(result));
        }
        match self {
            Self::Due {
                since,
                reading,
                held,
                ..
            } => Self::Due {
                since,
                reading,
                may_ask: false,
                held,
            },
            other => other,
        }
    }

    /// The agent made a prompted change to `waiting for input` after the last
    /// run of the level ended. A due level may ask again when no office text
    /// is pending.
    #[must_use]
    pub const fn prompted_wait(self, office_text_pending: bool) -> Self {
        match self {
            Self::Due {
                since,
                reading,
                held,
                ..
            } if !office_text_pending => Self::Due {
                since,
                reading,
                may_ask: true,
                held,
            },
            other => other,
        }
    }

    /// Whether a hold or pause covers the agent now (`rule_run_delay` is
    /// `Some`). When the cover ends, a due level that it held may ask again.
    #[must_use]
    pub const fn hold_changed(self, is_covered: bool) -> Self {
        match self {
            Self::Due {
                since,
                reading,
                may_ask,
                held,
            } => match (is_covered, held) {
                (true, _) => Self::Due {
                    since,
                    reading,
                    may_ask,
                    held: true,
                },
                (false, true) => Self::Due {
                    since,
                    reading,
                    may_ask: true,
                    held: false,
                },
                (false, false) => self,
            },
            other => other,
        }
    }

    /// True while the level is due and may ask. The other conditions of the
    /// asking rule (status, open run, share, cover) are the caller's.
    #[must_use]
    pub const fn may_ask(self) -> bool {
        matches!(self, Self::Due { may_ask: true, .. })
    }

    /// A run was asked for: the level asks no more until an input allows it.
    #[must_use]
    pub const fn asked(self) -> Self {
        match self {
            Self::Due {
                since,
                reading,
                held,
                ..
            } => Self::Due {
                since,
                reading,
                may_ask: false,
                held,
            },
            other => other,
        }
    }

    const fn waits(self, last_result: LastResult) -> Self {
        match self {
            Self::Due { .. } | Self::Waits { .. } => Self::Waits { last_result },
            other => other,
        }
    }
}

#[cfg(test)]
#[path = "share_level_state.tests.rs"]
mod tests;
