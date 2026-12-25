// SPDX-License-Identifier: AGPL-3.0-or-later

use kernel::{AgentId, Timestamp};
use notification_domain::{ConfirmationItem, ConfirmationState, ItemDocument};

use crate::common::errors::NotificationApplicationError;

/// What the store did with a new item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredOpening {
    /// The item is stored. `replaced` is the open item of the same key that
    /// became stale, as it is now. Boxed so a refusal stays small.
    Opened {
        replaced: Option<Box<ConfirmationItem>>,
    },
    /// The asker already has the most open items that it may have; nothing
    /// was written.
    CapReached,
}

/// Where the confirmation items live. Every method that changes state does
/// it as one conditional write, so two callers never both win an item.
pub trait ConfirmationStore: Send + Sync {
    /// In one transaction: makes the open item of the same key stale with
    /// `replaced_reason`, refuses when the asker then has `max_open` open
    /// items, else stores `item`.
    ///
    /// # Errors
    /// `Storage`.
    fn open(
        &self,
        item: &ConfirmationItem,
        replaced_reason: &str,
        max_open: usize,
    ) -> Result<StoredOpening, NotificationApplicationError>;

    /// Moves the item from open to deciding. The item as it is now, or
    /// `None` when it is not open.
    ///
    /// # Errors
    /// `Storage`.
    fn claim(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError>;

    /// Moves the item from deciding to `state`. True when it was deciding.
    ///
    /// # Errors
    /// `Storage`.
    fn finish(
        &self,
        item_id: &str,
        state: ConfirmationState,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, NotificationApplicationError>;

    /// Moves the item from open to declined. The item as it is now, or
    /// `None` when it is not open.
    ///
    /// # Errors
    /// `Storage`.
    fn decline(
        &self,
        item_id: &str,
        at: Timestamp,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError>;

    /// Makes every open item whose asker or agent target is `agent_id` stale.
    /// The items as they are now.
    ///
    /// # Errors
    /// `Storage`.
    fn make_stale_for(
        &self,
        agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// Makes every open item whose target is `target_id`, an agent, a team,
    /// or a project, stale. The items as they are now.
    ///
    /// # Errors
    /// `Storage`.
    fn make_stale_of_target(
        &self,
        target_id: &str,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// Makes every item that a stop left in `deciding` stale: the accept
    /// that claimed it never ended. The items as they are now.
    ///
    /// # Errors
    /// `Storage`.
    fn make_deciding_stale(
        &self,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// Makes every open grant item for the agent target stale. The items as
    /// they are now.
    ///
    /// # Errors
    /// `Storage`.
    fn make_grant_items_stale(
        &self,
        target_agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// Every open item, oldest first.
    ///
    /// # Errors
    /// `Storage`.
    fn list_open(&self) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// The asker's items: the open ones, and the others created at or after
    /// `since`. Oldest first.
    ///
    /// # Errors
    /// `Storage`.
    fn list_for_asker(
        &self,
        asker_id: AgentId,
        since: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError>;

    /// The item in any state.
    ///
    /// # Errors
    /// `Storage`.
    fn get(&self, item_id: &str) -> Result<Option<ConfirmationItem>, NotificationApplicationError>;

    /// The document of each item in any state, with the id of the item.
    ///
    /// # Errors
    /// `Storage`.
    fn list_documents(&self) -> Result<Vec<(String, ItemDocument)>, NotificationApplicationError>;

    /// Writes the description of the item's document again, and no other
    /// field.
    ///
    /// # Errors
    /// `Storage`.
    fn set_document(
        &self,
        item_id: &str,
        document: &ItemDocument,
    ) -> Result<(), NotificationApplicationError>;

    /// Deletes the items that are not open and were decided before `cutoff`.
    /// How many went.
    ///
    /// # Errors
    /// `Storage`.
    fn prune(&self, cutoff: Timestamp) -> Result<usize, NotificationApplicationError>;
}
