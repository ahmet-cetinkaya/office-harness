// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Card, CardActivity, CardId, Comment};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;

/// A card with its note, its comments oldest first, and its activity newest
/// first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPage {
    pub card: Card,
    pub comments: Vec<Comment>,
    pub activity: CardActivity,
}

/// Reads one card with its note.
#[derive(Clone)]
pub struct GetCard {
    store: Arc<dyn BoardStore>,
}

impl GetCard {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>) -> Self {
        Self { store }
    }

    /// # Errors
    /// `NotFound`, `Storage`.
    pub fn run(&self, id: CardId) -> Result<Card, BoardApplicationError> {
        self.store.get(id)?.ok_or(BoardApplicationError::NotFound)
    }

    /// The card with its comments and its activity.
    ///
    /// # Errors
    /// `NotFound`, `Storage`.
    pub fn page(&self, id: CardId) -> Result<CardPage, BoardApplicationError> {
        Ok(CardPage {
            card: self.run(id)?,
            comments: self.store.comments(id)?,
            activity: self.store.activity(id)?,
        })
    }

    /// The activity of a card, newest first.
    ///
    /// # Errors
    /// `Storage`.
    pub fn activity(&self, id: CardId) -> Result<CardActivity, BoardApplicationError> {
        self.store.activity(id)
    }
}

#[cfg(test)]
#[path = "get_card.tests.rs"]
mod tests;
