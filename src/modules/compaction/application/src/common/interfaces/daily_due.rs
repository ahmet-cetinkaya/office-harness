// SPDX-License-Identifier: AGPL-3.0-or-later

use compaction_domain::DailyTime;
use kernel::Timestamp;

/// The next due time of a daily time, computed by the one function that the
/// schedules use, so the rules of the local day agree.
pub trait DailyDue: Send + Sync {
    fn next_due_after(&self, time: DailyTime, after: Timestamp) -> Option<Timestamp>;
}
