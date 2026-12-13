// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use compaction_application::common::errors::CompactionApplicationError;
use compaction_application::common::interfaces::CompactionStore;
use compaction_application::common::models::{NewRun, Run, StoredRule};
use compaction_domain::{DailyTime, Rule, RunActor, RunResult, ShareLevel, Trigger};
use kernel::{AgentId, Timestamp};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, params};

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

const SELECT_RUN: &str = "SELECT id, agent_id, \"trigger\", actor, level, session_run, \
     share_before, asked_at, submitted_at, session_reports, result, reason, share_after, \
     ended_at FROM compaction_runs";

fn corrupt(field: &'static str, text: &str) -> CompactionApplicationError {
    CompactionApplicationError::Storage {
        message: format!("stored data is invalid, {field}: {text}"),
        is_disk_failure: false,
    }
}

fn storage_failure(error: &rusqlite::Error) -> CompactionApplicationError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    CompactionApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}

fn limit_of(count: usize) -> i64 {
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// The share level, the daily minute, the blocked reason, and the change time
/// of a rule as stored.
type RuleColumns = (Option<i64>, Option<i64>, Option<String>, i64);

/// The columns of one run as stored, before they are checked.
struct RunRow {
    id: i64,
    agent_id: String,
    trigger: String,
    actor: String,
    level: Option<i64>,
    session_run: Option<String>,
    share_before: Option<i64>,
    asked_at: i64,
    submitted_at: Option<i64>,
    session_reports: Option<i64>,
    result: Option<String>,
    reason: Option<String>,
    share_after: Option<i64>,
    ended_at: Option<i64>,
}

fn percent_of(
    field: &'static str,
    value: Option<i64>,
) -> Result<Option<u8>, CompactionApplicationError> {
    value
        .map(|stored| u8::try_from(stored).map_err(|_| corrupt(field, &stored.to_string())))
        .transpose()
}

impl RunRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            agent_id: row.get(1)?,
            trigger: row.get(2)?,
            actor: row.get(3)?,
            level: row.get(4)?,
            session_run: row.get(5)?,
            share_before: row.get(6)?,
            asked_at: row.get(7)?,
            submitted_at: row.get(8)?,
            session_reports: row.get(9)?,
            result: row.get(10)?,
            reason: row.get(11)?,
            share_after: row.get(12)?,
            ended_at: row.get(13)?,
        })
    }

    fn into_run(self) -> Result<Run, CompactionApplicationError> {
        let level = percent_of("level", self.level)?
            .map(|percent| {
                ShareLevel::new(percent).map_err(|error| corrupt("level", &error.to_string()))
            })
            .transpose()?;
        Ok(Run {
            id: self.id,
            agent_id: AgentId::from_uuid_text(&self.agent_id)
                .ok_or_else(|| corrupt("agent id", &self.agent_id))?,
            trigger: Trigger::from_stored(&self.trigger)
                .ok_or_else(|| corrupt("trigger", &self.trigger))?,
            actor: RunActor::from_stored(&self.actor)
                .ok_or_else(|| corrupt("actor", &self.actor))?,
            level,
            session_run: self.session_run,
            share_before: percent_of("share before", self.share_before)?,
            asked_at: Timestamp::from_unix_millis(self.asked_at),
            submitted_at: self.submitted_at.map(Timestamp::from_unix_millis),
            session_reports: self.session_reports.map(|stored| stored != 0),
            result: self
                .result
                .map(|text| RunResult::from_stored(&text).ok_or_else(|| corrupt("result", &text)))
                .transpose()?,
            reason: self.reason,
            share_after: percent_of("share after", self.share_after)?,
            ended_at: self.ended_at.map(Timestamp::from_unix_millis),
        })
    }
}

/// The rules and runs in the `compaction_rules` and `compaction_runs` tables.
#[derive(Clone)]
pub struct CompactionRepository {
    connection: SharedHandle,
}

impl CompactionRepository {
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

    fn select_runs(
        &self,
        condition: &str,
        parameters: &[&dyn rusqlite::ToSql],
    ) -> Result<Vec<Run>, CompactionApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&format!("{SELECT_RUN} {condition}"))
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map(parameters, RunRow::read)
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(RunRow::into_run).collect()
    }

    fn execute(
        &self,
        sql: &str,
        parameters: &[&dyn rusqlite::ToSql],
    ) -> Result<usize, CompactionApplicationError> {
        self.connection()
            .execute(sql, parameters)
            .map_err(|error| storage_failure(&error))
    }
}

impl CompactionStore for CompactionRepository {
    fn rule(&self, agent: &AgentId) -> Result<Option<StoredRule>, CompactionApplicationError> {
        let row: Option<RuleColumns> = self
            .connection()
            .query_row(
                "SELECT share_level, daily_minute, share_blocked, updated_at \
                 FROM compaction_rules WHERE agent_id = ?1",
                params![agent.as_uuid_text()],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(|error| storage_failure(&error))?;
        let Some((share_level, daily_minute, share_blocked, updated_at)) = row else {
            return Ok(None);
        };
        let share_level = percent_of("share level", share_level)?
            .map(|percent| {
                ShareLevel::new(percent).map_err(|error| corrupt("share level", &error.to_string()))
            })
            .transpose()?;
        let daily_time = daily_minute
            .map(|minute| {
                u16::try_from(minute)
                    .ok()
                    .and_then(|minutes| DailyTime::from_minutes(minutes).ok())
                    .ok_or_else(|| corrupt("daily minute", &minute.to_string()))
            })
            .transpose()?;
        Ok(Some(StoredRule {
            rule: Rule {
                share_level,
                daily_time,
            },
            share_blocked,
            updated_at: Timestamp::from_unix_millis(updated_at),
        }))
    }

    fn save_rule(
        &self,
        agent: &AgentId,
        share_level: Option<ShareLevel>,
        daily_time: Option<DailyTime>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError> {
        self.execute(
            "INSERT INTO compaction_rules (agent_id, share_level, daily_minute, updated_at) \
             VALUES (?1, ?2, ?3, ?4) ON CONFLICT (agent_id) DO UPDATE SET \
             share_level = excluded.share_level, daily_minute = excluded.daily_minute, \
             updated_at = excluded.updated_at",
            params![
                agent.as_uuid_text(),
                share_level.map(ShareLevel::percent),
                daily_time.map(DailyTime::minutes),
                at.as_unix_millis(),
            ],
        )
        .map(drop)
    }

    fn set_share_blocked(
        &self,
        agent: &AgentId,
        code: Option<&str>,
        at: Timestamp,
    ) -> Result<(), CompactionApplicationError> {
        self.execute(
            "INSERT INTO compaction_rules (agent_id, share_blocked, updated_at) \
             VALUES (?1, ?2, ?3) ON CONFLICT (agent_id) DO UPDATE SET \
             share_blocked = excluded.share_blocked, updated_at = excluded.updated_at",
            params![agent.as_uuid_text(), code, at.as_unix_millis()],
        )
        .map(drop)
    }

    fn insert_run(&self, run: &NewRun) -> Result<i64, CompactionApplicationError> {
        let connection = self.connection();
        connection
            .execute(
                "INSERT INTO compaction_runs (agent_id, \"trigger\", actor, level, session_run, \
                 share_before, asked_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    run.agent_id.as_uuid_text(),
                    run.trigger.as_stored(),
                    run.actor.as_stored(),
                    run.level.map(ShareLevel::percent),
                    run.session_run,
                    run.share_before,
                    run.asked_at.as_unix_millis(),
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(connection.last_insert_rowid())
    }

    fn submit_run(
        &self,
        id: i64,
        at: Timestamp,
        session_reports: bool,
    ) -> Result<(), CompactionApplicationError> {
        self.execute(
            "UPDATE compaction_runs SET submitted_at = ?1, session_reports = ?2 WHERE id = ?3",
            params![at.as_unix_millis(), session_reports, id],
        )
        .map(drop)
    }

    fn end_run(
        &self,
        id: i64,
        result: RunResult,
        reason: Option<&str>,
        at: Timestamp,
    ) -> Result<bool, CompactionApplicationError> {
        self.execute(
            "UPDATE compaction_runs SET result = ?1, reason = ?2, ended_at = ?3 \
             WHERE id = ?4 AND result IS NULL",
            params![result.as_stored(), reason, at.as_unix_millis(), id],
        )
        .map(|changed| changed > 0)
    }

    fn set_share_after(&self, id: i64, share: u8) -> Result<(), CompactionApplicationError> {
        self.execute(
            "UPDATE compaction_runs SET share_after = ?1 WHERE id = ?2",
            params![share, id],
        )
        .map(drop)
    }

    fn runs(&self, agent: &AgentId, limit: usize) -> Result<Vec<Run>, CompactionApplicationError> {
        self.select_runs(
            "WHERE agent_id = ?1 ORDER BY id DESC LIMIT ?2",
            params![agent.as_uuid_text(), limit_of(limit)],
        )
    }

    fn open_runs(&self) -> Result<Vec<Run>, CompactionApplicationError> {
        self.select_runs("WHERE result IS NULL ORDER BY id", &[])
    }

    fn prune(&self, agent: &AgentId, keep: usize) -> Result<(), CompactionApplicationError> {
        self.execute(
            "DELETE FROM compaction_runs WHERE agent_id = ?1 AND result IS NOT NULL \
             AND id NOT IN (SELECT id FROM compaction_runs \
                 WHERE agent_id = ?1 AND result IS NOT NULL ORDER BY id DESC LIMIT ?2) \
             AND id IS NOT (SELECT MAX(id) FROM compaction_runs \
                 WHERE agent_id = ?1 AND result IN ('done', 'sent'))",
            params![agent.as_uuid_text(), limit_of(keep)],
        )
        .map(drop)
    }

    fn remove_agent(&self, agent: &AgentId) -> Result<(), CompactionApplicationError> {
        let mut connection = self.connection();
        let transaction = connection
            .transaction()
            .map_err(|error| storage_failure(&error))?;
        let agent_id = agent.as_uuid_text();
        for sql in [
            "DELETE FROM compaction_runs WHERE agent_id = ?1",
            "DELETE FROM compaction_rules WHERE agent_id = ?1",
        ] {
            transaction
                .execute(sql, params![agent_id])
                .map_err(|error| storage_failure(&error))?;
        }
        transaction
            .commit()
            .map_err(|error| storage_failure(&error))
    }
}

#[cfg(test)]
#[path = "compaction_repository.tests.rs"]
mod tests;
