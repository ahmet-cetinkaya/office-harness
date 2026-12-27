// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::TextRedactor;

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::MemoryStore;

/// Replaces the values of the secrets in every kept entry, version, and
/// proposal before a secret changes (0100/FR-004).
pub struct ReplaceValues {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

impl ReplaceValues {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// How many texts changed; all of them in one step.
    ///
    /// # Errors
    /// `Storage`; then no text changed.
    pub fn run(&self, redactor: &dyn TextRedactor) -> Result<usize, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        self.store
            .replace_values(&|text| redactor.redact_text(text))
    }
}
