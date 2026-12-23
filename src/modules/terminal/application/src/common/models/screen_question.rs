// SPDX-License-Identifier: AGPL-3.0-or-later

use super::RunId;

/// What the screen of a run says of its questions at the moment of the
/// request (0094 Terms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenQuestion {
    pub run: RunId,
    /// The number of the last question that showed in the run; 0 before the
    /// first.
    pub number: u64,
    /// A question line shows now.
    pub shows: bool,
    /// The last question is over: no question line showed for a second.
    pub is_over: bool,
}
