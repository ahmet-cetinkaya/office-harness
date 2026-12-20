// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows that an office backup reads and writes for the board cards. The
//! store knows nothing of the export file, and it does not apply the card
//! cap: the file checks and the import rules own that.

use board_application::common::errors::BoardApplicationError;
use board_domain::{ActivityKind, CardId, CardStatus, Changer};
use rusqlite::{Connection, Transaction, params};

use super::activity_rows::{self, FieldChange};
use super::board_repository::{corrupt, storage_failure};

const KIND_CARDS: &str = "cards";
const FIRST_VERSION: i64 = 1;
const FIRST_REVISION: i64 = 1;
const PERSON_CHANGER: &str = "person";
const SELECT_CARDS: &str = "SELECT id, title, note, status, project_id, assignee_id, \
                            changed_by_name FROM board_cards ORDER BY seq";
const INSERT_CARD: &str = "INSERT INTO board_cards \
                           (id, title, note, status, project_id, assignee_id, changed_by, \
                            changed_by_name, seq, version, revision, request_key) \
                           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, \
                           (SELECT COALESCE(MAX(seq), 0) + 1 FROM board_cards), ?8, ?9, NULL)";

/// One card as a backup keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardBackupRow {
    /// The new id on a write; the read gives the stored id.
    pub id: String,
    pub title: String,
    pub note: String,
    /// The column: `todo`, `doing`, `blocked`, or `done`. Text, so the host
    /// maps it without a board-domain dependency.
    pub status: String,
    /// The place in the column, counted from 0, so that the order of the
    /// board survives without the raw `seq` counter.
    pub order: i64,
    pub project_id: Option<String>,
    pub assignee_id: Option<String>,
    /// The agent name that the card kept at its last change, the only name
    /// the card holds for an assignee that is gone. Read only.
    pub kept_agent_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BoardBackupRows {
    pub cards: Vec<CardBackupRow>,
}

/// Reads every card in board order, with the place of each in its column.
///
/// # Errors
/// A storage failure, or a stored card with an unknown id or status.
pub fn read(connection: &Connection) -> Result<BoardBackupRows, BoardApplicationError> {
    let mut statement = connection
        .prepare(SELECT_CARDS)
        .map_err(|error| storage_failure(&error))?;
    let stored = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?;
    let mut next_order = [0_i64; CardStatus::ALL.len()];
    let mut cards = Vec::with_capacity(stored.len());
    for (id, title, note, status_text, project_id, assignee_id, kept_agent_name) in stored {
        let status = status_text
            .parse::<CardStatus>()
            .map_err(|error| corrupt("status", &error.to_string()))?;
        let order = &mut next_order[column_index(status)];
        cards.push(CardBackupRow {
            id,
            title,
            note,
            status: status.as_text().to_owned(),
            order: *order,
            project_id,
            assignee_id,
            kept_agent_name,
        });
        *order += 1;
    }
    Ok(BoardBackupRows { cards })
}

/// Writes the cards with their new ids, a fresh version and revision, no
/// request key, and the person as the one who changed them. The board order
/// is rebuilt from the column and the place in it.
///
/// # Errors
/// A storage failure or an id that is not a card id; the caller's
/// transaction then rolls back.
pub fn write(
    transaction: &Transaction,
    rows: &BoardBackupRows,
) -> Result<(), BoardApplicationError> {
    let mut in_board_order = Vec::with_capacity(rows.cards.len());
    for card in &rows.cards {
        card.id
            .parse::<CardId>()
            .map_err(|error| corrupt("card id", &error.to_string()))?;
        let status = card
            .status
            .parse::<CardStatus>()
            .map_err(|error| corrupt("status", &error.to_string()))?;
        in_board_order.push((column_index(status), card.order, status, card));
    }
    in_board_order.sort_by_key(|(column, order, _, _)| (*column, *order));
    for (_, _, status, card) in in_board_order {
        transaction
            .execute(
                INSERT_CARD,
                params![
                    card.id,
                    card.title,
                    card.note,
                    status.as_text(),
                    card.project_id,
                    card.assignee_id,
                    PERSON_CHANGER,
                    FIRST_VERSION,
                    FIRST_REVISION
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        // A backup carries no activity, so the history of an imported card
        // starts as that of a card made before the board kept it.
        activity_rows::record(
            transaction,
            &card.id,
            &[FieldChange::of(ActivityKind::HistoryNotKept)],
            &Changer::Office,
        )
        .map_err(|error| storage_failure(&error))?;
    }
    Ok(())
}

/// A fresh card id, so the host needs no board-domain dependency.
#[must_use]
pub fn new_card_id() -> String {
    CardId::generate().to_string()
}

/// `["cards"]` when the board holds a card, else nothing.
///
/// # Errors
/// A storage failure.
pub fn kinds_present(connection: &Connection) -> Result<Vec<&'static str>, BoardApplicationError> {
    let has_card: bool = connection
        .query_row("SELECT EXISTS (SELECT 1 FROM board_cards)", [], |row| {
            row.get(0)
        })
        .map_err(|error| storage_failure(&error))?;
    Ok(if has_card {
        vec![KIND_CARDS]
    } else {
        Vec::new()
    })
}

fn column_index(status: CardStatus) -> usize {
    CardStatus::ALL
        .iter()
        .position(|column| *column == status)
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "backup_store.tests.rs"]
mod tests;
