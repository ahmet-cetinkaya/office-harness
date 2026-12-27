// SPDX-License-Identifier: AGPL-3.0-or-later

//! Removes what is over a cap of 0100/FR-007, the oldest first. Each function
//! runs in the transaction of the write that went over it.

use memory_domain::{KEPT_ARCHIVED_CAP, KEPT_REJECTED_CAP, KEPT_VERSION_CAP};
use rusqlite::{Transaction, params};

/// Keeps the newest versions of the entry and the latest one with the word of
/// the person. The numbers of an entry have no gap at the top, so the newest
/// ones follow from the current number.
pub(super) fn trim_versions(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    transaction.execute(
        &format!(
            "DELETE FROM memory_versions WHERE entry_id = ?1              AND number <= (SELECT version FROM memory_entries WHERE id = ?1) - {KEPT_VERSION_CAP}              AND number <> COALESCE((SELECT MAX(number) FROM memory_versions                                      WHERE entry_id = ?1 AND has_person_word = 1), 0)"
        ),
        [entry_id],
    )?;
    Ok(())
}

/// Keeps the newest archived entries of the scope that `entry_id` is in.
pub(super) fn trim_archived(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    transaction.execute(
        &format!(
            "DELETE FROM memory_entries WHERE id IN (                SELECT other.id FROM memory_entries AS other                JOIN memory_entries AS own ON own.id = ?1                 AND own.scope_kind = other.scope_kind AND own.scope_id = other.scope_id                WHERE other.state = 'archived'                ORDER BY other.state_changed_at DESC, other.rowid DESC                LIMIT -1 OFFSET {KEPT_ARCHIVED_CAP})"
        ),
        [entry_id],
    )?;
    Ok(())
}

/// Keeps the newest rejected entries and proposals, counted together, of the
/// scope that `entry_id` is in.
pub(super) fn trim_rejected(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    let (scope_kind, scope_id): (String, String) = transaction.query_row(
        "SELECT scope_kind, scope_id FROM memory_entries WHERE id = ?1",
        [entry_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let surplus = transaction
        .prepare(&format!(
            "SELECT id, state_changed_at FROM memory_entries              WHERE scope_kind = ?1 AND scope_id = ?2 AND state = 'rejected'              UNION ALL              SELECT proposal.id, proposal.state_changed_at FROM memory_proposals AS proposal              JOIN memory_entries AS entry ON entry.id = proposal.entry_id              WHERE entry.scope_kind = ?1 AND entry.scope_id = ?2 AND proposal.state = 'rejected'              ORDER BY 2 DESC LIMIT -1 OFFSET {KEPT_REJECTED_CAP}"
        ))?
        .query_map(params![scope_kind, scope_id], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    for id in surplus {
        transaction.execute("DELETE FROM memory_proposals WHERE id = ?1", [&id])?;
        transaction.execute("DELETE FROM memory_entries WHERE id = ?1", [&id])?;
    }
    Ok(())
}
