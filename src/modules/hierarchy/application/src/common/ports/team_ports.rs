// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;

/// The wall time a new team takes as its creation time.
pub trait TeamClock: Send + Sync {
    #[must_use]
    fn now(&self) -> Timestamp;
}
