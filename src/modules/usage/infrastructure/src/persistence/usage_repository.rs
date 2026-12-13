// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use usage_application::common::errors::UsageApplicationError;
use usage_application::common::interfaces::UsageStore;
use usage_application::common::models::{
    AgentPeriodUsage, AppliedCalls, DayUsage, HourDelta, PlanId, ReasonRecord, RetentionReport,
    SessionStart,
};
use usage_domain::{NoReading, Period, PlanKey, local_day};

use super::retention;

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

type Stored<T> = Result<T, UsageApplicationError>;

const INSERT_PLAN: &str =
    "INSERT INTO usage_plans (cli, folder) VALUES (?1, ?2) ON CONFLICT (cli, folder) DO NOTHING";
const SELECT_PLAN_ID: &str = "SELECT id FROM usage_plans WHERE cli = ?1 AND folder = ?2";
const INSERT_SESSION: &str = "INSERT INTO usage_sessions \
     (session_id, agent_id, plan_id, started_at, last_at, reason_code, reason_detail) \
     VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)";
const UPSERT_AGENT_PLAN: &str = "INSERT INTO usage_agent_plans (agent_id, plan_id, at) \
     VALUES (?1, ?2, ?3) ON CONFLICT (agent_id) DO UPDATE SET plan_id = ?2, at = ?3";
const SET_HAD_READING: &str = "UPDATE usage_sessions SET had_reading = 1 WHERE session_id = ?1";
const SET_LAST_AT: &str =
    "UPDATE usage_sessions SET last_at = MAX(last_at, ?2) WHERE session_id = ?1";
const END_SESSION: &str = "UPDATE usage_sessions SET ended_at = ?2, last_at = MAX(last_at, ?2) \
     WHERE session_id = ?1";
const END_SESSION_REASON: &str = "UPDATE usage_sessions SET reason_code = ?2, reason_detail = ?3 \
     WHERE session_id = ?1";
/// An addition that passes the largest integer turns into a real number in
/// SQLite; `MIN` with that integer keeps every stored hour an integer.
const UPSERT_HOUR: &str = "INSERT INTO usage_hours (agent_id, plan_id, hour_start, counted, cache_read) \
     VALUES (?1, ?2, ?3, ?4, ?5) ON CONFLICT (agent_id, plan_id, hour_start) DO UPDATE SET \
     counted = MIN(counted + excluded.counted, 9223372036854775807), \
     cache_read = MIN(cache_read + excluded.cache_read, 9223372036854775807)";
const SELECT_PERIOD_SESSIONS: &str = "SELECT s.agent_id, s.session_id, s.ended_at, s.had_reading, \
     s.reason_code, s.reason_detail, p.cli, p.folder \
     FROM usage_sessions s LEFT JOIN usage_plans p ON p.id = s.plan_id \
     WHERE s.ended_at IS NULL OR s.ended_at >= ?1 ORDER BY s.started_at, s.session_id";
const SELECT_SESSION_REASON: &str =
    "SELECT reason_code, reason_detail FROM usage_sessions WHERE session_id = ?1";
/// `SUM` fails on an integer overflow; `TOTAL` adds as real numbers, and the
/// cast turns a sum past the largest integer into that integer.
const SELECT_PERIOD_SUMS: &str = "SELECT agent_id, CAST(TOTAL(counted) AS INTEGER), \
     CAST(TOTAL(cache_read) AS INTEGER) FROM usage_hours WHERE hour_start >= ?1 GROUP BY agent_id";
const SELECT_AGENT_HOURS: &str = "SELECT hour_start, CAST(TOTAL(counted) AS INTEGER), \
     CAST(TOTAL(cache_read) AS INTEGER) \
     FROM usage_hours WHERE agent_id = ?1 AND hour_start >= ?2 \
     GROUP BY hour_start ORDER BY hour_start DESC";
const UPSERT_DELETED_AGENT: &str = "INSERT INTO usage_deleted_agents (agent_id, last_name, deleted_at) \
     VALUES (?1, ?2, ?3) ON CONFLICT (agent_id) DO UPDATE SET last_name = ?2, deleted_at = ?3";
const DELETE_AGENT_PLAN: &str = "DELETE FROM usage_agent_plans WHERE agent_id = ?1";
const SELECT_DELETED_NAMES: &str = "SELECT agent_id, last_name FROM usage_deleted_agents";
const CLOSE_OPEN_SESSIONS: &str =
    "UPDATE usage_sessions SET ended_at = last_at WHERE ended_at IS NULL";
const SELECT_AGENT_PLANS: &str = "SELECT a.agent_id, p.cli, p.folder \
     FROM usage_agent_plans a JOIN usage_plans p ON p.id = a.plan_id";

/// The usage tables on the shared connection.
#[derive(Clone)]
pub struct UsageRepository {
    connection: SharedHandle,
}

impl UsageRepository {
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

fn storage_failure(error: &rusqlite::Error) -> UsageApplicationError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    UsageApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}

fn invalid(message: String) -> UsageApplicationError {
    UsageApplicationError::Storage {
        message,
        is_disk_failure: false,
    }
}

fn folder_text(key: &PlanKey) -> Stored<&str> {
    key.folder
        .to_str()
        .ok_or_else(|| invalid("the plan folder is not valid text".to_owned()))
}

fn stored_agent_id(text: &str) -> Stored<AgentId> {
    AgentId::from_uuid_text(text)
        .ok_or_else(|| invalid(format!("stored agent id is invalid: {text}")))
}

fn stored_reason(code: Option<String>, detail: Option<String>) -> Stored<Option<ReasonRecord>> {
    let Some(code) = code else { return Ok(None) };
    let code = NoReading::from_code(&code)
        .ok_or_else(|| invalid(format!("stored reason code is invalid: {code}")))?;
    Ok(Some(ReasonRecord { code, detail }))
}

fn plan_key(cli: Option<String>, folder: Option<String>) -> Option<PlanKey> {
    let (cli, folder) = cli.zip(folder)?;
    Some(PlanKey {
        cli,
        folder: PathBuf::from(folder),
    })
}

fn non_negative(sum: i64) -> u64 {
    u64::try_from(sum).unwrap_or(0)
}

fn plan_id_in(connection: &Connection, key: &PlanKey) -> Stored<PlanId> {
    let folder = folder_text(key)?;
    connection
        .execute(INSERT_PLAN, params![key.cli, folder])
        .map_err(|error| storage_failure(&error))?;
    connection
        .query_row(SELECT_PLAN_ID, params![key.cli, folder], |row| row.get(0))
        .map(PlanId)
        .map_err(|error| storage_failure(&error))
}

fn upsert_hour(
    connection: &Connection,
    agent_id: AgentId,
    plan_id: PlanId,
    delta: &HourDelta,
) -> rusqlite::Result<()> {
    connection.execute(
        UPSERT_HOUR,
        params![
            agent_id.as_uuid_text(),
            plan_id.0,
            delta.hour_start.as_unix_millis(),
            delta.counted_delta,
            delta.cache_read_delta
        ],
    )?;
    Ok(())
}

fn immediate(connection: &mut Connection) -> Stored<Transaction<'_>> {
    connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| storage_failure(&error))
}

fn execute_one(
    connection: &Connection,
    sql: &str,
    parameters: impl rusqlite::Params,
) -> Stored<()> {
    connection
        .execute(sql, parameters)
        .map(|_| ())
        .map_err(|error| storage_failure(&error))
}

/// The folded rows of the sessions of one agent that overlap a period.
struct AgentFold {
    sessions_with_reading: u32,
    sessions_without_reading: u32,
    latest_session_id: String,
    latest_session_is_open: bool,
    latest_plan: Option<PlanKey>,
    latest_reason: Option<ReasonRecord>,
}

fn fold_sessions(
    connection: &Connection,
    period_start: Timestamp,
) -> Stored<Vec<(AgentId, AgentFold)>> {
    let mut statement = connection
        .prepare(SELECT_PERIOD_SESSIONS)
        .map_err(|error| storage_failure(&error))?;
    let mut rows = statement
        .query(params![period_start.as_unix_millis()])
        .map_err(|error| storage_failure(&error))?;
    let mut order: Vec<(AgentId, AgentFold)> = Vec::new();
    let mut position: HashMap<AgentId, usize> = HashMap::new();
    while let Some(row) = rows.next().map_err(|error| storage_failure(&error))? {
        let agent_id = stored_agent_id(
            &row.get::<_, String>(0)
                .map_err(|error| storage_failure(&error))?,
        )?;
        let had_reading: bool = row.get(3).map_err(|error| storage_failure(&error))?;
        let latest_reason = stored_reason(
            row.get(4).map_err(|error| storage_failure(&error))?,
            row.get(5).map_err(|error| storage_failure(&error))?,
        )?;
        let fold = AgentFold {
            sessions_with_reading: u32::from(had_reading),
            sessions_without_reading: u32::from(!had_reading),
            latest_session_id: row.get(1).map_err(|error| storage_failure(&error))?,
            latest_session_is_open: row
                .get::<_, Option<i64>>(2)
                .map_err(|error| storage_failure(&error))?
                .is_none(),
            latest_plan: plan_key(
                row.get(6).map_err(|error| storage_failure(&error))?,
                row.get(7).map_err(|error| storage_failure(&error))?,
            ),
            latest_reason,
        };
        if let Some(&index) = position.get(&agent_id) {
            let earlier = &mut order[index].1;
            *earlier = AgentFold {
                sessions_with_reading: earlier.sessions_with_reading + fold.sessions_with_reading,
                sessions_without_reading: earlier.sessions_without_reading
                    + fold.sessions_without_reading,
                // A later session of a CLI without a plan keeps the plan of
                // the counted tokens on the row.
                latest_plan: fold.latest_plan.or_else(|| earlier.latest_plan.take()),
                ..fold
            };
        } else {
            position.insert(agent_id, order.len());
            order.push((agent_id, fold));
        }
    }
    Ok(order)
}

fn period_sums(
    connection: &Connection,
    period_start: Timestamp,
) -> Stored<HashMap<AgentId, (u64, u64)>> {
    let mut statement = connection
        .prepare(SELECT_PERIOD_SUMS)
        .map_err(|error| storage_failure(&error))?;
    let mut rows = statement
        .query(params![period_start.as_unix_millis()])
        .map_err(|error| storage_failure(&error))?;
    let mut sums = HashMap::new();
    while let Some(row) = rows.next().map_err(|error| storage_failure(&error))? {
        let agent_id = stored_agent_id(
            &row.get::<_, String>(0)
                .map_err(|error| storage_failure(&error))?,
        )?;
        let counted: i64 = row.get(1).map_err(|error| storage_failure(&error))?;
        let cache_read: i64 = row.get(2).map_err(|error| storage_failure(&error))?;
        sums.insert(agent_id, (non_negative(counted), non_negative(cache_read)));
    }
    Ok(sums)
}

/// Writes outside the worker's path, which seed a history directly.
impl UsageRepository {
    /// The row of the plan, made when it is new.
    ///
    /// # Errors
    /// `Storage`.
    pub fn get_or_create_plan(&self, key: &PlanKey) -> Stored<PlanId> {
        plan_id_in(&self.connection(), key)
    }

    /// Adds `delta` to the hour of the agent on the plan; the hour row is
    /// made when it is new.
    ///
    /// # Errors
    /// `Storage`.
    pub fn add_hour_delta(
        &self,
        agent_id: AgentId,
        plan_id: PlanId,
        delta: &HourDelta,
    ) -> Stored<()> {
        upsert_hour(&self.connection(), agent_id, plan_id, delta)
            .map_err(|error| storage_failure(&error))
    }
}

impl UsageStore for UsageRepository {
    fn start_session(&self, start: &SessionStart) -> Stored<Option<PlanId>> {
        let mut connection = self.connection();
        let transaction = immediate(&mut connection)?;
        let plan_id = start
            .plan
            .as_ref()
            .map(|key| plan_id_in(&transaction, key))
            .transpose()?;
        let agent_text = start.agent_id.as_uuid_text();
        let started_at = start.started_at.as_unix_millis();
        let (code, detail) = start.no_reading.as_ref().map_or((None, None), |reason| {
            (Some(reason.code.code()), reason.detail.as_deref())
        });
        execute_one(
            &transaction,
            INSERT_SESSION,
            params![
                start.session_id,
                agent_text,
                plan_id.map(|id| id.0),
                started_at,
                code,
                detail
            ],
        )?;
        if let Some(plan_id) = plan_id {
            execute_one(
                &transaction,
                UPSERT_AGENT_PLAN,
                params![agent_text, plan_id.0, started_at],
            )?;
        }
        transaction
            .commit()
            .map_err(|error| storage_failure(&error))?;
        Ok(plan_id)
    }

    fn set_had_reading(&self, session_id: &str) -> Stored<()> {
        execute_one(&self.connection(), SET_HAD_READING, params![session_id])
    }

    fn end_session(
        &self,
        session_id: &str,
        ended_at: Timestamp,
        reason: Option<&ReasonRecord>,
    ) -> Stored<()> {
        let mut connection = self.connection();
        let transaction = immediate(&mut connection)?;
        execute_one(
            &transaction,
            END_SESSION,
            params![session_id, ended_at.as_unix_millis()],
        )?;
        if let Some(reason) = reason {
            execute_one(
                &transaction,
                END_SESSION_REASON,
                params![session_id, reason.code.code(), reason.detail],
            )?;
        }
        transaction
            .commit()
            .map_err(|error| storage_failure(&error))
    }

    fn apply_calls(&self, applied: &AppliedCalls) -> Stored<()> {
        let mut connection = self.connection();
        let transaction = immediate(&mut connection)?;
        for delta in &applied.deltas {
            upsert_hour(&transaction, applied.agent_id, applied.plan_id, delta)
                .map_err(|error| storage_failure(&error))?;
        }
        execute_one(
            &transaction,
            SET_LAST_AT,
            params![applied.session_id, applied.last_at.as_unix_millis()],
        )?;
        if applied.marks_reading {
            execute_one(&transaction, SET_HAD_READING, params![applied.session_id])?;
        }
        transaction
            .commit()
            .map_err(|error| storage_failure(&error))
    }

    fn period_usage(&self, period_start: Timestamp) -> Stored<Vec<AgentPeriodUsage>> {
        let connection = self.connection();
        let sums = period_sums(&connection, period_start)?;
        Ok(fold_sessions(&connection, period_start)?
            .into_iter()
            .map(|(agent_id, fold)| {
                let (counted, cache_read) = sums.get(&agent_id).copied().unwrap_or((0, 0));
                AgentPeriodUsage {
                    agent_id,
                    counted,
                    cache_read,
                    sessions_with_reading: fold.sessions_with_reading,
                    sessions_without_reading: fold.sessions_without_reading,
                    latest_session_id: fold.latest_session_id,
                    latest_session_is_open: fold.latest_session_is_open,
                    latest_plan: fold.latest_plan,
                    latest_reason: fold.latest_reason,
                }
            })
            .collect())
    }

    fn session_reason(&self, session_id: &str) -> Stored<Option<ReasonRecord>> {
        let stored = self
            .connection()
            .query_row(SELECT_SESSION_REASON, params![session_id], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()
            .map_err(|error| storage_failure(&error))?;
        let Some((code, detail)) = stored else {
            return Ok(None);
        };
        stored_reason(code, detail)
    }

    fn days_of_agent(
        &self,
        agent_id: AgentId,
        now: Timestamp,
        zone: &TimeZone,
    ) -> Stored<Vec<DayUsage>> {
        let window_start = Period::Days30
            .start(now, zone)
            .ok_or_else(|| invalid("the time is out of range".to_owned()))?;
        let connection = self.connection();
        let mut statement = connection
            .prepare(SELECT_AGENT_HOURS)
            .map_err(|error| storage_failure(&error))?;
        let hours = statement
            .query_map(
                params![agent_id.as_uuid_text(), window_start.as_unix_millis()],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .map_err(|error| storage_failure(&error))?;
        let mut days: Vec<DayUsage> = Vec::new();
        for hour in hours {
            let (hour_start, counted, cache_read) =
                hour.map_err(|error| storage_failure(&error))?;
            let date = local_day(Timestamp::from_unix_millis(hour_start), zone)
                .ok_or_else(|| invalid("a stored hour is out of range".to_owned()))?;
            match days.last_mut() {
                Some(day) if day.date == date => {
                    day.counted = day.counted.saturating_add(non_negative(counted));
                    day.cache_read = day.cache_read.saturating_add(non_negative(cache_read));
                }
                _ => days.push(DayUsage {
                    date,
                    counted: non_negative(counted),
                    cache_read: non_negative(cache_read),
                }),
            }
        }
        days.retain(|day| day.counted > 0 || day.cache_read > 0);
        Ok(days)
    }

    fn record_deleted_agent(
        &self,
        agent_id: AgentId,
        last_name: &str,
        deleted_at: Timestamp,
    ) -> Stored<()> {
        let mut connection = self.connection();
        let transaction = immediate(&mut connection)?;
        let agent_text = agent_id.as_uuid_text();
        execute_one(
            &transaction,
            UPSERT_DELETED_AGENT,
            params![agent_text, last_name, deleted_at.as_unix_millis()],
        )?;
        execute_one(&transaction, DELETE_AGENT_PLAN, params![agent_text])?;
        transaction
            .commit()
            .map_err(|error| storage_failure(&error))
    }

    fn deleted_agent_names(&self) -> Stored<Vec<(AgentId, String)>> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(SELECT_DELETED_NAMES)
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| storage_failure(&error))?;
        rows.map(|row| {
            let (agent_text, name) = row.map_err(|error| storage_failure(&error))?;
            Ok((stored_agent_id(&agent_text)?, name))
        })
        .collect()
    }

    fn run_retention(&self, now: Timestamp) -> Stored<RetentionReport> {
        retention::run(&mut self.connection(), now).map_err(|error| storage_failure(&error))
    }

    fn close_open_sessions(&self) -> Stored<usize> {
        self.connection()
            .execute(CLOSE_OPEN_SESSIONS, [])
            .map_err(|error| storage_failure(&error))
    }

    fn agent_plans(&self) -> Stored<Vec<(AgentId, PlanKey)>> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(SELECT_AGENT_PLANS)
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                ))
            })
            .map_err(|error| storage_failure(&error))?;
        rows.map(|row| {
            let (agent_text, cli, folder) = row.map_err(|error| storage_failure(&error))?;
            let key = PlanKey {
                cli,
                folder: PathBuf::from(folder),
            };
            Ok((stored_agent_id(&agent_text)?, key))
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "usage_repository.tests.rs"]
mod tests;
