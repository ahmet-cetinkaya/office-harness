// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether the request on this thread is the person's own, from the window or
//! from a confirmation item the person accepted (0074 D10). A kept command or
//! working folder is stored as approved only inside this scope. Nothing infers
//! it from the actor, whose default is the person: a path that forgets to
//! enter its actor still stores no approved value.

use std::cell::Cell;

thread_local! {
    static APPROVING: Cell<bool> = const { Cell::new(false) };
}

/// Marks the person's approval until it drops at the end of the request, so a
/// later request on the same pooled thread never inherits it.
#[must_use = "the approval ends when the scope drops"]
pub struct ApprovalScope {
    was_approving: bool,
}

impl ApprovalScope {
    /// Enters the person's approval. Only the entrances that serve the
    /// window and the accept of a confirmation item call it.
    pub fn enter() -> Self {
        Self {
            was_approving: APPROVING.replace(true),
        }
    }

    /// Whether the request on this thread runs inside the person's approval.
    #[must_use]
    pub fn is_entered() -> bool {
        APPROVING.get()
    }
}

impl Drop for ApprovalScope {
    fn drop(&mut self) {
        APPROVING.set(self.was_approving);
    }
}

#[cfg(test)]
#[path = "approval_scope.tests.rs"]
mod tests;
