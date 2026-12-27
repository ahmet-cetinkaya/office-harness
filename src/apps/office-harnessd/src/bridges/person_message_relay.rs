// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, OnceLock};

use hierarchy_application::commands::send_directive::{Origin, WaitingDirective};
use hierarchy_application::common::ports::PersonMessageOutcomes;

/// Hands the outcome of a message of the person to the part of the office that
/// sent it. The reviews need the queue, and the queue needs this, so they join
/// last.
#[derive(Clone)]
pub struct PersonMessageRelay {
    references: Arc<dyn PersonMessageOutcomes>,
    reviews: Arc<OnceLock<Arc<dyn PersonMessageOutcomes>>>,
}

impl PersonMessageRelay {
    #[must_use]
    pub fn new(references: Arc<dyn PersonMessageOutcomes>) -> Self {
        Self {
            references,
            reviews: Arc::default(),
        }
    }

    pub fn connect_reviews(&self, reviews: Arc<dyn PersonMessageOutcomes>) {
        // The server connects once; a second call has nothing to change.
        let _ = self.reviews.set(reviews);
    }

    fn receiver_of(&self, entry: &WaitingDirective) -> Option<&dyn PersonMessageOutcomes> {
        match entry.origin {
            Origin::MemoryReview => self.reviews.get().map(|reviews| &**reviews),
            _ => Some(&*self.references),
        }
    }
}

impl PersonMessageOutcomes for PersonMessageRelay {
    fn submitted(&self, entry: &WaitingDirective) {
        if let Some(receiver) = self.receiver_of(entry) {
            receiver.submitted(entry);
        }
    }

    fn unsubmitted(&self, entry: &WaitingDirective, reason: &str) {
        if let Some(receiver) = self.receiver_of(entry) {
            receiver.unsubmitted(entry, reason);
        }
    }

    fn withdrawn(&self, entry: &WaitingDirective, reason: &str) {
        if let Some(receiver) = self.receiver_of(entry) {
            receiver.withdrawn(entry, reason);
        }
    }

    fn cut_off(&self, entry: &WaitingDirective) {
        if let Some(receiver) = self.receiver_of(entry) {
            receiver.cut_off(entry);
        }
    }
}
