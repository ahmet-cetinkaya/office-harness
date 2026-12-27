// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::Arc;

use kernel::Timestamp;
use memory_domain::{MemoryId, Scope};

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::MemoryStore;

/// An open question about a delete, and the number that it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteQuestion {
    pub id: MemoryId,
    /// The entries of the scopes in every state.
    pub entry_count: usize,
}

/// Why a delete does not begin.
#[derive(Debug, PartialEq, Eq)]
pub enum DeleteFault {
    /// The question named another number.
    CountChanged {
        current: usize,
    },
    Memory(MemoryApplicationError),
}

impl From<MemoryApplicationError> for DeleteFault {
    fn from(error: MemoryApplicationError) -> Self {
        Self::Memory(error)
    }
}

/// Removes the entries of projects and teams that the office deletes
/// (0100/FR-007). The delete itself runs between `begin` and `end`, outside
/// the memory lock.
pub struct DeleteScopes {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

impl DeleteScopes {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// # Errors
    /// `Storage`.
    pub fn count(&self, scopes: &[Scope]) -> Result<usize, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        self.count_held(scopes)
    }

    /// Closes the scopes for agents while the person decides.
    ///
    /// # Errors
    /// `Storage`; then no question is open.
    pub fn ask(
        &self,
        scopes: Vec<Scope>,
        now: Timestamp,
    ) -> Result<DeleteQuestion, MemoryApplicationError> {
        let mut closed = self.lock.acquire();
        let entry_count = self.count_held(&scopes)?;
        Ok(DeleteQuestion {
            id: closed.ask(scopes, now),
            entry_count,
        })
    }

    pub fn end_question(&self, id: MemoryId) {
        self.lock.acquire().end_question(id);
    }

    /// Closes the scopes for everyone when they still hold `expected` entries.
    ///
    /// # Errors
    /// `CountChanged`, or a storage failure; then nothing is closed.
    pub fn begin(&self, scopes: &[Scope], expected: usize) -> Result<(), DeleteFault> {
        let mut closed = self.lock.acquire();
        let current = self.count_held(scopes)?;
        if current != expected {
            return Err(DeleteFault::CountChanged { current });
        }
        closed.begin_delete(scopes);
        Ok(())
    }

    /// Opens the scopes of `begin` again, after it removed the entries of
    /// those that are gone.
    ///
    /// # Errors
    /// `Storage`: the entries stay, and the sweep of the next start removes
    /// them.
    pub fn end(&self, scopes: &[Scope], gone: &[Scope]) -> Result<(), MemoryApplicationError> {
        let mut closed = self.lock.acquire();
        let deleted = gone
            .iter()
            .try_for_each(|scope| self.store.delete_scope(scope));
        closed.end_delete(scopes);
        deleted
    }

    /// Removes the entries of every scope that is not in `existing`, as a
    /// stop between the two steps of a delete leaves them, and says of how
    /// many scopes.
    ///
    /// # Errors
    /// `Storage`.
    pub fn sweep(&self, existing: &HashSet<Scope>) -> Result<usize, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        let mut gone = self.store.scopes()?;
        gone.retain(|scope| !existing.contains(scope));
        for scope in &gone {
            self.store.delete_scope(scope)?;
        }
        Ok(gone.len())
    }

    fn count_held(&self, scopes: &[Scope]) -> Result<usize, MemoryApplicationError> {
        scopes
            .iter()
            .map(|scope| self.store.entry_count(scope))
            .sum()
    }
}
