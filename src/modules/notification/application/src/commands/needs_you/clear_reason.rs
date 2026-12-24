// SPDX-License-Identifier: AGPL-3.0-or-later

use notification_domain::{AttentionKind, NeedsYouItem};

/// Why an agent's item is cleared (0008 D2). A dismiss and a read of the
/// origin notification have their own service methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeedsYouClearReason {
    /// The user opened the agent's terminal (`notification.read_agent`).
    TerminalOpened,
    /// The user only looked at the terminal (`notification.read_agent` with
    /// `keep_item`): an item that holds a report stays (0107).
    TerminalLooked,
    /// The agent went to `starting` or `working`. It leaves an item that
    /// holds a report, which the user has not read yet (0015/FR-008).
    Resumed,
    /// The agent went to `stopped`.
    Stopped,
    /// An agent hold was released. It clears an automatic hold and the hold of
    /// a failed resume only, and never an item that holds a report.
    HoldReleased,
}

impl NeedsYouClearReason {
    /// While an answer waits or was not delivered, only a terminal open and
    /// a stop clear the item: the item shows what became of the answer
    /// (0055 D9).
    pub(super) fn clears(self, item: &NeedsYouItem) -> bool {
        match self {
            Self::TerminalOpened | Self::Stopped => true,
            Self::Resumed | Self::HoldReleased if item.keeps_answer() => false,
            Self::TerminalLooked | Self::Resumed => item.report.is_none(),
            Self::HoldReleased => {
                item.report.is_none()
                    && matches!(
                        item.latest.kind,
                        AttentionKind::AutoHold | AttentionKind::ResumeHold
                    )
            }
        }
    }
}
