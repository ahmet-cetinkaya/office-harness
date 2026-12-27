// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows of `memory_scopes` and the numbers that the tree and the Memory
//! tab show for a scope (0101/FR-006).

use memory_domain::{Scope, ScopeNews};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

/// Moves the revision of the scope that the entry is in.
pub(super) fn move_revision(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO memory_scopes (scope_kind, scope_id, revision) \
         SELECT scope_kind, scope_id, 1 FROM memory_entries WHERE id = ?1 \
         ON CONFLICT (scope_kind, scope_id) DO UPDATE SET revision = revision + 1",
        [entry_id],
    )?;
    Ok(())
}

/// Moves the revision of the scope, and makes its row when there is none.
pub(super) fn move_scope_revision(
    transaction: &Transaction<'_>,
    scope: &Scope,
) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO memory_scopes (scope_kind, scope_id, revision) VALUES (?1, ?2, 1) \
         ON CONFLICT (scope_kind, scope_id) DO UPDATE SET revision = revision + 1",
        params![scope.kind.as_str(), scope.id],
    )?;
    Ok(())
}

/// Moves the revision of every scope that has an entry.
pub(super) fn move_every_revision(transaction: &Transaction<'_>) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO memory_scopes (scope_kind, scope_id, revision) \
         SELECT DISTINCT scope_kind, scope_id, 1 FROM memory_entries WHERE true \
         ON CONFLICT (scope_kind, scope_id) DO UPDATE SET revision = revision + 1",
        [],
    )?;
    Ok(())
}

pub(super) fn read_news(connection: &Connection, scope: &Scope) -> rusqlite::Result<ScopeNews> {
    let key = params![scope.kind.as_str(), scope.id];
    let (seen_change, revision): (i64, i64) = connection
        .query_row(
            "SELECT seen_change_number, revision FROM memory_scopes \
             WHERE scope_kind = ?1 AND scope_id = ?2",
            key,
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .unwrap_or_default();
    let (new, changed, proposed, newest_entry): (u32, u32, u32, i64) = connection.query_row(
        "SELECT COALESCE(SUM(state = 'active' AND added_change_number > ?3), 0), \
         COALESCE(SUM(state = 'active' AND added_change_number <= ?3 AND change_number > ?3), 0), \
         COALESCE(SUM(state = 'proposed'), 0), COALESCE(MAX(change_number), 0) \
         FROM memory_entries WHERE scope_kind = ?1 AND scope_id = ?2",
        params![scope.kind.as_str(), scope.id, seen_change],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?;
    let (waiting_changes, newest_change): (u32, i64) = connection.query_row(
        "SELECT COALESCE(SUM(proposal.state = 'waiting'), 0), \
         COALESCE(MAX(proposal.change_number), 0) FROM memory_proposals AS proposal \
         JOIN memory_entries AS entry ON entry.id = proposal.entry_id \
         WHERE entry.scope_kind = ?1 AND entry.scope_id = ?2",
        key,
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(ScopeNews {
        new,
        changed,
        waiting: proposed + waiting_changes,
        newest_change: newest_entry.max(newest_change),
        seen_change,
        revision,
    })
}

/// Keeps a higher number only.
pub(super) fn write_seen(
    connection: &Connection,
    scope: &Scope,
    change: i64,
) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO memory_scopes (scope_kind, scope_id, seen_change_number) \
         VALUES (?1, ?2, ?3) ON CONFLICT (scope_kind, scope_id) \
         DO UPDATE SET seen_change_number = MAX(seen_change_number, ?3)",
        params![scope.kind.as_str(), scope.id, change],
    )?;
    Ok(())
}
