// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::TextRedactor;
use memory_domain::{
    CheckState, Content, EntryVersion, Flag, ListedEntry, MemoryEntry, MemoryId, Proposal, Scope,
    ScopeNews,
};

use super::{MemoryLock, Review};
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::MemoryStore;

/// Everything in the memory of one project or team at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeView {
    pub entries: Vec<ListedEntry>,
    pub proposals: Vec<Proposal>,
    pub news: ScopeNews,
    pub flags: Vec<Flag>,
    pub checks: CheckState,
    pub review: Option<Review>,
}

/// One entry with its history at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView {
    pub entry: MemoryEntry,
    /// The kept versions, the newest first.
    pub versions: Vec<EntryVersion>,
    pub proposals: Vec<Proposal>,
    pub news: ScopeNews,
    pub flags: Vec<Flag>,
}

/// What the person reads in the Memory tab and the tree (0101/FR-001, FR-006).
/// Each read holds the lock, so that it shows one moment.
pub struct PersonView {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
    redactor: Arc<dyn TextRedactor>,
}

impl PersonView {
    #[must_use]
    pub fn new(
        store: Arc<dyn MemoryStore>,
        lock: MemoryLock,
        redactor: Arc<dyn TextRedactor>,
    ) -> Self {
        Self {
            store,
            lock,
            redactor,
        }
    }

    /// Every scope that has a memory.
    ///
    /// # Errors
    /// `Storage`.
    pub fn scopes(&self) -> Result<Vec<Scope>, MemoryApplicationError> {
        self.store.scopes()
    }

    /// Every scope with something new, changed, or waiting.
    ///
    /// # Errors
    /// `Storage`.
    pub fn scopes_with_news(&self) -> Result<Vec<(Scope, ScopeNews)>, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        let mut found = Vec::new();
        for scope in self.store.scopes()? {
            let news = self.store.news(&scope)?;
            if !news.is_quiet() {
                found.push((scope, news));
            }
        }
        Ok(found)
    }

    /// # Errors
    /// `Storage`.
    pub fn news(&self, scope: &Scope) -> Result<ScopeNews, MemoryApplicationError> {
        self.store.news(scope)
    }

    /// # Errors
    /// `Storage`.
    pub fn scope(&self, scope: &Scope) -> Result<ScopeView, MemoryApplicationError> {
        let mut view = {
            let states = self.lock.acquire();
            ScopeView {
                entries: self.store.listed_entries(scope)?,
                proposals: self.store.proposals_in(scope)?,
                news: self.store.news(scope)?,
                flags: self.store.flags_in(scope)?,
                checks: self.store.check_state(scope)?,
                review: states.reviews.of(scope).cloned(),
            }
        };
        for listed in &mut view.entries {
            self.replace_values(&mut listed.entry.content);
        }
        self.replace_in_proposals(&mut view.proposals);
        Ok(view)
    }

    /// # Errors
    /// `NotFound` or `Storage`.
    pub fn entry(&self, id: MemoryId) -> Result<EntryView, MemoryApplicationError> {
        let mut view = {
            let _turn = self.lock.acquire();
            let entry = self
                .store
                .entry(id)?
                .ok_or(MemoryApplicationError::NotFound)?;
            EntryView {
                versions: self.store.versions(id)?,
                proposals: self.store.proposals(id)?,
                news: self.store.news(&entry.scope)?,
                flags: self.store.flags_of(id)?,
                entry,
            }
        };
        self.replace_values(&mut view.entry.content);
        for version in &mut view.versions {
            self.replace_values(&mut version.content);
        }
        self.replace_in_proposals(&mut view.proposals);
        Ok(view)
    }

    /// Keeps `change` as the newest write that the person has seen, and says
    /// whether that changed the numbers of the scope. A number that no write of
    /// the scope has yet counts as that of its newest one, so that the next
    /// write is new again.
    ///
    /// # Errors
    /// `Storage`.
    pub fn mark_seen(&self, scope: &Scope, change: i64) -> Result<bool, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        let news = self.store.news(scope)?;
        let change = change.min(news.newest_change);
        if change <= news.seen_change {
            return Ok(false);
        }
        self.store.mark_seen(scope, change)?;
        Ok(true)
    }

    fn replace_in_proposals(&self, proposals: &mut [Proposal]) {
        for proposal in proposals {
            self.replace_values(&mut proposal.content);
            if let Some(reason) = &mut proposal.removal_reason {
                *reason = self.redactor.redact_text(reason);
            }
        }
    }

    fn replace_values(&self, content: &mut Content) {
        let replaced = |text: &str| self.redactor.redact_text(text);
        content.title = replaced(&content.title);
        content.text = replaced(&content.text);
        content.source = content.source.as_deref().map(replaced);
    }
}
