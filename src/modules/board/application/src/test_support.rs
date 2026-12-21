// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of the store and the office directory, for the use case
//! tests.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_domain::{Card, CardId, CardPatch, Changer};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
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
            project_id: new_card.project_id.clone(),
            assignee_id: new_card.assignee_id.clone(),
            changer: new_card.changer.clone(),
            seq: next_seq(&rows.cards),
            version: 1,
            revision: 1,
            created_at: Some(1),
            changed_at: Some(1),
        };
        rows.request_keys
            .push((new_card.request_key.clone(), card.id));
        rows.cards.push(card.clone());
        Ok(card)
    }

    fn update(
        &self,
        id: CardId,
        patch: &CardPatch,
        changer: &Changer,
    ) -> Result<Option<Card>, BoardApplicationError> {
        let mut rows = self.rows();
        let seq = next_seq(&rows.cards);
        let Some(card) = rows.cards.iter_mut().find(|card| card.id == id) else {
            return Ok(None);
        };
        if let Some(title) = &patch.title {
            card.title = title.clone();
        }
        if let Some(note) = &patch.note {
            card.note = note.clone();
        }
        if let Some(status) = patch.status {
            card.status = status;
            card.seq = seq;
        }
        if let Some(project_id) = &patch.project_id {
            card.project_id = project_id.clone();
        }
        if let Some(assignee_id) = &patch.assignee_id {
            card.assignee_id = assignee_id.clone();
        }
        card.changer = changer.clone();
        card.version += 1;
        card.revision += 1;
        Ok(Some(card.clone()))
    }

    fn delete(&self, id: CardId) -> Result<bool, BoardApplicationError> {
        let mut rows = self.rows();
        let before = rows.cards.len();
        rows.cards.retain(|card| card.id != id);
        Ok(rows.cards.len() < before)
    }

    fn clear_gone_links(
        &self,
        live_agent_ids: &HashSet<String>,
        live_project_ids: &HashSet<String>,
    ) -> Result<Vec<Card>, BoardApplicationError> {
        let mut cleared = Vec::new();
        for card in &mut self.rows().cards {
            let agent_gone = card
                .assignee_id
                .as_ref()
                .is_some_and(|id| !live_agent_ids.contains(id));
            let project_gone = card
                .project_id
                .as_ref()
                .is_some_and(|id| !live_project_ids.contains(id));
            if !agent_gone && !project_gone {
                continue;
            }
            if agent_gone {
                card.assignee_id = None;
            }
            if project_gone {
                card.project_id = None;
            }
            card.changer = Changer::Office;
            card.revision += 1;
            cleared.push(card.clone());
        }
        Ok(cleared)
    }

    fn count(&self) -> Result<u32, BoardApplicationError> {
        Ok(u32::try_from(self.rows().cards.len()).unwrap_or(u32::MAX))
    }
}

#[derive(Default)]
struct Office {
    agents: HashSet<String>,
    projects: HashSet<String>,
    unreadable: bool,
}

/// An office with the agents and projects that a test adds.
#[derive(Default)]
pub struct MemoryDirectory(Mutex<Office>);

impl MemoryDirectory {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn office(&self) -> MutexGuard<'_, Office> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn add_agent(&self, id: &str) {
        self.office().agents.insert(id.to_owned());
    }

    pub fn add_project(&self, id: &str) {
        self.office().projects.insert(id.to_owned());
    }

    pub fn remove_agent(&self, id: &str) {
        self.office().agents.remove(id);
    }

    pub fn remove_project(&self, id: &str) {
        self.office().projects.remove(id);
    }

    /// Makes every read fail, as a broken office database would.
    pub fn break_reads(&self) {
        self.office().unreadable = true;
    }

    fn readable(&self) -> Result<MutexGuard<'_, Office>, BoardApplicationError> {
        let office = self.office();
        if office.unreadable {
            return Err(BoardApplicationError::Storage {
                message: "the office cannot be read".to_owned(),
                is_disk_failure: false,
            });
        }
        Ok(office)
    }
}

impl OfficeDirectory for MemoryDirectory {
    fn agent_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        Ok(self.readable()?.agents.contains(id))
    }

    fn project_exists(&self, id: &str) -> Result<bool, BoardApplicationError> {
        Ok(self.readable()?.projects.contains(id))
    }

    fn live_agent_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(self.readable()?.agents.clone())
    }

    fn live_project_ids(&self) -> Result<HashSet<String>, BoardApplicationError> {
        Ok(self.readable()?.projects.clone())
    }
}
