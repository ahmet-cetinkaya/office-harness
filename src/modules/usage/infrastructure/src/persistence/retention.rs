// SPDX-License-Identifier: AGPL-3.0-or-later

//! The retention job in the three steps of the data model. The database runs
//! with foreign keys on, where one restricted row fails a whole `DELETE`, so
//! hours and sessions never wait for plans and plans go one row at a time.

use kernel::Timestamp;
use rusqlite::ffi::ErrorCode;
use rusqlite::{Connection, TransactionBehavior, params};
use usage_application::common::models::RetentionReport;

const MILLIS_PER_HOUR: i64 = 3_600_000;
const RETENTION_MILLIS: i64 = 30 * 24 * MILLIS_PER_HOUR;

/// An hour goes once its end is at the cutoff; the bare column keeps the
/// `hour_start` index usable.
const DELETE_AGED_HOURS: &str = "DELETE FROM usage_hours WHERE hour_start <= ?1";
const DELETE_AGED_SESSIONS: &str =
    "DELETE FROM usage_sessions WHERE ended_at IS NOT NULL AND ended_at < ?1";
const DELETE_ORPHAN_NAMES: &str = "DELETE FROM usage_deleted_agents WHERE \
     NOT EXISTS (SELECT 1 FROM usage_hours WHERE usage_hours.agent_id = usage_deleted_agents.agent_id) \
     AND NOT EXISTS (SELECT 1 FROM usage_sessions WHERE usage_sessions.agent_id = usage_deleted_agents.agent_id)";
const SELECT_ORPHAN_PLANS: &str = "SELECT id FROM usage_plans WHERE \
     NOT EXISTS (SELECT 1 FROM usage_hours WHERE usage_hours.plan_id = usage_plans.id) \
     AND NOT EXISTS (SELECT 1 FROM usage_sessions WHERE usage_sessions.plan_id = usage_plans.id) \
     AND NOT EXISTS (SELECT 1 FROM usage_agent_plans WHERE usage_agent_plans.plan_id = usage_plans.id)";
const DELETE_PLAN: &str = "DELETE FROM usage_plans WHERE id = ?1";

pub fn run(connection: &mut Connection, now: Timestamp) -> rusqlite::Result<RetentionReport> {
    let cutoff = now.as_unix_millis().saturating_sub(RETENTION_MILLIS);
    let (hours, sessions) = delete_aged_rows(connection, cutoff)?;
    let deleted_names = connection.execute(DELETE_ORPHAN_NAMES, [])?;
    let plans = delete_orphan_plans(connection)?;
    Ok(RetentionReport {
        hours,
        sessions,
        deleted_names,
        plans,
    })
}

/// Step 1, committed on its own.
fn delete_aged_rows(connection: &mut Connection, cutoff: i64) -> rusqlite::Result<(usize, usize)> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let last_aged_hour_start = cutoff.saturating_sub(MILLIS_PER_HOUR);
    let hours = transaction.execute(DELETE_AGED_HOURS, params![last_aged_hour_start])?;
    let sessions = transaction.execute(DELETE_AGED_SESSIONS, params![cutoff])?;
    transaction.commit()?;
    Ok((hours, sessions))
}

/// Step 3. A plan that a later table still references stays.
fn delete_orphan_plans(connection: &Connection) -> rusqlite::Result<usize> {
    let ids: Vec<i64> = connection
        .prepare(SELECT_ORPHAN_PLANS)?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut removed = 0;
    for id in ids {
        match connection.execute(DELETE_PLAN, params![id]) {
            Ok(count) => removed += count,
            Err(error) if is_foreign_key_refusal(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(removed)
}

/// A delete of one plan row can fail on a constraint only through a foreign
/// key. SQLite reports a `RESTRICT` refusal with an extended code of its own,
/// so the check is on the primary code.
fn is_foreign_key_refusal(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::ConstraintViolation)
}
