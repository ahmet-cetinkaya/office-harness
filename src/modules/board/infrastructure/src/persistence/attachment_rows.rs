// SPDX-License-Identifier: AGPL-3.0-or-later

//! The attachments of a card in the `board_attachments` table. The bytes are
//! not here: they are kept in files under the id of the row.

use std::collections::HashSet;

use board_application::common::errors::BoardApplicationError;
use board_application::common::models::{AttachmentChange, NewAttachment};
use board_domain::{
    Activity, ActivityKind, Attachment, AttachmentId, AttachmentKind, AttachmentName, CardId,
    Changer, CommentAuthor,
};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params};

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

/// Starts a change of the attachments. The caller reads what it answers
/// before the commit, so a read that fails leaves the board as it was.
fn begin(connection: &mut Connection) -> Result<Transaction<'_>, BoardApplicationError> {
    connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| storage_failure(&error))
}

/// Records the change and answers its entry as kept.
fn record_entry(
    transaction: &Transaction<'_>,
    card_id: &str,
    change: FieldChange,
    actor: &Changer,
) -> Result<Activity, BoardApplicationError> {
    activity_rows::record(transaction, card_id, &[change], actor)
        .map_err(|error| storage_failure(&error))?;
    activity_rows::entry(transaction, transaction.last_insert_rowid())
}

/// Keeps the row and the entry that says so, in one step.
pub(super) fn insert(
    connection: &mut Connection,
    attachment: &NewAttachment,
) -> Result<AttachmentChange, BoardApplicationError> {
    let transaction = begin(connection)?;
    insert_row(&transaction, attachment).map_err(|error| storage_failure(&error))?;
    let kept = get(&transaction, attachment.id)?
        .ok_or_else(|| corrupt("attachment", "missing after insert"))?;
    let addition = FieldChange::between(
        ActivityKind::AttachmentAdded,
        None,
        Some(attachment.name.as_str()),
    );
    let entry = record_entry(
        &transaction,
        &attachment.card_id.to_string(),
        addition,
        &Changer::from(&attachment.author),
    )?;
    transaction
        .commit()
        .map_err(|error| storage_failure(&error))?;
    Ok(AttachmentChange {
        attachment: kept,
        entry,
    })
}

fn insert_row(connection: &Connection, attachment: &NewAttachment) -> rusqlite::Result<usize> {
    connection.execute(
        &format!(
            "INSERT INTO board_attachments (id, card_id, name, kind, size, author, \
             author_agent_id, author_name, created_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, {NOW_MILLIS})"
        ),
        params![
            attachment.id.to_string(),
            attachment.card_id.to_string(),
            attachment.name.as_str(),
            attachment.kind.as_text(),
            i64::try_from(attachment.size).unwrap_or(i64::MAX),
            attachment.author.kind_text(),
            attachment.author.agent_id(),
            attachment.author.name(),
        ],
    )
}

/// Keeps the entry that says the attachment was copied; `None` when the
/// attachment is not there. The row stays as it is.
pub(super) fn record_copy(
    connection: &mut Connection,
    id: AttachmentId,
    copier: &Changer,
    copy_name: &str,
) -> Result<Option<AttachmentChange>, BoardApplicationError> {
    let transaction = begin(connection)?;
    let Some(attachment) = get(&transaction, id)? else {
        return Ok(None);
    };
    let copy = FieldChange::between(ActivityKind::AttachmentCopied, None, Some(copy_name));
    let entry = record_entry(&transaction, &attachment.card_id.to_string(), copy, copier)?;
    transaction
        .commit()
        .map_err(|error| storage_failure(&error))?;
    Ok(Some(AttachmentChange { attachment, entry }))
}

/// Removes the row and keeps the entry that says so, in one step; `None` when
/// the attachment is not there.
pub(super) fn remove(
    connection: &mut Connection,
    id: AttachmentId,
    remover: &Changer,
) -> Result<Option<AttachmentChange>, BoardApplicationError> {
    let transaction = begin(connection)?;
    let Some(attachment) = get(&transaction, id)? else {
        return Ok(None);
    };
    transaction
        .execute(
            "DELETE FROM board_attachments WHERE id = ?1",
            params![id.to_string()],
        )
        .map_err(|error| storage_failure(&error))?;
    let removal = FieldChange::between(
        ActivityKind::AttachmentRemoved,
        Some(attachment.name.as_str()),
        None,
    );
    let entry = record_entry(
        &transaction,
        &attachment.card_id.to_string(),
        removal,
        remover,
    )?;
    transaction
        .commit()
        .map_err(|error| storage_failure(&error))?;
    Ok(Some(AttachmentChange { attachment, entry }))
}
