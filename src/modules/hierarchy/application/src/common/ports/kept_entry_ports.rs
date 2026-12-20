// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use hierarchy_domain::EntryId;
use kernel::{AgentId, Timestamp};

use crate::commands::send_directive::WaitingDirective;

/// The table of waiting entries that outlives an end of the server
/// (0063/FR-001). The queue calls it under its lock before it changes
/// memory, so the table always equals the queue. A store message never
/// reaches a client; it goes to the log and to `KeptStoreAlerts`.
///
/// Lock order: the queue lock first, then the connection lock of the store.
/// A store never calls back into the queue.
pub trait KeptEntryStore: Send + Sync {
    /// Adds the entry at the end of the office-wide order.
    ///
    /// # Errors
    /// The storage message.
    fn insert(&self, entry: &WaitingDirective) -> Result<(), String>;

    /// Adds the entry before every row of its target whose typing has not
    /// begun, and after the rows whose typing began: the place that
    /// `DirectiveQueue::push_at_head` gives it in memory. A restart then
    /// restores the same order.
    ///
    /// # Errors
    /// The storage message.
    fn insert_at_head(&self, entry: &WaitingDirective) -> Result<(), String>;

    /// Replaces the entry `old` with `new` in one transaction; the new row
    /// takes the place in the order of the old one.
    ///
    /// # Errors
    /// The storage message, or no row for `old`.
    fn replace(&self, old: EntryId, new: &WaitingDirective) -> Result<(), String>;

    /// Sets or clears the mark that the typing of the entry began.
    ///
    /// # Errors
    /// The storage message, or no row for the entry.
    fn mark_typing(&self, entry_id: EntryId, begun: bool) -> Result<(), String>;

    /// Writes the body of an edited entry.
    ///
    /// # Errors
    /// The storage message, or no row for the entry.
    fn update_body(&self, entry: &WaitingDirective) -> Result<(), String>;

    /// Removes the row of an entry that left the queue; no row is no error.
    ///
    /// # Errors
    /// The storage message.
    fn remove(&self, entry_id: EntryId) -> Result<(), String>;

    /// Removes the rows of several entries in one transaction.
    ///
    /// # Errors
    /// The storage message; then no row left.
    fn remove_all(&self, entry_ids: &[EntryId]) -> Result<(), String>;

    /// Removes the rows with these keys in one transaction. The start step
    /// uses it for a row that did not read, which `remove_all` cannot name.
    ///
    /// # Errors
    /// The storage message; then no row left.
    fn remove_raw(&self, keys: &[KeptRowKey]) -> Result<(), String>;

    /// Writes the counted time of each entry; an entry with no row is
    /// skipped, because a removal may have run since the count was read.
    ///
    /// # Errors
    /// The storage message.
    fn save_counts(&self, counts: &[(EntryId, Duration)]) -> Result<(), String>;

    /// Clears `kept_since` for every row of the target.
    ///
    /// # Errors
    /// The storage message.
    fn runs_again(&self, target: AgentId) -> Result<(), String>;

    /// Reads every row in `(target, seq)` order. A row that cannot be read
    /// is a `LostRow`; it never stops the others.
    ///
    /// # Errors
    /// The storage message when the table cannot be read at all.
    fn load(&self) -> Result<KeptLoad, String>;

    /// Sets `kept_since` to `now` for every row where it is null.
    ///
    /// # Errors
    /// The storage message.
    fn stamp_kept_since(&self, now: Timestamp) -> Result<(), String>;

    /// Removes every row, in one transaction.
    ///
    /// # Errors
    /// The storage message.
    fn clear(&self) -> Result<(), String>;

    /// Truncates the write log, so the text of a removed entry leaves the
    /// disk.
    ///
    /// # Errors
    /// The storage message, or a reader that kept the log from truncating.
    fn checkpoint_log(&self) -> Result<(), String>;
}

/// What the store holds: the rows that read, and the rows that do not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptLoad {
    pub readable: Vec<KeptRow>,
    pub unreadable: Vec<LostRow>,
}

/// A row that read. The queue entry comes with the stored typing mark; the
/// count and the first start since the target ran are the stored columns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptRow {
    pub entry: WaitingDirective,
    pub typing_begun: bool,
    pub counted: Duration,
    pub kept_since: Option<Timestamp>,
}

/// How the start step names a row to remove: a row that read by its entry
/// id, a row that did not read by its row id, which every row has even when
/// its id column is null or not text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeptRowKey {
    EntryId(String),
    RowId(i64),
}

/// A row that did not read. Each field is set when its column reads, so the
/// start can still settle the run and the task delivery of the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LostRow {
    pub rowid: i64,
    pub entry_id: Option<String>,
    pub target: Option<AgentId>,
    pub run_id: Option<i64>,
    pub delivery_id: Option<String>,
}

/// Where a failed store write is reported to the person (0063/OD-13). The
/// host adapter raises a storage alert.
pub trait KeptStoreAlerts: Send + Sync {
    fn store_failed(&self, message: &str);
}
