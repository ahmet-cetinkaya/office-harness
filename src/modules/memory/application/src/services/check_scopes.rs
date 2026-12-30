// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use kernel::Timestamp;
use memory_domain::{
    ComparedTitle, Flag, FlagReason, MemoryId, SIMILAR_TITLE_CAP, Scope, is_unread_too_long,
};

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::{CheckResult, CheckedEntry, MemoryStore, UnseenSource};

const MAX_LOOKS_AT_ONCE: usize = 200;

/// What stands at the source of an entry in the folder of the project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceLook {
    File,
    Missing,
    /// A commit, a web address, a path that leads out of the folder, or a
    /// place that cannot be read.
    NotLookedAt,
}

/// Where the sources of a scope are looked for.
pub enum SourceFolder<'host> {
    /// A team without a project.
    None,
    /// The folder of the project is not on this machine.
    Missing,
    Present(&'host dyn Fn(&str) -> SourceLook),
}

/// The daily check of the memories (0101/FR-008). It changes no entry. The
/// looks at the files and the comparison run without the lock.
pub struct CheckScopes {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

impl CheckScopes {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// Switches the daily check of the scope.
    ///
    /// # Errors
    /// `NotFound` for a scope that goes, and `Storage`.
    pub fn switch(&self, scope: &Scope, is_on: bool) -> Result<(), MemoryApplicationError> {
        let closed = self.lock.acquire();
        if closed.is_deleting(scope) {
            return Err(MemoryApplicationError::NotFound);
        }
        self.store.switch_check(scope, is_on)
    }

    /// The scopes with an active entry whose check is due.
    ///
    /// # Errors
    /// `Storage`.
    pub fn due(&self, now: Timestamp) -> Result<Vec<Scope>, MemoryApplicationError> {
        let mut due = Vec::new();
        for scope in self.store.scopes()? {
            let is_due = self.store.check_state(&scope)?.is_due(now);
            if is_due && self.store.active_count(&scope)? > 0 {
                due.push(scope);
            }
        }
        Ok(due)
    }

    /// The sources that were saved since the last look.
    ///
    /// # Errors
    /// `Storage`.
    pub fn unseen_sources(&self) -> Result<Vec<UnseenSource>, MemoryApplicationError> {
        self.store.unseen_sources(MAX_LOOKS_AT_ONCE)
    }

    /// Keeps whether a saved source is a file. Only such a file can be gone
    /// at a later check.
    ///
    /// # Errors
    /// `Storage`.
    pub fn keep_look(
        &self,
        unseen: &UnseenSource,
        look: SourceLook,
    ) -> Result<(), MemoryApplicationError> {
        let _turn = self.lock.acquire();
        let is_file = look == SourceLook::File;
        self.store
            .keep_look(unseen.entry_id, &unseen.source, is_file)
    }

    /// Checks the scope and says whether it kept the result: a scope that
    /// goes, or whose check was switched off meanwhile, keeps none.
    ///
    /// # Errors
    /// `Storage`.
    pub fn check(
        &self,
        scope: &Scope,
        folder: &SourceFolder<'_>,
        now: Timestamp,
    ) -> Result<bool, MemoryApplicationError> {
        let entries = self.store.checked_entries(scope)?;
        let looks = looks_at(&entries, folder);
        let mut flags = similar_titles(&entries, now);

        let closed = self.lock.acquire();
        if closed.is_deleting(scope) || !self.store.check_state(scope)?.is_on {
            return Ok(false);
        }
        let current = self.store.checked_entries(scope)?;
        if current.is_empty() {
            return Ok(false);
        }
        let unchanged = unchanged_entries(&entries, &current);
        flags.retain(|flag| {
            unchanged.contains(&flag.entry_id)
                && flag
                    .other_entry_id
                    .is_none_or(|other| unchanged.contains(&other))
        });
        flags.extend(
            current
                .iter()
                .filter(|entry| is_unread_too_long(entry.touched_at, now))
                .map(|entry| flag_of(entry.id, FlagReason::NotRead, now)),
        );
        let has_checked_sources = !matches!(folder, SourceFolder::Missing);
        if has_checked_sources {
            let looks = looks
                .into_iter()
                .filter(|(entry, _)| unchanged.contains(&entry.id));
            flags.extend(self.gone_sources(looks, now)?);
        } else {
            flags.extend(self.earlier_gone_sources(scope)?);
        }
        let result = CheckResult {
            flags,
            at: now,
            has_checked_sources,
        };
        self.store.keep_check(scope, &result)?;
        Ok(true)
    }

    fn gone_sources<'entries>(
        &self,
        looks: impl Iterator<Item = (&'entries CheckedEntry, SourceLook)>,
        now: Timestamp,
    ) -> Result<Vec<Flag>, MemoryApplicationError> {
        let mut gone = Vec::new();
        for (entry, look) in looks {
            match look {
                SourceLook::File => self.keep_file(entry)?,
                SourceLook::Missing if entry.was_source_file => {
                    gone.push(flag_of(entry.id, FlagReason::SourceGone, now));
                }
                SourceLook::Missing | SourceLook::NotLookedAt => {}
            }
        }
        Ok(gone)
    }

    /// Without the folder nothing says that a source came back.
    fn earlier_gone_sources(&self, scope: &Scope) -> Result<Vec<Flag>, MemoryApplicationError> {
        let mut earlier = self.store.flags_in(scope)?;
        earlier.retain(|flag| flag.reason == FlagReason::SourceGone);
        Ok(earlier)
    }

    /// The file is there now, so it can be gone at a later check.
    fn keep_file(&self, entry: &CheckedEntry) -> Result<(), MemoryApplicationError> {
        match &entry.source {
            Some(source) if !entry.was_source_file => self.store.keep_look(entry.id, source, true),
            _ => Ok(()),
        }
    }
}

const fn flag_of(entry_id: MemoryId, reason: FlagReason, found_at: Timestamp) -> Flag {
    Flag {
        entry_id,
        reason,
        other_entry_id: None,
        found_at,
    }
}

/// The entries that have the version that the check read.
fn unchanged_entries(read: &[CheckedEntry], current: &[CheckedEntry]) -> HashSet<MemoryId> {
    let versions: HashMap<MemoryId, u32> =
        read.iter().map(|entry| (entry.id, entry.version)).collect();
    current
        .iter()
        .filter(|entry| versions.get(&entry.id) == Some(&entry.version))
        .map(|entry| entry.id)
        .collect()
}

fn looks_at<'entries>(
    entries: &'entries [CheckedEntry],
    folder: &SourceFolder<'_>,
) -> Vec<(&'entries CheckedEntry, SourceLook)> {
    let SourceFolder::Present(look) = folder else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| Some((entry, look(entry.source.as_deref()?))))
        .collect()
}

/// A flag for each of two entries whose titles nearly match, at most
/// `SIMILAR_TITLE_CAP` for one entry. The entries come in the order of their
/// ids, so each check keeps the same ones.
fn similar_titles(entries: &[CheckedEntry], now: Timestamp) -> Vec<Flag> {
    let titles: Vec<ComparedTitle> = entries
        .iter()
        .map(|entry| ComparedTitle::of(&entry.title))
        .collect();
    let mut counts = vec![0; entries.len()];
    let mut flags = Vec::new();
    for (first, title) in titles.iter().enumerate() {
        for (second, other) in titles.iter().enumerate().skip(first + 1) {
            let is_full = counts[first] >= SIMILAR_TITLE_CAP && counts[second] >= SIMILAR_TITLE_CAP;
            if is_full || !title.nearly_matches(other) {
                continue;
            }
            for (flagged, similar) in [(first, second), (second, first)] {
                if counts[flagged] < SIMILAR_TITLE_CAP {
                    counts[flagged] += 1;
                    flags.push(Flag {
                        other_entry_id: Some(entries[similar].id),
                        ..flag_of(entries[flagged].id, FlagReason::SimilarTitle, now)
                    });
                }
            }
        }
    }
    flags
}
