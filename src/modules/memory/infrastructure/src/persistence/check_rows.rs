// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows of the daily check: its setting, its flags, and what it looks at.

use std::collections::HashMap;

use kernel::Timestamp;
use memory_application::common::interfaces::{CheckResult, CheckedEntry, UnseenSource};
use memory_domain::{CheckState, ComparedTitle, Flag, FlagReason, MemoryId, Scope};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};

use super::entry_rows::{read_scope_at, word};
use super::scope_rows::move_scope_revision;

const SELECT_FLAG: &str =
    "SELECT entry_id, reason, other_entry_id, found_at FROM memory_flags AS flag";

pub(super) fn read_state(connection: &Connection, scope: &Scope) -> rusqlite::Result<CheckState> {
    let found = connection
        .query_row(
            "SELECT daily_check, last_check_at, sources_checked FROM memory_scopes \
             WHERE scope_kind = ?1 AND scope_id = ?2",
            params![scope.kind.as_str(), scope.id],
            |row| {
                Ok(CheckState {
                    is_on: row.get(0)?,
                    last_check_at: row
                        .get::<_, Option<i64>>(1)?
                        .map(Timestamp::from_unix_millis),
                    has_checked_sources: row.get(2)?,
                })
            },
        )
        .optional()?;
    Ok(found.unwrap_or_default())
}

/// A check that is off finds nothing, so its flags go.
pub(super) fn switch_check(
    transaction: &Transaction<'_>,
    scope: &Scope,
    is_on: bool,
) -> rusqlite::Result<()> {
    move_scope_revision(transaction, scope)?;
    transaction.execute(
        "UPDATE memory_scopes SET daily_check = ?3 WHERE scope_kind = ?1 AND scope_id = ?2",
        params![scope.kind.as_str(), scope.id, is_on],
    )?;
    if !is_on {
        delete_flags_of_scope(transaction, scope)?;
    }
    Ok(())
}

pub(super) fn read_flags_in(connection: &Connection, scope: &Scope) -> rusqlite::Result<Vec<Flag>> {
    connection
        .prepare(&format!(
            "{SELECT_FLAG} JOIN memory_entries AS entry ON entry.id = flag.entry_id \
             WHERE entry.scope_kind = ?1 AND entry.scope_id = ?2 \
             ORDER BY flag.reason, flag.other_entry_id"
        ))?
        .query_map(params![scope.kind.as_str(), scope.id], read_flag)?
        .collect()
}

pub(super) fn read_flags_of(
    connection: &Connection,
    entry_id: MemoryId,
) -> rusqlite::Result<Vec<Flag>> {
    connection
        .prepare(&format!(
            "{SELECT_FLAG} WHERE entry_id = ?1 ORDER BY reason, other_entry_id"
        ))?
        .query_map([entry_id.to_string()], read_flag)?
        .collect()
}

/// The active entries of the scope. The state changes last when the entry is
/// approved, restored, or imported.
pub(super) fn read_checked(
    connection: &Connection,
    scope: &Scope,
) -> rusqlite::Result<Vec<CheckedEntry>> {
    connection
        .prepare(
            "SELECT id, version, title, source, source_was_file, \
             MAX(changed_at, state_changed_at, COALESCE(last_read_at, 0), \
             COALESCE(confirmed_at, 0)) FROM memory_entries \
             WHERE scope_kind = ?1 AND scope_id = ?2 AND state = 'active' ORDER BY id",
        )?
        .query_map(params![scope.kind.as_str(), scope.id], |row| {
            Ok(CheckedEntry {
                id: word(row, 0)?,
                version: row.get(1)?,
                title: row.get(2)?,
                source: row.get(3)?,
                was_source_file: row.get::<_, Option<bool>>(4)?.unwrap_or_default(),
                touched_at: Timestamp::from_unix_millis(row.get(5)?),
            })
        })?
        .collect()
}

pub(super) fn read_unseen_sources(
    connection: &Connection,
    at_most: usize,
) -> rusqlite::Result<Vec<UnseenSource>> {
    connection
        .prepare(&format!(
            "SELECT id, source, scope_kind, scope_id FROM memory_entries \
             WHERE state = 'active' AND source IS NOT NULL AND source_was_file IS NULL \
             LIMIT {at_most}"
        ))?
        .query_map([], |row| {
            Ok(UnseenSource {
                entry_id: word(row, 0)?,
                source: row.get(1)?,
                scope: read_scope_at(row, 2)?,
            })
        })?
        .collect()
}

/// Keeps the look only for the source that it was about.
pub(super) fn keep_look(
    connection: &Connection,
    entry_id: MemoryId,
    source: &str,
    is_file: bool,
) -> rusqlite::Result<()> {
    connection.execute(
        "UPDATE memory_entries SET source_was_file = ?3 WHERE id = ?1 AND source = ?2",
        params![entry_id.to_string(), source, is_file],
    )?;
    Ok(())
}

/// Replaces the flags of the scope. One that was there keeps its time.
pub(super) fn keep_check(
    transaction: &Transaction<'_>,
    scope: &Scope,
    result: &CheckResult,
) -> rusqlite::Result<()> {
    let earlier: HashMap<_, _> = read_flags_in(transaction, scope)?
        .into_iter()
        .map(|flag| (subject_of(&flag), flag.found_at))
        .collect();
    delete_flags_of_scope(transaction, scope)?;
    let mut insert = transaction.prepare(
        "INSERT INTO memory_flags (entry_id, reason, other_entry_id, found_at) \
         VALUES (?1, ?2, ?3, ?4)",
    )?;
    for flag in &result.flags {
        let found_at = earlier.get(&subject_of(flag)).unwrap_or(&flag.found_at);
        insert.execute(params![
            flag.entry_id.to_string(),
            flag.reason.as_str(),
            flag.other_entry_id.map(|id| id.to_string()),
            found_at.as_unix_millis(),
        ])?;
    }
    move_scope_revision(transaction, scope)?;
    transaction.execute(
        "UPDATE memory_scopes SET last_check_at = ?3, sources_checked = ?4 \
         WHERE scope_kind = ?1 AND scope_id = ?2",
        params![
            scope.kind.as_str(),
            scope.id,
            result.at.as_unix_millis(),
            result.has_checked_sources
        ],
    )?;
    Ok(())
}

/// Removes the flags whose reason a new version of the entry ends.
pub(super) fn settle_flags_of_version(
    transaction: &Transaction<'_>,
    entry_id: &str,
    title: &str,
    source: Option<&str>,
) -> rusqlite::Result<()> {
    delete_flag(transaction, entry_id, FlagReason::NotRead)?;
    let has_same_source: bool = transaction.query_row(
        "SELECT source IS ?2 FROM memory_entries WHERE id = ?1",
        params![entry_id, source],
        |row| row.get(0),
    )?;
    if !has_same_source {
        delete_flag(transaction, entry_id, FlagReason::SourceGone)?;
    }
    // The cap can leave a flag on one entry of a pair only.
    let similar: Vec<(String, String)> = transaction
        .prepare(
            "SELECT id, title FROM memory_entries WHERE id IN \
             (SELECT other_entry_id FROM memory_flags WHERE entry_id = ?1 \
             UNION SELECT entry_id FROM memory_flags WHERE other_entry_id = ?1)",
        )?
        .query_map([entry_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let title = ComparedTitle::of(title);
    for (other_id, other_title) in similar {
        if !title.nearly_matches(&ComparedTitle::of(&other_title)) {
            transaction.execute(
                "DELETE FROM memory_flags WHERE (entry_id = ?1 AND other_entry_id = ?2) \
                 OR (entry_id = ?2 AND other_entry_id = ?1)",
                [entry_id, &other_id],
            )?;
        }
    }
    Ok(())
}

/// Every flag that is about the entry, those of the others too.
pub(super) fn delete_flags_about(
    transaction: &Transaction<'_>,
    entry_id: &str,
) -> rusqlite::Result<()> {
    transaction.execute(
        "DELETE FROM memory_flags WHERE entry_id = ?1 OR other_entry_id = ?1",
        [entry_id],
    )?;
    Ok(())
}

/// True when there was one.
pub(super) fn delete_flag(
    transaction: &Transaction<'_>,
    entry_id: &str,
    reason: FlagReason,
) -> rusqlite::Result<bool> {
    let deleted = transaction.execute(
        "DELETE FROM memory_flags WHERE entry_id = ?1 AND reason = ?2",
        [entry_id, reason.as_str()],
    )?;
    Ok(deleted > 0)
}

fn delete_flags_of_scope(transaction: &Transaction<'_>, scope: &Scope) -> rusqlite::Result<()> {
    transaction.execute(
        "DELETE FROM memory_flags WHERE entry_id IN \
         (SELECT id FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2)",
        params![scope.kind.as_str(), scope.id],
    )?;
    Ok(())
}

/// What a flag is about, whenever it was found.
const fn subject_of(flag: &Flag) -> (MemoryId, FlagReason, Option<MemoryId>) {
    (flag.entry_id, flag.reason, flag.other_entry_id)
}

fn read_flag(row: &Row<'_>) -> rusqlite::Result<Flag> {
    let other: Option<String> = row.get(2)?;
    Ok(Flag {
        entry_id: word(row, 0)?,
        reason: word(row, 1)?,
        other_entry_id: other.map(|_| word(row, 2)).transpose()?,
        found_at: Timestamp::from_unix_millis(row.get(3)?),
    })
}
