// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::Timestamp;
use memory_domain::{
    Author, Content, ContentDraft, EntryState, EntryVersion, MemoryEntry, MemoryId, Proposal,
    REPLACE_CAP, REPLACE_CAP_PERIOD_MS, Scope, WAITING_PROPOSAL_CAP_PER_AGENT,
    WAITING_PROPOSAL_CAP_PER_SCOPE, WriteWay, parse_reason,
};

use super::MemoryLock;
use super::entry_rules::{check_active_room, check_open, check_room, check_title, way_in_review};
use crate::common::errors::{MemoryApplicationError, MemoryCap};
use crate::common::interfaces::MemoryStore;

const FIRST_VERSION: u32 = 1;

/// A new entry for a scope in the reach of the author.
#[derive(Debug, Clone)]
pub struct AddRequest {
    pub scope: Scope,
    pub draft: ContentDraft,
    pub author: Author,
    /// What the table Access says for this author and scope.
    pub way: WriteWay,
    pub at: Timestamp,
}

/// New content for an entry in the reach of the author.
#[derive(Debug, Clone)]
pub struct ReplaceRequest {
    pub entry_id: MemoryId,
    /// The version that the author read.
    pub version: u32,
    pub draft: ContentDraft,
    pub author: Author,
    /// What the table Access says for this author and the scope of the entry.
    pub way: WriteWay,
    pub at: Timestamp,
}

/// Why an entry in the reach of the author should go.
#[derive(Debug, Clone)]
pub struct RemovalRequest {
    pub entry_id: MemoryId,
    /// The version that the author read.
    pub version: u32,
    pub reason: String,
    pub author: Author,
    pub at: Timestamp,
}

/// What was kept. A proposed change has the id of the entry and the version
/// that stays the current one until the person decides.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub entry_id: MemoryId,
    pub scope: Scope,
    pub version: u32,
    pub way: WriteWay,
    /// False when the entry already had this content.
    pub is_changed: bool,
}

/// Adds and replaces entries within the rules of 0100/FR-006.
pub struct SaveEntry {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

impl SaveEntry {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// # Errors
    /// The rule that the request breaks, or `Storage`.
    pub fn add(&self, request: AddRequest) -> Result<Saved, MemoryApplicationError> {
        let content = Content::parse(&request.draft)?;
        let closed = self.lock.acquire();
        check_open(&closed, &request.scope, &request.author)?;
        check_title(&*self.store, &request.scope, &content, None)?;
        let way = way_in_review(&closed, &request.scope, &request.author, request.way);
        let state = match way {
            WriteWay::AtOnce => {
                check_active_room(&*self.store, &request.scope)?;
                EntryState::Active
            }
            WriteWay::ForThePerson => {
                self.check_proposal_room(&request.scope, &request.author)?;
                EntryState::Proposed
            }
        };
        let entry = MemoryEntry {
            id: MemoryId::generate(),
            scope: request.scope,
            state,
            version: FIRST_VERSION,
            content,
            has_person_word: request.author.is_person(),
            author: request.author,
            changed_at: request.at,
            last_read_at: None,
            pinned_at: None,
        };
        self.store.insert(&entry)?;
        Ok(Saved {
            entry_id: entry.id,
            scope: entry.scope.clone(),
            version: entry.version,
            way,
            is_changed: true,
        })
    }

    /// # Errors
    /// The rule that the request breaks, or `Storage`.
    pub fn replace(&self, request: ReplaceRequest) -> Result<Saved, MemoryApplicationError> {
        let content = Content::parse(&request.draft)?;
        let closed = self.lock.acquire();
        let entry = self.current_entry(request.entry_id, request.version, |entry| {
            check_open(&closed, &entry.scope, &request.author)
        })?;
        if entry.content == content {
            return Ok(Saved {
                entry_id: entry.id,
                scope: entry.scope,
                version: entry.version,
                way: WriteWay::AtOnce,
                is_changed: false,
            });
        }
        check_title(&*self.store, &entry.scope, &content, Some(entry.id))?;
        let way = way_in_review(&closed, &entry.scope, &request.author, request.way);
        if request.author.is_person() || (way == WriteWay::AtOnce && !entry.is_kept_by_person()) {
            self.replace_at_once(&entry, content, request)
        } else {
            self.propose_change(&entry, content, request)
        }
    }

    /// Asks the person to remove an entry, also one of the own team.
    ///
    /// # Errors
    /// The rule that the request breaks, or `Storage`.
    pub fn propose_removal(
        &self,
        request: RemovalRequest,
    ) -> Result<Saved, MemoryApplicationError> {
        let reason = parse_reason(&request.reason)?;
        let closed = self.lock.acquire();
        let entry = self.current_entry(request.entry_id, request.version, |entry| {
            check_open(&closed, &entry.scope, &request.author)
        })?;
        let is_waiting =
            |proposal: &Proposal| proposal.removal_reason.is_some() && !proposal.is_rejected;
        if self.store.proposals(entry.id)?.iter().any(is_waiting) {
            return Err(MemoryApplicationError::RemovalWaits);
        }
        self.check_proposal_room(&entry.scope, &request.author)?;
        self.store.propose(&Proposal {
            id: MemoryId::generate(),
            entry_id: entry.id,
            base_version: entry.version,
            content: entry.content,
            removal_reason: Some(reason),
            author: request.author,
            made_at: request.at,
            is_rejected: false,
        })?;
        Ok(Saved {
            entry_id: entry.id,
            scope: entry.scope,
            version: entry.version,
            way: WriteWay::ForThePerson,
            is_changed: true,
        })
    }

    /// The active entry in the version that the writer read.
    fn current_entry(
        &self,
        id: MemoryId,
        version: u32,
        check_scope: impl FnOnce(&MemoryEntry) -> Result<(), MemoryApplicationError>,
    ) -> Result<MemoryEntry, MemoryApplicationError> {
        let entry = self
            .store
            .entry(id)?
            .ok_or(MemoryApplicationError::NotFound)?;
        check_scope(&entry)?;
        if entry.state != EntryState::Active {
            return Err(MemoryApplicationError::NotActive);
        }
        if entry.version != version {
            return Err(MemoryApplicationError::VersionChanged {
                current: entry.version,
            });
        }
        Ok(entry)
    }

    fn replace_at_once(
        &self,
        entry: &MemoryEntry,
        content: Content,
        request: ReplaceRequest,
    ) -> Result<Saved, MemoryApplicationError> {
        let has_person_word = request.author.is_person();
        if !has_person_word {
            self.check_replace_room(entry.id, request.at)?;
        }
        let version = EntryVersion {
            number: entry.version + 1,
            content,
            author: request.author,
            has_person_word,
            written_at: request.at,
            is_undo: false,
        };
        self.store.replace(entry.id, &version)?;
        Ok(Saved {
            entry_id: entry.id,
            scope: entry.scope.clone(),
            version: version.number,
            way: WriteWay::AtOnce,
            is_changed: true,
        })
    }

    fn propose_change(
        &self,
        entry: &MemoryEntry,
        content: Content,
        request: ReplaceRequest,
    ) -> Result<Saved, MemoryApplicationError> {
        self.check_proposal_room(&entry.scope, &request.author)?;
        self.store.propose(&Proposal {
            id: MemoryId::generate(),
            entry_id: entry.id,
            base_version: entry.version,
            content,
            removal_reason: None,
            author: request.author,
            made_at: request.at,
            is_rejected: false,
        })?;
        Ok(Saved {
            entry_id: entry.id,
            scope: entry.scope.clone(),
            version: entry.version,
            way: WriteWay::ForThePerson,
            is_changed: true,
        })
    }

    fn check_replace_room(
        &self,
        id: MemoryId,
        at: Timestamp,
    ) -> Result<(), MemoryApplicationError> {
        let since = Timestamp::from_unix_millis(at.as_unix_millis() - REPLACE_CAP_PERIOD_MS);
        let replaces = self.store.agent_replaces_after(id, since)?;
        check_room(replaces, REPLACE_CAP, MemoryCap::Replaces)
    }

    fn check_proposal_room(
        &self,
        scope: &Scope,
        author: &Author,
    ) -> Result<(), MemoryApplicationError> {
        if let Some(agent_id) = &author.agent_id {
            check_room(
                self.store.waiting_count_of(agent_id)?,
                WAITING_PROPOSAL_CAP_PER_AGENT,
                MemoryCap::ProposalsOfAgent,
            )?;
        }
        check_room(
            self.store.waiting_count_in(scope)?,
            WAITING_PROPOSAL_CAP_PER_SCOPE,
            MemoryCap::ProposalsOfScope,
        )
    }
}
