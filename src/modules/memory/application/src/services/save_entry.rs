// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::Timestamp;
use memory_domain::{
    ACTIVE_ENTRY_CAP, Author, AuthorKind, Content, ContentDraft, EntryState, EntryVersion,
    MemoryEntry, MemoryId, Proposal, REPLACE_CAP, REPLACE_CAP_PERIOD_MS, Scope,
    WAITING_PROPOSAL_CAP_PER_AGENT, WAITING_PROPOSAL_CAP_PER_SCOPE, WriteWay, title_key,
};

use super::{ClosedScopes, MemoryLock};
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

/// What was kept. A proposed change has the id of the entry and the version
/// that stays the current one until the person decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Saved {
    pub entry_id: MemoryId,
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
        check_open(&closed, &request.scope, &request.author, request.at)?;
        self.check_title(&request.scope, &content, None)?;
        let state = match request.way {
            WriteWay::AtOnce => {
                self.check_active_room(&request.scope)?;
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
            has_person_word: is_person(&request.author),
            author: request.author,
            changed_at: request.at,
            last_read_at: None,
            pinned_at: None,
        };
        self.store.insert(&entry)?;
        Ok(Saved {
            entry_id: entry.id,
            version: entry.version,
            way: request.way,
            is_changed: true,
        })
    }

    /// # Errors
    /// The rule that the request breaks, or `Storage`.
    pub fn replace(&self, request: ReplaceRequest) -> Result<Saved, MemoryApplicationError> {
        let content = Content::parse(&request.draft)?;
        let closed = self.lock.acquire();
        let entry = self
            .store
            .entry(request.entry_id)?
            .ok_or(MemoryApplicationError::NotFound)?;
        check_open(&closed, &entry.scope, &request.author, request.at)?;
        if entry.state != EntryState::Active {
            return Err(MemoryApplicationError::NotActive);
        }
        if entry.version != request.version {
            return Err(MemoryApplicationError::VersionChanged {
                current: entry.version,
            });
        }
        if entry.content == content {
            return Ok(Saved {
                entry_id: entry.id,
                version: entry.version,
                way: WriteWay::AtOnce,
                is_changed: false,
            });
        }
        self.check_title(&entry.scope, &content, Some(entry.id))?;
        if is_person(&request.author)
            || (request.way == WriteWay::AtOnce && !entry.is_kept_by_person())
        {
            self.replace_at_once(&entry, content, request)
        } else {
            self.propose_change(&entry, content, request)
        }
    }

    fn replace_at_once(
        &self,
        entry: &MemoryEntry,
        content: Content,
        request: ReplaceRequest,
    ) -> Result<Saved, MemoryApplicationError> {
        let has_person_word = is_person(&request.author);
        if !has_person_word {
            self.check_replace_room(entry.id, request.at)?;
        }
        let version = EntryVersion {
            number: entry.version + 1,
            content,
            author: request.author,
            has_person_word,
            written_at: request.at,
        };
        self.store.replace(entry.id, &version)?;
        Ok(Saved {
            entry_id: entry.id,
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
        self.store.propose_change(&Proposal {
            id: MemoryId::generate(),
            entry_id: entry.id,
            base_version: entry.version,
            content,
            author: request.author,
            made_at: request.at,
            is_rejected: false,
        })?;
        Ok(Saved {
            entry_id: entry.id,
            version: entry.version,
            way: WriteWay::ForThePerson,
            is_changed: true,
        })
    }

    fn check_title(
        &self,
        scope: &Scope,
        content: &Content,
        own_id: Option<MemoryId>,
    ) -> Result<(), MemoryApplicationError> {
        let holder = self
            .store
            .active_titled(scope, &title_key(&content.title))?;
        match holder {
            Some(entry_id) if Some(entry_id) != own_id => {
                Err(MemoryApplicationError::TitleTaken { entry_id })
            }
            _ => Ok(()),
        }
    }

    fn check_active_room(&self, scope: &Scope) -> Result<(), MemoryApplicationError> {
        let active = self.store.active_count(scope)?;
        check_room(active, ACTIVE_ENTRY_CAP, MemoryCap::ActiveEntries)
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

fn check_open(
    closed: &ClosedScopes,
    scope: &Scope,
    author: &Author,
    now: Timestamp,
) -> Result<(), MemoryApplicationError> {
    let is_asked_about = !is_person(author) && closed.is_asked_about(scope, now);
    if closed.is_deleting(scope) || is_asked_about {
        return Err(MemoryApplicationError::ScopeClosed(scope.kind));
    }
    Ok(())
}

fn is_person(author: &Author) -> bool {
    author.kind == AuthorKind::Person
}

fn check_room(count: usize, cap: usize, reached: MemoryCap) -> Result<(), MemoryApplicationError> {
    if count >= cap {
        return Err(reached.into());
    }
    Ok(())
}
