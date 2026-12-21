// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of the store and the office directory, for the use case
//! tests.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_domain::{
    Activity, ActivityKind, Card, CardActivity, CardId, CardPatch, Changer, Comment, CommentId,
    CommentText,
};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{BoardStore, OfficeDirectory};
use crate::common::models::{CardSummary, NewCard, NewComment};

#[derive(Default)]
struct Rows {
    cards: Vec<Card>,
    request_keys: Vec<(String, CardId)>,
    comments: Vec<Comment>,
    comment_keys: Vec<(CardId, String, CommentId)>,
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

impl Rows {
    fn comment_count(&self, card_id: CardId) -> u32 {
        let count = self
            .comments
            .iter()
            .filter(|comment| comment.card_id == card_id)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    fn with_count(&self, card: &Card) -> Card {
        Card {
            comment_count: self.comment_count(card.id),
            ..card.clone()
        }
    }
}

fn next_seq(cards: &[Card]) -> i64 {
    cards.iter().map(|card| card.seq).max().unwrap_or(0) + 1
}

impl BoardStore for MemoryStore {
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        let rows = self.rows();
        let mut summaries: Vec<CardSummary> = rows
            .cards
            .iter()
            .map(|card| rows.with_count(card).into())
            .collect();
        summaries.sort_by_key(|card| card.seq);
        Ok(summaries)
    }

    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError> {
        let rows = self.rows();
        Ok(rows
            .cards
            .iter()
            .find(|card| card.id == id)
            .map(|card| rows.with_count(card)))
    }

    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError> {
        let rows = self.rows();
        let found = rows.request_keys.iter().find(|(key, _)| key == request_key);
        Ok(found.and_then(|(_, id)| {
            let card = rows.cards.iter().find(|card| card.id == *id)?;
            Some(rows.with_count(card))
        }))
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
            comment_count: 0,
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
        let updated = card.clone();
        Ok(Some(rows.with_count(&updated)))
    }

    fn delete(&self, id: CardId) -> Result<bool, BoardApplicationError> {
        let mut rows = self.rows();
        let before = rows.cards.len();
        rows.cards.retain(|card| card.id != id);
        rows.comments.retain(|comment| comment.card_id != id);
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

    fn comments(&self, card_id: CardId) -> Result<Vec<Comment>, BoardApplicationError> {
        let comments = self.rows().comments.clone();
        Ok(comments
            .into_iter()
            .filter(|comment| comment.card_id == card_id)
            .collect())
    }

    fn comment(&self, id: CommentId) -> Result<Option<Comment>, BoardApplicationError> {
        Ok(self
            .rows()
            .comments
            .iter()
            .find(|comment| comment.id == id)
            .cloned())
    }

    fn find_comment_by_key(
        &self,
        card_id: CardId,
        request_key: &str,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        let rows = self.rows();
        let found = rows
            .comment_keys
            .iter()
            .find(|(card, key, _)| *card == card_id && key == request_key);
        Ok(found.and_then(|(_, _, id)| rows.comments.iter().find(|c| c.id == *id).cloned()))
    }

    fn add_comment(&self, comment: &NewComment) -> Result<Comment, BoardApplicationError> {
        let mut rows = self.rows();
        if let Some(key) = &comment.request_key {
            rows.comment_keys
                .push((comment.card_id, key.clone(), comment.id));
        }
        let kept = Comment {
            id: comment.id,
            card_id: comment.card_id,
            text: comment.text.clone(),
            author: comment.author.clone(),
            created_at: 1,
            edited_at: None,
            mention_ids: comment.mention_ids.clone(),
        };
        rows.comments.push(kept.clone());
        Ok(kept)
    }

    fn edit_comment(
        &self,
        id: CommentId,
        text: &CommentText,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        let mut rows = self.rows();
        let Some(comment) = rows.comments.iter_mut().find(|comment| comment.id == id) else {
            return Ok(None);
        };
        comment.text = text.clone();
        comment.edited_at = Some(2);
        Ok(Some(comment.clone()))
    }

    fn delete_comment(
        &self,
        id: CommentId,
        remover: &Changer,
    ) -> Result<Option<Activity>, BoardApplicationError> {
        let mut rows = self.rows();
        let before = rows.comments.len();
        rows.comments.retain(|comment| comment.id != id);
        Ok((rows.comments.len() < before).then(|| Activity {
            id: 1,
            kind: ActivityKind::CommentRemoved,
            old_value: None,
            new_value: None,
            actor: remover.clone(),
            at: 0,
        }))
    }

    /// The fake keeps no activity: the repository owns it, and its tests
    /// cover it.
    fn activity(&self, _card_id: CardId) -> Result<CardActivity, BoardApplicationError> {
        Ok(CardActivity::default())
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
