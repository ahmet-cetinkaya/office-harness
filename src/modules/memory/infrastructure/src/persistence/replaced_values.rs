// SPDX-License-Identifier: AGPL-3.0-or-later

//! Replaces values in every stored text of the memory (0100/D4, D10).

use std::collections::HashSet;

use memory_domain::{Content, numbered_title, replaced_content, title_key};
use rusqlite::{Row, Transaction, params};

const ENTRIES: &str = "memory_entries";
const VERSIONS: &str = "memory_versions";
const PROPOSALS: &str = "memory_proposals";
const FIRST_NUMBER: usize = 2;

/// The words of one row. The three tables name their columns alike.
#[derive(Clone, PartialEq, Eq)]
struct StoredWords {
    rowid: i64,
    content: Content,
    author_name: String,
}

/// Replaces the values in each table and says how many rows changed. Two
/// active titles that become equal stay apart by a number.
pub(super) fn replace_values(
    transaction: &Transaction<'_>,
    replace: &dyn Fn(&str) -> String,
) -> rusqlite::Result<usize> {
    let mut changed = 0;
    for table in [ENTRIES, VERSIONS, PROPOSALS] {
        for stored in stored_words(transaction, table)? {
            let mut words = StoredWords {
                rowid: stored.rowid,
                content: replaced_content(&stored.content, replace),
                author_name: replace(&stored.author_name),
            };
            if words == stored {
                continue;
            }
            if table == ENTRIES {
                words.content.title = free_title(transaction, &words)?;
            }
            write_words(transaction, table, &words)?;
            changed += 1;
        }
    }
    // A number of an entry belongs to its current version too.
    transaction.execute(
        "UPDATE memory_versions SET title = entry.title FROM memory_entries AS entry \
         WHERE entry.id = entry_id AND entry.version = number \
         AND entry.title <> memory_versions.title",
        [],
    )?;
    Ok(changed)
}

fn stored_words(transaction: &Transaction<'_>, table: &str) -> rusqlite::Result<Vec<StoredWords>> {
    transaction
        .prepare(&format!(
            "SELECT rowid, title, text, kind, source, author_name FROM {table} \
             WHERE title IS NOT NULL ORDER BY rowid"
        ))?
        .query_map([], read_words)?
        .collect()
}

fn read_words(row: &Row<'_>) -> rusqlite::Result<StoredWords> {
    Ok(StoredWords {
        rowid: row.get(0)?,
        content: Content {
            title: row.get(1)?,
            text: row.get(2)?,
            kind: super::entry_rows::word(row, 3)?,
            source: row.get(4)?,
        },
        author_name: row.get(5)?,
    })
}

/// The title of an active entry, with a number when another active entry of
/// its scope has it already.
fn free_title(transaction: &Transaction<'_>, words: &StoredWords) -> rusqlite::Result<String> {
    let taken: HashSet<String> = transaction
        .prepare(
            "SELECT other.title_key FROM memory_entries AS other \
             JOIN memory_entries AS own ON own.rowid = ?1 AND own.state = 'active' \
             AND own.scope_kind = other.scope_kind AND own.scope_id = other.scope_id \
             WHERE other.state = 'active' AND other.rowid <> ?1",
        )?
        .query_map([words.rowid], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut title = words.content.title.clone();
    let mut number = FIRST_NUMBER;
    while taken.contains(&title_key(&title)) {
        title = numbered_title(&words.content.title, number);
        number += 1;
    }
    Ok(title)
}

fn write_words(
    transaction: &Transaction<'_>,
    table: &str,
    words: &StoredWords,
) -> rusqlite::Result<()> {
    transaction.execute(
        &format!(
            "UPDATE {table} SET title = ?2, text = ?3, source = ?4, author_name = ?5 \
             WHERE rowid = ?1"
        ),
        params![
            words.rowid,
            words.content.title,
            words.content.text,
            words.content.source,
            words.author_name,
        ],
    )?;
    if table == ENTRIES {
        transaction.execute(
            "UPDATE memory_entries SET title_key = ?2 WHERE rowid = ?1",
            params![words.rowid, title_key(&words.content.title)],
        )?;
    }
    Ok(())
}
