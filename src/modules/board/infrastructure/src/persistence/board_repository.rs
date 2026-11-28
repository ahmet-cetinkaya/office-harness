// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::BoardStore;
use board_application::common::models::{CardSummary, NewCard};
use board_domain::{Card, CardId, CardNote, CardStatus, CardTitle};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

const SELECT_CARD: &str = "SELECT id, title, note, status, seq, version FROM board_cards";
const SELECT_SUMMARY: &str = "SELECT id, title, status, seq, version FROM board_cards";
const NEXT_SEQ: &str = "(SELECT COALESCE(MAX(seq), 0) + 1 FROM board_cards)";
const FIRST_VERSION: i64 = 1;

fn corrupt(field: &'static str, text: &str) -> BoardApplicationError {
    BoardApplicationError::Storage {
        message: format!("stored data is invalid, {field}: {text}"),
        is_disk_failure: false,
    }
}

fn storage_failure(error: &rusqlite::Error) -> BoardApplicationError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    BoardApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}

/// The columns of one card as stored, before they are checked.
struct CardRow {
    id: String,
    title: String,
    note: Option<String>,
    status: String,
    seq: i64,
    version: i64,
}

impl CardRow {
    fn read_card(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            note: Some(row.get(2)?),
            status: row.get(3)?,
            seq: row.get(4)?,
            version: row.get(5)?,
        })
    }

    fn read_summary(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            note: None,
            status: row.get(2)?,
            seq: row.get(3)?,
            version: row.get(4)?,
        })
    }

    fn into_summary(self) -> Result<CardSummary, BoardApplicationError> {
        Ok(CardSummary {
            id: self
                .id
                .parse::<CardId>()
                .map_err(|error| corrupt("card id", &error.to_string()))?,
            title: CardTitle::parse(&self.title)
                .map_err(|error| corrupt("title", &error.to_string()))?,
            status: self
                .status
                .parse::<CardStatus>()
                .map_err(|error| corrupt("status", &error.to_string()))?,
            seq: self.seq,
            version: self.version,
        })
    }

    fn into_card(self) -> Result<Card, BoardApplicationError> {
        let note = CardNote::parse(self.note.as_deref().unwrap_or_default())
            .map_err(|error| corrupt("note", &error.to_string()))?;
        let summary = self.into_summary()?;
        Ok(Card {
            id: summary.id,
            title: summary.title,
            note,
            status: summary.status,
            seq: summary.seq,
            version: summary.version,
        })
    }
}

/// The cards in the `board_cards` table.
#[derive(Clone)]
pub struct BoardRepository {
    connection: SharedHandle,
}

impl BoardRepository {
    #[must_use]
    pub fn new(connection: SharedHandle) -> Self {
        Self { connection }
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn find_card(
    connection: &Connection,
    condition: &str,
    value: &str,
) -> rusqlite::Result<Option<CardRow>> {
    connection
        .query_row(
            &format!("{SELECT_CARD} WHERE {condition} = ?1"),
            params![value],
            CardRow::read_card,
        )
        .optional()
}

fn insert_card(connection: &mut Connection, card: &NewCard) -> rusqlite::Result<Option<CardRow>> {
    // The write lock is taken at the start, so the next seq is read and used
    // with no other write in between.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = card.id.to_string();
    transaction.execute(
        &format!(
            "INSERT INTO board_cards (id, title, note, status, seq, version, request_key) \
             VALUES (?1, ?2, ?3, ?4, {NEXT_SEQ}, ?5, ?6)"
        ),
        params![
            id,
            card.title.as_str(),
            card.note.as_str(),
            card.status.as_text(),
            FIRST_VERSION,
            card.request_key,
        ],
    )?;
    let stored = find_card(&transaction, "id", &id)?;
    transaction.commit()?;
    Ok(stored)
}

fn change_status(
    connection: &mut Connection,
    id: CardId,
    status: CardStatus,
) -> rusqlite::Result<Option<CardRow>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = id.to_string();
    let changed = transaction.execute(
        &format!(
            "UPDATE board_cards SET status = ?1, seq = {NEXT_SEQ}, version = version + 1 \
             WHERE id = ?2"
        ),
        params![status.as_text(), id],
    )?;
    if changed == 0 {
        return Ok(None);
    }
    let stored = find_card(&transaction, "id", &id)?;
    transaction.commit()?;
    Ok(stored)
}

impl BoardStore for BoardRepository {
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&format!("{SELECT_SUMMARY} ORDER BY seq"))
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], CardRow::read_summary)
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(CardRow::into_summary).collect()
    }

    fn get(&self, id: CardId) -> Result<Option<Card>, BoardApplicationError> {
        find_card(&self.connection(), "id", &id.to_string())
            .map_err(|error| storage_failure(&error))?
            .map(CardRow::into_card)
            .transpose()
    }

    fn find_by_key(&self, request_key: &str) -> Result<Option<Card>, BoardApplicationError> {
        find_card(&self.connection(), "request_key", request_key)
            .map_err(|error| storage_failure(&error))?
            .map(CardRow::into_card)
            .transpose()
    }

    fn insert(&self, card: &NewCard) -> Result<Card, BoardApplicationError> {
        let stored = insert_card(&mut self.connection(), card)
            .map_err(|error| storage_failure(&error))?
            .ok_or_else(|| corrupt("card", "missing after insert"))?;
        stored.into_card()
    }

    fn update_status(
        &self,
        id: CardId,
        status: CardStatus,
    ) -> Result<Option<Card>, BoardApplicationError> {
        change_status(&mut self.connection(), id, status)
            .map_err(|error| storage_failure(&error))?
            .map(CardRow::into_card)
            .transpose()
    }

    fn count(&self) -> Result<u32, BoardApplicationError> {
        let count: i64 = self
            .connection()
            .query_row("SELECT COUNT(*) FROM board_cards", [], |row| row.get(0))
            .map_err(|error| storage_failure(&error))?;
        u32::try_from(count).map_err(|_| corrupt("card count", &count.to_string()))
    }
}

#[cfg(test)]
#[path = "board_repository.tests.rs"]
mod tests;
