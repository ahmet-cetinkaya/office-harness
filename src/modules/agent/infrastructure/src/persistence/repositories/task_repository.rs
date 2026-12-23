// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_domain::entities::{DeliveryEnd, Task, TaskDelivery, TaskSession};
use agent_domain::value_objects::{TaskDeliveryId, TaskSessionId};
use kernel::{AgentId, Timestamp};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::persistence::{PersistenceError, SharedConnection};

/// The prefix of the ids the office gives (0052/FR-001).
const NUMBERED_PREFIX: &str = "T-";
/// The longest task id (0052/FR-001); a next number that would not fit is
/// refused rather than stored.
const TASK_ID_MAX_CHARS: usize = 32;

const SELECT_TASK: &str = "SELECT task_id, name, first_sent_at FROM agent_tasks";
const SELECT_TASK_SESSION: &str = "SELECT id, agent_id, task_id, session_name, name_in_cli, \
                                   cli_session_id, can_reopen, started_at, last_used_at, \
                                   last_text, submitted_at FROM agent_task_sessions";
const SELECT_DELIVERY: &str = "SELECT id, task_id, sender_agent_id, target_agent_id, \
                               task_session_id, accepted_at, ended_at, end_reason \
                               FROM agent_task_deliveries";

/// Tasks, task sessions, and task deliveries (0052 D4).
pub struct TaskRepository {
    connection: SharedConnection,
}

impl TaskRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// A storage failure.
    pub fn find_task(&self, task_id: &str) -> Result<Option<Task>, PersistenceError> {
        self.connection
            .with(|connection| Ok(find_task_in(connection, task_id)?))
    }

    /// # Errors
    /// A storage failure.
    pub fn insert_or_find_task(
        &self,
        task_id: &str,
        name: &str,
        at: Timestamp,
    ) -> Result<Task, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            transaction.execute(
                "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES (?1, ?2, ?3) \
                 ON CONFLICT (task_id) DO NOTHING",
                params![task_id, name, at.as_unix_millis()],
            )?;
            let task =
                find_task_in(&transaction, task_id)?.ok_or_else(|| PersistenceError::NotFound {
                    what: format!("task {task_id}"),
                })?;
            transaction.commit()?;
            Ok(task)
        })
    }

    /// # Errors
    /// A storage failure, or `Duplicate` when the next number no longer fits
    /// a task id.
    pub fn insert_numbered_task(
        &self,
        name: &str,
        at: Timestamp,
    ) -> Result<Task, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let task_id = next_numbered_id(&transaction)?;
            transaction.execute(
                "INSERT INTO agent_tasks (task_id, name, first_sent_at) VALUES (?1, ?2, ?3)",
                params![task_id, name, at.as_unix_millis()],
            )?;
            transaction.commit()?;
            Ok(Task {
                task_id,
                name: name.to_owned(),
                first_sent_at: at,
            })
        })
    }

    /// # Errors
    /// `Duplicate` for a second task session that can be reopened for the
    /// same agent and task; a storage failure, which includes an unknown task
    /// or agent.
    pub fn insert_task_session(&self, session: &TaskSession) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection
                .execute(
                    &format!(
                        "INSERT INTO agent_task_sessions (id, agent_id, task_id, session_name, \
                         name_in_cli, cli_session_id, can_reopen, started_at, last_used_at, \
                         last_text, submitted_at) \
                         VALUES (?1, ?2, {}, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        stored_task_id(3)
                    ),
                    params![
                        session.id.to_string(),
                        session.agent_id.to_string(),
                        session.task_id,
                        session.session_name,
                        session.name_in_cli,
                        session.cli_session_id,
                        session.can_reopen,
                        session.started_at.as_unix_millis(),
                        session.last_used_at.as_unix_millis(),
                        session.last_text,
                        session.submitted_at.map(Timestamp::as_unix_millis),
                    ],
                )
                .map_err(|error| {
                    PersistenceError::from_insert(
                        error,
                        format!(
                            "a task session that can be reopened for task {}",
                            session.task_id
                        ),
                    )
                })?;
            Ok(())
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn find_task_session(
        &self,
        id: TaskSessionId,
    ) -> Result<Option<TaskSession>, PersistenceError> {
        self.connection
            .with(|connection| find_task_session_in(connection, id))
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn reopenable_task_session(
        &self,
        agent_id: AgentId,
        task_id: &str,
    ) -> Result<Option<TaskSession>, PersistenceError> {
        self.connection.with(|connection| {
            let row = connection
                .query_row(
                    &format!(
                        "{SELECT_TASK_SESSION} WHERE agent_id = ?1 AND task_id = ?2 \
                         AND can_reopen = 1"
                    ),
                    params![agent_id.to_string(), task_id],
                    TaskSessionRow::read,
                )
                .optional()?;
            row.map(TaskSessionRow::into_task_session).transpose()
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn task_sessions_of_agent(
        &self,
        agent_id: AgentId,
    ) -> Result<Vec<TaskSession>, PersistenceError> {
        self.connection.with(|connection| {
            let mut statement = connection.prepare(&format!(
                "{SELECT_TASK_SESSION} WHERE agent_id = ?1 ORDER BY started_at DESC, rowid DESC"
            ))?;
            let rows = statement
                .query_map([agent_id.to_string()], TaskSessionRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter()
                .map(TaskSessionRow::into_task_session)
                .collect()
        })
    }

    /// # Errors
    /// `NotFound` when no task session has the id; `Duplicate` when the
    /// change would give the agent a second task session that can be
    /// reopened for the task; a storage failure.
    pub fn update_task_session(&self, session: &TaskSession) -> Result<(), PersistenceError> {
        self.connection
            .with(|connection| update_task_session_in(connection, session))
    }

    /// Reads the task session, applies `change`, and writes it back in one
    /// transaction, so two writers that change different fields never undo
    /// each other's change. Answers the changed task session.
    ///
    /// # Errors
    /// As `update_task_session`.
    pub fn change_task_session(
        &self,
        id: TaskSessionId,
        change: &mut dyn FnMut(&mut TaskSession),
    ) -> Result<TaskSession, PersistenceError> {
        self.connection.with(|connection| {
            let transaction = connection.transaction()?;
            let mut session = find_task_session_in(&transaction, id)?.ok_or_else(|| {
                PersistenceError::NotFound {
                    what: format!("task session {id}"),
                }
            })?;
            change(&mut session);
            update_task_session_in(&transaction, &session)?;
            transaction.commit()?;
            Ok(session)
        })
    }

    /// # Errors
    /// A storage failure, which includes an unknown task, sender, or target.
    pub fn insert_delivery(&self, delivery: &TaskDelivery) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                &format!(
                    "INSERT INTO agent_task_deliveries (id, task_id, sender_agent_id, \
                     target_agent_id, task_session_id, accepted_at, ended_at, end_reason) \
                     VALUES (?1, {}, ?3, ?4, ?5, ?6, ?7, ?8)",
                    stored_task_id(2)
                ),
                params![
                    delivery.id.to_string(),
                    delivery.task_id,
                    delivery.sender_id.to_string(),
                    delivery.target_id.to_string(),
                    delivery.task_session_id.map(|id| id.to_string()),
                    delivery.accepted_at.as_unix_millis(),
                    delivery.ended_at.map(Timestamp::as_unix_millis),
                    delivery.end_reason.map(|reason| reason.to_string()),
                ],
            )?;
            Ok(())
        })
    }

    /// # Errors
    /// `NotFound` when no delivery has the id; a storage failure.
    pub fn set_delivery_session(
        &self,
        id: TaskDeliveryId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_task_deliveries SET task_session_id = ?2 WHERE id = ?1",
                params![id.to_string(), task_session_id.to_string()],
            )?;
            require_one_row(changed, || format!("task delivery {id}"))
        })
    }

    /// # Errors
    /// A storage failure.
    pub fn end_delivery(
        &self,
        id: TaskDeliveryId,
        reason: DeliveryEnd,
        at: Timestamp,
    ) -> Result<bool, PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_task_deliveries SET ended_at = ?2, end_reason = ?3 \
                 WHERE id = ?1 AND ended_at IS NULL",
                params![id.to_string(), at.as_unix_millis(), reason.to_string()],
            )?;
            Ok(changed > 0)
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn open_deliveries(&self) -> Result<Vec<TaskDelivery>, PersistenceError> {
        self.connection.with(|connection| {
            let mut statement = connection.prepare(&format!(
                "{SELECT_DELIVERY} WHERE ended_at IS NULL ORDER BY accepted_at, rowid"
            ))?;
            let rows = statement
                .query_map([], DeliveryRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter().map(DeliveryRow::into_delivery).collect()
        })
    }
}

fn find_task_session_in(
    connection: &Connection,
    id: TaskSessionId,
) -> Result<Option<TaskSession>, PersistenceError> {
    let row = connection
        .query_row(
            &format!("{SELECT_TASK_SESSION} WHERE id = ?1"),
            [id.to_string()],
            TaskSessionRow::read,
        )
        .optional()?;
    row.map(TaskSessionRow::into_task_session).transpose()
}

/// A name that this write replaces is one that the office formed again, so it
/// is no name of the person any more (0102).
fn update_task_session_in(
    connection: &Connection,
    session: &TaskSession,
) -> Result<(), PersistenceError> {
    let changed = connection
        .execute(
            "UPDATE agent_task_sessions SET name_in_cli = ?2, cli_session_id = ?3, \
             can_reopen = ?4, last_used_at = ?5, last_text = ?6, submitted_at = ?7, \
             named_by_person = CASE WHEN session_name = ?8 THEN named_by_person ELSE 0 END, \
             session_name = ?8 WHERE id = ?1",
            params![
                session.id.to_string(),
                session.name_in_cli,
                session.cli_session_id,
                session.can_reopen,
                session.last_used_at.as_unix_millis(),
                session.last_text,
                session.submitted_at.map(Timestamp::as_unix_millis),
                session.session_name,
            ],
        )
        .map_err(|error| {
            PersistenceError::from_insert(
                error,
                format!(
                    "a task session that can be reopened for task {}",
                    session.task_id
                ),
            )
        })?;
    require_one_row(changed, || format!("task session {}", session.id))
}

/// The stored spelling of the task id in parameter `index`, so a row never
/// keeps the caller's case; NULL for an unknown task, which the NOT NULL
/// column refuses.
fn stored_task_id(index: usize) -> String {
    format!("(SELECT task_id FROM agent_tasks WHERE task_id = ?{index})")
}

fn find_task_in(connection: &Connection, task_id: &str) -> rusqlite::Result<Option<Task>> {
    connection
        .query_row(
            &format!("{SELECT_TASK} WHERE task_id = ?1"),
            [task_id],
            |row| {
                Ok(Task {
                    task_id: row.get(0)?,
                    name: row.get(1)?,
                    first_sent_at: Timestamp::from_unix_millis(row.get(2)?),
                })
            },
        )
        .optional()
}

/// `T-<n>` with n one more than the largest number of a stored id of that
/// form, compared ignoring case as the ids are.
fn next_numbered_id(connection: &Connection) -> Result<String, PersistenceError> {
    let mut statement =
        connection.prepare("SELECT task_id FROM agent_tasks WHERE task_id LIKE 'T-%'")?;
    let ids = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let largest = ids.iter().filter_map(|id| number_of(id)).max().unwrap_or(0);
    let next = format!("{NUMBERED_PREFIX}{}", largest.saturating_add(1));
    if next.len() > TASK_ID_MAX_CHARS {
        return Err(PersistenceError::Duplicate {
            what: "the largest task id of the form T-<number>".to_owned(),
        });
    }
    Ok(next)
}

/// The number of an id of the form `T-<digits>` in either case.
fn number_of(task_id: &str) -> Option<u128> {
    let (prefix, digits) = task_id.split_at_checked(NUMBERED_PREFIX.len())?;
    let is_numbered = prefix.eq_ignore_ascii_case(NUMBERED_PREFIX)
        && !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit());
    if !is_numbered {
        return None;
    }
    digits.parse().ok()
}

fn require_one_row(changed: usize, what: impl FnOnce() -> String) -> Result<(), PersistenceError> {
    if changed == 0 {
        return Err(PersistenceError::NotFound { what: what() });
    }
    Ok(())
}

struct TaskSessionRow {
    id: String,
    agent_id: String,
    task_id: String,
    session_name: String,
    name_in_cli: bool,
    cli_session_id: Option<String>,
    can_reopen: bool,
    started_at: i64,
    last_used_at: i64,
    last_text: Option<String>,
    submitted_at: Option<i64>,
}

impl TaskSessionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            agent_id: row.get(1)?,
            task_id: row.get(2)?,
            session_name: row.get(3)?,
            name_in_cli: row.get(4)?,
            cli_session_id: row.get(5)?,
            can_reopen: row.get(6)?,
            started_at: row.get(7)?,
            last_used_at: row.get(8)?,
            last_text: row.get(9)?,
            submitted_at: row.get(10)?,
        })
    }

    fn into_task_session(self) -> Result<TaskSession, PersistenceError> {
        Ok(TaskSession {
            id: self.id.parse()?,
            agent_id: self.agent_id.parse()?,
            task_id: self.task_id,
            session_name: self.session_name,
            name_in_cli: self.name_in_cli,
            cli_session_id: self.cli_session_id,
            can_reopen: self.can_reopen,
            started_at: Timestamp::from_unix_millis(self.started_at),
            last_used_at: Timestamp::from_unix_millis(self.last_used_at),
            last_text: self.last_text,
            submitted_at: self.submitted_at.map(Timestamp::from_unix_millis),
        })
    }
}

struct DeliveryRow {
    id: String,
    task_id: String,
    sender_id: String,
    target_id: String,
    task_session_id: Option<String>,
    accepted_at: i64,
    ended_at: Option<i64>,
    end_reason: Option<String>,
}

impl DeliveryRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            task_id: row.get(1)?,
            sender_id: row.get(2)?,
            target_id: row.get(3)?,
            task_session_id: row.get(4)?,
            accepted_at: row.get(5)?,
            ended_at: row.get(6)?,
            end_reason: row.get(7)?,
        })
    }

    fn into_delivery(self) -> Result<TaskDelivery, PersistenceError> {
        Ok(TaskDelivery {
            id: self.id.parse()?,
            task_id: self.task_id,
            sender_id: self.sender_id.parse()?,
            target_id: self.target_id.parse()?,
            task_session_id: self.task_session_id.map(|id| id.parse()).transpose()?,
            accepted_at: Timestamp::from_unix_millis(self.accepted_at),
            ended_at: self.ended_at.map(Timestamp::from_unix_millis),
            end_reason: self.end_reason.map(|text| text.parse()).transpose()?,
        })
    }
}
