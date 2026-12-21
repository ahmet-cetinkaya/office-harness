// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

/// What the office remembers about its keep-awake starts of one CEO (0088).
/// A CEO with no stored row has the default: no short run, no start, and not
/// given up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeepAwakeRow {
    /// The short runs in a row, 0 to 3.
    pub short_runs: u8,
    pub last_start_at: Option<Timestamp>,
    /// True after the third short run, until the person releases the hold or
    /// starts, continues, or wakes the CEO.
    pub gave_up: bool,
    /// True from a keep-awake start until the loop counts its end, so a
    /// server stop between the end and the count still counts it at the
    /// next start.
    pub is_in_flight: bool,
}
