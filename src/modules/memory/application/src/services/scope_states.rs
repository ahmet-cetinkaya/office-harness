// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use memory_domain::{MemoryId, Scope};

use super::open_reviews::OpenReviews;

/// How long an open delete question keeps the agents out (0100/FR-007).
pub const QUESTION_LIMIT: Duration = Duration::from_mins(5);

/// Tells the time that has passed. A change of the clock of the computer does
/// not move it.
pub(super) type Stopwatch = Arc<dyn Fn() -> Instant + Send + Sync>;

struct Question {
    scopes: Vec<Scope>,
    opened_at: Instant,
}

/// What the office knows of the scopes besides their entries: which take no
/// write now, because the person decides about their delete or the office
/// deletes them, and which an agent reviews. It lives in the memory lock, so no
/// write passes between a count and the delete, or a start of a review and its
/// first proposal. A restart forgets it.
pub struct ScopeStates {
    stopwatch: Stopwatch,
    questions: HashMap<MemoryId, Question>,
    deleting: Vec<Scope>,
    pub(super) reviews: OpenReviews,
}

impl ScopeStates {
    pub(super) fn new(stopwatch: Stopwatch) -> Self {
        Self {
            stopwatch,
            questions: HashMap::new(),
            deleting: Vec::new(),
            reviews: OpenReviews::default(),
        }
    }

    /// True when nobody may write to the scope.
    pub(super) fn is_deleting(&self, scope: &Scope) -> bool {
        self.deleting.contains(scope)
    }

    /// True when agents may not write to the scope.
    pub(super) fn is_asked_about(&self, scope: &Scope) -> bool {
        let now = (self.stopwatch)();
        self.questions
            .values()
            .any(|question| question.is_open(now) && question.scopes.contains(scope))
    }

    pub(super) fn ask(&mut self, scopes: Vec<Scope>) -> MemoryId {
        let now = (self.stopwatch)();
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
    fn is_open(&self, now: Instant) -> bool {
        now.duration_since(self.opened_at) < QUESTION_LIMIT
    }
}
