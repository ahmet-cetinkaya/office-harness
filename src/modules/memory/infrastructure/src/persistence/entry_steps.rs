// SPDX-License-Identifier: AGPL-3.0-or-later

//! The parts of a change of an entry, each inside the transaction of the whole.

use kernel::Timestamp;
use memory_application::common::interfaces::EntryStep;
use memory_domain::{EntryState, EntryVersion, FlagReason, MemoryId, title_key};
use rusqlite::{Transaction, params};

use super::check_rows::{delete_flag, delete_flags_about, settle_flags_of_version};
use super::kept_caps::{trim_archived, trim_rejected, trim_versions};
use super::memory_repository::NOT_COUNTED;
use super::scope_rows::move_revision;

pub(super) fn apply_step(transaction: &Transaction<'_>, step: &EntryStep) -> rusqlite::Result<()> {
    match step {
        EntryStep::ReplaceVersion { entry_id, version } => {
            replace_version(transaction, &entry_id.to_string(), version, NOT_COUNTED)
        }
        EntryStep::KeepVersion { entry_id, version } => {
            keep_version(transaction, &entry_id.to_string(), version)
        }
        EntryStep::Approve { entry_id } => approve(transaction, &entry_id.to_string()),
        EntryStep::SetState {
            entry_id,
            state,
            at,
        } => set_state(transaction, &entry_id.to_string(), *state, *at),
        EntryStep::SetPin {
            entry_id,
            pinned_at,
        } => {
            let pinned_at = pinned_at.map(Timestamp::as_unix_millis);
            set_time(transaction, "pinned_at", *entry_id, pinned_at)
        }
        EntryStep::Confirm { entry_id, at } => {
            delete_flag(transaction, &entry_id.to_string(), FlagReason::NotRead)?;
            let confirmed_at = Some(at.as_unix_millis());
            set_time(transaction, "confirmed_at", *entry_id, confirmed_at)
        }
        EntryStep::RejectProposal { id, at } => reject_proposal(transaction, *id, *at),
        EntryStep::RejectWaiting { entry_id, at } => {
            reject_waiting(transaction, &entry_id.to_string(), *at)
        }
        EntryStep::RemoveProposal { id } => transaction
            .execute(
                "DELETE FROM memory_proposals WHERE id = ?1",
                [id.to_string()],
            )
            .and_then(expect_one),
        EntryStep::Delete { entry_id } => delete(transaction, &entry_id.to_string()),
    }
}

/// Makes `version` the current one and keeps it in the history.
pub(super) fn replace_version(
    transaction: &Transaction<'_>,
    entry_id: &str,
    version: &EntryVersion,
    change_number: i64,
) -> rusqlite::Result<()> {
    let content = &version.content;
    settle_flags_of_version(
        transaction,
        entry_id,
        &content.title,
        content.source.as_deref(),
    )?;
    let changed = transaction.execute(
        "UPDATE memory_entries SET source_was_file = CASE WHEN source IS ?7 \
         THEN source_was_file END, version = ?2, title = ?3, title_key = ?4, text = ?5, \
         kind = ?6, source = ?7, author_kind = ?8, author_id = ?9, author_name = ?10, \
         has_person_word = ?11, changed_at = ?12, \
         change_number = MAX(change_number, ?13) WHERE id = ?1",
        params![
            entry_id,
            version.number,
            content.title,
            title_key(&content.title),
            content.text,
            content.kind.as_str(),
            content.source,
            version.author.kind.as_str(),
            version.author.agent_id,
            version.author.name,
            version.has_person_word,
            version.written_at.as_unix_millis(),
            change_number,
        ],
    )?;
    expect_one(changed)?;
    copy_current_version(transaction, entry_id)?;
    move_revision(transaction, entry_id)?;
    trim_versions(transaction, entry_id)
}

/// Keeps the current words of the entry as the version with its number.
pub(super) fn copy_current_version(
    transaction: &Transaction<'_>,
    entry_id: &str,
) -> rusqlite::Result<()> {
    transaction.execute(
        "INSERT INTO memory_versions (entry_id, number, title, text, kind, source, author_kind, \
         author_id, author_name, has_person_word, written_at) \
         SELECT id, version, title, text, kind, source, author_kind, author_id, author_name, \
         has_person_word, changed_at FROM memory_entries WHERE id = ?1",
        [entry_id],
    )?;
    Ok(())
}

fn keep_version(
    transaction: &Transaction<'_>,
    entry_id: &str,
    version: &EntryVersion,
) -> rusqlite::Result<()> {
    let content = &version.content;
    transaction.execute(
        "INSERT INTO memory_versions (entry_id, number, title, text, kind, source, author_kind, \
         author_id, author_name, has_person_word, written_at, is_undo) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            entry_id,
            version.number,
            content.title,
            content.text,
            content.kind.as_str(),
            content.source,
            version.author.kind.as_str(),
            version.author.agent_id,
            version.author.name,
            version.has_person_word,
            version.written_at.as_unix_millis(),
            version.is_undo,
        ],
    )?;
    Ok(())
}

fn approve(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    let changed = transaction.execute(
        "UPDATE memory_entries SET has_person_word = 1 WHERE id = ?1",
        [entry_id],
    )?;
    expect_one(changed)?;
    transaction.execute(
        "UPDATE memory_versions SET has_person_word = 1 WHERE entry_id = ?1 \
         AND number = (SELECT version FROM memory_entries WHERE id = ?1)",
        [entry_id],
    )?;
    move_revision(transaction, entry_id)
}

fn set_state(
    transaction: &Transaction<'_>,
    entry_id: &str,
    state: EntryState,
    at: Timestamp,
) -> rusqlite::Result<()> {
    let changed = transaction.execute(
        "UPDATE memory_entries SET state = ?2, state_changed_at = ?3, \
         pinned_at = CASE ?2 WHEN 'active' THEN pinned_at END, \
         added_change_number = CASE ?2 WHEN 'active' THEN ?4 ELSE added_change_number END, \
         change_number = CASE ?2 WHEN 'active' THEN ?4 ELSE change_number END WHERE id = ?1",
        params![entry_id, state.as_str(), at.as_unix_millis(), NOT_COUNTED],
    )?;
    expect_one(changed)?;
    if state != EntryState::Active {
        delete_flags_about(transaction, entry_id)?;
    }
    move_revision(transaction, entry_id)?;
    match state {
        EntryState::Archived => trim_archived(transaction, entry_id),
        EntryState::Rejected => trim_rejected(transaction, entry_id),
        EntryState::Active | EntryState::Proposed => Ok(()),
    }
}

/// `column` is a name of this file, never one of a request.
fn set_time(
    transaction: &Transaction<'_>,
    column: &'static str,
    entry_id: MemoryId,
    time: Option<i64>,
) -> rusqlite::Result<()> {
    let entry_id = entry_id.to_string();
    let changed = transaction.execute(
        &format!("UPDATE memory_entries SET {column} = ?2 WHERE id = ?1"),
        params![entry_id, time],
    )?;
    expect_one(changed)?;
    move_revision(transaction, &entry_id)
}

fn reject_proposal(
    transaction: &Transaction<'_>,
    id: MemoryId,
    at: Timestamp,
) -> rusqlite::Result<()> {
    let entry_id: String = transaction.query_row(
        "UPDATE memory_proposals SET state = 'rejected', state_changed_at = ?2 \
         WHERE id = ?1 RETURNING entry_id",
        params![id.to_string(), at.as_unix_millis()],
        |row| row.get(0),
    )?;
    move_revision(transaction, &entry_id)?;
    trim_rejected(transaction, &entry_id)
}

fn reject_waiting(
    transaction: &Transaction<'_>,
    entry_id: &str,
    at: Timestamp,
) -> rusqlite::Result<()> {
    transaction.execute(
        "UPDATE memory_proposals SET state = 'rejected', state_changed_at = ?2 \
         WHERE entry_id = ?1 AND state = 'waiting'",
        params![entry_id, at.as_unix_millis()],
    )?;
    move_revision(transaction, entry_id)?;
    trim_rejected(transaction, entry_id)
}

fn delete(transaction: &Transaction<'_>, entry_id: &str) -> rusqlite::Result<()> {
    // The revision first: it finds the scope through the entry.
    move_revision(transaction, entry_id)?;
    transaction
        .execute("DELETE FROM memory_entries WHERE id = ?1", [entry_id])
        .and_then(expect_one)
}

fn expect_one(changed: usize) -> rusqlite::Result<()> {
    if changed == 1 {
        Ok(())
    } else {
        Err(rusqlite::Error::StatementChangedRows(changed))
    }
}
