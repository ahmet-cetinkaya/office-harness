// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use board_application::common::errors::BoardApplicationError;
use board_application::common::interfaces::BoardStore;
use board_application::common::models::{
    AttachmentChange, BODY_START_CHARACTERS, CardSummary, NewAttachment, NewCard, NewComment,
    body_start,
};
use board_domain::{
    Activity, ActivityKind, Attachment, AttachmentId, Card, CardActivity, CardId, CardNote,
    CardPatch, CardStatus, CardTitle, Changer, Comment, CommentId, CommentText,
};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, params};

use super::activity_rows::{self, FieldChange};
use super::{attachment_rows, comment_rows};

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

// The number of comments is counted on every read, so it never goes stale.
const COMMENT_COUNT: &str = "(SELECT COUNT(*) FROM board_comments \
     WHERE board_comments.card_id = board_cards.id)";
const ATTACHMENT_COUNT: &str = "(SELECT COUNT(*) FROM board_attachments \
     WHERE board_attachments.card_id = board_cards.id)";
const SELECT_CARD: &str = "SELECT id, title, note, status, project_id, assignee_id, changed_by, \
     changed_by_name, seq, version, revision, created_at, changed_at, ";
const NEXT_SEQ: &str = "(SELECT COALESCE(MAX(seq), 0) + 1 FROM board_cards)";
// The time of a kept write, taken by the database so that the insert and the
// changes of one connection agree on it.
pub(super) const NOW_MILLIS: &str = "CAST(unixepoch('subsec') * 1000 AS INTEGER)";
const FIRST_VERSION: i64 = 1;
const FIRST_REVISION: i64 = 1;

pub(super) fn corrupt(field: &'static str, text: &str) -> BoardApplicationError {
    BoardApplicationError::Storage {
        message: format!("stored data is invalid, {field}: {text}"),
        is_disk_failure: false,
    }
}

pub(super) fn storage_failure(error: &rusqlite::Error) -> BoardApplicationError {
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

/// The columns of `SELECT_CARD` with the note cut to its start, so that a
/// list does not read every whole note. SQLite counts characters in `substr`,
/// and `body_start` applies the one rule again on what it gets.
fn select_summary() -> String {
    format!(
        "SELECT id, title, substr(note, 1, {BODY_START_CHARACTERS}), status, project_id, \
         assignee_id, changed_by, changed_by_name, seq, version, revision, created_at, \
         changed_at, {COMMENT_COUNT}, {ATTACHMENT_COUNT} FROM board_cards ORDER BY seq"
    )
}

/// The columns of one card as stored, before they are checked.
struct CardRow {
    id: String,
    title: String,
    note: Option<String>,
    status: String,
    project_id: Option<String>,
    assignee_id: Option<String>,
    changed_by: String,
    changed_by_name: Option<String>,
    seq: i64,
    version: i64,
    revision: i64,
    created_at: Option<i64>,
    changed_at: Option<i64>,
    comment_count: i64,
    attachment_count: i64,
}

impl CardRow {
    fn read_card(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            title: row.get(1)?,
            note: Some(row.get(2)?),
            status: row.get(3)?,
            project_id: row.get(4)?,
            assignee_id: row.get(5)?,
            changed_by: row.get(6)?,
            changed_by_name: row.get(7)?,
            seq: row.get(8)?,
            version: row.get(9)?,
            revision: row.get(10)?,
            created_at: row.get(11)?,
            changed_at: row.get(12)?,
            comment_count: row.get(13)?,
            attachment_count: row.get(14)?,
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
            project_id: self.project_id,
            assignee_id: self.assignee_id,
            changer: Changer::from_stored(&self.changed_by, self.changed_by_name.as_deref())
                .map_err(|error| corrupt("changer", &error.to_string()))?,
            seq: self.seq,
            version: self.version,
            revision: self.revision,
            created_at: self.created_at,
            changed_at: self.changed_at,
            comment_count: u32::try_from(self.comment_count)
                .map_err(|_| corrupt("comment count", &self.comment_count.to_string()))?,
            attachment_count: u32::try_from(self.attachment_count)
                .map_err(|_| corrupt("attachment count", &self.attachment_count.to_string()))?,
            body_start: body_start(self.note.as_deref().unwrap_or_default()),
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
            project_id: summary.project_id,
            assignee_id: summary.assignee_id,
            changer: summary.changer,
            seq: summary.seq,
            version: summary.version,
            revision: summary.revision,
            created_at: summary.created_at,
            changed_at: summary.changed_at,
            comment_count: summary.comment_count,
            attachment_count: summary.attachment_count,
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
            &format!("{SELECT_CARD}{COMMENT_COUNT}, {ATTACHMENT_COUNT} FROM board_cards WHERE {condition} = ?1"),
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
            "INSERT INTO board_cards (id, title, note, status, project_id, assignee_id, \
             changed_by, changed_by_name, seq, version, revision, request_key, created_at, \
             changed_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, {NEXT_SEQ}, ?9, ?10, ?11, \
             {NOW_MILLIS}, {NOW_MILLIS})"
        ),
        params![
            id,
            card.title.as_str(),
            card.note.as_str(),
            card.status.as_text(),
            card.project_id,
            card.assignee_id,
            card.changer.kind_text(),
            card.changer.name(),
            FIRST_VERSION,
            FIRST_REVISION,
            card.request_key,
        ],
    )?;
    activity_rows::record(
        &transaction,
        &id,
        &[FieldChange::of(ActivityKind::Created)],
        &card.changer,
    )?;
    let stored = find_card(&transaction, "id", &id)?;
    transaction.commit()?;
    Ok(stored)
}

fn next_seq(transaction: &Connection) -> rusqlite::Result<i64> {
    transaction.query_row(
        "SELECT COALESCE(MAX(seq), 0) + 1 FROM board_cards",
        [],
        |row| row.get(0),
    )
}

fn change_card(
    connection: &mut Connection,
    id: CardId,
    patch: &CardPatch,
    changer: &Changer,
) -> rusqlite::Result<Option<CardRow>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let id = id.to_string();
    let Some(current) = find_card(&transaction, "id", &id)? else {
        return Ok(None);
    };
    let field_changes = changed_fields(&current, patch);
    let seq = if patch.status.is_some() {
        next_seq(&transaction)?
    } else {
        current.seq
    };
    let status = patch.status.map_or_else(
        || current.status.clone(),
        |status| status.as_text().to_owned(),
    );
    transaction.execute(
        &format!(
            "UPDATE board_cards SET title = ?1, note = ?2, status = ?3, project_id = ?4, \
             assignee_id = ?5, changed_by = ?6, changed_by_name = ?7, seq = ?8, \
             version = version + 1, revision = revision + 1, changed_at = {NOW_MILLIS} \
             WHERE id = ?9"
        ),
        params![
            patch
                .title
                .as_ref()
                .map_or(current.title.as_str(), CardTitle::as_str),
            patch.note.as_ref().map_or(
                current.note.as_deref().unwrap_or_default(),
                CardNote::as_str
            ),
            status,
            patch
                .project_id
                .as_ref()
                .map_or(current.project_id.as_deref(), Option::as_deref),
            patch
                .assignee_id
                .as_ref()
                .map_or(current.assignee_id.as_deref(), Option::as_deref),
            changer.kind_text(),
            changer.name(),
            seq,
            id,
        ],
    )?;
    activity_rows::record(&transaction, &id, &field_changes, changer)?;
    let stored = find_card(&transaction, "id", &id)?;
    transaction.commit()?;
    Ok(stored)
}

/// One change for each field that the patch gives a value other than the
/// card's own. The body change holds no text.
fn changed_fields(current: &CardRow, patch: &CardPatch) -> Vec<FieldChange> {
    let mut changes = Vec::new();
    if let Some(title) = patch
        .title
        .as_ref()
        .filter(|title| title.as_str() != current.title)
    {
        changes.push(FieldChange::between(
            ActivityKind::Title,
            Some(&current.title),
            Some(title.as_str()),
        ));
    }
    if let Some(note) = &patch.note
        && Some(note.as_str()) != current.note.as_deref()
    {
        changes.push(FieldChange::of(ActivityKind::Body));
    }
    if let Some(status) = patch
        .status
        .filter(|status| status.as_text() != current.status)
    {
        changes.push(FieldChange::between(
            ActivityKind::Status,
            Some(&current.status),
            Some(status.as_text()),
        ));
    }
    if let Some(link) = &patch.project_id
        && *link != current.project_id
    {
        changes.push(FieldChange::between(
            ActivityKind::Project,
            current.project_id.as_deref(),
            link.as_deref(),
        ));
    }
    if let Some(link) = &patch.assignee_id
        && *link != current.assignee_id
    {
        changes.push(FieldChange::between(
            ActivityKind::Assignee,
            current.assignee_id.as_deref(),
            link.as_deref(),
        ));
    }
    changes
}

fn remove_card(connection: &Connection, id: CardId) -> rusqlite::Result<bool> {
    let removed = connection.execute(
        "DELETE FROM board_cards WHERE id = ?1",
        params![id.to_string()],
    )?;
    Ok(removed > 0)
}

/// One change for each link that the office clears, with the id it held.
fn gone_link_changes(project_id: Option<&str>, assignee_id: Option<&str>) -> Vec<FieldChange> {
    let project = project_id.map(|id| FieldChange::between(ActivityKind::Project, Some(id), None));
    let assignee =
        assignee_id.map(|id| FieldChange::between(ActivityKind::Assignee, Some(id), None));
    project.into_iter().chain(assignee).collect()
}

fn clear_links(
    connection: &mut Connection,
    live_agent_ids: &HashSet<String>,
    live_project_ids: &HashSet<String>,
) -> rusqlite::Result<Vec<CardRow>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let linked: Vec<(String, Option<String>, Option<String>)> = transaction
        .prepare(
            "SELECT id, project_id, assignee_id FROM board_cards \
             WHERE project_id IS NOT NULL OR assignee_id IS NOT NULL ORDER BY seq",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<Result<_, _>>()?;
    let mut cleared = Vec::new();
    for (id, project_id, assignee_id) in linked {
        let project_gone = project_id
            .as_ref()
            .is_some_and(|link| !live_project_ids.contains(link));
        let assignee_gone = assignee_id
            .as_ref()
            .is_some_and(|link| !live_agent_ids.contains(link));
        if !project_gone && !assignee_gone {
            continue;
        }
        let changes = gone_link_changes(
            project_id.as_deref().filter(|_| project_gone),
            assignee_id.as_deref().filter(|_| assignee_gone),
        );
        transaction.execute(
            &format!(
                "UPDATE board_cards SET project_id = ?1, assignee_id = ?2, \
                 changed_by = 'office', changed_by_name = NULL, revision = revision + 1, \
                 changed_at = {NOW_MILLIS} WHERE id = ?3"
            ),
            params![
                project_id.filter(|_| !project_gone),
                assignee_id.filter(|_| !assignee_gone),
                id,
            ],
        )?;
        activity_rows::record(&transaction, &id, &changes, &Changer::Office)?;
        cleared.extend(find_card(&transaction, "id", &id)?);
    }
    transaction.commit()?;
    Ok(cleared)
}

impl BoardStore for BoardRepository {
    fn list(&self) -> Result<Vec<CardSummary>, BoardApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&select_summary())
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], CardRow::read_card)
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

    fn update(
        &self,
        id: CardId,
        patch: &CardPatch,
        changer: &Changer,
    ) -> Result<Option<Card>, BoardApplicationError> {
        change_card(&mut self.connection(), id, patch, changer)
            .map_err(|error| storage_failure(&error))?
            .map(CardRow::into_card)
            .transpose()
    }

    fn delete(&self, id: CardId) -> Result<bool, BoardApplicationError> {
        remove_card(&self.connection(), id).map_err(|error| storage_failure(&error))
    }

    fn clear_gone_links(
        &self,
        live_agent_ids: &HashSet<String>,
        live_project_ids: &HashSet<String>,
    ) -> Result<Vec<Card>, BoardApplicationError> {
        clear_links(&mut self.connection(), live_agent_ids, live_project_ids)
            .map_err(|error| storage_failure(&error))?
            .into_iter()
            .map(CardRow::into_card)
            .collect()
    }

    fn comments(&self, card_id: CardId) -> Result<Vec<Comment>, BoardApplicationError> {
        comment_rows::list(&self.connection(), card_id)
    }

    fn comment(&self, id: CommentId) -> Result<Option<Comment>, BoardApplicationError> {
        comment_rows::get(&self.connection(), id)
    }

    fn find_comment_by_key(
        &self,
        card_id: CardId,
        request_key: &str,
    ) -> Result<Option<Comment>, BoardApplicationError> {
        comment_rows::find_by_key(&self.connection(), card_id, request_key)
    }

    fn add_comment(&self, comment: &NewComment) -> Result<Comment, BoardApplicationError> {
        comment_rows::insert(&self.connection(), comment)
    }

    fn edit_comment(
        &self,
        id: CommentId,
        text: &CommentText,
        mention_ids: &[String],
    ) -> Result<Option<Comment>, BoardApplicationError> {
        comment_rows::edit(&self.connection(), id, text, mention_ids)
    }

    fn delete_comment(
        &self,
        id: CommentId,
        remover: &Changer,
    ) -> Result<Option<Activity>, BoardApplicationError> {
        comment_rows::remove(&mut self.connection(), id, remover)
    }

    fn attachments(&self, card_id: CardId) -> Result<Vec<Attachment>, BoardApplicationError> {
        attachment_rows::list(&self.connection(), card_id)
    }

    fn attachment(&self, id: AttachmentId) -> Result<Option<Attachment>, BoardApplicationError> {
        attachment_rows::get(&self.connection(), id)
    }

    fn attachment_ids(&self) -> Result<HashSet<AttachmentId>, BoardApplicationError> {
        attachment_rows::ids(&self.connection())
    }

    fn attachment_bytes(&self) -> Result<u64, BoardApplicationError> {
        attachment_rows::total_bytes(&self.connection())
    }

    fn add_attachment(
        &self,
        attachment: &NewAttachment,
    ) -> Result<AttachmentChange, BoardApplicationError> {
        attachment_rows::insert(&mut self.connection(), attachment)
    }

    fn record_attachment_copy(
        &self,
        id: AttachmentId,
        copier: &Changer,
        copy_name: &str,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError> {
        attachment_rows::record_copy(&mut self.connection(), id, copier, copy_name)
    }

    fn delete_attachment(
        &self,
        id: AttachmentId,
        remover: &Changer,
    ) -> Result<Option<AttachmentChange>, BoardApplicationError> {
        attachment_rows::remove(&mut self.connection(), id, remover)
    }

    fn activity(&self, card_id: CardId) -> Result<CardActivity, BoardApplicationError> {
        activity_rows::read(&self.connection(), &card_id.to_string())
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
