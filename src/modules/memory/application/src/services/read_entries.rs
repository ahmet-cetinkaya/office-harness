// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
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
    pub nearest: Nearest,
}

/// Which of the found entries do not have every word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Nearest {
    /// Each has every word.
    None,
    /// No entry has every word; these have some of them (0119).
    BySomeWords,
    /// So many of them are near in meaning, or have some of the words when no
    /// entry has every word (0120).
    ByMeaning { without_every_word: usize },
}

/// Another way to rank than by words. The search by words decides first and
/// loses nothing, so a second way can come later beside this one.
pub trait MeaningSearch: Send + Sync {
    /// How near the entries of the scopes are to the query, the greater the
    /// nearer; `None` when this way is off, not ready, or too slow now.
    fn nearness(&self, query: &Query, scopes: &[Scope]) -> Option<HashMap<MemoryId, f32>>;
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
    meaning: Arc<dyn MeaningSearch>,
}

impl ReadEntries {
    #[must_use]
    pub fn new(
        store: Arc<dyn MemoryStore>,
        lock: MemoryLock,
        redactor: Arc<dyn TextRedactor>,
        meaning: Arc<dyn MeaningSearch>,
    ) -> Self {
        Self {
            store,
            lock,
            redactor,
            meaning,
        }
    }

    /// The active entries of the scopes that match, in this order. In the
    /// order `BestFirst`, the nearest ones by meaning follow, or, without the
    /// search by meaning, those with some of the words when none has all.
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
        let by_words = by_words(self.covered(scopes, kind)?, query, order);
        let is_enough =
            by_words.nearest == Nearest::None && by_words.entries.len() >= SEARCH_RESULT_CAP;
        if order != SearchOrder::BestFirst || !query.has_words() || is_enough {
            return Ok(by_words.cut());
        }
        let Some(nearness) = self.meaning.nearness(query, scopes) else {
            return Ok(by_words.cut());
        };
        // An entry can have changed while the model worked.
        let covered = self.covered(scopes, kind)?;
        Ok(with_nearest(covered, query, &nearness))
    }

    /// The active entries of the scopes and the kind. Their secret values are
    /// replaced before any match: a stored text can still hold one, and an
    /// answer that depends on it would give it away.
    fn covered(
        &self,
        scopes: &[Scope],
        kind: Option<EntryKind>,
    ) -> Result<Vec<MemoryEntry>, MemoryApplicationError> {
        let mut entries = Vec::new();
        for scope in scopes {
            entries.extend(self.store.active_entries(scope)?);
        }
        entries.retain(|entry| kind.is_none_or(|kind| entry.content.kind == kind));
        for entry in &mut entries {
            entry.content = self.replaced(&entry.content);
        }
        Ok(entries)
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

/// Every match of the search by words, before the cap.
struct ByWords {
    entries: Vec<MemoryEntry>,
    nearest: Nearest,
}

impl ByWords {
    fn cut(mut self) -> Found {
        let more = self.entries.len().saturating_sub(SEARCH_RESULT_CAP);
        self.entries.truncate(SEARCH_RESULT_CAP);
        Found {
            entries: self.entries,
            more,
            nearest: self.nearest,
        }
    }
}

fn by_words(mut entries: Vec<MemoryEntry>, query: &Query, order: SearchOrder) -> ByWords {
    let has_match = entries.iter().any(|entry| query.matches(&entry.content));
    let is_nearest = order == SearchOrder::BestFirst && !has_match;
    entries.retain(|entry| {
        if is_nearest {
            query.count_in(&entry.content).words > 0
        } else {
            query.matches(&entry.content)
        }
    });
    match order {
        SearchOrder::BestFirst if is_nearest => entries.sort_by_cached_key(|entry| {
            (
                Reverse(query.count_in(&entry.content)),
                Reverse(entry.changed_at),
                entry.id,
            )
        }),
        SearchOrder::BestFirst => entries.sort_by_cached_key(|entry| {
            (
                !query.is_in_title(&entry.content),
                Reverse(entry.changed_at),
                entry.id,
            )
        }),
        SearchOrder::ById { after } => {
            entries.retain(|entry| after.is_none_or(|after| entry.id > after));
            entries.sort_by_key(|entry| entry.id);
        }
    }
    let nearest = if is_nearest && !entries.is_empty() {
        Nearest::BySomeWords
    } else {
        Nearest::None
    };
    ByWords { entries, nearest }
}

/// The entries with every word, then the nearest others by meaning, then what
/// the search by words found besides (0120).
fn with_nearest(
    covered: Vec<MemoryEntry>,
    query: &Query,
    nearness: &HashMap<MemoryId, f32>,
) -> Found {
    let mut by_meaning: Vec<(f32, MemoryEntry)> = covered
        .iter()
        .filter(|entry| !query.matches(&entry.content))
        .filter_map(|entry| Some((*nearness.get(&entry.id)?, entry.clone())))
        .collect();
    by_meaning.sort_by(|(one, first), (another, second)| {
        another
            .total_cmp(one)
            .then(second.changed_at.cmp(&first.changed_at))
            .then(first.id.cmp(&second.id))
    });
    by_meaning.truncate(SEARCH_RESULT_CAP);
    let words = by_words(covered, query, SearchOrder::BestFirst);
    if by_meaning.is_empty() {
        return words.cut();
    }
    let near_ids: HashSet<MemoryId> = by_meaning.iter().map(|(_, entry)| entry.id).collect();
    let shown_twice = words
        .entries
        .iter()
        .filter(|entry| near_ids.contains(&entry.id))
        .count();
    let has_every_word = words.nearest == Nearest::None;
    let Found { entries, more, .. } = words.cut();
    let hidden_matches = entries.len() + more - shown_twice;
    let near = by_meaning.into_iter().map(|(_, entry)| entry);
    let (first, last) = if has_every_word {
        (entries, Vec::new())
    } else {
        (Vec::new(), entries)
    };
    let rest: Vec<MemoryEntry> = last
        .into_iter()
        .filter(|entry| !near_ids.contains(&entry.id))
        .collect();
    let full = first.len();
    let more = hidden_matches - full - rest.len();
    let entries: Vec<MemoryEntry> = first.into_iter().chain(near).chain(rest).collect();
    Found {
        nearest: Nearest::ByMeaning {
            without_every_word: entries.len() - full,
        },
        entries,
        more,
    }
}
