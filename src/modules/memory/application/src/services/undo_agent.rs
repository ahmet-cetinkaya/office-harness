// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{TextRedactor, Timestamp};
use memory_domain::{
    Author, Content, EntryState, EntryVersion, MemoryEntry, Revert, Scope, UndoPlan, UndoSource,
    replaced_content,
};

use super::MemoryLock;
use super::entry_rules::check_open;
use crate::common::errors::MemoryApplicationError;
use crate::common::interfaces::{EntryStep, MemoryStore};

/// Whose writes in one scope are taken back, and since when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoTarget {
    pub scope: Scope,
    pub agent_id: String,
    pub since: Timestamp,
}

#[derive(Debug, PartialEq, Eq)]
pub enum UndoFault {
    /// The list that the person confirmed is not the one of now.
    PlanChanged(Box<UndoPlan>),
    Memory(MemoryApplicationError),
}

impl From<MemoryApplicationError> for UndoFault {
    fn from(error: MemoryApplicationError) -> Self {
        Self::Memory(error)
    }
}

/// Takes back what one agent wrote in one scope (0101/FR-004).
pub struct UndoAgent {
    store: Arc<dyn MemoryStore>,
    lock: MemoryLock,
}

impl UndoAgent {
    #[must_use]
    pub fn new(store: Arc<dyn MemoryStore>, lock: MemoryLock) -> Self {
        Self { store, lock }
    }

    /// The agents that wrote in the scope, deleted ones too.
    ///
    /// # Errors
    /// `Storage`.
    pub fn writers(&self, scope: &Scope) -> Result<Vec<Author>, MemoryApplicationError> {
        self.store.writers(scope)
    }

    /// # Errors
    /// `Storage`.
    pub fn plan(
        &self,
        target: &UndoTarget,
        redactor: &dyn TextRedactor,
    ) -> Result<UndoPlan, MemoryApplicationError> {
        let _turn = self.lock.acquire();
        self.plan_now(target, redactor)
    }

    /// Does what the plan with this id says, as one change.
    ///
    /// # Errors
    /// `PlanChanged` with the plan of now, or a failure of the memory; then
    /// nothing changed.
    pub fn run(
        &self,
        target: &UndoTarget,
        plan_id: &str,
        redactor: &dyn TextRedactor,
        at: Timestamp,
    ) -> Result<UndoPlan, UndoFault> {
        let closed = self.lock.acquire();
        check_open(&closed, &target.scope, &Author::person())?;
        let plan = self.plan_now(target, redactor)?;
        if plan.is_empty() || plan.id() != plan_id {
            return Err(UndoFault::PlanChanged(Box::new(plan)));
        }
        self.store.apply(&steps_of(&plan, at))?;
        Ok(plan)
    }

    /// The words are without the secrets that the office learned after a
    /// save, because a revert keeps the earlier ones as a new version.
    fn plan_now(
        &self,
        target: &UndoTarget,
        redactor: &dyn TextRedactor,
    ) -> Result<UndoPlan, MemoryApplicationError> {
        let UndoTarget {
            scope,
            agent_id,
            since,
        } = target;
        let listed = self.store.listed_entries(scope)?;
        let without_secrets =
            |content: &Content| replaced_content(content, &|text| redactor.redact_text(text));
        let mut entries: Vec<MemoryEntry> = listed.into_iter().map(|listed| listed.entry).collect();
        for entry in &mut entries {
            entry.content = without_secrets(&entry.content);
        }
        let mut versions = self.store.versions_written_since(scope, agent_id, *since)?;
        for version in versions.values_mut().flatten() {
            version.content = without_secrets(&version.content);
        }
        let source = UndoSource {
            entries,
            versions,
            proposals: self.store.proposals_in(scope)?,
        };
        Ok(UndoPlan::of(source, agent_id, *since))
    }
}

fn steps_of(plan: &UndoPlan, at: Timestamp) -> Vec<EntryStep> {
    // The rejections first: an archived entry can be one too many and go.
    let rejected = plan.rejected.iter().map(|item| match item.changed_entry {
        Some(_) => EntryStep::RejectProposal { id: item.id, at },
        None => EntryStep::SetState {
            entry_id: item.id,
            state: EntryState::Rejected,
            at,
        },
    });
    let archived = plan.archived.iter().map(|entry| EntryStep::SetState {
        entry_id: entry.id,
        state: EntryState::Archived,
        at,
    });
    let reverted = plan.reverted.iter().map(|revert| revert_step(revert, at));
    rejected.chain(archived).chain(reverted).collect()
}

/// The earlier words as a new version, with their author and the word of the
/// person that they had (D4).
fn revert_step(revert: &Revert, at: Timestamp) -> EntryStep {
    EntryStep::ReplaceVersion {
        entry_id: revert.entry.id,
        version: EntryVersion {
            number: revert.entry.version + 1,
            written_at: at,
            is_undo: true,
            ..revert.earlier.clone()
        },
    }
}
