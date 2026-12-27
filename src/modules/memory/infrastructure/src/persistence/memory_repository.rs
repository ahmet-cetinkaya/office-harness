// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use kernel::Timestamp;
use memory_application::common::errors::MemoryApplicationError;
use memory_application::common::interfaces::MemoryStore;
use memory_domain::{
    Author, AuthorKind, EntryState, EntryVersion, ListedEntry, MemoryEntry, MemoryId, Proposal,
    Scope, ScopeNews, title_key,
};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Params, Transaction, TransactionBehavior, params};

use super::entry_rows::{
    SELECT_ENTRY, SELECT_LISTED, SELECT_PROPOSAL, SELECT_VERSION, read_entry, read_listed,
    read_proposal, read_scope, read_version,
};
use super::kept_caps::{trim_archived, trim_rejected, trim_versions};
use super::replaced_values::replace_values;
use super::scope_rows::{move_every_revision, move_revision, read_news, write_seen};

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

/// The number of a write of the person, which the counter does not count.
pub(super) const NOT_COUNTED: i64 = 0;

/// The entries in the `memory_` tables.
#[derive(Clone)]
pub struct MemoryRepository {
    connection: SharedHandle,
}

impl MemoryRepository {
    #[must_use]
    pub fn new(connection: SharedHandle) -> Self {
        Self { connection }
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `write` as one step.
    fn write<T>(
        &self,
        write: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T>,
    ) -> Result<T, MemoryApplicationError> {
        let mut connection = self.connection();
        let run = || {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let written = write(&transaction)?;
            transaction.commit()?;
            Ok(written)
        };
        run().map_err(|error: rusqlite::Error| storage_failure(&error))
    }

    fn count(&self, query: &str, values: impl Params) -> Result<usize, MemoryApplicationError> {
        self.connection()
            .query_row(query, values, |row| row.get::<_, i64>(0))
            // A COUNT is never negative.
            .map(|count| usize::try_from(count).unwrap_or_default())
            .map_err(|error| storage_failure(&error))
    }

    fn list<T>(
        &self,
        query: &str,
        values: impl Params,
        read: fn(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, MemoryApplicationError> {
        let connection = self.connection();
        let read_all = || {
            connection
                .prepare(query)?
                .query_map(values, read)?
                .collect::<rusqlite::Result<Vec<_>>>()
        };
        read_all().map_err(|error: rusqlite::Error| storage_failure(&error))
    }
}

impl MemoryStore for MemoryRepository {
    fn entry(&self, id: MemoryId) -> Result<Option<MemoryEntry>, MemoryApplicationError> {
        self.connection()
            .query_row(
                &format!("{SELECT_ENTRY} WHERE id = ?1"),
                [id.to_string()],
                read_entry,
            )
            .optional()
            .map_err(|error| storage_failure(&error))
    }

    fn versions(&self, id: MemoryId) -> Result<Vec<EntryVersion>, MemoryApplicationError> {
        let query = format!("{SELECT_VERSION} WHERE entry_id = ?1 ORDER BY number DESC");
        self.list(&query, [id.to_string()], read_version)
    }

    fn proposals(&self, entry_id: MemoryId) -> Result<Vec<Proposal>, MemoryApplicationError> {
        let query = format!(
            "{SELECT_PROPOSAL} WHERE entry_id = ?1 AND action = 'change' \
             ORDER BY made_at DESC, rowid DESC"
        );
        self.list(&query, [entry_id.to_string()], read_proposal)
    }

    fn active_titled(
        &self,
        scope: &Scope,
        title_key: &str,
    ) -> Result<Option<MemoryId>, MemoryApplicationError> {
        self.connection()
            .query_row(
                &format!(
                    "{SELECT_ENTRY} WHERE scope_kind = ?1 AND scope_id = ?2 \
                     AND title_key = ?3 AND state = 'active'"
                ),
                params![scope.kind.as_str(), scope.id, title_key],
                read_entry,
            )
            .optional()
            .map(|entry| entry.map(|entry| entry.id))
            .map_err(|error| storage_failure(&error))
    }

    fn active_entries(&self, scope: &Scope) -> Result<Vec<MemoryEntry>, MemoryApplicationError> {
        let query =
            format!("{SELECT_ENTRY} WHERE scope_kind = ?1 AND scope_id = ?2 AND state = 'active'");
        self.list(&query, params![scope.kind.as_str(), scope.id], read_entry)
    }

    fn pinned_entries(&self) -> Result<Vec<MemoryEntry>, MemoryApplicationError> {
        let query = format!(
            "{SELECT_ENTRY} WHERE pinned_at IS NOT NULL AND state = 'active' \
             ORDER BY pinned_at DESC, id"
        );
        self.list(&query, [], read_entry)
    }

    fn active_count(&self, scope: &Scope) -> Result<usize, MemoryApplicationError> {
        self.count(
            "SELECT COUNT(*) FROM memory_entries \
             WHERE scope_kind = ?1 AND scope_id = ?2 AND state = 'active'",
            params![scope.kind.as_str(), scope.id],
        )
    }

    fn waiting_count_in(&self, scope: &Scope) -> Result<usize, MemoryApplicationError> {
        self.count(
            "SELECT (SELECT COUNT(*) FROM memory_entries \
             WHERE scope_kind = ?1 AND scope_id = ?2 AND state = 'proposed') \
             + (SELECT COUNT(*) FROM memory_proposals AS proposal \
             JOIN memory_entries AS entry ON entry.id = proposal.entry_id \
             WHERE entry.scope_kind = ?1 AND entry.scope_id = ?2 \
             AND proposal.state = 'waiting')",
            params![scope.kind.as_str(), scope.id],
        )
    }

    fn waiting_count_of(&self, agent_id: &str) -> Result<usize, MemoryApplicationError> {
        self.count(
            "SELECT (SELECT COUNT(*) FROM memory_entries \
             WHERE author_id = ?1 AND state = 'proposed') \
             + (SELECT COUNT(*) FROM memory_proposals \
             WHERE author_id = ?1 AND state = 'waiting')",
            [agent_id],
        )
    }

    fn agent_replaces_after(
        &self,
        id: MemoryId,
        since: Timestamp,
    ) -> Result<usize, MemoryApplicationError> {
        self.count(
            "SELECT COUNT(*) FROM memory_versions WHERE entry_id = ?1 AND number > 1 \
             AND has_person_word = 0 AND written_at > ?2",
            params![id.to_string(), since.as_unix_millis()],
        )
    }

    fn insert(&self, entry: &MemoryEntry) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            let change_number = next_change_number(transaction, &entry.author)?;
            insert_entry(transaction, entry, entry.changed_at, change_number)
        })
    }

    fn mark_read(&self, id: MemoryId, at: Timestamp) -> Result<(), MemoryApplicationError> {
        self.connection()
            .execute(
                "UPDATE memory_entries SET last_read_at = ?2 WHERE id = ?1",
                params![id.to_string(), at.as_unix_millis()],
            )
            .map(|_| ())
            .map_err(|error| storage_failure(&error))
    }

    fn replace(&self, id: MemoryId, version: &EntryVersion) -> Result<(), MemoryApplicationError> {
        let id = id.to_string();
        self.write(|transaction| {
            let change_number = next_change_number(transaction, &version.author)?;
            let content = &version.content;
            let changed = transaction.execute(
                "UPDATE memory_entries SET version = ?2, title = ?3, title_key = ?4, text = ?5, \
                 kind = ?6, source = ?7, author_kind = ?8, author_id = ?9, author_name = ?10, \
                 has_person_word = ?11, changed_at = ?12, \
                 change_number = MAX(change_number, ?13) WHERE id = ?1",
                params![
                    id,
                    version.number,
                    content.title,
                    title_key(&content.title),
                    content.text,
                    content.kind.as_str(),
                    content.source,
                    version.author.kind.as_str(),
                    version.author.agent_id,
                    version.author.name,
                    version.has_person_word,
                    version.written_at.as_unix_millis(),
                    change_number,
                ],
            )?;
            expect_one(changed)?;
            copy_current_version(transaction, &id)?;
            move_revision(transaction, &id)?;
            trim_versions(transaction, &id)
        })
    }

    fn propose_change(&self, proposal: &Proposal) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            let change_number = next_change_number(transaction, &proposal.author)?;
            insert_change(transaction, proposal, change_number)
        })
    }

    fn set_state(
        &self,
        id: MemoryId,
        state: EntryState,
        at: Timestamp,
    ) -> Result<(), MemoryApplicationError> {
        let id = id.to_string();
        self.write(|transaction| {
            let changed = transaction.execute(
                "UPDATE memory_entries SET state = ?2, state_changed_at = ?3 WHERE id = ?1",
                params![id, state.as_str(), at.as_unix_millis()],
            )?;
            expect_one(changed)?;
            move_revision(transaction, &id)?;
            match state {
                EntryState::Archived => trim_archived(transaction, &id),
                EntryState::Rejected => trim_rejected(transaction, &id),
                EntryState::Active | EntryState::Proposed => Ok(()),
            }
        })
    }

    fn scopes(&self) -> Result<Vec<Scope>, MemoryApplicationError> {
        self.list(
            "SELECT scope_kind, scope_id FROM memory_entries \
             UNION SELECT scope_kind, scope_id FROM memory_scopes",
            [],
            read_scope,
        )
    }

    fn entry_count(&self, scope: &Scope) -> Result<usize, MemoryApplicationError> {
        self.count(
            "SELECT COUNT(*) FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2",
            params![scope.kind.as_str(), scope.id],
        )
    }

    fn delete_scope(&self, scope: &Scope) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            transaction.execute(
                "DELETE FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2",
                params![scope.kind.as_str(), scope.id],
            )?;
            transaction.execute(
                "DELETE FROM memory_scopes WHERE scope_kind = ?1 AND scope_id = ?2",
                params![scope.kind.as_str(), scope.id],
            )?;
            Ok(())
        })
    }

    fn replace_values(
        &self,
        replace: &dyn Fn(&str) -> String,
    ) -> Result<usize, MemoryApplicationError> {
        self.write(|transaction| {
            let changed = replace_values(transaction, replace)?;
            if changed > 0 {
                move_every_revision(transaction)?;
            }
            Ok(changed)
        })
    }

    fn listed_entries(&self, scope: &Scope) -> Result<Vec<ListedEntry>, MemoryApplicationError> {
        let query = format!("{SELECT_LISTED} WHERE scope_kind = ?1 AND scope_id = ?2");
        self.list(&query, params![scope.kind.as_str(), scope.id], read_listed)
    }

    fn proposals_in(&self, scope: &Scope) -> Result<Vec<Proposal>, MemoryApplicationError> {
        let query = format!(
            "{SELECT_PROPOSAL} WHERE action = 'change' AND entry_id IN \
             (SELECT id FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2)"
        );
        self.list(
            &query,
            params![scope.kind.as_str(), scope.id],
            read_proposal,
        )
    }

    fn news(&self, scope: &Scope) -> Result<ScopeNews, MemoryApplicationError> {
        read_news(&self.connection(), scope).map_err(|error| storage_failure(&error))
    }

    fn mark_seen(&self, scope: &Scope, change: i64) -> Result<(), MemoryApplicationError> {
        write_seen(&self.connection(), scope, change).map_err(|error| storage_failure(&error))
    }

    fn reject_proposal(&self, id: MemoryId, at: Timestamp) -> Result<(), MemoryApplicationError> {
        self.write(|transaction| {
            let entry_id: String = transaction.query_row(
                "UPDATE memory_proposals SET state = 'rejected', state_changed_at = ?2 \
                 WHERE id = ?1 RETURNING entry_id",
                params![id.to_string(), at.as_unix_millis()],
                |row| row.get(0),
            )?;
            move_revision(transaction, &entry_id)?;
            trim_rejected(transaction, &entry_id)
        })
    }
}

/// Adds an entry with its current version.
pub(super) fn insert_entry(
    transaction: &Transaction<'_>,
    entry: &MemoryEntry,
    state_changed_at: Timestamp,
    change_number: i64,
) -> rusqlite::Result<()> {
    let content = &entry.content;
    transaction.execute(
        "INSERT INTO memory_entries (id, scope_kind, scope_id, state, version, title, \
         title_key, text, kind, source, author_kind, author_id, author_name, \
         has_person_word, changed_at, state_changed_at, last_read_at, pinned_at, \
         added_change_number, change_number) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, \
         ?17, ?18, ?19, ?19)",
        params![
            entry.id.to_string(),
            entry.scope.kind.as_str(),
            entry.scope.id,
            entry.state.as_str(),
            entry.version,
            content.title,
            title_key(&content.title),
            content.text,
            content.kind.as_str(),
            content.source,
            entry.author.kind.as_str(),
            entry.author.agent_id,
            entry.author.name,
            entry.has_person_word,
            entry.changed_at.as_unix_millis(),
            state_changed_at.as_unix_millis(),
            entry.last_read_at.map(Timestamp::as_unix_millis),
            entry.pinned_at.map(Timestamp::as_unix_millis),
            change_number,
        ],
    )?;
    let id = entry.id.to_string();
    copy_current_version(transaction, &id)?;
    move_revision(transaction, &id)
}

/// Adds a proposed change that waits for the person.
pub(super) fn insert_change(
    transaction: &Transaction<'_>,
    proposal: &Proposal,
    change_number: i64,
) -> rusqlite::Result<()> {
    let content = &proposal.content;
    transaction.execute(
        "INSERT INTO memory_proposals (id, entry_id, action, base_version, title, text, \
         kind, source, reason, author_kind, author_id, author_name, made_at, state, \
         state_changed_at, change_number) \
         VALUES (?1, ?2, 'change', ?3, ?4, ?5, ?6, ?7, NULL, ?8, ?9, ?10, ?11, \
         'waiting', ?11, ?12)",
        params![
            proposal.id.to_string(),
            proposal.entry_id.to_string(),
            proposal.base_version,
            content.title,
            content.text,
            content.kind.as_str(),
            content.source,
            proposal.author.kind.as_str(),
            proposal.author.agent_id,
            proposal.author.name,
            proposal.made_at.as_unix_millis(),
            change_number,
        ],
    )?;
    move_revision(transaction, &proposal.entry_id.to_string())
}

/// Keeps the current words of the entry as the version with its number.
fn copy_current_version(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO memory_versions (entry_id, number, title, text, kind, source, author_kind, \
         author_id, author_name, has_person_word, written_at) \
         SELECT id, version, title, text, kind, source, author_kind, author_id, author_name, \
         has_person_word, changed_at FROM memory_entries WHERE id = ?1",
        [entry_id],
    )?;
    Ok(())
}

/// Counts a write of an agent.
fn next_change_number(transaction: &Transaction<'_>, author: &Author) -> rusqlite::Result<i64> {
    if author.kind == AuthorKind::Person {
        return Ok(NOT_COUNTED);
    }
    transaction.query_row(
        "UPDATE memory_counters SET last_change_number = last_change_number + 1 \
         RETURNING last_change_number",
        [],
        |row| row.get(0),
    )
}

fn expect_one(changed: usize) -> rusqlite::Result<()> {
    if changed == 1 {
        Ok(())
    } else {
        Err(rusqlite::Error::StatementChangedRows(changed))
    }
}

pub(super) fn storage_failure(error: &rusqlite::Error) -> MemoryApplicationError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    MemoryApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}
