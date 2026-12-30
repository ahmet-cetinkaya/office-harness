// SPDX-License-Identifier: AGPL-3.0-or-later

//! The titles that active entries had before (0119/FR-002).

use kernel::Timestamp;
use memory_domain::EarlierTitle;
use rusqlite::Row;

use super::entry_rows::word;

/// A version gives its title up when the next kept one has another.
pub(super) const SELECT_EARLIER_TITLES: &str = "SELECT entry_id, title, MAX(given_up_at) FROM ( \
     SELECT version.entry_id, version.title, \
     LEAD(version.title) OVER by_entry AS next_title, \
     LEAD(version.written_at) OVER by_entry AS given_up_at \
     FROM memory_versions AS version JOIN memory_entries AS entry ON entry.id = version.entry_id \
     WHERE entry.state = 'active' \
     WINDOW by_entry AS (PARTITION BY version.entry_id ORDER BY version.number)) \
     WHERE next_title <> title GROUP BY entry_id, title";

pub(super) fn read_earlier_title(row: &Row<'_>) -> rusqlite::Result<EarlierTitle> {
    Ok(EarlierTitle {
        entry_id: word(row, 0)?,
        title: row.get(1)?,
        given_up_at: Timestamp::from_unix_millis(row.get(2)?),
    })
}
