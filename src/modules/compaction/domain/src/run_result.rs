// SPDX-License-Identifier: AGPL-3.0-or-later

/// How a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunResult {
    Done,
    Sent,
    Failed,
    Unsubmitted,
    Withdrawn,
    Skipped,
}

impl RunResult {
    #[must_use]
    pub const fn as_stored(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Sent => "sent",
            Self::Failed => "failed",
            Self::Unsubmitted => "unsubmitted",
            Self::Withdrawn => "withdrawn",
            Self::Skipped => "skipped",
        }
    }

    #[must_use]
    pub fn from_stored(text: &str) -> Option<Self> {
        [
            Self::Done,
            Self::Sent,
            Self::Failed,
            Self::Unsubmitted,
            Self::Withdrawn,
            Self::Skipped,
        ]
        .into_iter()
        .find(|result| result.as_stored() == text)
    }

    /// Every result except `done` and `sent` says why it ended so.
    #[must_use]
    pub const fn requires_reason(self) -> bool {
        !matches!(self, Self::Done | Self::Sent)
    }
}

#[cfg(test)]
#[path = "run_result.tests.rs"]
mod tests;
