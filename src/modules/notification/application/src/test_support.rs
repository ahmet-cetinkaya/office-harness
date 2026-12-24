// SPDX-License-Identifier: AGPL-3.0-or-later

//! In-memory fake of the store port, shared by the unit tests.

use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use kernel::{AgentId, Timestamp};
use notification_domain::{
    ConfirmationAction, ConfirmationItem, ConfirmationState, ItemDocument, NeedsYouItem,
    Notification, NotificationEvent, NotificationId,
};

use crate::common::errors::NotificationApplicationError;
use crate::common::interfaces::{
    AgentNameLookup, ConfirmationStore, DocumentFiles, NeedsYouStore, NotificationClock,
    NotificationStore, StoredOpening,
};
use crate::queries::list_notifications::LIST_LIMIT;

/// The clock the tests stamp reads with.
pub struct TestClock(pub Timestamp);

impl NotificationClock for TestClock {
    fn now(&self) -> Timestamp {
        self.0
    }
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Keeps the rows the way the store contract hands them out: unread first,
/// then newest first, at most `LIST_LIMIT`. Inserts carry their own created
/// time, so the order is by it.
#[derive(Default)]
pub struct MemoryNotifications(Mutex<Vec<Notification>>);

impl MemoryNotifications {
    #[must_use]
    pub fn all(&self) -> Vec<Notification> {
        locked(&self.0).clone()
    }

    /// Seeds a row as it is, read time included, for tests that arrange a
    /// specific stored state.
    pub fn seed(&self, notification: Notification) {
        locked(&self.0).push(notification);
    }
}

fn newest_first(left: &Notification, right: &Notification) -> std::cmp::Ordering {
    right
        .created_at
        .cmp(&left.created_at)
        .then_with(|| left.id.as_uuid_text().cmp(&right.id.as_uuid_text()))
}

fn unread_first_then_newest(rows: &mut [Notification]) {
    rows.sort_by(|left, right| {
        let left_unread = u8::from(left.is_unread());
        let right_unread = u8::from(right.is_unread());
        right_unread
            .cmp(&left_unread)
            .then_with(|| newest_first(left, right))
    });
}

impl NotificationStore for MemoryNotifications {
    fn insert(
        &self,
        notification: &Notification,
    ) -> Result<Notification, NotificationApplicationError> {
        let mut rows = locked(&self.0);
        rows.push(notification.clone());
        Ok(notification.clone())
    }

    fn list(&self) -> Result<Vec<Notification>, NotificationApplicationError> {
        let mut rows = locked(&self.0).clone();
        unread_first_then_newest(&mut rows);
        rows.truncate(LIST_LIMIT);
        Ok(rows)
    }

    fn list_unread(&self) -> Result<Vec<Notification>, NotificationApplicationError> {
        let mut rows: Vec<Notification> = locked(&self.0)
            .iter()
            .filter(|notification| notification.is_unread())
            .cloned()
            .collect();
        unread_first_then_newest(&mut rows);
        rows.truncate(LIST_LIMIT);
        Ok(rows)
    }

    fn find(
        &self,
        notification_id: NotificationId,
    ) -> Result<Option<Notification>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .find(|notification| notification.id == notification_id)
            .cloned())
    }

    fn update(&self, notification: &Notification) -> Result<(), NotificationApplicationError> {
        let mut rows = locked(&self.0);
        if let Some(stored) = rows.iter_mut().find(|stored| stored.id == notification.id) {
            *stored = notification.clone();
        }
        Ok(())
    }

    fn list_unread_for_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<Vec<Notification>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .filter(|notification| {
                notification.agent_id == Some(agent_id) && notification.is_unread()
            })
            .cloned()
            .collect())
    }
}

/// A notification of one agent with the given event and created time.
#[must_use]
pub fn notification_of(
    agent_id: AgentId,
    name: &str,
    event: NotificationEvent,
    created_at: i64,
) -> Notification {
    Notification::new(
        NotificationId::generate(),
        Some(agent_id),
        name.to_owned(),
        event,
        Timestamp::from_unix_millis(created_at),
    )
}

/// Keeps the needs-you items in memory, one per agent.
#[derive(Default)]
pub struct MemoryNeedsYou(Mutex<Vec<NeedsYouItem>>);

impl NeedsYouStore for MemoryNeedsYou {
    fn find(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<NeedsYouItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .find(|item| item.agent_id == agent_id)
            .cloned())
    }

    fn save(&self, item: &NeedsYouItem) -> Result<(), NotificationApplicationError> {
        let mut items = locked(&self.0);
        items.retain(|stored| stored.agent_id != item.agent_id);
        items.push(item.clone());
        Ok(())
    }

    fn list(&self) -> Result<Vec<NeedsYouItem>, NotificationApplicationError> {
        Ok(locked(&self.0).clone())
    }

    fn remove(&self, agent_id: AgentId) -> Result<bool, NotificationApplicationError> {
        let mut items = locked(&self.0);
        let before = items.len();
        items.retain(|item| item.agent_id != agent_id);
        Ok(items.len() != before)
    }

    fn remove_by_origin(
        &self,
        notification_id: NotificationId,
    ) -> Result<bool, NotificationApplicationError> {
        let mut items = locked(&self.0);
        let before = items.len();
        items.retain(|item| item.origin != Some(notification_id));
        Ok(items.len() != before)
    }
}

/// Names every agent the same, so the order tests rely on wait times alone.
pub struct NoNames;

impl AgentNameLookup for NoNames {
    fn name_of(&self, _agent_id: AgentId) -> String {
        String::new()
    }
}

/// Keeps the confirmation items in memory with the store's rules.
#[derive(Default)]
pub struct MemoryConfirmations(Mutex<Vec<ConfirmationItem>>);

fn make_stale(item: &mut ConfirmationItem, reason: &str, at: Timestamp) {
    item.state = ConfirmationState::Stale;
    item.reason = Some(reason.to_owned());
    item.decided_at = Some(at);
}

impl MemoryConfirmations {
    fn make_open_stale(
        &self,
        applies: impl Fn(&ConfirmationItem) -> bool,
        reason: &str,
        at: Timestamp,
    ) -> Vec<ConfirmationItem> {
        locked(&self.0)
            .iter_mut()
            .filter(|item| item.state == ConfirmationState::Open && applies(item))
            .map(|item| {
                make_stale(item, reason, at);
                item.clone()
            })
            .collect()
    }
}

impl ConfirmationStore for MemoryConfirmations {
    fn open(
        &self,
        item: &ConfirmationItem,
        replaced_reason: &str,
        max_open: usize,
    ) -> Result<StoredOpening, NotificationApplicationError> {
        let mut items = locked(&self.0);
        let replaced = items
            .iter_mut()
            .find(|stored| stored.state == ConfirmationState::Open && stored.has_key_of(item))
            .map(|stored| {
                make_stale(stored, replaced_reason, item.created_at);
                Box::new(stored.clone())
            });
        let open_of_asker = items
            .iter()
            .filter(|stored| {
                stored.state == ConfirmationState::Open && stored.asker_id == item.asker_id
            })
            .count();
        if open_of_asker >= max_open {
            return Ok(StoredOpening::CapReached);
        }
        items.push(item.clone());
        Ok(StoredOpening::Opened { replaced })
    }

    fn claim(
        &self,
        item_id: &str,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter_mut()
            .find(|item| item.id == item_id && item.state == ConfirmationState::Open)
            .map(|item| {
                item.state = ConfirmationState::Deciding;
                item.clone()
            }))
    }

    fn finish(
        &self,
        item_id: &str,
        state: ConfirmationState,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, NotificationApplicationError> {
        let mut items = locked(&self.0);
        let Some(item) = items
            .iter_mut()
            .find(|item| item.id == item_id && item.state == ConfirmationState::Deciding)
        else {
            return Ok(false);
        };
        item.state = state;
        item.reason = reason.map(str::to_owned);
        item.decided_at = Some(at);
        Ok(true)
    }

    fn decline(
        &self,
        item_id: &str,
        at: Timestamp,
    ) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter_mut()
            .find(|item| item.id == item_id && item.state == ConfirmationState::Open)
            .map(|item| {
                item.state = ConfirmationState::Declined;
                item.decided_at = Some(at);
                item.clone()
            }))
    }

    fn make_stale_for(
        &self,
        agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        Ok(self.make_open_stale(|item| item.involves_agent(agent_id), reason, at))
    }

    fn make_stale_of_target(
        &self,
        target_id: &str,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        Ok(self.make_open_stale(|item| item.target_id == target_id, reason, at))
    }

    fn make_deciding_stale(
        &self,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter_mut()
            .filter(|item| item.state == ConfirmationState::Deciding)
            .map(|item| {
                make_stale(item, reason, at);
                item.clone()
            })
            .collect())
    }

    fn make_grant_items_stale(
        &self,
        target_agent_id: AgentId,
        reason: &str,
        at: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        let target = target_agent_id.to_string();
        Ok(self.make_open_stale(
            |item| item.action == ConfirmationAction::GrantSecret && item.target_id == target,
            reason,
            at,
        ))
    }

    fn list_open(&self) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .filter(|item| item.state == ConfirmationState::Open)
            .cloned()
            .collect())
    }

    fn list_for_asker(
        &self,
        asker_id: AgentId,
        since: Timestamp,
    ) -> Result<Vec<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .filter(|item| {
                item.asker_id == asker_id
                    && (item.state == ConfirmationState::Open || item.created_at >= since)
            })
            .cloned()
            .collect())
    }

    fn get(&self, item_id: &str) -> Result<Option<ConfirmationItem>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .find(|item| item.id == item_id)
            .cloned())
    }

    fn list_documents(&self) -> Result<Vec<(String, ItemDocument)>, NotificationApplicationError> {
        Ok(locked(&self.0)
            .iter()
            .filter_map(|item| Some((item.id.clone(), item.document.clone()?)))
            .collect())
    }

    fn set_document(
        &self,
        item_id: &str,
        document: &ItemDocument,
    ) -> Result<(), NotificationApplicationError> {
        if let Some(item) = locked(&self.0).iter_mut().find(|item| item.id == item_id) {
            item.document = Some(document.clone());
        }
        Ok(())
    }

    fn prune(&self, cutoff: Timestamp) -> Result<usize, NotificationApplicationError> {
        let mut items = locked(&self.0);
        let before = items.len();
        items.retain(|item| {
            item.state == ConfirmationState::Open
                || item
                    .decided_at
                    .is_none_or(|decided_at| decided_at >= cutoff)
        });
        Ok(before - items.len())
    }
}

/// Keeps the document files in memory; `fails` makes each write fail.
#[derive(Default)]
pub struct MemoryDocuments {
    pub files: Mutex<BTreeMap<String, Vec<u8>>>,
    pub fails: bool,
    /// Set to let every read fail.
    pub read_fails: AtomicBool,
}

impl MemoryDocuments {
    pub fn ids(&self) -> Vec<String> {
        locked(&self.files).keys().cloned().collect()
    }
}

impl DocumentFiles for MemoryDocuments {
    fn write(&self, document_id: &str, content: &[u8]) -> Result<(), NotificationApplicationError> {
        if self.fails {
            return Err(NotificationApplicationError::Storage {
                message: "no space".to_owned(),
                is_disk_failure: true,
            });
        }
        locked(&self.files).insert(document_id.to_owned(), content.to_vec());
        Ok(())
    }

    fn read(&self, document_id: &str) -> Result<Option<Vec<u8>>, NotificationApplicationError> {
        if self.read_fails.load(Ordering::SeqCst) {
            return Err(NotificationApplicationError::Storage {
                message: "too many open files".to_owned(),
                is_disk_failure: false,
            });
        }
        Ok(locked(&self.files).get(document_id).cloned())
    }

    fn remove(&self, document_id: &str) -> Result<(), NotificationApplicationError> {
        locked(&self.files).remove(document_id);
        Ok(())
    }

    fn sweep(&self, kept: &HashSet<String>) -> Result<usize, NotificationApplicationError> {
        let mut files = locked(&self.files);
        let before = files.len();
        files.retain(|id, _| kept.contains(id));
        Ok(before - files.len())
    }
}
