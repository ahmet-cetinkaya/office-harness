// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::Timestamp;
use memory_domain::{
    Author, Content, ContentDraft, EntryState, EntryVersion, MemoryEntry, MemoryId, Proposal, Scope,
};

use super::MemoryLock;
use super::entry_rules::{check_active_room, check_open, check_title};
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::{EntryStep, MemoryStore};

/// The entry that a change is about, in the version that the window shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryAtVersion {
    pub id: MemoryId,
    pub version: u32,
}

/// What the person says to a proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Approve,
    /// The proposed version stays in the history before this one.
    ApproveEdited(ContentDraft),
    Reject,
}

/// An entry after a change of the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedEntry {
    pub id: MemoryId,
    pub scope: Scope,
    /// The title of what the change was about.
    pub title: String,
    pub version: u32,
    pub state: EntryState,
    /// The person approved it with words of their own.
    pub is_edited: bool,
}

/// The changes and decisions of the person (0101/FR-002, FR-003). Each checks
/// the version that the person saw and changes all or nothing.
pub struct PersonChanges {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

type Changed = Result<ChangedEntry, MemoryApplicationError>;

impl PersonChanges {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn pin(&self, shown: EntryAtVersion, at: Timestamp) -> Changed {
        self.change_active(shown, |entry| EntryStep::SetPin {
            entry_id: entry.id,
            pinned_at: entry.pinned_at.or(Some(at)),
        })
    }

    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn unpin(&self, shown: EntryAtVersion) -> Changed {
        self.change_active(shown, |entry| EntryStep::SetPin {
            entry_id: entry.id,
            pinned_at: None,
        })
    }

    /// Keeps that the person looked at the entry and found it right.
    ///
    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn confirm(&self, shown: EntryAtVersion, at: Timestamp) -> Changed {
        self.change_active(shown, |entry| EntryStep::Confirm {
            entry_id: entry.id,
            at,
        })
    }

    /// Ends the pin and rejects the waiting proposals too.
    ///
    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn archive(&self, shown: EntryAtVersion, at: Timestamp) -> Changed {
        let closed = self.lock.acquire();
        let entry = self.shown_entry(shown)?;
        check_open(&closed, &entry.scope, &Author::person())?;
        check_active(&entry)?;
        self.store.apply(&archive_steps(entry.id, at))?;
        Ok(changed(entry, EntryState::Archived))
    }

    /// Makes an archived or a rejected entry active.
    ///
    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn restore(&self, shown: EntryAtVersion, at: Timestamp) -> Changed {
        let closed = self.lock.acquire();
        let entry = self.shown_entry(shown)?;
        check_open(&closed, &entry.scope, &Author::person())?;
        if !matches!(entry.state, EntryState::Archived | EntryState::Rejected) {
            return Err(MemoryApplicationError::NotRestorable);
        }
        self.check_activation(&entry.scope, &entry.content)?;
        self.store.apply(&[activation(entry.id, at)])?;
        Ok(changed(entry, EntryState::Active))
    }

    /// Removes the entry for good, in every state.
    ///
    /// # Errors
    /// The rule that the change breaks, or `Storage`.
    pub fn delete(&self, shown: EntryAtVersion) -> Changed {
        let closed = self.lock.acquire();
        let entry = self.shown_entry(shown)?;
        check_open(&closed, &entry.scope, &Author::person())?;
        self.store
            .apply(&[EntryStep::Delete { entry_id: entry.id }])?;
        let state = entry.state;
        Ok(changed(entry, state))
    }

    /// `item_id` names a proposed entry, change, or removal, and `version` is
    /// the current version of the entry that the window shows.
    ///
    /// # Errors
    /// The rule that the decision breaks, or `Storage`.
    pub fn decide(
        &self,
        item_id: MemoryId,
        version: u32,
        decision: &Decision,
        at: Timestamp,
    ) -> Changed {
        let edited = match decision {
            Decision::ApproveEdited(draft) => Some(Content::parse(draft)?),
            Decision::Approve | Decision::Reject => None,
        };
        let closed = self.lock.acquire();
        let proposal = self.store.proposal(item_id)?;
        if proposal.is_none() && self.store.entry(item_id)?.is_none() {
            // An approval removes its proposal.
            return Err(MemoryApplicationError::NotWaiting);
        }
        let entry = self.shown_entry(EntryAtVersion {
            id: proposal
                .as_ref()
                .map_or(item_id, |proposal| proposal.entry_id),
            version,
        })?;
        check_open(&closed, &entry.scope, &Author::person())?;
        let is_rejected = *decision == Decision::Reject;
        match proposal {
            Some(proposal) if is_rejected => self.reject_change(entry, &proposal, at),
            Some(proposal) if proposal.removal_reason.is_some() => {
                self.approve_removal(entry, &proposal, edited.as_ref(), at)
            }
            Some(proposal) => self.approve_change(entry, proposal, edited, at),
            None if is_rejected => self.reject_entry(entry, at),
            None => self.approve_entry(entry, edited, at),
        }
    }

    fn approve_entry(&self, entry: MemoryEntry, edited: Option<Content>, at: Timestamp) -> Changed {
        check_waiting(entry.state == EntryState::Proposed)?;
        let edited = edited.filter(|content| *content != entry.content);
        self.check_activation(&entry.scope, edited.as_ref().unwrap_or(&entry.content))?;
        let entry_id = entry.id;
        let Some(content) = edited else {
            self.store
                .apply(&[EntryStep::Approve { entry_id }, activation(entry_id, at)])?;
            return Ok(changed(entry, EntryState::Active));
        };
        let version = version_of_person(entry.version + 1, content, at);
        let mut approved = changed(entry, EntryState::Active);
        approved.version = version.number;
        approved.is_edited = true;
        approved.title.clone_from(&version.content.title);
        // The version first: another active entry can have the proposed title.
        self.store.apply(&[
            EntryStep::ReplaceVersion { entry_id, version },
            activation(entry_id, at),
        ])?;
        Ok(approved)
    }

    fn reject_entry(&self, entry: MemoryEntry, at: Timestamp) -> Changed {
        check_waiting(entry.state == EntryState::Proposed)?;
        self.store.apply(&[EntryStep::SetState {
            entry_id: entry.id,
            state: EntryState::Rejected,
            at,
        }])?;
        Ok(changed(entry, EntryState::Rejected))
    }

    fn approve_change(
        &self,
        entry: MemoryEntry,
        proposal: Proposal,
        edited: Option<Content>,
        at: Timestamp,
    ) -> Changed {
        check_waiting(!proposal.is_rejected)?;
        check_active(&entry)?;
        let is_outdated = proposal.base_version != entry.version;
        // The person can keep the words of an outdated proposal, as an edit.
        let edited = edited.filter(|content| is_outdated || *content != proposal.content);
        if edited.is_none() && is_outdated {
            return Err(MemoryApplicationError::ProposalOutdated);
        }
        let content = edited.as_ref().unwrap_or(&proposal.content);
        check_title(&*self.store, &entry.scope, content, Some(entry.id))?;
        let title = content.title.clone();
        let is_edited = edited.is_some();
        let entry_id = entry.id;
        let proposed = EntryVersion {
            number: entry.version + 1,
            content: proposal.content,
            author: proposal.author,
            has_person_word: edited.is_none(),
            written_at: at,
            is_undo: false,
        };
        let mut steps = match edited {
            None => vec![EntryStep::ReplaceVersion {
                entry_id,
                version: proposed,
            }],
            Some(content) => {
                let version = version_of_person(proposed.number + 1, content, at);
                vec![
                    EntryStep::KeepVersion {
                        entry_id,
                        version: proposed,
                    },
                    EntryStep::ReplaceVersion { entry_id, version },
                ]
            }
        };
        let added = u32::try_from(steps.len()).unwrap_or_default();
        steps.push(EntryStep::RemoveProposal { id: proposal.id });
        self.store.apply(&steps)?;
        let mut approved = changed(entry, EntryState::Active);
        approved.version += added;
        approved.is_edited = is_edited;
        approved.title = title;
        Ok(approved)
    }

    /// Archives the entry, so that a wrong approval can be taken back (A7).
    fn approve_removal(
        &self,
        entry: MemoryEntry,
        proposal: &Proposal,
        edited: Option<&Content>,
        at: Timestamp,
    ) -> Changed {
        check_waiting(!proposal.is_rejected)?;
        if edited.is_some() {
            return Err(MemoryApplicationError::NothingToEdit);
        }
        check_active(&entry)?;
        if proposal.base_version != entry.version {
            return Err(MemoryApplicationError::ProposalOutdated);
        }
        let mut steps = vec![EntryStep::RemoveProposal { id: proposal.id }];
        steps.extend(archive_steps(entry.id, at));
        self.store.apply(&steps)?;
        Ok(changed(entry, EntryState::Archived))
    }

    fn reject_change(&self, entry: MemoryEntry, proposal: &Proposal, at: Timestamp) -> Changed {
        check_waiting(!proposal.is_rejected)?;
        self.store.apply(&[EntryStep::RejectProposal {
            id: proposal.id,
            at,
        }])?;
        let state = entry.state;
        let mut rejected = changed(entry, state);
        rejected.title.clone_from(&proposal.content.title);
        Ok(rejected)
    }

    fn change_active(
        &self,
        shown: EntryAtVersion,
        step: impl FnOnce(&MemoryEntry) -> EntryStep,
    ) -> Changed {
        let closed = self.lock.acquire();
        let entry = self.shown_entry(shown)?;
        check_open(&closed, &entry.scope, &Author::person())?;
        check_active(&entry)?;
        self.store.apply(&[step(&entry)])?;
        Ok(changed(entry, EntryState::Active))
    }

    /// The entry, when its current version is the shown one.
    fn shown_entry(&self, shown: EntryAtVersion) -> Result<MemoryEntry, MemoryApplicationError> {
        let entry = self
            .store
            .entry(shown.id)?
            .ok_or(MemoryApplicationError::NotFound)?;
        if entry.version != shown.version {
            return Err(MemoryApplicationError::VersionChanged {
                current: entry.version,
            });
        }
        Ok(entry)
    }

    fn check_activation(
        &self,
        scope: &Scope,
        content: &Content,
    ) -> Result<(), MemoryApplicationError> {
        check_title(&*self.store, scope, content, None)?;
        check_active_room(&*self.store, scope)
    }
}

fn check_active(entry: &MemoryEntry) -> Result<(), MemoryApplicationError> {
    if entry.state == EntryState::Active {
        return Ok(());
    }
    Err(MemoryApplicationError::NotActive)
}

fn check_waiting(is_waiting: bool) -> Result<(), MemoryApplicationError> {
    if is_waiting {
        return Ok(());
    }
    Err(MemoryApplicationError::NotWaiting)
}

fn archive_steps(entry_id: MemoryId, at: Timestamp) -> [EntryStep; 2] {
    [
        EntryStep::RejectWaiting { entry_id, at },
        EntryStep::SetState {
            entry_id,
            state: EntryState::Archived,
            at,
        },
    ]
}

fn activation(entry_id: MemoryId, at: Timestamp) -> EntryStep {
    EntryStep::SetState {
        entry_id,
        state: EntryState::Active,
        at,
    }
}

fn version_of_person(number: u32, content: Content, at: Timestamp) -> EntryVersion {
    EntryVersion {
        number,
        content,
        author: Author::person(),
        has_person_word: true,
        written_at: at,
        is_undo: false,
    }
}

fn changed(entry: MemoryEntry, state: EntryState) -> ChangedEntry {
    ChangedEntry {
        id: entry.id,
        scope: entry.scope,
        title: entry.content.title,
        version: entry.version,
        state,
        is_edited: false,
    }
}
