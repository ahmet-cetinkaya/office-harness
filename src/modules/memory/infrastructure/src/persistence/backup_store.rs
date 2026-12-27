// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows that an office backup reads and writes for the memory. The store
//! knows nothing of the export file: the file checks and the import rules own
//! the caps and the titles.

use std::collections::HashMap;

use kernel::Timestamp;
use memory_application::common::errors::MemoryApplicationError;
use memory_domain::{MemoryEntry, MemoryId, Proposal};
use rusqlite::{Connection, Row, Transaction};

use super::entry_rows::{SELECT_ENTRY, SELECT_PROPOSAL, read_entry, read_proposal};
use super::memory_repository::{NOT_COUNTED, insert_entry, insert_proposal, storage_failure};

/// One entry in its current version and the proposals that wait for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryBackupRow {
    pub entry: MemoryEntry,
    pub proposals: Vec<Proposal>,
}

/// Reads every entry in every state, in the order in which each got its state.
///
/// # Errors
/// A storage failure, or a stored word that is unknown.
pub fn read(connection: &Connection) -> Result<Vec<MemoryBackupRow>, MemoryApplicationError> {
    let read_all = || {
        let mut proposals: HashMap<MemoryId, Vec<Proposal>> = HashMap::new();
        for proposal in rows(
            connection,
            &format!("{SELECT_PROPOSAL} WHERE state = 'waiting' ORDER BY made_at, place"),
            read_proposal,
        )? {
            proposals
                .entry(proposal.entry_id)
                .or_default()
                .push(proposal);
        }
        let entries = rows(
            connection,
            &format!("{SELECT_ENTRY} ORDER BY state_changed_at, rowid"),
            read_entry,
        )?;
        Ok(entries
            .into_iter()
            .map(|entry| MemoryBackupRow {
                proposals: proposals.remove(&entry.id).unwrap_or_default(),
                entry,
            })
            .collect())
    };
    read_all().map_err(|error: rusqlite::Error| storage_failure(&error))
}

/// Writes the entries in their order, each with its one version. No write
/// counts as one of an agent of this office.
///
/// # Errors
/// A storage failure; the caller's transaction then rolls back.
pub fn write(
    transaction: &Transaction<'_>,
    rows: &[MemoryBackupRow],
    imported_at: Timestamp,
) -> Result<(), MemoryApplicationError> {
    let write_all = || {
        for row in rows {
            insert_entry(transaction, &row.entry, imported_at, NOT_COUNTED)?;
            for proposal in &row.proposals {
                insert_proposal(transaction, proposal, NOT_COUNTED)?;
            }
        }
        Ok(())
    };
    write_all().map_err(|error: rusqlite::Error| storage_failure(&error))
}

fn rows<T>(
    connection: &Connection,
    query: &str,
    read: fn(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    connection.prepare(query)?.query_map([], read)?.collect()
}
