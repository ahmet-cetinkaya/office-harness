// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::PathBuf;

use agent_domain::entities::Session;
use agent_domain::value_objects::{ExitResult, SessionId, TaskSessionId};
use kernel::{AgentId, Timestamp};
use rusqlite::{OptionalExtension, Row, params};

use super::session_process_repository::{delete_ended_rows_of_lost_sessions, delete_session_rows};
use crate::persistence::additions_document::AdditionsDocument;
use crate::persistence::{PersistenceError, SharedConnection};

const SELECT_SESSION: &str = "SELECT id, agent_id, cli_session_id, continued_from, \
                              additions_snapshot, started_at, ended_at, exit_result, \
                              program, folder, task_session_id FROM agent_sessions";

pub struct SessionRepository {
    connection: SharedConnection,
}

struct SessionRow {
    id: String,
    agent_id: String,
    cli_session_id: Option<String>,
    continued_from: Option<String>,
    additions_snapshot: String,
    started_at: i64,
    ended_at: Option<i64>,
    exit_result: Option<String>,
    program: Option<String>,
    folder: Option<String>,
    task_session_id: Option<String>,
}

impl SessionRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            agent_id: row.get(1)?,
            cli_session_id: row.get(2)?,
            continued_from: row.get(3)?,
            additions_snapshot: row.get(4)?,
            started_at: row.get(5)?,
            ended_at: row.get(6)?,
            exit_result: row.get(7)?,
            program: row.get(8)?,
            folder: row.get(9)?,
            task_session_id: row.get(10)?,
        })
    }

    fn into_session(self) -> Result<Session, PersistenceError> {
        Ok(Session {
            id: self.id.parse()?,
            agent_id: self.agent_id.parse()?,
            cli_session_id: self.cli_session_id,
            continued_from: self.continued_from.map(|id| id.parse()).transpose()?,
            additions_snapshot: AdditionsDocument::parse(&self.additions_snapshot)?,
            started_at: Timestamp::from_unix_millis(self.started_at),
            ended_at: self.ended_at.map(Timestamp::from_unix_millis),
            exit_result: self.exit_result.map(|text| text.parse()).transpose()?,
            program: self.program,
            folder: self.folder.map(PathBuf::from),
            task_session_id: self.task_session_id.map(|id| id.parse()).transpose()?,
        })
    }
}

impl SessionRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// # Errors
    /// A storage failure, which includes an agent that does not exist.
    pub fn insert(&self, session: &Session) -> Result<(), PersistenceError> {
        let snapshot = AdditionsDocument::text_of(&session.additions_snapshot)?;
        self.connection.with(|connection| {
            // One transaction, so a new session never shows without the removal
            // of the ended identities of the agent's earlier `lost` sessions
            // (0023/FR-001).
            let transaction = connection.transaction()?;
            delete_ended_rows_of_lost_sessions(&transaction, session.agent_id)?;
            // A run that continues another holds the same session, so it has
            // the same name, taken here so no rename falls in between (0102).
            transaction.execute(
                "INSERT INTO agent_sessions (id, agent_id, cli_session_id, continued_from, \
                 additions_snapshot, started_at, ended_at, exit_result, program, folder, \
                 task_session_id, name, name_in_cli, named_by_person) \
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, earlier.name, \
                 IFNULL(earlier.name_in_cli, 0), IFNULL(earlier.named_by_person, 0) \
                 FROM (SELECT 1) LEFT JOIN agent_sessions AS earlier ON earlier.id = ?4",
                params![
                    session.id.to_string(),
                    session.agent_id.to_string(),
                    session.cli_session_id,
                    session.continued_from.map(|id| id.to_string()),
                    snapshot,
                    session.started_at.as_unix_millis(),
                    session.ended_at.map(Timestamp::as_unix_millis),
                    session.exit_result.as_ref().map(ToString::to_string),
                    session.program.as_deref(),
                    session
                        .folder
                        .as_ref()
                        .map(|folder| folder.to_string_lossy()),
                    session.task_session_id.map(|id| id.to_string()),
                ],
            )?;
            transaction.commit()?;
            Ok(())
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn find(&self, id: SessionId) -> Result<Option<Session>, PersistenceError> {
        self.connection.with(|connection| {
            let row = connection
                .query_row(
                    &format!("{SELECT_SESSION} WHERE id = ?1"),
                    [id.to_string()],
                    SessionRow::read,
                )
                .optional()?;
            row.map(SessionRow::into_session).transpose()
        })
    }

    /// The agent's sessions, newest first.
    ///
    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn list_for_agent(&self, agent_id: AgentId) -> Result<Vec<Session>, PersistenceError> {
        self.connection.with(|connection| {
            let mut statement = connection.prepare(&format!(
                "{SELECT_SESSION} WHERE agent_id = ?1 ORDER BY started_at DESC, rowid DESC"
            ))?;
            let rows = statement
                .query_map([agent_id.to_string()], SessionRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter().map(SessionRow::into_session).collect()
        })
    }

    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn latest_for_agent(&self, agent_id: AgentId) -> Result<Option<Session>, PersistenceError> {
        self.connection.with(|connection| {
            let row = connection
                .query_row(
                    &format!(
                        "{SELECT_SESSION} WHERE agent_id = ?1 \
                         ORDER BY started_at DESC, rowid DESC LIMIT 1"
                    ),
                    [agent_id.to_string()],
                    SessionRow::read,
                )
                .optional()?;
            row.map(SessionRow::into_session).transpose()
        })
    }

    /// The first stored session of the chain of continues that ends at `id`,
    /// in one query (0055 D2).
    ///
    /// # Errors
    /// `NotFound` when no session has the id.
    pub fn root_of(&self, id: SessionId) -> Result<SessionId, PersistenceError> {
        self.connection.with(|connection| {
            let root: Option<String> = connection
                .query_row(
                    "WITH RECURSIVE chain(id, continued_from, depth) AS ( \
                         SELECT id, continued_from, 0 FROM agent_sessions WHERE id = ?1 \
                         UNION ALL \
                         SELECT earlier.id, earlier.continued_from, chain.depth + 1 \
                         FROM agent_sessions AS earlier \
                         JOIN chain ON earlier.id = chain.continued_from \
                     ) \
                     SELECT id FROM chain ORDER BY depth DESC LIMIT 1",
                    [id.to_string()],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(root) = root else {
                return Err(PersistenceError::NotFound {
                    what: format!("session {id}"),
                });
            };
            Ok(root.parse()?)
        })
    }

    /// # Errors
    /// `NotFound` when no session has the id.
    pub fn set_cli_session_id(
        &self,
        id: SessionId,
        cli_session_id: &str,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_sessions SET cli_session_id = ?2 WHERE id = ?1",
                params![id.to_string(), cli_session_id],
            )?;
            if changed == 0 {
                return Err(PersistenceError::NotFound {
                    what: format!("session {id}"),
                });
            }
            Ok(())
        })
    }

    /// Whether any stored session of any agent has this CLI session id.
    ///
    /// # Errors
    /// A storage failure.
    pub fn cli_session_id_exists(&self, cli_session_id: &str) -> Result<bool, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM agent_sessions WHERE cli_session_id = ?1)",
                [cli_session_id],
                |row| row.get(0),
            )?)
        })
    }

    /// Links the session to the task session it holds.
    ///
    /// # Errors
    /// `NotFound` when the session does not exist; a storage failure.
    pub fn set_task_session_id(
        &self,
        id: SessionId,
        task_session_id: TaskSessionId,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            let changed = connection.execute(
                "UPDATE agent_sessions SET task_session_id = ?2 WHERE id = ?1",
                params![id.to_string(), task_session_id.to_string()],
            )?;
            if changed == 0 {
                return Err(PersistenceError::NotFound {
                    what: format!("session {id}"),
                });
            }
            Ok(())
        })
    }

    /// The sessions that have not ended.
    ///
    /// # Errors
    /// A storage failure or a stored row that the domain rejects.
    pub fn running(&self) -> Result<Vec<Session>, PersistenceError> {
        self.connection.with(|connection| {
            let mut statement = connection.prepare(&format!(
                "{SELECT_SESSION} WHERE ended_at IS NULL ORDER BY started_at, rowid"
            ))?;
            let rows = statement
                .query_map([], SessionRow::read)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            rows.into_iter().map(SessionRow::into_session).collect()
        })
    }

    /// Ends the agent's running session, if it has one.
    ///
    /// # Errors
    /// A storage failure.
    pub fn end_running(
        &self,
        agent_id: AgentId,
        result: &ExitResult,
        at: Timestamp,
    ) -> Result<bool, PersistenceError> {
        self.connection.with(|connection| {
            // One transaction, so a stored identity never outlives the session
            // that ended, and no command line of it stays (0017/FR-008, 0023).
            let transaction = connection.transaction()?;
            for session_id in running_session_ids(&transaction, agent_id)? {
                delete_session_rows(&transaction, &session_id)?;
            }
            let changed = transaction.execute(
                "UPDATE agent_sessions SET ended_at = ?2, exit_result = ?3 \
                 WHERE agent_id = ?1 AND ended_at IS NULL",
                params![
                    agent_id.to_string(),
                    at.as_unix_millis(),
                    result.to_string()
                ],
            )?;
            transaction.commit()?;
            Ok(changed > 0)
        })
    }

    /// Ends every session that still runs as `lost` and returns how many
    /// changed. The server calls it once at start. A session that is still
    /// open then was not ended by a clean stop, so its CLI may still run
    /// (0013 FR-008); a clean stop ends its sessions as `interrupted` before.
    ///
    /// # Errors
    /// A storage failure.
    pub fn mark_running_as_interrupted(&self, at: Timestamp) -> Result<usize, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection.execute(
                "UPDATE agent_sessions SET ended_at = ?1, exit_result = ?2 \
                 WHERE ended_at IS NULL",
                params![at.as_unix_millis(), ExitResult::Lost.to_string()],
            )?)
        })
    }
}

fn running_session_ids(
    connection: &rusqlite::Connection,
    agent_id: AgentId,
) -> rusqlite::Result<Vec<String>> {
    connection
        .prepare("SELECT id FROM agent_sessions WHERE agent_id = ?1 AND ended_at IS NULL")?
        .query_map([agent_id.to_string()], |row| row.get(0))?
        .collect()
}
