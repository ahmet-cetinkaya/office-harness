// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::Timestamp;
use memory_domain::{MemoryId, Scope};

use super::{MemoryLock, Review, ReviewRequest};
use crate::common::errors::MemoryApplicationError;

/// The agent that the person picked for a review.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviewer {
    pub agent_id: String,
    pub name: String,
}

/// Opens and ends the reviews of the memories (0101/FR-009). The queue and the
/// state of the agents are the host's.
#[derive(Clone)]
pub struct ReviewScopes {
    lock: MemoryLock,
}

impl ReviewScopes {
    #[must_use]
    pub const fn new(lock: MemoryLock) -> Self {
        Self { lock }
    }

    /// From now on each write of the reviewer to the scope waits.
    ///
    /// # Errors
    /// `ReviewOpen`, or `ScopeClosed` while a delete is asked or runs.
    pub fn open(
        &self,
        scope: Scope,
        reviewer: Reviewer,
        at: Timestamp,
    ) -> Result<MemoryId, MemoryApplicationError> {
        let mut states = self.lock.acquire();
        if states.is_deleting(&scope) || states.is_asked_about(&scope) {
            return Err(MemoryApplicationError::ScopeClosed(scope.kind));
        }
        if states.reviews.of(&scope).is_some() {
            return Err(MemoryApplicationError::ReviewOpen);
        }
        let id = MemoryId::generate();
        states.reviews.open(Review {
            id,
            scope,
            agent_id: reviewer.agent_id,
            agent_name: reviewer.name,
            started_at: at,
            request: ReviewRequest::NotQueued,
        });
        Ok(id)
    }

    /// Keeps where the request of the review waits.
    pub fn request_waits(&self, id: MemoryId, key: String) {
        let mut states = self.lock.acquire();
        if let Some(review) = states.reviews.find_mut(|review| review.id == id) {
            review.request = ReviewRequest::Waiting(key);
        }
    }

    /// The agent got the request with this key.
    pub fn request_given(&self, key: &str) {
        let mut states = self.lock.acquire();
        let is_wanted =
            |review: &Review| matches!(&review.request, ReviewRequest::Waiting(own) if own == key);
        if let Some(review) = states.reviews.find_mut(is_wanted) {
            review.request = ReviewRequest::Given;
        }
    }

    #[must_use]
    pub fn all(&self) -> Vec<Review> {
        self.lock.acquire().reviews.all().to_vec()
    }

    /// `None` when it ended already.
    #[must_use]
    pub fn end(&self, id: MemoryId) -> Option<Review> {
        self.lock.acquire().reviews.end(id)
    }
}
