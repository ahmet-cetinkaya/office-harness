// SPDX-License-Identifier: AGPL-3.0-or-later

//! The attachments of a card in the `board_attachments` table. The bytes are
//! not here: they are kept in files under the id of the row.

use std::collections::HashSet;

use board_application::common::errors::BoardApplicationError;
use board_application::common::models::{AttachmentChange, NewAttachment};
use board_domain::{
    ActivityKind, Attachment, AttachmentId, AttachmentKind, AttachmentName, CardId, Changer,
    CommentAuthor,
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use super::activity_rows::{self, FieldChange};
use super::board_repository::{NOW_MILLIS, corrupt, storage_failure};

const SELECT_ATTACHMENT: &str = "SELECT id, card_id, name, kind, size, author, author_agent_id, \
     author_name, created_at FROM board_attachments";

/// The columns of one attachment as stored, before they are checked.
struct AttachmentRow {
    id: String,
    card_id: String,
    name: String,
    kind: String,
    size: i64,
    author: String,
    author_agent_id: Option<String>,
    author_name: Option<String>,
    created_at: i64,
}

impl AttachmentRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            card_id: row.get(1)?,
            name: row.get(2)?,
            kind: row.get(3)?,
            size: row.get(4)?,
            author: row.get(5)?,
            author_agent_id: row.get(6)?,
            author_name: row.get(7)?,
            created_at: row.get(8)?,
        })
    }

    fn into_attachment(self) -> Result<Attachment, BoardApplicationError> {
        Ok(Attachment {
            id: self
                .id
                .parse::<AttachmentId>()
                .map_err(|error| corrupt("attachment id", &error.to_string()))?,
            card_id: self
                .card_id
                .parse::<CardId>()
                .map_err(|error| corrupt("card id", &error.to_string()))?,
            name: AttachmentName::parse(&self.name)
                .map_err(|error| corrupt("attachment name", &error.to_string()))?,
            kind: self
                .kind
                .parse::<AttachmentKind>()
                .map_err(|error| corrupt("attachment kind", &error.to_string()))?,
            size: u64::try_from(self.size)
                .map_err(|_| corrupt("attachment size", &self.size.to_string()))?,
            author: CommentAuthor::from_stored(
                &self.author,
                self.author_agent_id.as_deref(),
                self.author_name.as_deref(),
            )
            .map_err(|error| corrupt("attachment author", &error.to_string()))?,
            created_at: self.created_at,
        })
    }
}

fn find(connection: &Connection, id: &str) -> rusqlite::Result<Option<AttachmentRow>> {
    connection
        .query_row(
            &format!("{SELECT_ATTACHMENT} WHERE id = ?1"),
            params![id],
            AttachmentRow::read,
        )
        .optional()
}

pub(super) fn get(
    connection: &Connection,
    id: AttachmentId,
) -> Result<Option<Attachment>, BoardApplicationError> {
    find(connection, &id.to_string())
        .map_err(|error| storage_failure(&error))?
        .map(AttachmentRow::into_attachment)
        .transpose()
}

pub(super) fn list(
    connection: &Connection,
    card_id: CardId,
) -> Result<Vec<Attachment>, BoardApplicationError> {
    let mut statement = connection
        .prepare(&format!(
            "{SELECT_ATTACHMENT} WHERE card_id = ?1 ORDER BY created_at, rowid"
        ))
        .map_err(|error| storage_failure(&error))?;
    let rows = statement
        .query_map(params![card_id.to_string()], AttachmentRow::read)
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?;
    rows.into_iter()
        .map(AttachmentRow::into_attachment)
        .collect()
}

pub(super) fn ids(connection: &Connection) -> Result<HashSet<AttachmentId>, BoardApplicationError> {
    let mut statement = connection
        .prepare("SELECT id FROM board_attachments")
        .map_err(|error| storage_failure(&error))?;
    let stored = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?;
    stored
        .iter()
        .map(|id| {
            id.parse::<AttachmentId>()
                .map_err(|error| corrupt("attachment id", &error.to_string()))
        })
        .collect()
}

pub(super) fn total_bytes(connection: &Connection) -> Result<u64, BoardApplicationError> {
    let total: i64 = connection
        .query_row(
            "SELECT COALESCE(SUM(size), 0) FROM board_attachments",
            [],
            |row| row.get(0),
        )
        .map_err(|error| storage_failure(&error))?;
    u64::try_from(total).map_err(|_| corrupt("attachment total", &total.to_string()))
}

/// Keeps the row and the entry that says so, in one step.
pub(super) fn insert(
    connection: &mut Connection,
    attachment: &NewAttachment,
) -> Result<AttachmentChange, BoardApplicationError> {
    let entry_id =
        insert_with_entry(connection, attachment).map_err(|error| storage_failure(&error))?;
    let kept = find(connection, &attachment.id.to_string())
        .map_err(|error| storage_failure(&error))?
        .ok_or_else(|| corrupt("attachment", "missing after insert"))?
        .into_attachment()?;
    Ok(AttachmentChange {
        attachment: kept,
        entry: activity_rows::entry(connection, entry_id)?,
    })
}

fn insert_with_entry(
    connection: &mut Connection,
    attachment: &NewAttachment,
) -> rusqlite::Result<i64> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let card_id = attachment.card_id.to_string();
    transaction.execute(
        &format!(
            "INSERT INTO board_attachments (id, card_id, name, kind, size, author, \
             author_agent_id, author_name, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, {NOW_MILLIS})"
        ),
        params![
            attachment.id.to_string(),
            card_id,
            attachment.name.as_str(),
            attachment.kind.as_text(),
            i64::try_from(attachment.size).unwrap_or(i64::MAX),
            attachment.author.kind_text(),
            attachment.author.agent_id(),
            attachment.author.name(),
        ],
    )?;
    let addition = FieldChange::between(
        ActivityKind::AttachmentAdded,
        None,
        Some(attachment.name.as_str()),
    );
    activity_rows::record(
        &transaction,
        &card_id,
        &[addition],
        &Changer::from(&attachment.author),
    )?;
    let entry_id = transaction.last_insert_rowid();
    transaction.commit()?;
    Ok(entry_id)
}

/// Keeps the entry that says the attachment was copied; `None` when the
/// attachment is not there. The row stays as it is.
pub(super) fn record_copy(
    connection: &mut Connection,
    id: AttachmentId,
    copier: &Changer,
    copy_name: &str,
) -> Result<Option<AttachmentChange>, BoardApplicationError> {
    let Some((row, entry_id)) = record_copy_entry(connection, id, copier, copy_name)
        .map_err(|error| storage_failure(&error))?
    else {
        return Ok(None);
    };
    Ok(Some(AttachmentChange {
        attachment: row.into_attachment()?,
        entry: activity_rows::entry(connection, entry_id)?,
    }))
}

fn record_copy_entry(
    connection: &mut Connection,
    id: AttachmentId,
    copier: &Changer,
    copy_name: &str,
) -> rusqlite::Result<Option<(AttachmentRow, i64)>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(row) = find(&transaction, &id.to_string())? else {
        return Ok(None);
    };
    let copy = FieldChange::between(ActivityKind::AttachmentCopied, None, Some(copy_name));
    activity_rows::record(&transaction, &row.card_id, &[copy], copier)?;
    let entry_id = transaction.last_insert_rowid();
    transaction.commit()?;
    Ok(Some((row, entry_id)))
}

/// Removes the row and keeps the entry that says so, in one step; `None` when
/// the attachment is not there.
pub(super) fn remove(
    connection: &mut Connection,
    id: AttachmentId,
    remover: &Changer,
) -> Result<Option<AttachmentChange>, BoardApplicationError> {
    let Some((row, entry_id)) =
        remove_with_entry(connection, id, remover).map_err(|error| storage_failure(&error))?
    else {
        return Ok(None);
    };
    Ok(Some(AttachmentChange {
        attachment: row.into_attachment()?,
        entry: activity_rows::entry(connection, entry_id)?,
    }))
}

fn remove_with_entry(
    connection: &mut Connection,
    id: AttachmentId,
    remover: &Changer,
) -> rusqlite::Result<Option<(AttachmentRow, i64)>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(row) = find(&transaction, &id.to_string())? else {
        return Ok(None);
    };
    transaction.execute(
        "DELETE FROM board_attachments WHERE id = ?1",
        params![row.id],
    )?;
    let removal = FieldChange::between(ActivityKind::AttachmentRemoved, Some(&row.name), None);
    activity_rows::record(&transaction, &row.card_id, &[removal], remover)?;
    let entry_id = transaction.last_insert_rowid();
    transaction.commit()?;
    Ok(Some((row, entry_id)))
}
