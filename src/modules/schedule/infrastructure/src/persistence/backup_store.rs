// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rows that an office backup reads and writes for the schedules. The
//! store knows nothing of the export file: the host maps these rows to and
//! from its records. Runs and changes are history and are never carried.

use rusqlite::{Connection, Transaction, params};
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_domain::{FIRST_VERSION, OffReason, ReviewedScope, normalize_name};

use super::schedule_repository::{corrupt, decode_reviewed, storage_failure};

const KIND_SCHEDULES: &str = "schedules";
const KIND_PERSON: &str = "person";
const KIND_AGENT: &str = "agent";
const KIND_NEW_TEMP: &str = "new_temp";
const KIND_OFFICE: &str = "office";
const SELECT_SCHEDULES: &str = "SELECT id, name, text, target_kind, target_agent_id, \
     temp_parent_id, temp_cli_command, temp_working_folder, temp_own_worktree, repeat_kind, \
     repeat_date, repeat_time, repeat_days, repeat_hours, maker_kind, maker_agent_id, maker_name, \
     reviewed_kind, reviewed_id FROM schedule_schedules ORDER BY rowid";
// A schedule that came in has not run, has not been handled, and was last
// changed by the office, which put it there.
const INSERT_SCHEDULE: &str = "INSERT INTO schedule_schedules \
     (id, name, name_key, text, target_kind, target_agent_id, temp_parent_id, temp_cli_command, \
      temp_working_folder, temp_own_worktree, repeat_kind, repeat_date, repeat_time, \
      repeat_days, repeat_hours, switched_on, anchor, next_due, off_reason, \
      notified_since_success, maker_kind, maker_agent_id, maker_name, changer_kind, version, \
      reviewed_kind, reviewed_id) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 0, ?16, NULL, ?17, \
      0, ?18, ?19, ?20, ?21, ?22, ?23, ?24)";

/// What a schedule runs against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleBackupTarget {
    Agent {
        agent_id: String,
    },
    NewTemp {
        parent_id: String,
        cli_command: String,
        working_folder: String,
        own_worktree: bool,
    },
}

/// Who made a schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScheduleBackupMaker {
    Person,
    Agent { agent_id: String, name: String },
}

/// The repeat rule as the columns that hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleBackupRepeat {
    pub kind: String,
    pub date: Option<String>,
    pub time: Option<String>,
    pub days: Option<String>,
    pub hours: Option<u32>,
}

/// One schedule. The id and every agent id are the stored ones on a read
/// and the new ones on a write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleBackupRow {
    pub id: String,
    pub name: String,
    pub text: String,
    pub target: ScheduleBackupTarget,
    pub repeat: ScheduleBackupRepeat,
    pub maker: ScheduleBackupMaker,
    /// Why the schedule is off after a write; a read leaves it `None`
    /// because the file does not carry it.
    pub off_reason: Option<OffReason>,
    /// The memory that a weekly review looks through, with the id of its
    /// project or team as for the links above.
    pub reviewed_scope: Option<ReviewedScope>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScheduleBackupRows {
    pub schedules: Vec<ScheduleBackupRow>,
}

/// Reads every schedule in rowid order.
///
/// # Errors
/// A storage failure, or a stored row that does not read back.
pub fn read(connection: &Connection) -> Result<ScheduleBackupRows, ScheduleApplicationError> {
    let mut statement = connection
        .prepare(SELECT_SCHEDULES)
        .map_err(|error| storage_failure(&error))?;
    let schedules = statement
        .query_map([], |row| Ok(read_row(row)))
        .map_err(|error| storage_failure(&error))?
        .map(|stored| {
            stored
                .map_err(|error| storage_failure(&error))
                .and_then(|row| row)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ScheduleBackupRows { schedules })
}

fn read_row(row: &rusqlite::Row<'_>) -> Result<ScheduleBackupRow, ScheduleApplicationError> {
    let column = |error: rusqlite::Error| storage_failure(&error);
    let target_kind: String = row.get(3).map_err(column)?;
    let target = match target_kind.as_str() {
        KIND_AGENT => ScheduleBackupTarget::Agent {
            agent_id: required(row.get(4).map_err(column)?, "target agent")?,
        },
        KIND_NEW_TEMP => ScheduleBackupTarget::NewTemp {
            parent_id: required(row.get(5).map_err(column)?, "temp parent")?,
            cli_command: required(row.get(6).map_err(column)?, "temp command")?,
            working_folder: required(row.get(7).map_err(column)?, "temp folder")?,
            own_worktree: required(row.get(8).map_err(column)?, "temp worktree")?,
        },
        other => return Err(corrupt("target kind", other)),
    };
    let maker_kind: String = row.get(14).map_err(column)?;
    let maker = match maker_kind.as_str() {
        KIND_PERSON => ScheduleBackupMaker::Person,
        KIND_AGENT => ScheduleBackupMaker::Agent {
            agent_id: required(row.get(15).map_err(column)?, "maker agent")?,
            name: required(row.get(16).map_err(column)?, "maker name")?,
        },
        other => return Err(corrupt("maker kind", other)),
    };
    Ok(ScheduleBackupRow {
        id: row.get(0).map_err(column)?,
        name: row.get(1).map_err(column)?,
        text: row.get(2).map_err(column)?,
        target,
        repeat: ScheduleBackupRepeat {
            kind: row.get(9).map_err(column)?,
            date: row.get(10).map_err(column)?,
            time: row.get(11).map_err(column)?,
            days: row.get(12).map_err(column)?,
            hours: row.get(13).map_err(column)?,
        },
        maker,
        off_reason: None,
        reviewed_scope: decode_reviewed(
            row.get::<_, Option<String>>(17).map_err(column)?.as_deref(),
            row.get(18).map_err(column)?,
        )?,
    })
}

fn required<T>(value: Option<T>, field: &'static str) -> Result<T, ScheduleApplicationError> {
    value.ok_or_else(|| corrupt(field, "missing"))
}

/// Writes the rows with their new ids, all switched off with the reason of
/// each row, no due time, and `anchor` set to the import time.
///
/// # Errors
/// A storage failure, such as a name that is already taken; the caller's
/// transaction then rolls back.
pub fn write(
    transaction: &Transaction,
    rows: &ScheduleBackupRows,
    imported_at: i64,
) -> Result<(), ScheduleApplicationError> {
    for row in &rows.schedules {
        write_row(transaction, row, imported_at).map_err(|error| storage_failure(&error))?;
    }
    Ok(())
}

fn write_row(
    transaction: &Transaction,
    row: &ScheduleBackupRow,
    imported_at: i64,
) -> rusqlite::Result<()> {
    let name = normalize_name(&row.name);
    let (target_kind, agent_id, parent_id, cli_command, working_folder, own_worktree) =
        match &row.target {
            ScheduleBackupTarget::Agent { agent_id } => {
                (KIND_AGENT, Some(agent_id), None, None, None, None)
            }
            ScheduleBackupTarget::NewTemp {
                parent_id,
                cli_command,
                working_folder,
                own_worktree,
            } => (
                KIND_NEW_TEMP,
                None,
                Some(parent_id),
                Some(cli_command),
                Some(working_folder),
                Some(*own_worktree),
            ),
        };
    let (maker_kind, maker_agent_id, maker_name) = match &row.maker {
        ScheduleBackupMaker::Person => (KIND_PERSON, None, None),
        ScheduleBackupMaker::Agent { agent_id, name } => (KIND_AGENT, Some(agent_id), Some(name)),
    };
    transaction.execute(
        INSERT_SCHEDULE,
        params![
            row.id,
            name,
            name.to_lowercase(),
            row.text,
            target_kind,
            agent_id,
            parent_id,
            cli_command,
            working_folder,
            own_worktree,
            row.repeat.kind,
            row.repeat.date,
            row.repeat.time,
            row.repeat.days,
            row.repeat.hours,
            imported_at,
            row.off_reason.map(OffReason::as_str),
            maker_kind,
            maker_agent_id,
            maker_name,
            KIND_OFFICE,
            FIRST_VERSION,
            row.reviewed_scope.as_ref().map(|scope| scope.kind.as_str()),
            row.reviewed_scope.as_ref().map(|scope| &scope.id),
        ],
    )?;
    Ok(())
}

/// `["schedules"]` when the office holds a schedule, else nothing.
///
/// # Errors
/// A storage failure.
pub fn kinds_present(
    connection: &Connection,
) -> Result<Vec<&'static str>, ScheduleApplicationError> {
    let has_schedule: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM schedule_schedules)",
            [],
            |row| row.get(0),
        )
        .map_err(|error| storage_failure(&error))?;
    Ok(if has_schedule {
        vec![KIND_SCHEDULES]
    } else {
        Vec::new()
    })
}

#[cfg(test)]
#[path = "backup_store.tests.rs"]
mod tests;
