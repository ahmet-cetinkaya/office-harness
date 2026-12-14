// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::time::Duration;

use crate::import_service::CheckedImport;

/// How long a slot holds its file before it ends (OD-12).
pub const SLOT_LIFETIME: Duration = Duration::from_mins(10);

/// A monotonic clock, so that a test moves time without sleeping.
pub trait SlotClock: Send + Sync {
    /// Time since an origin of the clock's own; never goes back.
    fn elapsed(&self) -> Duration;
}

struct Slot<T> {
    id: String,
    value: T,
    stored_at: Duration,
}

/// Holds at most one value. A next `put` replaces it, and it ends
/// `SLOT_LIFETIME` after it was put.
pub struct SlotHolder<T> {
    clock: Arc<dyn SlotClock>,
    id_prefix: &'static str,
    slot: Option<Slot<T>>,
}

impl<T> SlotHolder<T> {
    #[must_use]
    pub fn new(clock: Arc<dyn SlotClock>, id_prefix: &'static str) -> Self {
        Self {
            clock,
            id_prefix,
            slot: None,
        }
    }

    /// Stores `value` in place of any earlier one and answers its new id. The
    /// id is random, so an id from before a server restart or from another
    /// window never names the new slot.
    pub fn put(&mut self, value: T) -> String {
        let id = format!("{}-{}", self.id_prefix, uuid::Uuid::new_v4());
        self.slot = Some(Slot {
            id: id.clone(),
            value,
            stored_at: self.clock.elapsed(),
        });
        id
    }

    /// The value under `id`, or `None` when the id is not the slot's or the
    /// slot has ended.
    pub fn get(&mut self, id: &str) -> Option<&T> {
        self.end_when_expired();
        self.slot
            .as_ref()
            .filter(|slot| slot.id == id)
            .map(|slot| &slot.value)
    }

    /// The value under `id` to change in place, with the same rules as `get`.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut T> {
        self.end_when_expired();
        self.slot
            .as_mut()
            .filter(|slot| slot.id == id)
            .map(|slot| &mut slot.value)
    }

    /// Stores `value` under `id` in place of the slot and starts its lifetime
    /// again, even when the slot has just ended: the caller holds the slot
    /// across a step that must not lose its answer.
    pub fn store_again(&mut self, id: &str, value: T) {
        self.slot = Some(Slot {
            id: id.to_owned(),
            value,
            stored_at: self.clock.elapsed(),
        });
    }

    /// Starts the lifetime of the slot of `id` again; an id that is not the
    /// slot's changes nothing.
    pub fn restart(&mut self, id: &str) {
        let now = self.clock.elapsed();
        if let Some(slot) = self.slot.as_mut().filter(|slot| slot.id == id) {
            slot.stored_at = now;
        }
    }

    /// Ends the slot when `id` is its id.
    pub fn remove(&mut self, id: &str) {
        if self.slot.as_ref().is_some_and(|slot| slot.id == id) {
            self.slot = None;
        }
    }

    pub fn clear(&mut self) {
        self.slot = None;
    }

    fn end_when_expired(&mut self) {
        let now = self.clock.elapsed();
        if self
            .slot
            .as_ref()
            .is_some_and(|slot| now.saturating_sub(slot.stored_at) >= SLOT_LIFETIME)
        {
            self.slot = None;
        }
    }
}

/// What the import slot holds, in the order of an import: the checked
/// records with the preview text, then only the result text.
pub enum ImportSlotContent {
    Checked(Box<CheckedImport>),
    Done(String),
}

pub type ImportSlot = SlotHolder<ImportSlotContent>;

#[cfg(test)]
#[path = "slots.tests.rs"]
pub(crate) mod tests;
