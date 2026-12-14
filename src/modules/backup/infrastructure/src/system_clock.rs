// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use backup_application::SlotClock;

/// The monotonic clock of the slots: a change of the wall clock never ends a
/// slot early or keeps it alive.
pub struct SystemClock {
    started: Instant,
}

impl SystemClock {
    #[must_use]
    pub fn new() -> Self {
        Self {
            started: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl SlotClock for SystemClock {
    fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
}

#[cfg(test)]
#[path = "system_clock.tests.rs"]
mod tests;
