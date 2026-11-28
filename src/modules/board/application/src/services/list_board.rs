// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::common::models::CardSummary;

/// Lists the cards of the board without their notes.
#[derive(Clone)]
pub struct ListBoard {
    store: Arc<dyn BoardStore>,
}

impl ListBoard {
    #[must_use]
    pub fn new(store: Arc<dyn BoardStore>) -> Self {
        Self { store }
    }

    /// # Errors
    /// `Storage`.
    pub fn run(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        self.store.list()
    }
}
