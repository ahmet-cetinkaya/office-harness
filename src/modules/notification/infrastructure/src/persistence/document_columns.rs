// SPDX-License-Identifier: AGPL-3.0-or-later

//! The six columns of a kept document, equal in both tables of the items.

use kernel::Timestamp;
use notification_domain::{DocumentFormat, ItemDocument};
use rusqlite::types::Type;
use rusqlite::{Error, Row};

/// Reads the document whose columns start at `first`; `None` when the row
/// holds none.
pub(super) fn read_document(row: &Row<'_>, first: usize) -> rusqlite::Result<Option<ItemDocument>> {
    let Some(id) = row.get::<_, Option<String>>(first)? else {
        return Ok(None);
    };
    let format_at = first + 2;
    let size_at = first + 3;
    let format = row
        .get::<_, String>(format_at)?
        .parse::<DocumentFormat>()
        .map_err(|error| Error::FromSqlConversionFailure(format_at, Type::Text, Box::new(error)))?;
    let size: i64 = row.get(size_at)?;
    Ok(Some(ItemDocument {
        id,
        name: row.get(first + 1)?,
        format,
        size: u64::try_from(size).map_err(|_| Error::IntegralValueOutOfRange(size_at, size))?,
        copied_at: Timestamp::from_unix_millis(row.get(first + 4)?),
        fingerprint: row.get(first + 5)?,
    }))
}

/// The size as the column keeps it.
pub(super) fn stored_size(document: &ItemDocument) -> i64 {
    i64::try_from(document.size).unwrap_or(i64::MAX)
}
