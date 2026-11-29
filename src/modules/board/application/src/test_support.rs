// SPDX-License-Identifier: AGPL-3.0-or-later

//! An in-memory fake of the store, for the use case tests.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_domain::{Card, CardId, CardStatus};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::BoardStore;
use crate::common::models::{CardSummary, NewCard};

#[derive(Default)]
struct Rows {
    cards: Vec<Card>,
    request_keys: Vec<(String, CardId)>,
}

#[derive(Default)]
pub struct MemoryStore(Mutex<Rows>);

impl MemoryStore {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn rows(&self) -> MutexGuard<'_, Rows> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn next_seq(cards: &[Card]) -> i64 {
    cards.iter().map(|card| card.seq).max().unwrap_or(0) + 1
}

impl BoardStore for MemoryStore {
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        let mut summaries: Vec<CardSummary> =
            self.rows().cards.iter().cloned().map(Into::into).collect();
        summaries.sort_by_key(|card| card.seq);
        Ok(summaries)
    }

    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError> {
        Ok(self.rows().cards.iter().find(|card| card.id == id).cloned())
    }

    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError> {
        let rows = self.rows();
        let found = rows.request_keys.iter().find(|(key, _)| key == request_key);
        Ok(found.and_then(|(_, id)| rows.cards.iter().find(|card| card.id == *id).cloned()))
    }

    fn insert(&self, new_card: &NewCard) -> Result<Card, BoardApplicationError> {
        let mut rows = self.rows();
        let card = Card {
            id: new_card.id,
            title: new_card.title.clone(),
            note: new_card.note.clone(),
            status: new_card.status,
            seq: next_seq(&rows.cards),
            version: 1,
        };
        rows.request_keys
            .push((new_card.request_key.clone(), card.id));
        rows.cards.push(card.clone());
        Ok(card)
    }

    fn update_status(
        &self,
        id: CardId,
        status: CardStatus,
    ) -> Result<Option<Card>, BoardApplicationError> {
        let mut rows = self.rows();
        let seq = next_seq(&rows.cards);
        let Some(card) = rows.cards.iter_mut().find(|card| card.id == id) else {
            return Ok(None);
        };
        card.status = status;
        card.seq = seq;
        card.version += 1;
        Ok(Some(card.clone()))
    }

    fn count(&self) -> Result<u32, BoardApplicationError> {
        Ok(u32::try_from(self.rows().cards.len()).unwrap_or(u32::MAX))
    }
}
