// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, PoisonError};

use audit_application::common::errors::AuditError;
use audit_application::common::interfaces::ActionLog;
use audit_domain::{ActionEntry, ActionKind, ActionRecord, ActionResult};
use kernel::{Actor, AgentId, ScheduleId, Timestamp};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, Row, params};

const USER_ACTOR: &str = "user";
const OFFICE_ACTOR: &str = "office";
const AGENT_ACTOR_PREFIX: &str = "agent:";
const SCHEDULE_ACTOR_PREFIX: &str = "schedule:";
/// The newest office-level entries one query returns.
const OFFICE_LEVEL_LIMIT: i64 = 500;

/// The action record in the `audit_actions` table. The connection is the one
/// the host app opened on the office database.
#[derive(Clone)]
pub struct ActionRepository {
    connection: Arc<Mutex<Connection>>,
}

struct ActionRow {
    id: i64,
    actor: String,
    target_agent_id: Option<String>,
    action: String,
    result: String,
    at: i64,
    detail: Option<String>,
    actor_label: Option<String>,
}

impl ActionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            actor: row.get(1)?,
            target_agent_id: row.get(2)?,
            action: row.get(3)?,
            result: row.get(4)?,
            at: row.get(5)?,
            detail: row.get(6)?,
            actor_label: row.get(7)?,
        })
    }

    fn into_entry(self) -> Result<ActionEntry, AuditError> {
        Ok(ActionEntry {
            id: self.id,
            record: ActionRecord {
                actor: parse_actor(&self.actor)?,
                target_agent_id: self
                    .target_agent_id
                    .as_deref()
                    .map(|text| text.parse().map_err(|_| corrupt("target agent id", text)))
                    .transpose()?,
                action: self.action.parse::<ActionKind>()?,
                result: ActionResult::from_text(&self.result),
                at: Timestamp::from_unix_millis(self.at),
                detail: self.detail,
                actor_label: self.actor_label,
            },
        })
    }
}

fn corrupt(field: &'static str, text: &str) -> AuditError {
    AuditError::Corrupt(audit_domain::ActionError {
        field,
        text: text.to_owned(),
    })
}

fn actor_text(actor: Actor) -> String {
    match actor {
        Actor::User => USER_ACTOR.to_owned(),
        Actor::Office => OFFICE_ACTOR.to_owned(),
        Actor::Agent(agent_id) => format!("{AGENT_ACTOR_PREFIX}{agent_id}"),
        Actor::Schedule(schedule_id) => format!("{SCHEDULE_ACTOR_PREFIX}{schedule_id}"),
    }
}

fn parse_actor(text: &str) -> Result<Actor, AuditError> {
    match text {
        USER_ACTOR => return Ok(Actor::User),
        OFFICE_ACTOR => return Ok(Actor::Office),
        _ => {}
    }
    if let Some(id) = text.strip_prefix(SCHEDULE_ACTOR_PREFIX) {
        return id
            .parse::<ScheduleId>()
            .map(Actor::Schedule)
            .map_err(|_| corrupt("actor", text));
    }
    text.strip_prefix(AGENT_ACTOR_PREFIX)
        .and_then(|id| id.parse().ok())
        .map(Actor::Agent)
        .ok_or_else(|| corrupt("actor", text))
}

fn storage_failure(error: &rusqlite::Error) -> AuditError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    AuditError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}

impl ActionRepository {
    #[must_use]
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }

    /// Appends the entry on the caller's connection or transaction, so a
    /// caller can write it in one transaction with a change of another
    /// module's table that shares the database (0017/FR-009).
    ///
    /// # Errors
    /// `Storage` when the insert fails.
    pub fn append_in(
        connection: &Connection,
        record: &ActionRecord,
    ) -> Result<ActionEntry, AuditError> {
        connection
            .execute(
                "INSERT INTO audit_actions (actor, target_agent_id, action, result, at, detail, \
                 actor_label) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    actor_text(record.actor),
                    record.target_agent_id.map(|agent_id| agent_id.to_string()),
                    record.action.as_str(),
                    record.result.as_text(),
                    record.at.as_unix_millis(),
                    record.detail.as_deref(),
                    record.actor_label.as_deref(),
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(ActionEntry {
            id: connection.last_insert_rowid(),
            record: record.clone(),
        })
    }

    /// Replaces the words of each stored entry by what `replace` gives for
    /// them, all in one transaction, and says how many entries changed. An
    /// entry keeps its place, time, kind, actor, and target.
    ///
    /// # Errors
    /// `Storage`; then no entry changed.
    pub fn replace_words(&self, replace: &dyn Fn(&str) -> String) -> Result<usize, AuditError> {
        replace_words(&mut self.connection(), replace).map_err(|error| storage_failure(&error))
    }

    /// The id of the newest accepted action of these kinds on the agent.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn newest_of(
        &self,
        agent_id: AgentId,
        actions: &[ActionKind],
    ) -> Result<Option<i64>, AuditError> {
        let connection = self.connection();
        let read = || {
            let mut statement = connection.prepare(
                "SELECT MAX(id) FROM audit_actions \
                 WHERE target_agent_id = ?1 AND action = ?2 AND result = ?3",
            )?;
            let mut newest = None;
            for action in actions {
                let found: Option<i64> = statement.query_row(
                    params![
                        agent_id.to_string(),
                        action.as_str(),
                        ActionResult::Ok.as_text()
                    ],
                    |row| row.get(0),
                )?;
                newest = newest.max(found);
            }
            Ok(newest)
        };
        read().map_err(|error| storage_failure(&error))
    }

    /// Whether an accepted action of this kind that the agent did after the
    /// entry with this id, on whatever agent, has such a detail.
    ///
    /// # Errors
    /// `Storage` when the read fails.
    pub fn has_detail_by_after(
        &self,
        agent_id: AgentId,
        action: ActionKind,
        after: i64,
        is_sought: impl Fn(&str) -> bool,
    ) -> Result<bool, AuditError> {
        let connection = self.connection();
        let find = || {
            let mut statement = connection.prepare(
                "SELECT detail FROM audit_actions WHERE id > ?1 AND actor = ?2 \
                 AND action = ?3 AND result = ?4 AND detail IS NOT NULL ORDER BY id DESC",
            )?;
            let mut rows = statement.query(params![
                after,
                actor_text(Actor::Agent(agent_id)),
                action.as_str(),
                ActionResult::Ok.as_text()
            ])?;
            while let Some(row) = rows.next()? {
                if is_sought(&row.get::<_, String>(0)?) {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        find().map_err(|error| storage_failure(&error))
    }

    fn connection(&self) -> std::sync::MutexGuard<'_, Connection> {
        // A panic in another call leaves SQLite consistent, so a poisoned
        // lock is safe to reuse.
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// The words of an entry, which can come from an agent or the person.
#[derive(PartialEq)]
struct StoredWords {
    id: i64,
    result: String,
    detail: Option<String>,
    actor_label: Option<String>,
}

impl StoredWords {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            result: row.get(1)?,
            detail: row.get(2)?,
            actor_label: row.get(3)?,
        })
    }

    fn replaced(&self, replace: &dyn Fn(&str) -> String) -> Self {
        Self {
            id: self.id,
            result: replace(&self.result),
            detail: self.detail.as_deref().map(replace),
            actor_label: self.actor_label.as_deref().map(replace),
        }
    }
}

fn replace_words(
    connection: &mut Connection,
    replace: &dyn Fn(&str) -> String,
) -> rusqlite::Result<usize> {
    let transaction = connection.transaction()?;
    let changed = {
        let mut select = transaction
            .prepare("SELECT id, result, detail, actor_label FROM audit_actions ORDER BY id")?;
        let mut changed = Vec::new();
        for stored in select.query_map([], StoredWords::read)? {
            let stored = stored?;
            let replaced = stored.replaced(replace);
            if replaced != stored {
                changed.push(replaced);
            }
        }
        changed
    };
    for words in &changed {
        transaction.execute(
            "UPDATE audit_actions SET result = ?2, detail = ?3, actor_label = ?4 WHERE id = ?1",
            params![words.id, words.result, words.detail, words.actor_label],
        )?;
    }
    transaction.commit()?;
    Ok(changed.len())
}

impl ActionLog for ActionRepository {
    fn append(&self, record: &ActionRecord) -> Result<ActionEntry, AuditError> {
        Self::append_in(&self.connection(), record)
    }

    fn list_for_agent(&self, agent_id: AgentId) -> Result<Vec<ActionEntry>, AuditError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(
                "SELECT id, actor, target_agent_id, action, result, at, detail, actor_label \
                 FROM audit_actions \
                 WHERE target_agent_id = ?1 ORDER BY id",
            )
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([agent_id.to_string()], ActionRow::read)
            .map_err(|error| storage_failure(&error))?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(ActionRow::into_entry).collect()
    }

    fn list_office_level(&self) -> Result<Vec<ActionEntry>, AuditError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(
                "SELECT id, actor, target_agent_id, action, result, at, detail, actor_label \
                 FROM audit_actions \
                 WHERE target_agent_id IS NULL ORDER BY id DESC LIMIT ?1",
            )
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([OFFICE_LEVEL_LIMIT], ActionRow::read)
            .map_err(|error| storage_failure(&error))?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(ActionRow::into_entry).collect()
    }
}

#[cfg(test)]
#[path = "action_repository.tests.rs"]
mod tests;
