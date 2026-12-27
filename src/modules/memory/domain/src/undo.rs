// SPDX-License-Identifier: AGPL-3.0-or-later

//! What taking back the writes of one agent does to a memory (0101/FR-004).

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

use kernel::Timestamp;

use crate::{Author, EntryState, EntryVersion, MemoryEntry, MemoryId, Proposal, title_key};

/// The memory of one scope, as far as an undo looks at it.
pub struct UndoSource {
    /// Every entry of the scope in every state.
    pub entries: Vec<MemoryEntry>,
    /// The kept versions of each entry that the agent wrote since the time.
    pub versions: HashMap<MemoryId, Vec<EntryVersion>>,
    /// Every proposed change of the scope.
    pub proposals: Vec<Proposal>,
}

/// An entry that gets an earlier version back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revert {
    pub entry: MemoryEntry,
    pub earlier: EntryVersion,
}

/// A proposed entry or a proposed change that is rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedItem {
    pub id: MemoryId,
    /// The entry of a proposed change; `None` for a proposed entry.
    pub changed_entry: Option<MemoryId>,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum KeptReason {
    /// Somebody else wrote a version after the agent did.
    ChangedLater(Author),
    /// Another active entry has the earlier title now.
    TitleInUse,
    /// The office keeps the version before the write of the agent no more.
    VersionGone,
}

/// An entry that the undo leaves as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptEntry {
    pub entry: MemoryEntry,
    pub reason: KeptReason,
}

/// Everything that an undo does and leaves, in the order of the ids.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UndoPlan {
    pub archived: Vec<MemoryEntry>,
    pub reverted: Vec<Revert>,
    pub rejected: Vec<RejectedItem>,
    pub kept: Vec<KeptEntry>,
}

impl UndoPlan {
    /// What it takes to undo the writes of `agent_id` since a time.
    #[must_use]
    pub fn of(mut source: UndoSource, agent_id: &str, since: Timestamp) -> Self {
        source.entries.sort_by_key(|entry| entry.id);
        source.proposals.sort_by_key(|proposal| proposal.id);
        let mut titles: HashSet<String> = source
            .entries
            .iter()
            .filter(|entry| entry.state == EntryState::Active)
            .map(|entry| title_key(&entry.content.title))
            .collect();
        let mut plan = Self::default();
        for entry in source.entries {
            match entry.state {
                EntryState::Proposed
                    if entry.author.is_agent(agent_id) && entry.changed_at >= since =>
                {
                    plan.rejected.push(RejectedItem {
                        id: entry.id,
                        changed_entry: None,
                        title: entry.content.title,
                    });
                }
                EntryState::Active => {
                    let versions = source.versions.remove(&entry.id).unwrap_or_default();
                    plan.add_active(entry, versions, &mut titles, |version| {
                        !version.is_undo
                            && version.author.is_agent(agent_id)
                            && version.written_at >= since
                    });
                }
                EntryState::Proposed | EntryState::Archived | EntryState::Rejected => {}
            }
        }
        plan.add_changes(source.proposals, agent_id, since);
        plan
    }

    /// True when there is nothing to undo. An entry that stays is no change.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.archived.is_empty() && self.reverted.is_empty() && self.rejected.is_empty()
    }

    /// A text that is another one as soon as a line of the plan is (D3).
    #[must_use]
    pub fn id(&self) -> String {
        let mut digest = DefaultHasher::new();
        for entry in &self.archived {
            hash_entry(entry, "archived", &mut digest);
        }
        for revert in &self.reverted {
            hash_entry(&revert.entry, "reverted", &mut digest);
            revert.earlier.number.hash(&mut digest);
        }
        for item in &self.rejected {
            (item.id, "rejected").hash(&mut digest);
        }
        for kept in &self.kept {
            hash_entry(&kept.entry, "kept", &mut digest);
            kept.reason.hash(&mut digest);
        }
        format!("{:016x}", digest.finish())
    }

    /// `titles` holds the keys that no earlier title may take: those of every
    /// active entry now, and those that this plan gives back.
    fn add_active(
        &mut self,
        entry: MemoryEntry,
        mut versions: Vec<EntryVersion>,
        titles: &mut HashSet<String>,
        is_undone: impl Fn(&EntryVersion) -> bool,
    ) {
        versions.sort_by_key(|version| version.number);
        let Some(first) = versions.iter().position(is_undone) else {
            return;
        };
        let number = versions[first].number;
        let earlier = versions[..first]
            .last()
            .filter(|version| version.number + 1 == number)
            .cloned();
        if earlier
            .as_ref()
            .is_some_and(|earlier| has_words_of(&entry, earlier))
        {
            // An undo or a person brought it back already.
            return;
        }
        let agent_id = versions[first].author.agent_id.clone();
        let later = versions[first..]
            .iter()
            .rev()
            .find(|version| !version.is_undo && version.author.agent_id != agent_id);
        if let Some(later) = later {
            let reason = KeptReason::ChangedLater(later.author.clone());
            self.kept.push(KeptEntry { entry, reason });
            return;
        }
        let Some(earlier) = earlier else {
            if number == 1 {
                self.archived.push(entry);
            } else {
                let reason = KeptReason::VersionGone;
                self.kept.push(KeptEntry { entry, reason });
            }
            return;
        };
        let earlier_title = title_key(&earlier.content.title);
        let has_title_now = earlier_title == title_key(&entry.content.title);
        if !has_title_now && !titles.insert(earlier_title) {
            let reason = KeptReason::TitleInUse;
            self.kept.push(KeptEntry { entry, reason });
            return;
        }
        self.reverted.push(Revert { entry, earlier });
    }

    /// The waiting changes of the agent, and all of an entry that is archived,
    /// because nothing waits for an entry that is not active.
    fn add_changes(&mut self, proposals: Vec<Proposal>, agent_id: &str, since: Timestamp) {
        let archived: HashSet<MemoryId> = self.archived.iter().map(|entry| entry.id).collect();
        let is_rejected = |proposal: &Proposal| {
            let is_undone = proposal.author.is_agent(agent_id) && proposal.made_at >= since;
            !proposal.is_rejected && (is_undone || archived.contains(&proposal.entry_id))
        };
        self.rejected
            .extend(
                proposals
                    .into_iter()
                    .filter(is_rejected)
                    .map(|proposal| RejectedItem {
                        id: proposal.id,
                        changed_entry: Some(proposal.entry_id),
                        title: proposal.content.title,
                    }),
            );
    }
}

fn has_words_of(entry: &MemoryEntry, version: &EntryVersion) -> bool {
    entry.content == version.content
        && entry.author == version.author
        && entry.has_person_word == version.has_person_word
}

fn hash_entry(entry: &MemoryEntry, what_happens: &str, digest: &mut DefaultHasher) {
    let pinned_at = entry.pinned_at.map(Timestamp::as_unix_millis);
    (entry.id, entry.version, pinned_at, what_happens).hash(digest);
}

#[cfg(test)]
#[path = "undo.tests.rs"]
mod tests;
