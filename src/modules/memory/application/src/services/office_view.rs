// SPDX-License-Identifier: AGPL-3.0-or-later

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use kernel::TextRedactor;
use memory_domain::{
    EarlierTitle, EntryState, LinkTarget, LinkTargets, ListedEntry, MemoryEntry, MemoryId,
    Proposal, Query, Scope, counted_links,
};

use super::MemoryLock;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::MemoryStore;

/// The most entries that `EntryLinks::linked_from` names (0119/FR-004).
pub const LINKED_FROM_CAP: usize = 100;

/// A project or a team of the office, as the host knows it now.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OfficeScope {
    pub scope: Scope,
    /// The project that a team belongs to.
    pub project: Option<Scope>,
    pub is_archived: bool,
}

/// Every active and every proposed entry of the office at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeEntries {
    pub revision: String,
    /// In the order of the ids.
    pub entries: Vec<OfficeEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeEntry {
    pub listed: ListedEntry,
    /// The newest write in the scope that the person has seen.
    pub seen_change: i64,
    /// A proposed entry, or an active one with a proposal that waits.
    pub is_waiting: bool,
    pub needs_look: bool,
    /// The targets of its links, each once, in the order of the text.
    pub links: Vec<MemoryId>,
}

/// The entries of the office that match a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficeMatches {
    pub revision: String,
    pub entry_ids: Vec<MemoryId>,
}

/// The links of one entry and those that lead to it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EntryLinks {
    /// One for each written form, in the order of the text.
    pub links: Vec<ShownLink>,
    /// The newest change first, at most `LINKED_FROM_CAP`.
    pub linked_from: Vec<LinkedEntry>,
    pub linked_from_more: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownLink {
    pub written: String,
    pub is_self: bool,
    pub target: Option<LinkedEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedEntry {
    pub id: MemoryId,
    pub title: String,
    pub scope: Scope,
}

/// What the person reads of the memory of the whole office (0119/FR-003,
/// FR-004). It changes nothing and marks nothing as seen.
pub struct OfficeView {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
    redactor: Arc<dyn TextRedactor>,
}

/// The rows of some scopes as they were together.
struct Moment {
    revision: String,
    entries: Vec<OfficeEntry>,
    /// Changes and removals that wait.
    waiting: Vec<Proposal>,
}

impl OfficeView {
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

    /// The entries of every scope that is not archived.
    ///
    /// # Errors
    /// `Storage`.
    pub fn entries(&self, office: &[OfficeScope]) -> Result<OfficeEntries, MemoryApplicationError> {
        let (mut moment, targets) = self.linked_moment(office, |scope| !scope.is_archived)?;
        for shown in &mut moment.entries {
            shown.links = targets_of(&shown.listed.entry, &targets);
        }
        Ok(OfficeEntries {
            revision: moment.revision,
            entries: moment.entries,
        })
    }

    /// The entries of `entries` with every word of the query, or with a
    /// waiting change that has them.
    ///
    /// # Errors
    /// `Storage`.
    pub fn search(
        &self,
        office: &[OfficeScope],
        query: &Query,
    ) -> Result<OfficeMatches, MemoryApplicationError> {
        let moment = self.moment(office, |scope| !scope.is_archived)?;
        let by_change: HashSet<MemoryId> = moment
            .waiting
            .iter()
            .filter(|proposal| proposal.removal_reason.is_none())
            .filter(|proposal| query.matches(&proposal.content))
            .map(|proposal| proposal.entry_id)
            .collect();
        let entry_ids = moment
            .entries
            .iter()
            .map(|shown| &shown.listed.entry)
            .filter(|entry| query.matches(&entry.content) || by_change.contains(&entry.id))
            .map(|entry| entry.id)
            .collect();
        Ok(OfficeMatches {
            revision: moment.revision,
            entry_ids,
        })
    }

    /// The links of an entry as the caller read it, so that they are those of
    /// the text that it shows. An entry that is not active has none.
    ///
    /// # Errors
    /// `Storage`.
    pub fn links_of(
        &self,
        entry: &MemoryEntry,
        office: &[OfficeScope],
    ) -> Result<EntryLinks, MemoryApplicationError> {
        if entry.state != EntryState::Active {
            return Ok(EntryLinks::default());
        }
        let (moment, targets) = self.linked_moment(office, |scope| {
            !scope.is_archived || scope.scope == entry.scope
        })?;
        let archived: HashSet<&Scope> = office
            .iter()
            .filter(|scope| scope.is_archived)
            .map(|scope| &scope.scope)
            .collect();
        let active = || {
            moment
                .entries
                .iter()
                .map(|shown| &shown.listed.entry)
                .filter(|other| other.state == EntryState::Active)
        };
        let by_id: HashMap<MemoryId, &MemoryEntry> =
            active().map(|other| (other.id, other)).collect();
        let links = counted_links(&entry.content.text)
            .into_iter()
            .map(|link| {
                let target = targets.target((entry.id, &entry.scope), &link.key);
                ShownLink {
                    written: link.written.to_owned(),
                    is_self: target == LinkTarget::Itself,
                    target: match target {
                        LinkTarget::Entry(id) => by_id.get(&id).map(|found| linked(found)),
                        LinkTarget::Itself | LinkTarget::Missing => None,
                    },
                }
            })
            .collect();
        let mut sources: Vec<&MemoryEntry> = active()
            .filter(|other| !archived.contains(&other.scope))
            .filter(|other| targets_of(other, &targets).contains(&entry.id))
            .collect();
        sources.sort_by_key(|source| Reverse((source.changed_at, source.id)));
        Ok(EntryLinks {
            links,
            linked_from_more: sources.len().saturating_sub(LINKED_FROM_CAP),
            linked_from: sources
                .into_iter()
                .take(LINKED_FROM_CAP)
                .map(linked)
                .collect(),
        })
    }

    /// The scopes that `is_read` picks, for a caller that needs no links.
    fn moment(
        &self,
        office: &[OfficeScope],
        is_read: impl Fn(&OfficeScope) -> bool,
    ) -> Result<Moment, MemoryApplicationError> {
        let turn = self.lock.acquire();
        let mut moment = self.read_rows(office, is_read)?;
        drop(turn);
        self.replace_values(&mut moment);
        Ok(moment)
    }

    /// As `moment`, with the targets of the links of the same moment.
    fn linked_moment(
        &self,
        office: &[OfficeScope],
        is_read: impl Fn(&OfficeScope) -> bool,
    ) -> Result<(Moment, LinkTargets), MemoryApplicationError> {
        let turn = self.lock.acquire();
        let mut moment = self.read_rows(office, is_read)?;
        let mut earlier_titles = self.store.earlier_titles()?;
        drop(turn);
        self.replace_values(&mut moment);
        for earlier in &mut earlier_titles {
            earlier.title = self.redactor.redact_text(&earlier.title);
        }
        let targets = targets_in(office, &moment.entries, &earlier_titles);
        Ok((moment, targets))
    }

    /// Reads the rows without their links. The caller holds the lock.
    fn read_rows(
        &self,
        office: &[OfficeScope],
        is_read: impl Fn(&OfficeScope) -> bool,
    ) -> Result<Moment, MemoryApplicationError> {
        let mut entries = Vec::new();
        let mut waiting = Vec::new();
        let mut revision = DefaultHasher::new();
        for read in office.iter().filter(|scope| is_read(scope)) {
            let news = self.store.news(&read.scope)?;
            (read, news.revision, news.seen_change).hash(&mut revision);
            let mut proposals = self.store.proposals_in(&read.scope)?;
            proposals.retain(|proposal| !proposal.is_rejected);
            let with_proposal: HashSet<MemoryId> =
                proposals.iter().map(|proposal| proposal.entry_id).collect();
            let flagged: HashSet<MemoryId> = self
                .store
                .flags_in(&read.scope)?
                .iter()
                .map(|flag| flag.entry_id)
                .collect();
            let shown = self
                .store
                .listed_entries(&read.scope)?
                .into_iter()
                .filter(|listed| {
                    matches!(
                        listed.entry.state,
                        EntryState::Active | EntryState::Proposed
                    )
                })
                .map(|listed| OfficeEntry {
                    seen_change: news.seen_change,
                    is_waiting: listed.entry.state == EntryState::Proposed
                        || with_proposal.contains(&listed.entry.id),
                    needs_look: flagged.contains(&listed.entry.id),
                    links: Vec::new(),
                    listed,
                });
            entries.extend(shown);
            waiting.extend(proposals);
        }
        entries.sort_by_key(|shown| shown.listed.entry.id);
        Ok(Moment {
            revision: format!("{:016x}", revision.finish()),
            entries,
            waiting,
        })
    }

    /// Only in the titles and the texts, because no one gets the sources.
    fn replace_values(&self, moment: &mut Moment) {
        let contents = moment
            .entries
            .iter_mut()
            .map(|shown| &mut shown.listed.entry.content)
            .chain(
                moment
                    .waiting
                    .iter_mut()
                    .map(|proposal| &mut proposal.content),
            );
        for content in contents {
            content.title = self.redactor.redact_text(&content.title);
            content.text = self.redactor.redact_text(&content.text);
        }
    }
}

fn targets_in(
    office: &[OfficeScope],
    entries: &[OfficeEntry],
    earlier_titles: &[EarlierTitle],
) -> LinkTargets {
    let project_of = office
        .iter()
        .filter_map(|place| Some((place.scope.clone(), place.project.clone()?)))
        .collect();
    let mut targets = LinkTargets::new(project_of);
    let mut scope_of: HashMap<MemoryId, &Scope> = HashMap::new();
    for entry in entries.iter().map(|shown| &shown.listed.entry) {
        if entry.state == EntryState::Active {
            targets.add_title(&entry.scope, &entry.content.title, entry.id);
            scope_of.insert(entry.id, &entry.scope);
        }
    }
    for earlier in earlier_titles {
        if let Some(scope) = scope_of.get(&earlier.entry_id) {
            targets.add_earlier_title(scope, earlier);
        }
    }
    targets
}

fn targets_of(entry: &MemoryEntry, targets: &LinkTargets) -> Vec<MemoryId> {
    if entry.state != EntryState::Active {
        return Vec::new();
    }
    let mut found = HashSet::new();
    counted_links(&entry.content.text)
        .iter()
        .filter_map(
            |link| match targets.target((entry.id, &entry.scope), &link.key) {
                LinkTarget::Entry(id) => found.insert(id).then_some(id),
                LinkTarget::Itself | LinkTarget::Missing => None,
            },
        )
        .collect()
}

fn linked(entry: &MemoryEntry) -> LinkedEntry {
    LinkedEntry {
        id: entry.id,
        title: entry.content.title.clone(),
        scope: entry.scope.clone(),
    }
}
