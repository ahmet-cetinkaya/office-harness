// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The one lock that every change of the memory holds, so two changes run one
/// at a time. While it is held only the store of the memory runs: no queue, no
/// event, and no call of another module (0100/D12).
#[derive(Clone, Default)]
pub struct MemoryLock(Arc<Mutex<()>>);

impl MemoryLock {
    /// Waits for the lock. A change that panicked left nothing half-kept (the
    /// store writes in one step), so a poisoned lock is still safe.
    pub fn acquire(&self) -> MutexGuard<'_, ()> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
