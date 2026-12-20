// SPDX-License-Identifier: AGPL-3.0-or-later

use agent_application::common::models::{
    ProcessKind, SessionProcess, StoredProcess, SweepOutcome, SweepSummary,
};
use agent_domain::value_objects::{ExitResult, SessionId};
use kernel::AgentId;
use rusqlite::types::Type;
use rusqlite::{Connection, Row, params};

use crate::persistence::{PersistenceError, SharedConnection};

const SELECT_PROCESS: &str = "SELECT id, session_id, pid, started_at, command_hash, \
                              command_display, boot, kind FROM agent_session_processes";

const KIND_CLI: &str = "cli";
const KIND_HELPER: &str = "helper";

/// A session that started after `earlier` for the same agent, in the order
/// that `SessionRepository::latest_for_agent` uses.
const LATER_SESSION_OF_SAME_AGENT: &str = "SELECT 1 FROM agent_sessions later \
     WHERE later.agent_id = earlier.agent_id \
     AND (later.started_at > earlier.started_at \
          OR (later.started_at = earlier.started_at AND later.rowid > earlier.rowid))";

/// The stored identities of the processes of sessions (0017).
pub struct SessionProcessRepository {
    connection: SharedConnection,
}

impl SessionProcessRepository {
    #[must_use]
    pub fn new(connection: SharedConnection) -> Self {
        Self { connection }
    }

    /// Stores the process as open, unless the session already holds a row for
    /// this process id and start time or has ended. Returns whether a row was
    /// stored.
    ///
    /// # Errors
    /// A storage failure, or a start time that does not fit the database.
    pub fn insert_open(
        &self,
        session_id: SessionId,
        kind: ProcessKind,
        process: &SessionProcess,
    ) -> Result<bool, PersistenceError> {
        let started_at = integer_of(process.started_at)?;
        self.connection.with(|connection| {
            let inserted = connection.execute(
                // The WHERE clause also settles SQLite's parse of an upsert
                // after a SELECT, and keeps a session that just ended from
                // getting an open row.
                "INSERT INTO agent_session_processes \
                 (session_id, pid, started_at, command_hash, command_display, boot, kind, state) \
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, 'open' \
                 WHERE EXISTS (SELECT 1 FROM agent_sessions WHERE id = ?1 AND ended_at IS NULL) \
                 ON CONFLICT (session_id, pid, started_at) DO NOTHING",
                params![
                    session_id.to_string(),
                    process.pid,
                    started_at,
                    process.command_hash.as_slice(),
                    process.command_display,
                    process.boot,
                    kind_text(kind),
                ],
            )?;
            Ok(inserted > 0)
        })
    }

    /// The open rows of one session.
    ///
    /// # Errors
    /// A storage failure or a stored row that does not read back.
    pub fn open_for_session(
        &self,
        session_id: SessionId,
    ) -> Result<Vec<StoredProcess>, PersistenceError> {
        self.connection.with(|connection| {
            open_rows(
                connection,
                "WHERE state = 'open' AND session_id = ?1 ORDER BY id",
                &session_id.to_string(),
            )
        })
    }

    /// The open rows of every session that ended as `lost`: the processes
    /// that an unclean stop may have left running.
    ///
    /// # Errors
    /// A storage failure or a stored row that does not read back.
    pub fn open_for_lost_sessions(&self) -> Result<Vec<StoredProcess>, PersistenceError> {
        self.connection.with(|connection| {
            open_rows(
                connection,
                "WHERE state = 'open' AND session_id IN \
                 (SELECT id FROM agent_sessions WHERE exit_result = ?1) ORDER BY id",
                &ExitResult::Lost.to_string(),
            )
        })
    }

    /// Replaces the command line of a row, which stays open.
    ///
    /// # Errors
    /// A storage failure.
    pub fn update_command(
        &self,
        id: i64,
        process: &SessionProcess,
    ) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                "UPDATE agent_session_processes SET command_hash = ?2, command_display = ?3 \
                 WHERE id = ?1",
                params![id, process.command_hash.as_slice(), process.command_display],
            )?;
            Ok(())
        })
    }

    /// Points a CLI row at another process, which stays open.
    ///
    /// # Errors
    /// A storage failure, or a start time that does not fit the database.
    pub fn replace_cli(&self, id: i64, process: &SessionProcess) -> Result<(), PersistenceError> {
        let started_at = integer_of(process.started_at)?;
        self.connection.with(|connection| {
            connection.execute(
                "UPDATE agent_session_processes SET pid = ?2, started_at = ?3, \
                 command_hash = ?4, command_display = ?5, boot = ?6 \
                 WHERE id = ?1 AND kind = ?7",
                params![
                    id,
                    process.pid,
                    started_at,
                    process.command_hash.as_slice(),
                    process.command_display,
                    process.boot,
                    KIND_CLI,
                ],
            )?;
            Ok(())
        })
    }

    /// Deletes a helper row. A CLI row stays for the end of its session.
    ///
    /// # Errors
    /// A storage failure.
    pub fn drop_helper(&self, id: i64) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                "DELETE FROM agent_session_processes WHERE id = ?1 AND kind = ?2",
                params![id, KIND_HELPER],
            )?;
            Ok(())
        })
    }

    /// Marks one row as ended, so no later sweep ends or records it.
    ///
    /// # Errors
    /// A storage failure.
    pub fn end_one(&self, id: i64, outcome: SweepOutcome) -> Result<(), PersistenceError> {
        self.connection
            .with(|connection| Self::end_one_in(connection, id, outcome))
    }

    /// Marks one row as ended with the sweep result, on the caller's
    /// connection or transaction, so the sweep can write it in one
    /// transaction with its action record entry (0017/FR-009).
    ///
    /// # Errors
    /// A storage failure.
    pub fn end_one_in(
        connection: &Connection,
        id: i64,
        outcome: SweepOutcome,
    ) -> Result<(), PersistenceError> {
        connection.execute(
            "UPDATE agent_session_processes SET state = 'ended', sweep_outcome = ?2 \
             WHERE id = ?1",
            params![id, outcome_text(outcome)],
        )?;
        Ok(())
    }

    /// What the sweep found for the processes of one session.
    ///
    /// # Errors
    /// A storage failure.
    pub fn sweep_summary(&self, session_id: SessionId) -> Result<SweepSummary, PersistenceError> {
        self.connection.with(|connection| {
            let counts = |outcome: SweepOutcome| {
                format!(
                    "COALESCE(SUM(sweep_outcome = '{}'), 0)",
                    outcome_text(outcome)
                )
            };
            let query = format!(
                "SELECT {}, {}, {}, {}, COALESCE(SUM(state = 'open'), 0), \
                 COALESCE(SUM(kind = '{KIND_CLI}'), 0), \
                 COALESCE((SELECT helpers_capped FROM agent_sessions WHERE id = ?1), 0) \
                 FROM agent_session_processes WHERE session_id = ?1",
                counts(SweepOutcome::Ended),
                counts(SweepOutcome::CouldNotEnd),
                counts(SweepOutcome::NotReadable),
                counts(SweepOutcome::BootTimeChanged),
            );
            Ok(
                connection.query_row(&query, [session_id.to_string()], |row| {
                    Ok(SweepSummary {
                        ended: row.get(0)?,
                        could_not_end: row.get(1)?,
                        not_readable: row.get(2)?,
                        boot_time_changed: row.get(3)?,
                        still_open: row.get(4)?,
                        cli_rows: row.get(5)?,
                        helpers_capped: row.get::<_, i64>(6)? != 0,
                    })
                })?,
            )
        })
    }

    /// Deletes every identity that the rules of 0023 no longer keep: all
    /// identities of a session that did not end as `lost`, and the ended
    /// identities of a `lost` session that is not the last session of its
    /// agent. Open identities of a `lost` session stay for the sweep. One
    /// statement, so a stop in the middle leaves the rest for the next start.
    /// Returns how many rows it deleted.
    ///
    /// # Errors
    /// A storage failure.
    pub fn delete_unkept(&self) -> Result<usize, PersistenceError> {
        self.connection.with(|connection| {
            Ok(connection.execute(
                &format!(
                    "DELETE FROM agent_session_processes WHERE session_id IN \
                     (SELECT id FROM agent_sessions \
                      WHERE ended_at IS NOT NULL AND COALESCE(exit_result, '') <> ?1) \
                     OR (state = 'ended' AND session_id IN \
                         (SELECT earlier.id FROM agent_sessions earlier \
                          WHERE earlier.exit_result = ?1 AND EXISTS \
                              ({LATER_SESSION_OF_SAME_AGENT})))"
                ),
                [ExitResult::Lost.to_string()],
            )?)
        })
    }

    /// Marks the session as having left helpers unstored (the helper limit).
    ///
    /// # Errors
    /// A storage failure.
    pub fn mark_helper_limit(&self, session_id: SessionId) -> Result<(), PersistenceError> {
        self.connection.with(|connection| {
            connection.execute(
                "UPDATE agent_sessions SET helpers_capped = 1 WHERE id = ?1",
                [session_id.to_string()],
            )?;
            Ok(())
        })
    }
}

/// Deletes every row of the session. A session end calls it in the same
/// transaction that ends the session row, so no command line of the session
/// stays (0017/FR-008 as changed by 0023).
pub(super) fn delete_session_rows(
    connection: &Connection,
    session_id: &str,
) -> rusqlite::Result<usize> {
    connection.execute(
        "DELETE FROM agent_session_processes WHERE session_id = ?1",
        [session_id],
    )
}

/// Deletes the ended rows of the agent's earlier `lost` sessions. Their open
/// rows stay for the next sweep (0023/FR-001, FR-003).
pub(super) fn delete_ended_rows_of_lost_sessions(
    connection: &Connection,
    agent_id: AgentId,
) -> rusqlite::Result<usize> {
    connection.execute(
        "DELETE FROM agent_session_processes WHERE state = 'ended' AND session_id IN \
         (SELECT id FROM agent_sessions WHERE agent_id = ?1 AND exit_result = ?2)",
        params![agent_id.to_string(), ExitResult::Lost.to_string()],
    )
}

fn open_rows(
    connection: &Connection,
    condition: &str,
    parameter: &str,
) -> Result<Vec<StoredProcess>, PersistenceError> {
    let mut statement = connection.prepare(&format!("{SELECT_PROCESS} {condition}"))?;
    let rows = statement
        .query_map([parameter], read_row)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter().map(StoredRow::into_stored).collect()
}

struct StoredRow {
    id: i64,
    session_id: String,
    kind: ProcessKind,
    process: SessionProcess,
}

impl StoredRow {
    fn into_stored(self) -> Result<StoredProcess, PersistenceError> {
        Ok(StoredProcess {
            id: self.id,
            session_id: self.session_id.parse()?,
            kind: self.kind,
            process: self.process,
        })
    }
}

fn read_row(row: &Row<'_>) -> rusqlite::Result<StoredRow> {
    let command_hash: Vec<u8> = row.get(4)?;
    let kind: String = row.get(7)?;
    Ok(StoredRow {
        id: row.get(0)?,
        session_id: row.get(1)?,
        kind: kind_of(&kind).ok_or_else(|| invalid_column(7, Type::Text, "process kind"))?,
        process: SessionProcess {
            pid: row.get(2)?,
            started_at: u64::try_from(row.get::<_, i64>(3)?)
                .map_err(|_| invalid_column(3, Type::Integer, "start time"))?,
            command_hash: command_hash
                .try_into()
                .map_err(|_| invalid_column(4, Type::Blob, "command hash"))?,
            command_display: row.get(5)?,
            boot: row.get(6)?,
        },
    })
}

fn invalid_column(index: usize, kind: Type, what: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(index, kind, format!("invalid {what}").into())
}

fn integer_of(started_at: u64) -> Result<i64, PersistenceError> {
    i64::try_from(started_at).map_err(|error| {
        PersistenceError::Storage(rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
    })
}

const fn outcome_text(outcome: SweepOutcome) -> &'static str {
    match outcome {
        SweepOutcome::Ended => "ended",
        SweepOutcome::CouldNotEnd => "could_not_end",
        SweepOutcome::NotReadable => "not_readable",
        SweepOutcome::BootTimeChanged => "boot_time_changed",
        SweepOutcome::Left => "left",
    }
}

fn kind_text(kind: ProcessKind) -> &'static str {
    match kind {
        ProcessKind::Cli => KIND_CLI,
        ProcessKind::Helper => KIND_HELPER,
    }
}

fn kind_of(text: &str) -> Option<ProcessKind> {
    match text {
        KIND_CLI => Some(ProcessKind::Cli),
        KIND_HELPER => Some(ProcessKind::Helper),
        _ => None,
    }
}
