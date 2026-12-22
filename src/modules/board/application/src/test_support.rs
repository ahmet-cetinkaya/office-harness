// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fakes of the store and the office directory, for the use case
//! tests.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_domain::{
    Activity, ActivityKind, Attachment, AttachmentId, Card, CardActivity, CardId, CardPatch,
    Changer, Comment, CommentId, CommentText,
};

use crate::common::errors::BoardApplicationError;
use crate::common::interfaces::{AttachmentFiles, BoardStore, OfficeDirectory};
use crate::common::models::{AttachmentChange, CardSummary, NewAttachment, NewCard, NewComment};

#[derive(Default)]
struct Rows {
    cards: Vec<Card>,
    request_keys: Vec<(String, CardId)>,
    comments: Vec<Comment>,
    comment_keys: Vec<(CardId, String, CommentId)>,
    attachments: Vec<Attachment>,
    is_attachment_add_failing: bool,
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

    /// Makes every `add_attachment` of the fake fail as a full disk.
    pub fn fail_attachment_add(&self) {
        self.rows().is_attachment_add_failing = true;
    }
}

impl Rows {
    fn attachment_count(&self, card_id: CardId) -> u32 {
        let count = self
            .attachments
            .iter()
            .filter(|attachment| attachment.card_id == card_id)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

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
            attachment_count: self.attachment_count(card.id),
            ..card.clone()
        }
    }
}

fn entry_of(kind: ActivityKind, actor: Changer) -> Activity {
    Activity {
        id: 1,
        kind,
        old_value: None,
        new_value: None,
        actor,
        at: 0,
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
            attachment_count: 0,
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
        rows.attachments
            .retain(|attachment| attachment.card_id != id);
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
        mention_ids: &[String],
    ) -> Result<Option<Comment>, BoardApplicationError> {
        let mut rows = self.rows();
        let Some(comment) = rows.comments.iter_mut().find(|comment| comment.id == id) else {
            return Ok(None);
        };
        comment.text = text.clone();
        comment.mention_ids = mention_ids.to_vec();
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

    fn attachments(&self, card_id: CardId) -> Result<Vec<Attachment>, BoardApplicationError> {
        let attachments = self.rows().attachments.clone();
        Ok(attachments
            .into_iter()
            .filter(|attachment| attachment.card_id == card_id)
            .collect())
    }

    fn attachment(&self, id: AttachmentId) -> Result<Option<Attachment>, BoardApplicationError> {
        Ok(self
            .rows()
            .attachments
            .iter()
            .find(|attachment| attachment.id == id)
            .cloned())
    }

    fn attachment_ids(&self) -> Result<HashSet<AttachmentId>, BoardApplicationError> {
        Ok(self.rows().attachments.iter().map(|a| a.id).collect())
    }

    fn attachment_bytes(&self) -> Result<u64, BoardApplicationError> {
        Ok(self.rows().attachments.iter().map(|a| a.size).sum())
    }

    fn add_attachment(
        &self,
        attachment: &NewAttachment,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        if self.rows().is_attachment_add_failing {
            return Err(storage_failure("disk full", true));
        }
        let kept = Attachment {
            id: attachment.id,
            card_id: attachment.card_id,
            name: attachment.name.clone(),
            kind: attachment.kind,
            size: attachment.size,
            author: attachment.author.clone(),
            created_at: 1,
        };
        self.rows().attachments.push(kept.clone());
        Ok(AttachmentChange {
            attachment: kept,
            entry: entry_of(ActivityKind::AttachmentAdded, Changer::Person),
        })
    }

    fn record_attachment_copy(
        &self,
        id: AttachmentId,
        copier: &Changer,
        copy_name: &str,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError> {
        let rows = self.rows();
        Ok(rows
            .attachments
            .iter()
            .find(|attachment| attachment.id == id)
            .map(|attachment| AttachmentChange {
                attachment: attachment.clone(),
                entry: Activity {
                    new_value: Some(copy_name.to_owned()),
                    ..entry_of(ActivityKind::AttachmentCopied, copier.clone())
                },
            }))
    }

    fn delete_attachment(
        &self,
        id: AttachmentId,
        remover: &Changer,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError> {
        let mut rows = self.rows();
        let Some(position) = rows.attachments.iter().position(|a| a.id == id) else {
            return Ok(None);
        };
        let attachment = rows.attachments.remove(position);
        Ok(Some(AttachmentChange {
            attachment,
            entry: entry_of(ActivityKind::AttachmentRemoved, remover.clone()),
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
struct Disk {
    parts: HashMap<AttachmentId, Vec<u8>>,
    kept: HashMap<AttachmentId, Vec<u8>>,
    appends: usize,
    failing_append: Option<usize>,
    is_remove_failing: bool,
    is_commit_failing: bool,
    start_reads: usize,
}

/// In-memory attachment files that a test can make fail.
#[derive(Default)]
pub struct MemoryFiles(Mutex<Disk>);

impl MemoryFiles {
    pub fn shared() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn disk(&self) -> MutexGuard<'_, Disk> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes the nth append of the fake, counted from 1, fail as a full disk.
    pub fn fail_append_number(&self, number: usize) {
        self.disk().failing_append = Some(number);
    }

    /// Makes every `remove` of the fake fail as a full disk.
    pub fn fail_remove(&self) {
        self.disk().is_remove_failing = true;
    }

    /// Makes every `commit` of the fake fail as a full disk.
    pub fn fail_commit(&self) {
        self.disk().is_commit_failing = true;
    }

    /// How many times the start of a part file was read.
    pub fn start_reads(&self) -> usize {
        self.disk().start_reads
    }

    pub fn kept_ids(&self) -> Vec<AttachmentId> {
        self.disk().kept.keys().copied().collect()
    }

    pub fn part_ids(&self) -> Vec<AttachmentId> {
        self.disk().parts.keys().copied().collect()
    }

    /// The number of kept files and part files.
    pub fn file_count(&self) -> usize {
        let disk = self.disk();
        disk.kept.len() + disk.parts.len()
    }

    pub fn total_bytes(&self) -> usize {
        let disk = self.disk();
        disk.kept
            .values()
            .chain(disk.parts.values())
            .map(Vec::len)
            .sum()
    }
}

fn storage_failure(message: &str, is_disk_failure: bool) -> BoardApplicationError {
    BoardApplicationError::Storage {
        message: message.to_owned(),
        is_disk_failure,
    }
}

impl AttachmentFiles for MemoryFiles {
    fn start(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        self.disk().parts.insert(id, Vec::new());
        Ok(())
    }

    fn append(&self, id: AttachmentId, bytes: &[u8]) -> Result<u64, BoardApplicationError> {
        let mut disk = self.disk();
        disk.appends += 1;
        if disk.failing_append == Some(disk.appends) {
            return Err(storage_failure("the disk is full", true));
        }
        let part = disk
            .parts
            .get_mut(&id)
            .ok_or_else(|| storage_failure("no part file", false))?;
        part.extend_from_slice(bytes);
        Ok(u64::try_from(part.len()).unwrap_or(u64::MAX))
    }

    fn part_size(&self, id: AttachmentId) -> Result<u64, BoardApplicationError> {
        let disk = self.disk();
        let part = disk
            .parts
            .get(&id)
            .ok_or_else(|| storage_failure("no part file", false))?;
        Ok(u64::try_from(part.len()).unwrap_or(u64::MAX))
    }

    fn part_start(
        &self,
        id: AttachmentId,
        length: usize,
    ) -> Result<Vec<u8>, BoardApplicationError> {
        let mut disk = self.disk();
        disk.start_reads += 1;
        let part = disk
            .parts
            .get(&id)
            .ok_or_else(|| storage_failure("no part file", false))?;
        Ok(part.iter().copied().take(length).collect())
    }

    fn commit(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        let mut disk = self.disk();
        if disk.is_commit_failing {
            return Err(storage_failure("disk full", true));
        }
        let part = disk
            .parts
            .remove(&id)
            .ok_or_else(|| storage_failure("no part file", false))?;
        disk.kept.insert(id, part);
        Ok(())
    }

    fn read(
        &self,
        id: AttachmentId,
        offset: u64,
        length: usize,
    ) -> Result<Option<Vec<u8>>, BoardApplicationError> {
        let disk = self.disk();
        let skipped = usize::try_from(offset).unwrap_or(usize::MAX);
        Ok(disk
            .kept
            .get(&id)
            .map(|bytes| bytes.iter().copied().skip(skipped).take(length).collect()))
    }

    fn discard_part(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        self.disk().parts.remove(&id);
        Ok(())
    }

    fn remove(&self, id: AttachmentId) -> Result<(), BoardApplicationError> {
        let mut disk = self.disk();
        if disk.is_remove_failing {
            return Err(storage_failure("disk full", true));
        }
        disk.parts.remove(&id);
        disk.kept.remove(&id);
        Ok(())
    }

    fn sweep(&self, kept: &HashSet<AttachmentId>) -> Result<usize, BoardApplicationError> {
        let mut disk = self.disk();
        let before = disk.parts.len() + disk.kept.len();
        disk.parts.retain(|id, _| kept.contains(id));
        disk.kept.retain(|id, _| kept.contains(id));
        Ok(before - disk.parts.len() - disk.kept.len())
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
