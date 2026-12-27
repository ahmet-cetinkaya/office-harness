// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use jiff::civil::Date;
use kernel::{AgentId, ScheduleId, Timestamp};
use rusqlite::ffi::{ErrorCode, SQLITE_CONSTRAINT_UNIQUE};
use rusqlite::types::Value;
use rusqlite::{
    Connection, OptionalExtension, Row, Transaction, TransactionBehavior, params, params_from_iter,
};
use schedule_application::common::errors::{ConflictReason, ScheduleApplicationError};
use schedule_application::common::interfaces::{SaveLimits, ScheduleStore};
use schedule_application::common::models::{
    HISTORY_LIMIT, NewRun, RunId, RunOutcome, RunResult, RunVia, ScheduleRun,
};
use schedule_domain::{
    Actor, ChangeKind, Changer, LastTemp, OffReason, Repeat, ReviewedKind, ReviewedScope, Schedule,
    ScheduleCap, ScheduleChange, Target, TempTemplate, parse_time, parse_weekday, time_text,
    weekday_code,
};

/// One shared SQLite connection, the way the host app hands the database to
/// every module (each module keeps its own tables).
pub type SharedHandle = Arc<Mutex<Connection>>;

const SELECT_SCHEDULE: &str = "SELECT id, name, text, target_agent_id, repeat_kind, repeat_date, \
     repeat_time, repeat_days, repeat_hours, switched_on, anchor, next_due, last_handled_due, \
     last_missed, off_reason, notified_since_success, target_kind, temp_parent_id, \
     temp_cli_command, temp_working_folder, temp_own_worktree, last_temp_id, last_temp_name, \
     maker_kind, maker_agent_id, maker_name, changer_kind, changer_agent_id, changer_name, \
     version, reviewed_kind, reviewed_id FROM schedule_schedules";
const SELECT_RUN: &str = "SELECT id, schedule_id, due, started, via, result, reason, queue_entry, \
     temp_id, temp_name FROM schedule_runs";
const UPSERT_SCHEDULE: &str = "INSERT INTO schedule_schedules \
     (id, name, name_key, text, target_agent_id, repeat_kind, repeat_date, repeat_time, \
      repeat_days, repeat_hours, switched_on, anchor, next_due, last_handled_due, last_missed, \
      off_reason, notified_since_success, target_kind, temp_parent_id, temp_cli_command, \
      temp_working_folder, temp_own_worktree, last_temp_id, last_temp_name, maker_kind, \
      maker_agent_id, maker_name, changer_kind, changer_agent_id, changer_name, version, \
      reviewed_kind, reviewed_id) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, \
      ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33) \
     ON CONFLICT(id) DO UPDATE SET name = ?2, name_key = ?3, text = ?4, target_agent_id = ?5, \
      repeat_kind = ?6, repeat_date = ?7, repeat_time = ?8, repeat_days = ?9, repeat_hours = ?10, \
      switched_on = ?11, anchor = ?12, next_due = ?13, last_handled_due = ?14, last_missed = ?15, \
      off_reason = ?16, notified_since_success = ?17, target_kind = ?18, temp_parent_id = ?19, \
      temp_cli_command = ?20, temp_working_folder = ?21, temp_own_worktree = ?22, \
      last_temp_id = ?23, last_temp_name = ?24";
// An upsert of the office's own write keeps the stored maker, last changer,
// and version; only a kept change sets them, with this.
const SET_REVISION: &str = "UPDATE schedule_schedules SET changer_kind = ?2, \
     changer_agent_id = ?3, changer_name = ?4, version = ?5 WHERE id = ?1";
const INSERT_CHANGE: &str = "INSERT INTO schedule_changes \
     (schedule_id, changed_at, changer_kind, changer_agent_id, changer_name, kind, fields) \
     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
const SELECT_CHANGES: &str = "SELECT schedule_id, changed_at, changer_kind, changer_agent_id, \
     changer_name, kind, fields FROM schedule_changes WHERE schedule_id = ?1 \
     ORDER BY id DESC LIMIT ?2";
const TRIM_CHANGES: &str = "DELETE FROM schedule_changes WHERE schedule_id = ?1 AND id NOT IN \
     (SELECT id FROM schedule_changes WHERE schedule_id = ?1 ORDER BY id DESC LIMIT ?2)";
/// The newest changes that the office keeps for each schedule; the history
/// shows no more, and an agent's rate limit makes the list grow without end
/// otherwise.
const CHANGES_LIMIT: usize = 50;
const KIND_PERSON: &str = "person";
const KIND_OFFICE: &str = "office";
const FIELD_SEPARATOR: &str = ",";
const KIND_AGENT: &str = "agent";
const KIND_NEW_TEMP: &str = "new_temp";
const DAY_SEPARATOR: &str = ",";

pub(super) fn corrupt(field: &'static str, text: &str) -> ScheduleApplicationError {
    ScheduleApplicationError::Storage {
        message: format!("stored data is invalid, {field}: {text}"),
        is_disk_failure: false,
    }
}

pub(super) fn storage_failure(error: &rusqlite::Error) -> ScheduleApplicationError {
    let is_disk_failure = matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::ReadOnly
                | ErrorCode::CannotOpen
        )
    );
    ScheduleApplicationError::Storage {
        message: error.to_string(),
        is_disk_failure,
    }
}

/// The repeat as the columns that hold it.
struct RepeatColumns {
    kind: &'static str,
    date: Option<String>,
    time: Option<String>,
    days: Option<String>,
    hours: Option<i64>,
}

fn encode_repeat(repeat: &Repeat) -> RepeatColumns {
    let none = RepeatColumns {
        kind: "",
        date: None,
        time: None,
        days: None,
        hours: None,
    };
    match repeat {
        Repeat::Once { date, time } => RepeatColumns {
            kind: "once",
            date: Some(date.to_string()),
            time: Some(time_text(*time)),
            ..none
        },
        Repeat::Daily { time } => RepeatColumns {
            kind: "daily",
            time: Some(time_text(*time)),
            ..none
        },
        Repeat::Weekly { days, time } => RepeatColumns {
            kind: "weekly",
            time: Some(time_text(*time)),
            days: Some(
                days.iter()
                    .map(|day| weekday_code(*day))
                    .collect::<Vec<_>>()
                    .join(DAY_SEPARATOR),
            ),
            ..none
        },
        Repeat::EveryHours { hours } => RepeatColumns {
            kind: "every_hours",
            hours: Some(i64::from(*hours)),
            ..none
        },
    }
}

fn decode_repeat(columns: &RepeatColumns, kind: &str) -> Result<Repeat, ScheduleApplicationError> {
    let time = || {
        columns
            .time
            .as_deref()
            .and_then(parse_time)
            .ok_or_else(|| corrupt("repeat time", kind))
    };
    match kind {
        "once" => Ok(Repeat::Once {
            date: columns
                .date
                .as_deref()
                .and_then(|text| text.parse::<Date>().ok())
                .ok_or_else(|| corrupt("repeat date", kind))?,
            time: time()?,
        }),
        "daily" => Ok(Repeat::Daily { time: time()? }),
        "weekly" => Ok(Repeat::Weekly {
            days: columns
                .days
                .as_deref()
                .unwrap_or_default()
                .split(DAY_SEPARATOR)
                .filter(|code| !code.is_empty())
                .map(|code| parse_weekday(code).ok_or_else(|| corrupt("repeat days", code)))
                .collect::<Result<Vec<_>, _>>()?,
            time: time()?,
        }),
        "every_hours" => Ok(Repeat::EveryHours {
            hours: columns
                .hours
                .and_then(|hours| u32::try_from(hours).ok())
                .ok_or_else(|| corrupt("repeat hours", kind))?,
        }),
        other => Err(corrupt("repeat kind", other)),
    }
}

/// The target and the last temp as the columns that hold them.
#[derive(Default)]
struct TargetColumns {
    kind: String,
    agent_id: Option<String>,
    parent_id: Option<String>,
    cli_command: Option<String>,
    working_folder: Option<String>,
    own_worktree: Option<bool>,
    last_temp_id: Option<String>,
    last_temp_name: Option<String>,
}

fn encode_target(target: &Target, last_temp: Option<&LastTemp>) -> TargetColumns {
    let last = TargetColumns {
        last_temp_id: last_temp.map(|temp| temp.id.to_string()),
        last_temp_name: last_temp.map(|temp| temp.name.clone()),
        ..TargetColumns::default()
    };
    match target {
        Target::Agent(agent_id) => TargetColumns {
            kind: KIND_AGENT.to_owned(),
            agent_id: Some(agent_id.to_string()),
            last_temp_id: None,
            last_temp_name: None,
            ..last
        },
        Target::NewTemp(template) => TargetColumns {
            kind: KIND_NEW_TEMP.to_owned(),
            parent_id: Some(template.parent.to_string()),
            cli_command: Some(template.cli_command.clone()),
            working_folder: Some(template.working_folder.clone()),
            own_worktree: Some(template.own_worktree),
            ..last
        },
    }
}

fn parse_agent_id(
    field: &'static str,
    text: Option<&str>,
) -> Result<AgentId, ScheduleApplicationError> {
    let text = text.ok_or_else(|| corrupt(field, "missing"))?;
    text.parse::<AgentId>()
        .map_err(|error| corrupt(field, &error.to_string()))
}

/// A maker or a changer as the columns that hold it.
struct ActorColumns {
    kind: &'static str,
    agent_id: Option<String>,
    name: Option<String>,
}

fn encode_changer(changer: &Changer) -> ActorColumns {
    match changer {
        Changer::Person => ActorColumns {
            kind: KIND_PERSON,
            agent_id: None,
            name: None,
        },
        Changer::Office => ActorColumns {
            kind: KIND_OFFICE,
            agent_id: None,
            name: None,
        },
        Changer::Agent { id, name } => agent_columns(*id, name),
    }
}

fn encode_maker(maker: &Actor) -> ActorColumns {
    match maker {
        Actor::Person => encode_changer(&Changer::Person),
        Actor::Agent { id, name } => agent_columns(*id, name),
    }
}

fn agent_columns(id: AgentId, name: &str) -> ActorColumns {
    ActorColumns {
        kind: KIND_AGENT,
        agent_id: Some(id.to_string()),
        name: Some(name.to_owned()),
    }
}

/// The agent of a stored actor: its id and the name it had.
fn decode_agent(
    field: &'static str,
    agent_id: Option<&str>,
    name: Option<&String>,
) -> Result<(AgentId, String), ScheduleApplicationError> {
    let name = name.ok_or_else(|| corrupt(field, "missing name"))?;
    Ok((parse_agent_id(field, agent_id)?, name.clone()))
}

fn decode_maker(
    kind: &str,
    agent_id: Option<&str>,
    name: Option<&String>,
) -> Result<Actor, ScheduleApplicationError> {
    match kind {
        KIND_PERSON => Ok(Actor::Person),
        KIND_AGENT => {
            let (id, name) = decode_agent("maker", agent_id, name)?;
            Ok(Actor::Agent { id, name })
        }
        other => Err(corrupt("maker kind", other)),
    }
}

fn decode_changer(
    kind: &str,
    agent_id: Option<&str>,
    name: Option<&String>,
) -> Result<Changer, ScheduleApplicationError> {
    match kind {
        KIND_PERSON => Ok(Changer::Person),
        KIND_OFFICE => Ok(Changer::Office),
        KIND_AGENT => {
            let (id, name) = decode_agent("changer", agent_id, name)?;
            Ok(Changer::Agent { id, name })
        }
        other => Err(corrupt("changer kind", other)),
    }
}

fn decode_target(columns: &TargetColumns) -> Result<Target, ScheduleApplicationError> {
    match columns.kind.as_str() {
        KIND_AGENT => Ok(Target::Agent(parse_agent_id(
            "target",
            columns.agent_id.as_deref(),
        )?)),
        KIND_NEW_TEMP => Ok(Target::NewTemp(TempTemplate {
            parent: parse_agent_id("temp parent", columns.parent_id.as_deref())?,
            cli_command: columns
                .cli_command
                .clone()
                .ok_or_else(|| corrupt("temp cli command", "missing"))?,
            working_folder: columns
                .working_folder
                .clone()
                .ok_or_else(|| corrupt("temp working folder", "missing"))?,
            own_worktree: columns
                .own_worktree
                .ok_or_else(|| corrupt("temp own worktree", "missing"))?,
        })),
        other => Err(corrupt("target kind", other)),
    }
}

fn decode_temp(
    id: Option<&str>,
    name: Option<&String>,
) -> Result<Option<LastTemp>, ScheduleApplicationError> {
    match (id, name) {
        (Some(id), Some(name)) => Ok(Some(LastTemp {
            id: parse_agent_id("last temp", Some(id))?,
            name: name.clone(),
        })),
        (None, None) => Ok(None),
        _ => Err(corrupt("last temp", "half set")),
    }
}

pub(super) fn decode_reviewed(
    kind: Option<&str>,
    id: Option<String>,
) -> Result<Option<ReviewedScope>, ScheduleApplicationError> {
    let (Some(kind), Some(id)) = (kind, id) else {
        return Ok(None);
    };
    let kind = ReviewedKind::parse(kind).ok_or_else(|| corrupt("reviewed kind", kind))?;
    Ok(Some(ReviewedScope { kind, id }))
}

struct ScheduleRow {
    id: String,
    name: String,
    text: String,
    target: TargetColumns,
    kind: String,
    repeat: RepeatColumns,
    switched_on: bool,
    anchor: i64,
    next_due: Option<i64>,
    last_handled_due: Option<i64>,
    last_missed: Option<i64>,
    off_reason: Option<String>,
    notified_since_success: bool,
    maker_kind: String,
    maker_agent_id: Option<String>,
    maker_name: Option<String>,
    changer_kind: String,
    changer_agent_id: Option<String>,
    changer_name: Option<String>,
    version: i64,
    reviewed_kind: Option<String>,
    reviewed_id: Option<String>,
}

impl ScheduleRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            text: row.get(2)?,
            target: TargetColumns {
                agent_id: row.get(3)?,
                kind: row.get(16)?,
                parent_id: row.get(17)?,
                cli_command: row.get(18)?,
                working_folder: row.get(19)?,
                own_worktree: row.get(20)?,
                last_temp_id: row.get(21)?,
                last_temp_name: row.get(22)?,
            },
            kind: row.get(4)?,
            repeat: RepeatColumns {
                kind: "",
                date: row.get(5)?,
                time: row.get(6)?,
                days: row.get(7)?,
                hours: row.get(8)?,
            },
            switched_on: row.get(9)?,
            anchor: row.get(10)?,
            next_due: row.get(11)?,
            last_handled_due: row.get(12)?,
            last_missed: row.get(13)?,
            off_reason: row.get(14)?,
            notified_since_success: row.get(15)?,
            maker_kind: row.get(23)?,
            maker_agent_id: row.get(24)?,
            maker_name: row.get(25)?,
            changer_kind: row.get(26)?,
            changer_agent_id: row.get(27)?,
            changer_name: row.get(28)?,
            version: row.get(29)?,
            reviewed_kind: row.get(30)?,
            reviewed_id: row.get(31)?,
        })
    }

    fn into_schedule(self) -> Result<Schedule, ScheduleApplicationError> {
        let off_reason = self
            .off_reason
            .as_deref()
            .map(|text| OffReason::parse(text).ok_or_else(|| corrupt("off reason", text)))
            .transpose()?;
        let millis = |value: Option<i64>| value.map(Timestamp::from_unix_millis);
        Ok(Schedule {
            id: self
                .id
                .parse::<ScheduleId>()
                .map_err(|error| corrupt("schedule id", &error.to_string()))?,
            name: self.name,
            text: self.text,
            target: decode_target(&self.target)?,
            repeat: decode_repeat(&self.repeat, &self.kind)?,
            switched_on: self.switched_on,
            anchor: Timestamp::from_unix_millis(self.anchor),
            next_due: millis(self.next_due),
            last_handled_due: millis(self.last_handled_due),
            last_missed: millis(self.last_missed),
            off_reason,
            notified_since_success: self.notified_since_success,
            last_temp: decode_temp(
                self.target.last_temp_id.as_deref(),
                self.target.last_temp_name.as_ref(),
            )?,
            maker: decode_maker(
                &self.maker_kind,
                self.maker_agent_id.as_deref(),
                self.maker_name.as_ref(),
            )?,
            last_changer: decode_changer(
                &self.changer_kind,
                self.changer_agent_id.as_deref(),
                self.changer_name.as_ref(),
            )?,
            version: u32::try_from(self.version)
                .map_err(|_| corrupt("version", &self.version.to_string()))?,
            reviewed_scope: decode_reviewed(self.reviewed_kind.as_deref(), self.reviewed_id)?,
        })
    }
}

struct RunRow {
    id: i64,
    schedule_id: String,
    due: i64,
    started: i64,
    via: String,
    result: Option<String>,
    reason: Option<String>,
    queue_entry: Option<String>,
    temp_id: Option<String>,
    temp_name: Option<String>,
}

impl RunRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            schedule_id: row.get(1)?,
            due: row.get(2)?,
            started: row.get(3)?,
            via: row.get(4)?,
            result: row.get(5)?,
            reason: row.get(6)?,
            queue_entry: row.get(7)?,
            temp_id: row.get(8)?,
            temp_name: row.get(9)?,
        })
    }

    fn into_run(self) -> Result<ScheduleRun, ScheduleApplicationError> {
        let outcome = self
            .result
            .as_deref()
            .map(|text| {
                RunResult::parse(text)
                    .map(|result| RunOutcome {
                        result,
                        reason: self.reason.clone(),
                        queue_entry: self.queue_entry.clone(),
                    })
                    .ok_or_else(|| corrupt("run result", text))
            })
            .transpose()?;
        Ok(ScheduleRun {
            id: RunId(self.id),
            schedule_id: self
                .schedule_id
                .parse::<ScheduleId>()
                .map_err(|error| corrupt("schedule id", &error.to_string()))?,
            due: Timestamp::from_unix_millis(self.due),
            started: Timestamp::from_unix_millis(self.started),
            via: RunVia::parse(&self.via).ok_or_else(|| corrupt("run via", &self.via))?,
            outcome,
            temp: decode_temp(self.temp_id.as_deref(), self.temp_name.as_ref())?,
        })
    }
}

struct ChangeRow {
    schedule_id: String,
    changed_at: i64,
    changer_kind: String,
    changer_agent_id: Option<String>,
    changer_name: Option<String>,
    kind: String,
    fields: String,
}

impl ChangeRow {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            schedule_id: row.get(0)?,
            changed_at: row.get(1)?,
            changer_kind: row.get(2)?,
            changer_agent_id: row.get(3)?,
            changer_name: row.get(4)?,
            kind: row.get(5)?,
            fields: row.get(6)?,
        })
    }

    fn into_change(self) -> Result<ScheduleChange, ScheduleApplicationError> {
        Ok(ScheduleChange {
            schedule_id: self
                .schedule_id
                .parse::<ScheduleId>()
                .map_err(|error| corrupt("schedule id", &error.to_string()))?,
            at: Timestamp::from_unix_millis(self.changed_at),
            changer: decode_changer(
                &self.changer_kind,
                self.changer_agent_id.as_deref(),
                self.changer_name.as_ref(),
            )?,
            kind: ChangeKind::parse(&self.kind)
                .ok_or_else(|| corrupt("change kind", &self.kind))?,
            fields: self
                .fields
                .split(FIELD_SEPARATOR)
                .filter(|field| !field.is_empty())
                .map(str::to_owned)
                .collect(),
        })
    }
}

/// The schedules and runs in the `schedule_schedules` and `schedule_runs`
/// tables.
#[derive(Clone)]
pub struct ScheduleRepository {
    connection: SharedHandle,
}

impl ScheduleRepository {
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

fn is_unique_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(failure, _) if failure.extended_code == SQLITE_CONSTRAINT_UNIQUE
    )
}

fn name_is_taken(transaction: &Transaction<'_>, schedule: &Schedule) -> rusqlite::Result<bool> {
    transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM schedule_schedules WHERE name_key = ?1 AND id <> ?2)",
        params![schedule.name.to_lowercase(), schedule.id.to_string()],
        |row| row.get(0),
    )
}

fn stored_version(transaction: &Transaction<'_>, id: ScheduleId) -> rusqlite::Result<Option<u32>> {
    transaction
        .query_row(
            "SELECT version FROM schedule_schedules WHERE id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()
}

fn count_schedules(transaction: &Transaction<'_>, made_by: Option<&str>) -> rusqlite::Result<i64> {
    match made_by {
        Some(agent_id) => transaction.query_row(
            "SELECT COUNT(*) FROM schedule_schedules WHERE maker_kind = ?1 AND maker_agent_id = ?2",
            params![KIND_AGENT, agent_id],
            |row| row.get(0),
        ),
        None => transaction.query_row("SELECT COUNT(*) FROM schedule_schedules", [], |row| {
            row.get(0)
        }),
    }
}

fn upsert_schedule(transaction: &Transaction<'_>, schedule: &Schedule) -> rusqlite::Result<()> {
    let repeat = encode_repeat(&schedule.repeat);
    let target = encode_target(&schedule.target, schedule.last_temp.as_ref());
    let maker = encode_maker(&schedule.maker);
    let changer = encode_changer(&schedule.last_changer);
    let millis = |value: Option<Timestamp>| value.map(Timestamp::as_unix_millis);
    transaction.execute(
        UPSERT_SCHEDULE,
        params![
            schedule.id.to_string(),
            schedule.name,
            schedule.name.to_lowercase(),
            schedule.text,
            target.agent_id,
            repeat.kind,
            repeat.date,
            repeat.time,
            repeat.days,
            repeat.hours,
            schedule.switched_on,
            schedule.anchor.as_unix_millis(),
            millis(schedule.next_due),
            millis(schedule.last_handled_due),
            millis(schedule.last_missed),
            schedule.off_reason.map(OffReason::as_str),
            schedule.notified_since_success,
            target.kind,
            target.parent_id,
            target.cli_command,
            target.working_folder,
            target.own_worktree,
            target.last_temp_id,
            target.last_temp_name,
            maker.kind,
            maker.agent_id,
            maker.name,
            changer.kind,
            changer.agent_id,
            changer.name,
            schedule.version,
            schedule
                .reviewed_scope
                .as_ref()
                .map(|scope| scope.kind.as_str()),
            schedule.reviewed_scope.as_ref().map(|scope| &scope.id),
        ],
    )?;
    Ok(())
}

/// A unique violation on the name is a taken name; any other SQLite error is a
/// storage failure.
fn keep_outcome(
    outcome: rusqlite::Result<Result<(), ScheduleApplicationError>>,
    schedule: &Schedule,
) -> Result<(), ScheduleApplicationError> {
    match outcome {
        Ok(outcome) => outcome,
        Err(error) if is_unique_violation(&error) => Err(name_taken(schedule)),
        Err(error) => Err(storage_failure(&error)),
    }
}

fn save_schedule(
    connection: &mut Connection,
    schedule: &Schedule,
    cap: ScheduleCap,
) -> rusqlite::Result<Result<(), ScheduleApplicationError>> {
    // The write lock is taken at the start, so two saves at the cap run one
    // after the other and the second sees the first one's row.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if name_is_taken(&transaction, schedule)? {
        return Ok(Err(name_taken(schedule)));
    }
    if stored_version(&transaction, schedule.id)?.is_none()
        && count_schedules(&transaction, None)? >= i64::from(cap.get())
    {
        return Ok(Err(ScheduleApplicationError::CapReached { cap: cap.get() }));
    }
    upsert_schedule(&transaction, schedule)?;
    transaction.commit()?;
    Ok(Ok(()))
}

fn name_taken(schedule: &Schedule) -> ScheduleApplicationError {
    ScheduleApplicationError::NameTaken {
        name: schedule.name.clone(),
    }
}

/// A make is within both caps and does not replace a row; any other change
/// builds on the version stored now.
fn check_change_allowed(
    transaction: &Transaction<'_>,
    schedule: &Schedule,
    kind: ChangeKind,
    limits: SaveLimits,
) -> rusqlite::Result<Result<(), ScheduleApplicationError>> {
    let stored = stored_version(transaction, schedule.id)?;
    if kind != ChangeKind::Made {
        return Ok(match stored {
            None => Err(ScheduleApplicationError::Conflict(ConflictReason::Deleted)),
            Some(version) if version + 1 != schedule.version => {
                Err(ScheduleApplicationError::Conflict(ConflictReason::Changed))
            }
            Some(_) => Ok(()),
        });
    }
    if stored.is_some() {
        return Ok(Err(ScheduleApplicationError::Conflict(
            ConflictReason::Changed,
        )));
    }
    if count_schedules(transaction, None)? >= i64::from(limits.cap.get()) {
        return Ok(Err(ScheduleApplicationError::CapReached {
            cap: limits.cap.get(),
        }));
    }
    let made_by_agent = schedule.maker.agent_id().map(|id| id.to_string());
    if let Some(agent_id) = made_by_agent
        && count_schedules(transaction, Some(&agent_id))? >= i64::from(limits.per_agent_cap)
    {
        return Ok(Err(ScheduleApplicationError::PerAgentCapReached {
            cap: limits.per_agent_cap,
        }));
    }
    Ok(Ok(()))
}

fn save_changed(
    connection: &mut Connection,
    schedule: &Schedule,
    change: &ScheduleChange,
    limits: SaveLimits,
) -> rusqlite::Result<Result<(), ScheduleApplicationError>> {
    // One write lock covers the name, both caps, the version, and the rows.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if name_is_taken(&transaction, schedule)? {
        return Ok(Err(name_taken(schedule)));
    }
    let allowed = check_change_allowed(&transaction, schedule, change.kind, limits)?;
    if allowed.is_err() {
        return Ok(allowed);
    }
    upsert_schedule(&transaction, schedule)?;
    let id = schedule.id.to_string();
    let changer = encode_changer(&schedule.last_changer);
    transaction.execute(
        SET_REVISION,
        params![
            id,
            changer.kind,
            changer.agent_id,
            changer.name,
            schedule.version
        ],
    )?;
    insert_change(&transaction, change)?;
    transaction.commit()?;
    Ok(Ok(()))
}

fn insert_change(transaction: &Transaction<'_>, change: &ScheduleChange) -> rusqlite::Result<()> {
    let id = change.schedule_id.to_string();
    let changer = encode_changer(&change.changer);
    transaction.execute(
        INSERT_CHANGE,
        params![
            id,
            change.at.as_unix_millis(),
            changer.kind,
            changer.agent_id,
            changer.name,
            change.kind.as_str(),
            change.fields.join(FIELD_SEPARATOR),
        ],
    )?;
    transaction.execute(
        TRIM_CHANGES,
        params![id, i64::try_from(CHANGES_LIMIT).unwrap_or(i64::MAX)],
    )?;
    Ok(())
}

fn insert_run(connection: &mut Connection, run: &NewRun) -> rusqlite::Result<RunId> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let schedule_id = run.schedule_id.to_string();
    let outcome = run.outcome.as_ref();
    transaction.execute(
        "INSERT INTO schedule_runs (schedule_id, due, started, via, result, reason, queue_entry) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            schedule_id,
            run.due.as_unix_millis(),
            run.started.as_unix_millis(),
            run.via.as_str(),
            outcome.map(|outcome| outcome.result.as_str()),
            outcome.and_then(|outcome| outcome.reason.as_deref()),
            outcome.and_then(|outcome| outcome.queue_entry.as_deref()),
        ],
    )?;
    let id = transaction.last_insert_rowid();
    transaction.execute(
        "DELETE FROM schedule_runs WHERE schedule_id = ?1 \
         AND result IS NOT NULL AND result <> ?3 AND id NOT IN \
         (SELECT id FROM schedule_runs WHERE schedule_id = ?1 ORDER BY id DESC LIMIT ?2)",
        params![
            schedule_id,
            i64::try_from(HISTORY_LIMIT).unwrap_or(i64::MAX),
            RunResult::Waiting.as_str()
        ],
    )?;
    transaction.commit()?;
    Ok(RunId(id))
}

fn delete_schedule(
    connection: &mut Connection,
    id: ScheduleId,
    expected_version: Option<u32>,
) -> rusqlite::Result<Result<bool, ScheduleApplicationError>> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(expected) = expected_version {
        match stored_version(&transaction, id)? {
            None => return Ok(Ok(false)),
            Some(stored) if stored != expected => {
                return Ok(Err(ScheduleApplicationError::Conflict(
                    ConflictReason::Changed,
                )));
            }
            Some(_) => {}
        }
    }
    let id = id.to_string();
    for table in ["schedule_runs", "schedule_changes"] {
        transaction.execute(
            &format!("DELETE FROM {table} WHERE schedule_id = ?1"),
            params![id],
        )?;
    }
    let removed =
        transaction.execute("DELETE FROM schedule_schedules WHERE id = ?1", params![id])?;
    transaction.commit()?;
    Ok(Ok(removed > 0))
}

impl ScheduleStore for ScheduleRepository {
    fn list(&self) -> Result<Vec<Schedule>, ScheduleApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&format!("{SELECT_SCHEDULE} ORDER BY name_key"))
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map([], ScheduleRow::read)
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(ScheduleRow::into_schedule).collect()
    }

    fn get(&self, id: ScheduleId) -> Result<Option<Schedule>, ScheduleApplicationError> {
        let row = self
            .connection()
            .query_row(
                &format!("{SELECT_SCHEDULE} WHERE id = ?1"),
                params![id.to_string()],
                ScheduleRow::read,
            )
            .optional()
            .map_err(|error| storage_failure(&error))?;
        row.map(ScheduleRow::into_schedule).transpose()
    }

    fn save(&self, schedule: &Schedule, cap: ScheduleCap) -> Result<(), ScheduleApplicationError> {
        keep_outcome(
            save_schedule(&mut self.connection(), schedule, cap),
            schedule,
        )
    }

    fn save_change(
        &self,
        schedule: &Schedule,
        change: &ScheduleChange,
        limits: SaveLimits,
    ) -> Result<(), ScheduleApplicationError> {
        keep_outcome(
            save_changed(&mut self.connection(), schedule, change, limits),
            schedule,
        )
    }

    fn changes(&self, id: ScheduleId) -> Result<Vec<ScheduleChange>, ScheduleApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(SELECT_CHANGES)
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map(
                params![
                    id.to_string(),
                    i64::try_from(CHANGES_LIMIT).unwrap_or(i64::MAX)
                ],
                ChangeRow::read,
            )
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(ChangeRow::into_change).collect()
    }

    fn delete(
        &self,
        id: ScheduleId,
        expected_version: Option<u32>,
    ) -> Result<bool, ScheduleApplicationError> {
        delete_schedule(&mut self.connection(), id, expected_version)
            .map_err(|error| storage_failure(&error))?
    }

    fn record_run(&self, run: &NewRun) -> Result<RunId, ScheduleApplicationError> {
        insert_run(&mut self.connection(), run).map_err(|error| storage_failure(&error))
    }

    fn get_run(&self, id: RunId) -> Result<Option<ScheduleRun>, ScheduleApplicationError> {
        let row = self
            .connection()
            .query_row(
                &format!("{SELECT_RUN} WHERE id = ?1"),
                params![id.0],
                RunRow::read,
            )
            .optional()
            .map_err(|error| storage_failure(&error))?;
        row.map(RunRow::into_run).transpose()
    }

    fn settle_run(
        &self,
        id: RunId,
        outcome: &RunOutcome,
    ) -> Result<bool, ScheduleApplicationError> {
        let changed = self
            .connection()
            .execute(
                "UPDATE schedule_runs SET result = ?2, reason = ?3, queue_entry = ?4 \
                 WHERE id = ?1 AND (result IS NULL OR (result = ?5 AND ?6))",
                params![
                    id.0,
                    outcome.result.as_str(),
                    outcome.reason,
                    outcome.queue_entry,
                    RunResult::Waiting.as_str(),
                    outcome.result.settles_a_waiting_run()
                ],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(changed > 0)
    }

    fn record_run_temp(
        &self,
        id: RunId,
        temp: &LastTemp,
    ) -> Result<bool, ScheduleApplicationError> {
        let changed = self
            .connection()
            .execute(
                "UPDATE schedule_runs SET temp_id = ?2, temp_name = ?3 WHERE id = ?1",
                params![id.0, temp.id.to_string(), temp.name],
            )
            .map_err(|error| storage_failure(&error))?;
        Ok(changed > 0)
    }

    fn history(&self, id: ScheduleId) -> Result<Vec<ScheduleRun>, ScheduleApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare(&format!(
                "{SELECT_RUN} WHERE schedule_id = ?1 ORDER BY id DESC LIMIT ?2"
            ))
            .map_err(|error| storage_failure(&error))?;
        let rows = statement
            .query_map(
                params![
                    id.to_string(),
                    i64::try_from(HISTORY_LIMIT).unwrap_or(i64::MAX)
                ],
                RunRow::read,
            )
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))?;
        rows.into_iter().map(RunRow::into_run).collect()
    }

    fn fail_open_runs(
        &self,
        reason: &str,
        keep: &[RunId],
    ) -> Result<usize, ScheduleApplicationError> {
        // One placeholder per kept run, numbered after the three fixed ones.
        let kept_places = (0..keep.len())
            .map(|index| format!("?{}", index + 4))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "UPDATE schedule_runs SET result = ?1, reason = ?2 \
             WHERE (result IS NULL OR result = ?3) AND id NOT IN ({kept_places})"
        );
        let fixed = [
            Value::from(RunResult::Failed.as_str().to_owned()),
            Value::from(reason.to_owned()),
            Value::from(RunResult::Waiting.as_str().to_owned()),
        ];
        let kept = keep.iter().map(|id| Value::from(id.0));
        self.connection()
            .execute(&sql, params_from_iter(fixed.into_iter().chain(kept)))
            .map_err(|error| storage_failure(&error))
    }

    fn waiting_run_ids(&self) -> Result<Vec<RunId>, ScheduleApplicationError> {
        let connection = self.connection();
        let mut statement = connection
            .prepare("SELECT id FROM schedule_runs WHERE result = ?1 ORDER BY id")
            .map_err(|error| storage_failure(&error))?;
        statement
            .query_map(params![RunResult::Waiting.as_str()], |row| {
                row.get(0).map(RunId)
            })
            .map_err(|error| storage_failure(&error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| storage_failure(&error))
    }
}

#[cfg(test)]
#[path = "schedule_repository.tests.rs"]
mod tests;
