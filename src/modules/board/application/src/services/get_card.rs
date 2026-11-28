// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use board_domain::{Card, CardId};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;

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
}

#[cfg(test)]
#[path = "get_card.tests.rs"]
mod tests;
