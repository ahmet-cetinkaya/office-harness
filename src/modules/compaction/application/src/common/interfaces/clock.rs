// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Instant;

use kernel::Timestamp;

/// The wall clock for stored times and the steady clock for waits.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;

    fn instant(&self) -> Instant;
}
