// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use kernel::Timestamp;
use memory_domain::{MemoryId, Scope};

/// How long an open delete question keeps the agents out (0100/FR-007).
pub const QUESTION_LIMIT_MS: i64 = 5 * 60 * 1_000;

struct Question {
    scopes: Vec<Scope>,
    opened_at: Timestamp,
}

/// The scopes that take no write now, because the person decides about their
/// delete or the office deletes them. They live in the memory lock, so no
/// write passes between a count and the delete. A restart forgets them.
#[derive(Default)]
pub struct ClosedScopes {
    questions: HashMap<MemoryId, Question>,
    deleting: Vec<Scope>,
}

impl ClosedScopes {
    /// True when nobody may write to the scope.
    pub(super) fn is_deleting(&self, scope: &Scope) -> bool {
        self.deleting.contains(scope)
    }

    /// True when agents may not write to the scope.
    pub(super) fn is_asked_about(&self, scope: &Scope, now: Timestamp) -> bool {
        self.questions
            .values()
            .any(|question| question.is_open(now) && question.scopes.contains(scope))
    }

    pub(super) fn ask(&mut self, scopes: Vec<Scope>, now: Timestamp) -> MemoryId {
        self.questions.retain(|_, question| question.is_open(now));
        let id = MemoryId::generate();
        self.questions.insert(
            id,
            Question {
                scopes,
                opened_at: now,
            },
        );
        id
    }

    pub(super) fn end_question(&mut self, id: MemoryId) {
        self.questions.remove(&id);
    }

    pub(super) fn begin_delete(&mut self, scopes: &[Scope]) {
        self.deleting.extend_from_slice(scopes);
    }

    /// Removes each scope once: another delete can hold it too.
    pub(super) fn end_delete(&mut self, scopes: &[Scope]) {
        for scope in scopes {
            if let Some(index) = self.deleting.iter().position(|held| held == scope) {
                self.deleting.swap_remove(index);
            }
        }
    }
}

impl Question {
    fn is_open(&self, now: Timestamp) -> bool {
        now.as_unix_millis() - self.opened_at.as_unix_millis() < QUESTION_LIMIT_MS
    }
}
