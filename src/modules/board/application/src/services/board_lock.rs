// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The one lock that every change of the board holds, so two changes run one
/// at a time in the order they arrive. The host makes one and gives a clone to
/// each handler.
#[derive(Clone, Default)]
pub struct BoardLock(Arc<Mutex<()>>);

impl BoardLock {
    /// Waits for the lock. A change that panicked left nothing half-kept (the
    /// store changes a card in one step), so a poisoned lock is still safe.
    pub fn acquire(&self) -> MutexGuard<'_, ()> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
