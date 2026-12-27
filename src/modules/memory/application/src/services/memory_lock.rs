// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use super::ClosedScopes;

/// The one lock that every change of the memory holds, so two changes run one
/// at a time. While it is held only the store of the memory runs: no queue, no
/// event, and no call of another module (0100/D12). It holds the scopes that
/// take no write now.
#[derive(Clone)]
pub struct MemoryLock(Arc<Mutex<ClosedScopes>>);

impl Default for MemoryLock {
    fn default() -> Self {
        Self::timed_by(Instant::now)
    }
}

impl MemoryLock {
    /// A lock whose open questions end by another stopwatch. Tests use this.
    #[must_use]
    pub fn timed_by(stopwatch: impl Fn() -> Instant + Send + Sync + 'static) -> Self {
        Self(Arc::new(Mutex::new(ClosedScopes::new(Arc::new(stopwatch)))))
    }

    /// Waits for the lock. A change that panicked left nothing half-kept (the
    /// store writes in one step), so a poisoned lock is still safe.
    pub fn acquire(&self) -> MutexGuard<'_, ClosedScopes> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
