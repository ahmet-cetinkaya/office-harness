// SPDX-License-Identifier: AGPL-3.0-or-later

//! The columns of the entry tables as values of the domain. Stored words are
//! not checked against the text rules again: a replaced secret may have made
//! one longer.

use std::str::FromStr;

use kernel::Timestamp;
use memory_domain::{
    Author, Content, EntryVersion, ListedEntry, MemoryEntry, MemoryId, Proposal, Scope,
};
use rusqlite::Row;
use rusqlite::types::Type;

/// The words and the author, in the order that `content` and `author` read.
pub(super) const SELECT_ENTRY: &str = "SELECT title, text, kind, source, author_kind, author_id, \
     author_name, id, scope_kind, scope_id, state, version, has_person_word, changed_at, \
     last_read_at, pinned_at FROM memory_entries";
/// As `SELECT_ENTRY`, with the numbers of the writes of agents.
pub(super) const SELECT_LISTED: &str = "SELECT title, text, kind, source, author_kind, author_id, \
     author_name, id, scope_kind, scope_id, state, version, has_person_word, changed_at, \
     last_read_at, pinned_at, added_change_number, change_number FROM memory_entries";
pub(super) const SELECT_VERSION: &str = "SELECT title, text, kind, source, author_kind, author_id, \
     author_name, number, has_person_word, written_at, is_undo FROM memory_versions";
/// As `SELECT_VERSION`, with the entry.
pub(super) const SELECT_VERSION_OF_ENTRY: &str = "SELECT title, text, kind, source, author_kind, \
     author_id, author_name, number, has_person_word, written_at, is_undo, entry_id FROM memory_versions";
/// A removal has the words of its entry.
pub(super) const SELECT_PROPOSAL: &str = "SELECT title, text, kind, source, author_kind, \
     author_id, author_name, id, entry_id, base_version, made_at, state, reason FROM ( \
     SELECT COALESCE(proposal.title, entry.title) AS title, \
     COALESCE(proposal.text, entry.text) AS text, COALESCE(proposal.kind, entry.kind) AS kind, \
     CASE proposal.action WHEN 'removal' THEN entry.source ELSE proposal.source END AS source, \
     proposal.author_kind, proposal.author_id, proposal.author_name, proposal.id, \
     proposal.entry_id, proposal.base_version, proposal.made_at, proposal.state, \
     CASE proposal.action WHEN 'removal' THEN COALESCE(proposal.reason, '') END AS reason, \
     proposal.rowid AS place FROM memory_proposals AS proposal \
     JOIN memory_entries AS entry ON entry.id = proposal.entry_id)";

const REJECTED: &str = "rejected";

pub(super) fn read_entry(row: &Row<'_>) -> rusqlite::Result<MemoryEntry> {
    Ok(MemoryEntry {
        content: content(row)?,
        author: author(row)?,
        id: word(row, 7)?,
        scope: Scope {
            kind: word(row, 8)?,
            id: row.get(9)?,
        },
        state: word(row, 10)?,
        version: row.get(11)?,
        has_person_word: row.get(12)?,
        changed_at: Timestamp::from_unix_millis(row.get(13)?),
        last_read_at: row
            .get::<_, Option<i64>>(14)?
            .map(Timestamp::from_unix_millis),
        pinned_at: row
            .get::<_, Option<i64>>(15)?
            .map(Timestamp::from_unix_millis),
    })
}

pub(super) fn read_listed(row: &Row<'_>) -> rusqlite::Result<ListedEntry> {
    Ok(ListedEntry {
        entry: read_entry(row)?,
        added_change: row.get(16)?,
        latest_change: row.get(17)?,
    })
}

pub(super) fn read_scope(row: &Row<'_>) -> rusqlite::Result<Scope> {
    read_scope_at(row, 0)
}

/// The kind of the scope from `column`, and the id from the next one.
pub(super) fn read_scope_at(row: &Row<'_>, column: usize) -> rusqlite::Result<Scope> {
    Ok(Scope {
        kind: word(row, column)?,
        id: row.get(column + 1)?,
    })
}

pub(super) fn read_version(row: &Row<'_>) -> rusqlite::Result<EntryVersion> {
    Ok(EntryVersion {
        content: content(row)?,
        author: author(row)?,
        number: row.get(7)?,
        has_person_word: row.get(8)?,
        written_at: Timestamp::from_unix_millis(row.get(9)?),
        is_undo: row.get(10)?,
    })
}

pub(super) fn read_version_of_entry(row: &Row<'_>) -> rusqlite::Result<(MemoryId, EntryVersion)> {
    Ok((word(row, 11)?, read_version(row)?))
}

/// The kind, the id, and the name of an author, in this order.
pub(super) fn read_writer(row: &Row<'_>) -> rusqlite::Result<Author> {
    Ok(Author {
        kind: word(row, 0)?,
        agent_id: row.get(1)?,
        name: row.get(2)?,
    })
}

pub(super) fn read_proposal(row: &Row<'_>) -> rusqlite::Result<Proposal> {
    Ok(Proposal {
        content: content(row)?,
        author: author(row)?,
        id: word(row, 7)?,
        entry_id: word(row, 8)?,
        base_version: row.get(9)?,
        made_at: Timestamp::from_unix_millis(row.get(10)?),
        is_rejected: row.get::<_, String>(11)? == REJECTED,
        removal_reason: row.get(12)?,
    })
}

fn content(row: &Row<'_>) -> rusqlite::Result<Content> {
    Ok(Content {
        title: row.get(0)?,
        text: row.get(1)?,
        kind: word(row, 2)?,
        source: row.get(3)?,
    })
}

fn author(row: &Row<'_>) -> rusqlite::Result<Author> {
    Ok(Author {
        kind: word(row, 4)?,
        agent_id: row.get(5)?,
        name: row.get(6)?,
    })
}

/// A column that holds one of a set of words, or an id.
pub(super) fn word<T>(row: &Row<'_>, column: usize) -> rusqlite::Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    row.get::<_, String>(column)?.parse().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(error))
    })
}
