// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use kernel::{AgentId, Timestamp};
use notification_domain::{ConfirmationItem, ConfirmationState};

use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{ConfirmationStore, NotificationClock, StoredOpening};

/// The most open items one asker may have (0074 FR-005).
pub const MAX_OPEN_PER_ASKER: usize = 10;
/// Why a newer request for the same key ended the open one.
pub const REASON_REPLACED: &str = "a newer request replaced it";
/// Why the request over the cap is refused.
pub const REASON_TOO_MANY_OPEN: &str =
    "10 requests wait for the person; wait until the person answers one";

/// An item that is now open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenedItem {
    pub item: ConfirmationItem,
    /// The item of the same key that it made stale, so the caller can tell
    /// its asker.
    pub replaced: Option<ConfirmationItem>,
}

/// Why an item did not open.
#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    /// The request is over the asker's cap; nothing was stored. The reason
    /// is for the asker.
    Refused {
        reason: &'static str,
    },
    Storage(NotificationApplicationError),
}

impl From<NotificationApplicationError> for OpenError {
    fn from(error: NotificationApplicationError) -> Self {
        Self::Storage(error)
    }
}

/// Keeps the confirmation items and their state moves (0074 D7). Each move
/// out of open returns the item, so the caller can tell the asker.
#[derive(Clone)]
pub struct ConfirmationService {
    store: Arc<dyn ConfirmationStore>,
    clock: Arc<dyn NotificationClock>,
}

impl ConfirmationService {
    #[must_use]
    pub fn new(store: Arc<dyn ConfirmationStore>, clock: Arc<dyn NotificationClock>) -> Self {
        Self { store, clock }
    }

    /// Opens the item: an open item of the same key becomes stale, then the
    /// asker's cap is checked, then the item is stored.
    ///
    /// # Errors
    /// `Refused` over the cap, `Storage`.
    pub fn open(&self, item: ConfirmationItem) -> Result<OpenedItem, OpenError> {
        let stored = self
            .store
            .open(&item, REASON_REPLACED, MAX_OPEN_PER_ASKER)?;
        match stored {
            StoredOpening::Opened { replaced } => Ok(OpenedItem {
                item,
                replaced: replaced.map(|replaced| *replaced),
            }),
            StoredOpening::CapReached => Err(OpenError::Refused {
                reason: REASON_TOO_MANY_OPEN,
            }),
        }
    }

    /// Takes an open item for deciding. `None` when it is not open, as when
    /// another answer or a newer request came first.
    ///
    /// # Errors
    /// `Storage`.
    pub fn claim(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        self.store.claim(item_id)
    }

    /// Whether an open item of the same asker, action, and target stands
    /// where `item_id` stood (0107).
    ///
    /// # Errors
    /// `Storage`.
    pub fn has_successor(&self, item_id: &str) -> Result<bool, NotificationApplicationError> {
        let Some(old) = self.store.get(item_id)? else {
            return Ok(false);
        };
        Ok(self
            .store
            .list_open()?
            .iter()
            .any(|open| open.id != old.id && open.has_key_of(&old)))
    }

    /// Checks the asker's cap before `item` has its document, and gives the
    /// id of the document of the open item that `item` will replace. `open`
    /// checks the cap again when it stores the item.
    ///
    /// # Errors
    /// `Refused` over the cap, `Storage`.
    pub fn check_room(&self, item: &ConfirmationItem) -> Result<Option<String>, OpenError> {
        let (replaced, others): (Vec<_>, Vec<_>) = self
            .store
            .list_open()?
            .into_iter()
            .filter(|open| open.asker_id == item.asker_id)
            .partition(|open| open.has_key_of(item));
        if others.len() >= MAX_OPEN_PER_ASKER {
            return Err(OpenError::Refused {
                reason: REASON_TOO_MANY_OPEN,
            });
        }
        Ok(replaced
            .into_iter()
            .find_map(|open| open.document)
            .map(|document| document.id))
    }

    /// Ends a claimed item as accepted, stale, or refused. True when the item
    /// was deciding; any other state is not an end of deciding and changes
    /// nothing.
    ///
    /// # Errors
    /// `Storage`.
    pub fn finish(
        &self,
        item_id: &str,
        state: ConfirmationState,
        reason: Option<&str>,
    ) -> Result<bool, NotificationApplicationError> {
        if !state.ends_deciding() {
            return Ok(false);
        }
        self.store.finish(item_id, state, reason, self.now())
    }

    /// The person declines an open item. `None` when it is not open.
    ///
    /// # Errors
    /// `Storage`.
    pub fn decline(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        self.store.decline(item_id, self.now())
    }

    /// The agent was archived or deleted: its open items, as asker or agent
    /// target, become stale.
    ///
    /// # Errors
    /// `Storage`.
    pub fn make_stale_for(
        &self,
        agent_id: AgentId,
        reason: &str,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store.make_stale_for(agent_id, reason, self.now())
    }

    /// The team or the project was deleted: its open items become stale.
    ///
    /// # Errors
    /// `Storage`.
    pub fn make_stale_of_target(
        &self,
        target_id: &str,
        reason: &str,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store
            .make_stale_of_target(target_id, reason, self.now())
    }

    /// The office started again: an item that the last run left in
    /// `deciding` never ended, so it becomes stale.
    ///
    /// # Errors
    /// `Storage`.
    pub fn make_deciding_stale(
        &self,
        reason: &str,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store.make_deciding_stale(reason, self.now())
    }

    /// The target's command, folder, or project changed: its open grant items
    /// become stale.
    ///
    /// # Errors
    /// `Storage`.
    pub fn make_grant_items_stale(
        &self,
        target_agent_id: AgentId,
        reason: &str,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store
            .make_grant_items_stale(target_agent_id, reason, self.now())
    }

    /// Every open item, oldest first.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list_open(&self) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store.list_open()
    }

    /// The asker's open items and the ones created since `since_ms`.
    ///
    /// # Errors
    /// `Storage`.
    pub fn list_for_asker(
        &self,
        asker_id: AgentId,
        since_ms: i64,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        self.store
            .list_for_asker(asker_id, Timestamp::from_unix_millis(since_ms))
    }

    /// The item in any state.
    ///
    /// # Errors
    /// `Storage`.
    pub fn get(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        self.store.get(item_id)
    }

    /// Deletes the items that left open before `older_than_ms`. How many
    /// went.
    ///
    /// # Errors
    /// `Storage`.
    pub fn prune(&self, older_than_ms: i64) -> Result<usize, NotificationApplicationError> {
        self.store.prune(Timestamp::from_unix_millis(older_than_ms))
    }

    fn now(&self) -> Timestamp {
        self.clock.now()
    }
}
