// SPDX-License-Identifier: AGPL-3.0-or-later

//! The activity of a card: the entries that the card's changes write in the
//! same transaction, the cap on them, and their read.

use board_application::common::errors::BoardApplicationError;
use board_domain::{ACTIVITY_CAP, Activity, ActivityKind, CardActivity, Changer};
use rusqlite::{Connection, params};

use super::board_repository::{NOW_MILLIS, corrupt, storage_failure};

/// What one entry says changed: the kind and the old and new value.
pub(super) struct FieldChange {
    pub kind: ActivityKind,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
}

impl FieldChange {
    pub(super) fn of(kind: ActivityKind) -> Self {
        Self {
            kind,
            old_value: None,
            new_value: None,
        }
    }

    pub(super) fn between(
        kind: ActivityKind,
        old_value: Option<&str>,
        new_value: Option<&str>,
    ) -> Self {
        Self {
            kind,
            old_value: old_value.map(str::to_owned),
            new_value: new_value.map(str::to_owned),
        }
    }
}

/// Keeps one entry per change for the card, then removes the oldest entries
/// beyond `ACTIVITY_CAP`, in the caller's transaction.
pub(super) fn record(
    transaction: &Connection,
    card_id: &str,
    changes: &[FieldChange],
    actor: &Changer,
) -> rusqlite::Result<()> {
    if changes.is_empty() {
        return Ok(());
    }
    for change in changes {
        transaction.execute(
            &format!(
                "INSERT INTO board_activity \
                 (card_id, kind, old_value, new_value, actor, actor_name, at) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, {NOW_MILLIS})"
            ),
            params![
                card_id,
                change.kind.as_text(),
                change.old_value,
                change.new_value,
                actor.kind_text(),
                actor.name(),
            ],
        )?;
    }
    transaction.execute(
        "DELETE FROM board_activity WHERE card_id = ?1 AND id NOT IN \
         (SELECT id FROM board_activity WHERE card_id = ?1 ORDER BY id DESC LIMIT ?2)",
        params![card_id, ACTIVITY_CAP],
    )?;
    Ok(())
}

type StoredEntry = (
    i64,
    String,
    Option<String>,
    Option<String>,
    String,
    Option<String>,
    i64,
);

fn read_entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredEntry> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
    ))
}

fn into_activity(stored: StoredEntry) -> Result<Activity, BoardApplicationError> {
    let (id, kind, old_value, new_value, actor, actor_name, at) = stored;
    Ok(Activity {
        id,
        kind: kind
            .parse()
            .map_err(|error: board_domain::ActivityKindError| {
                corrupt("activity kind", &error.to_string())
            })?,
        old_value,
        new_value,
        actor: Changer::from_stored(&actor, actor_name.as_deref())
            .map_err(|error| corrupt("activity actor", &error.to_string()))?,
        at,
    })
}

/// The entry with this id.
pub(super) fn entry(
    connection: &Connection,
    entry_id: i64,
) -> Result<Activity, BoardApplicationError> {
    let stored = connection
        .query_row(
            "SELECT id, kind, old_value, new_value, actor, actor_name, at \
             FROM board_activity WHERE id = ?1",
            params![entry_id],
            read_entry,
        )
        .map_err(|error| storage_failure(&error))?;
    into_activity(stored)
}

/// The entries of a card, newest first. The oldest kept entry is a start of
/// the history only while nothing was removed.
pub(super) fn read(
    connection: &Connection,
    card_id: &str,
) -> Result<CardActivity, BoardApplicationError> {
    let mut statement = connection
        .prepare(
            "SELECT id, kind, old_value, new_value, actor, actor_name, at \
             FROM board_activity WHERE card_id = ?1 ORDER BY id DESC",
        )
        .map_err(|error| storage_failure(&error))?;
    let entries = statement
        .query_map(params![card_id], read_entry)
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?
        .into_iter()
        .map(into_activity)
        .collect::<Result<Vec<_>, _>>()?;
    let trimmed = entries
        .last()
        .is_some_and(|oldest| !oldest.kind.starts_history());
    Ok(CardActivity { entries, trimmed })
}
