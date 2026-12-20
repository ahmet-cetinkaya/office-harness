// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use hierarchy_domain::EntryId;
use kernel::{AgentId, Timestamp};

use super::{KeptEntryStore, KeptLoad, KeptRowKey, KeptStoreAlerts};
use crate::commands::send_directive::WaitingDirective;

/// One call a queue test made on the store, with what it passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum KeptCall {
    Insert(EntryId),
    InsertAtHead(EntryId),
    Replace { old: EntryId, new: EntryId },
    MarkTyping(EntryId, bool),
    UpdateBody(EntryId),
    Remove(EntryId),
    RemoveAll(Vec<EntryId>),
    RemoveRaw(Vec<KeptRowKey>),
    SaveCounts(Vec<(EntryId, Duration)>),
    RunsAgain(AgentId),
    Load,
    StampKeptSince(Timestamp),
    Clear,
    CheckpointLog,
}

impl KeptCall {
    /// The method name of the store, which `FakeKeptStore::fail_on` takes.
    fn method(&self) -> &'static str {
        match self {
            Self::Insert(_) => "insert",
            Self::InsertAtHead(_) => "insert_at_head",
            Self::Replace { .. } => "replace",
            Self::MarkTyping(..) => "mark_typing",
            Self::UpdateBody(_) => "update_body",
            Self::Remove(_) => "remove",
            Self::RemoveAll(_) => "remove_all",
            Self::RemoveRaw(_) => "remove_raw",
            Self::SaveCounts(_) => "save_counts",
            Self::RunsAgain(_) => "runs_again",
            Self::Load => "load",
            Self::StampKeptSince(_) => "stamp_kept_since",
            Self::Clear => "clear",
            Self::CheckpointLog => "checkpoint_log",
        }
    }
}

/// The message of a call that `fail_on` named.
pub(crate) const FAKE_STORE_FAILURE: &str = "the store failed";

#[derive(Default)]
struct FakeState {
    calls: Vec<KeptCall>,
    failing: HashSet<&'static str>,
    loaded: Option<KeptLoad>,
}

/// An in-memory `KeptEntryStore` that records every call in order, including
/// a call that it fails, so a test sees where a queue change stopped.
#[derive(Default)]
pub(crate) struct FakeKeptStore {
    state: Mutex<FakeState>,
}

impl FakeKeptStore {
    fn state(&self) -> MutexGuard<'_, FakeState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes every later call of the method fail, by its store method name.
    pub(crate) fn fail_on(&self, method: &'static str) {
        self.state().failing.insert(method);
    }

    pub(crate) fn stop_failing(&self, method: &'static str) {
        self.state().failing.remove(method);
    }

    /// What `load` answers; with nothing set it answers an empty table.
    pub(crate) fn set_load(&self, load: KeptLoad) {
        self.state().loaded = Some(load);
    }

    pub(crate) fn calls(&self) -> Vec<KeptCall> {
        self.state().calls.clone()
    }

    fn record(&self, call: KeptCall) -> Result<(), String> {
        let mut state = self.state();
        let fails = state.failing.contains(call.method());
        state.calls.push(call);
        if fails {
            return Err(FAKE_STORE_FAILURE.to_owned());
        }
        Ok(())
    }
}

impl KeptEntryStore for FakeKeptStore {
    fn insert(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.record(KeptCall::Insert(entry.entry_id))
    }

    fn insert_at_head(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.record(KeptCall::InsertAtHead(entry.entry_id))
    }

    fn replace(&self, old: EntryId, new: &WaitingDirective) -> Result<(), String> {
        self.record(KeptCall::Replace {
            old,
            new: new.entry_id,
        })
    }

    fn mark_typing(&self, entry_id: EntryId, begun: bool) -> Result<(), String> {
        self.record(KeptCall::MarkTyping(entry_id, begun))
    }

    fn update_body(&self, entry: &WaitingDirective) -> Result<(), String> {
        self.record(KeptCall::UpdateBody(entry.entry_id))
    }

    fn remove(&self, entry_id: EntryId) -> Result<(), String> {
        self.record(KeptCall::Remove(entry_id))
    }

    fn remove_all(&self, entry_ids: &[EntryId]) -> Result<(), String> {
        self.record(KeptCall::RemoveAll(entry_ids.to_vec()))
    }

    fn remove_raw(&self, keys: &[KeptRowKey]) -> Result<(), String> {
        self.record(KeptCall::RemoveRaw(keys.to_vec()))
    }

    fn save_counts(&self, counts: &[(EntryId, Duration)]) -> Result<(), String> {
        self.record(KeptCall::SaveCounts(counts.to_vec()))
    }

    fn runs_again(&self, target: AgentId) -> Result<(), String> {
        self.record(KeptCall::RunsAgain(target))
    }

    fn load(&self) -> Result<KeptLoad, String> {
        self.record(KeptCall::Load)?;
        Ok(self.state().loaded.clone().unwrap_or(KeptLoad {
            readable: Vec::new(),
            unreadable: Vec::new(),
        }))
    }

    fn stamp_kept_since(&self, now: Timestamp) -> Result<(), String> {
        self.record(KeptCall::StampKeptSince(now))
    }

    fn clear(&self) -> Result<(), String> {
        self.record(KeptCall::Clear)
    }

    fn checkpoint_log(&self) -> Result<(), String> {
        self.record(KeptCall::CheckpointLog)
    }
}

/// A `KeptStoreAlerts` that keeps the messages it was given.
#[derive(Default)]
pub(crate) struct FakeKeptAlerts {
    messages: Mutex<Vec<String>>,
}

impl FakeKeptAlerts {
    pub(crate) fn messages(&self) -> Vec<String> {
        self.messages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl KeptStoreAlerts for FakeKeptAlerts {
    fn store_failed(&self, message: &str) {
        self.messages
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(message.to_owned());
    }
}

#[cfg(test)]
#[path = "kept_entry_fake.tests.rs"]
mod tests;
