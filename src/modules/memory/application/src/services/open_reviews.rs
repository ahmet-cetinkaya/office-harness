// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;
use memory_domain::{Author, AuthorKind, MemoryId, Scope};

/// A look through the entries of a scope by one agent that the person picked
/// (0101/FR-009). While it is open, that agent only proposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Review {
    pub id: MemoryId,
    pub scope: Scope,
    pub agent_id: String,
    pub agent_name: String,
    pub started_at: Timestamp,
    pub request: ReviewRequest,
}

/// Where the request of a review is. The key is that of its entry in the
/// queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewRequest {
    NotQueued,
    Waiting(String),
    Given,
}

/// The open reviews. A stop of the server ends the sessions of the agents and
/// so every review, which is why they are kept nowhere else.
#[derive(Default)]
pub(super) struct OpenReviews(Vec<Review>);

impl OpenReviews {
    pub fn all(&self) -> &[Review] {
        &self.0
    }

    pub fn of(&self, scope: &Scope) -> Option<&Review> {
        self.0.iter().find(|review| review.scope == *scope)
    }

    pub fn is_reviewer(&self, scope: &Scope, author: &Author) -> bool {
        author.kind == AuthorKind::Agent
            && self
                .of(scope)
                .is_some_and(|review| author.agent_id.as_ref() == Some(&review.agent_id))
    }

    pub fn open(&mut self, review: Review) {
        self.0.push(review);
    }

    pub fn find_mut(&mut self, is_wanted: impl Fn(&Review) -> bool) -> Option<&mut Review> {
        self.0.iter_mut().find(|review| is_wanted(review))
    }

    pub fn end(&mut self, id: MemoryId) -> Option<Review> {
        let index = self.0.iter().position(|review| review.id == id)?;
        Some(self.0.swap_remove(index))
    }
}
