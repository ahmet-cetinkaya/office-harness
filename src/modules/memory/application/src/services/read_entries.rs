// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Reverse;
use std::sync::Arc;

use kernel::{TextRedactor, Timestamp};
use memory_domain::{
    Content, EntryKind, EntryState, MemoryEntry, MemoryId, Place, Proposal, Query, Scope,
};

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::MemoryStore;

/// The most entries that one search answers (0100/FR-003).
pub const SEARCH_RESULT_CAP: usize = 5;

/// Which matches one search answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchOrder {
    /// Those with every word in the title first, then the newest change first.
    /// When no entry has every word, those with the most words.
    BestFirst,
    /// In the order of the ids, those after this one, so that a reader gets
    /// every match in several searches also while entries change.
    ById { after: Option<MemoryId> },
}

/// The matches that a search answers and how many more there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub entries: Vec<MemoryEntry>,
    pub more: usize,
    /// No entry has every word; these have some of them (0119).
    pub is_nearest: bool,
}

/// An entry and the changes of it that the reader proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadEntry {
    pub entry: MemoryEntry,
    pub own_proposals: Vec<Proposal>,
    /// The read took away the flag that nobody read the entry.
    pub is_flag_gone: bool,
}

/// Searches and reads entries for agents. Every text that it gives has the
/// stored secret values replaced, also one that was no secret at the save
/// (0100/FR-004).
pub struct ReadEntries {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
    redactor: Arc<dyn TextRedactor>,
}

impl ReadEntries {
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

    /// The active entries of the scopes that match, in this order, or, in the
    /// order `BestFirst`, the nearest ones when none matches.
    ///
    /// # Errors
    /// `Storage`.
    pub fn search(
        &self,
        scopes: &[Scope],
        query: &Query,
        kind: Option<EntryKind>,
        order: SearchOrder,
    ) -> Result<Found, MemoryApplicationError> {
        let mut entries = Vec::new();
        for scope in scopes {
            entries.extend(self.store.active_entries(scope)?);
        }
        let is_candidate = |content: &Content| match order {
            SearchOrder::BestFirst => query.matches(content) || query.count_in(content).words > 0,
            SearchOrder::ById { .. } => query.matches(content),
        };
        entries.retain(|entry| {
            kind.is_none_or(|kind| entry.content.kind == kind) && is_candidate(&entry.content)
        });
        // Twice, so that a word of a secret value finds nothing, and so that
        // only the candidates cost a replacement.
        for entry in &mut entries {
            entry.content = self.replaced(&entry.content);
        }
        entries.retain(|entry| is_candidate(&entry.content));
        let is_nearest =
            !entries.is_empty() && !entries.iter().any(|entry| query.matches(&entry.content));
        match order {
            SearchOrder::BestFirst if is_nearest => entries.sort_by_cached_key(|entry| {
                (
                    Reverse(query.count_in(&entry.content)),
                    Reverse(entry.changed_at),
                    entry.id,
                )
            }),
            SearchOrder::BestFirst => {
                entries.retain(|entry| query.matches(&entry.content));
                entries.sort_by_cached_key(|entry| {
                    (
                        !query.is_in_title(&entry.content),
                        Reverse(entry.changed_at),
                        entry.id,
                    )
                });
            }
            SearchOrder::ById { after } => {
                entries.retain(|entry| after.is_none_or(|after| entry.id > after));
                entries.sort_by_key(|entry| entry.id);
            }
        }
        let more = entries.len().saturating_sub(SEARCH_RESULT_CAP);
        entries.truncate(SEARCH_RESULT_CAP);
        Ok(Found {
            entries,
            more,
            is_nearest,
        })
    }

    /// Reads an active entry in the reach of the agent, or one that it
    /// proposed itself, and counts the read of an active one.
    ///
    /// # Errors
    /// `NotFound` for every other entry, or `Storage`.
    pub fn read(
        &self,
        place: &Place,
        agent_id: &str,
        id: MemoryId,
        at: Timestamp,
    ) -> Result<ReadEntry, MemoryApplicationError> {
        let mut entry = self.reachable(place, id)?;
        let is_own_proposal = matches!(entry.state, EntryState::Proposed | EntryState::Rejected)
            && entry.author.is_agent(agent_id);
        let is_flag_gone = match entry.state {
            EntryState::Active => {
                // A check that runs now would keep its flag over this read.
                let _turn = self.lock.acquire();
                self.store.mark_read(id, at)?
            }
            _ if is_own_proposal => false,
            _ => return Err(MemoryApplicationError::NotFound),
        };
        entry.content = self.replaced(&entry.content);
        let mut own_proposals = self.store.proposals(id)?;
        // The answer has the fields of a change (0100/PB-7), so a removal is
        // not in it.
        own_proposals.retain(|proposal| {
            proposal.author.is_agent(agent_id) && proposal.removal_reason.is_none()
        });
        for proposal in &mut own_proposals {
            proposal.content = self.replaced(&proposal.content);
        }
        Ok(ReadEntry {
            entry,
            own_proposals,
            is_flag_gone,
        })
    }

    /// The entry, in any state, when its scope is in the reach of the agent.
    ///
    /// # Errors
    /// `NotFound` outside the reach as for an unknown id, or `Storage`.
    pub fn reachable(
        &self,
        place: &Place,
        id: MemoryId,
    ) -> Result<MemoryEntry, MemoryApplicationError> {
        self.store
            .entry(id)?
            .filter(|entry| place.reaches(&entry.scope))
            .ok_or(MemoryApplicationError::NotFound)
    }

    fn replaced(&self, content: &Content) -> Content {
        let replaced = |text: &str| self.redactor.redact_text(text);
        Content {
            title: replaced(&content.title),
            text: replaced(&content.text),
            kind: content.kind,
            source: content.source.as_deref().map(replaced),
        }
    }
}
