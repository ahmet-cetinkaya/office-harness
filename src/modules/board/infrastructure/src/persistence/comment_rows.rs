// SPDX-License-Identifier: AGPL-3.0-or-later

//! The comments of a card in the `board_comments` table.

use board_application::common::errors::BoardApplicationError;
use board_application::common::models::NewComment;
use board_domain::{
    Activity, ActivityKind, CardId, Changer, Comment, CommentAuthor, CommentId, CommentText,
};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use super::activity_rows::{self, FieldChange};
use super::board_repository::{NOW_MILLIS, corrupt, storage_failure};

const SELECT_COMMENT: &str = "SELECT id, card_id, text, author, author_agent_id, author_name, \
     created_at, edited_at, mention_ids FROM board_comments";

/// The columns of one comment as stored, before they are checked.
struct CommentRow {
    id: String,
    card_id: String,
    text: String,
    author: String,
    author_agent_id: Option<String>,
    author_name: Option<String>,
    created_at: i64,
    edited_at: Option<i64>,
    mention_ids: String,
}

impl CommentRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            card_id: row.get(1)?,
            text: row.get(2)?,
            author: row.get(3)?,
            author_agent_id: row.get(4)?,
            author_name: row.get(5)?,
            created_at: row.get(6)?,
            edited_at: row.get(7)?,
            mention_ids: row.get(8)?,
        })
    }

    fn into_comment(self) -> Result<Comment, BoardApplicationError> {
        Ok(Comment {
            id: self
                .id
                .parse::<CommentId>()
                .map_err(|error| corrupt("comment id", &error.to_string()))?,
            card_id: self
                .card_id
                .parse::<CardId>()
                .map_err(|error| corrupt("card id", &error.to_string()))?,
            text: CommentText::parse(&self.text)
                .map_err(|error| corrupt("comment text", &error.to_string()))?,
            author: CommentAuthor::from_stored(
                &self.author,
                self.author_agent_id.as_deref(),
                self.author_name.as_deref(),
            )
            .map_err(|error| corrupt("comment author", &error.to_string()))?,
            created_at: self.created_at,
            edited_at: self.edited_at,
            mention_ids: serde_json::from_str(&self.mention_ids)
                .map_err(|error| corrupt("mention ids", &error.to_string()))?,
        })
    }
}

fn find(connection: &Connection, id: &str) -> rusqlite::Result<Option<CommentRow>> {
    connection
        .query_row(
            &format!("{SELECT_COMMENT} WHERE id = ?1"),
            params![id],
            CommentRow::read,
        )
        .optional()
}

pub(super) fn list(
    connection: &Connection,
    card_id: CardId,
) -> Result<Vec<Comment>, BoardApplicationError> {
    let mut statement = connection
        .prepare(&format!(
            "{SELECT_COMMENT} WHERE card_id = ?1 ORDER BY created_at, rowid"
        ))
        .map_err(|error| storage_failure(&error))?;
    let rows = statement
        .query_map(params![card_id.to_string()], CommentRow::read)
        .map_err(|error| storage_failure(&error))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| storage_failure(&error))?;
    rows.into_iter().map(CommentRow::into_comment).collect()
}

pub(super) fn get(
    connection: &Connection,
    id: CommentId,
) -> Result<Option<Comment>, BoardApplicationError> {
    find(connection, &id.to_string())
        .map_err(|error| storage_failure(&error))?
        .map(CommentRow::into_comment)
        .transpose()
}

pub(super) fn find_by_key(
    connection: &Connection,
    card_id: CardId,
    request_key: &str,
) -> Result<Option<Comment>, BoardApplicationError> {
    connection
        .query_row(
            &format!("{SELECT_COMMENT} WHERE card_id = ?1 AND request_key = ?2"),
            params![card_id.to_string(), request_key],
            CommentRow::read,
        )
        .optional()
        .map_err(|error| storage_failure(&error))?
        .map(CommentRow::into_comment)
        .transpose()
}

fn stored_mentions(mention_ids: &[String]) -> Result<String, BoardApplicationError> {
    serde_json::to_string(mention_ids).map_err(|error| corrupt("mention ids", &error.to_string()))
}

pub(super) fn insert(
    connection: &Connection,
    comment: &NewComment,
) -> Result<Comment, BoardApplicationError> {
    let id = comment.id.to_string();
    let mention_ids = stored_mentions(&comment.mention_ids)?;
    connection
        .execute(
            &format!(
                "INSERT INTO board_comments (id, card_id, text, author, author_agent_id, \
                 author_name, created_at, mention_ids, request_key) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, {NOW_MILLIS}, ?7, ?8)"
            ),
            params![
                id,
                comment.card_id.to_string(),
                comment.text.as_str(),
                comment.author.kind_text(),
                comment.author.agent_id(),
                comment.author.name(),
                mention_ids,
                comment.request_key,
            ],
        )
        .map_err(|error| storage_failure(&error))?;
    get(connection, comment.id)?.ok_or_else(|| corrupt("comment", "missing after insert"))
}

pub(super) fn edit(
    connection: &Connection,
    id: CommentId,
    text: &CommentText,
    mention_ids: &[String],
) -> Result<Option<Comment>, BoardApplicationError> {
    let mention_ids = stored_mentions(mention_ids)?;
    connection
        .execute(
            &format!(
                "UPDATE board_comments SET text = ?1, mention_ids = ?2, \
                 edited_at = {NOW_MILLIS} WHERE id = ?3"
            ),
            params![text.as_str(), mention_ids, id.to_string()],
        )
        .map_err(|error| storage_failure(&error))?;
    get(connection, id)
}

/// Removes the comment and keeps the entry that says so, in one step, and
/// returns that entry; `None` when the comment is not there.
pub(super) fn remove(
    connection: &mut Connection,
    id: CommentId,
    remover: &Changer,
) -> Result<Option<Activity>, BoardApplicationError> {
    let entry_id =
        remove_with_entry(connection, id, remover).map_err(|error| storage_failure(&error))?;
    entry_id
        .map(|entry_id| activity_rows::entry(connection, entry_id))
        .transpose()
}

/// The id of the entry that the removal kept, or `None` when the comment is
/// not there.
fn remove_with_entry(
    connection: &mut Connection,
    id: CommentId,
    remover: &Changer,
) -> rusqlite::Result<Option<i64>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let Some(comment) = find(&transaction, &id.to_string())? else {
        return Ok(None);
    };
    transaction.execute(
        "DELETE FROM board_comments WHERE id = ?1",
        params![comment.id],
    )?;
    let removal = FieldChange::between(
        ActivityKind::CommentRemoved,
        comment.author_name.as_deref(),
        None,
    );
    activity_rows::record(&transaction, &comment.card_id, &[removal], remover)?;
    let entry_id = transaction.last_insert_rowid();
    transaction.commit()?;
    Ok(Some(entry_id))
}
