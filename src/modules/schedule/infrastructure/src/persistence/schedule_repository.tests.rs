// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;
use std::sync::Barrier;
use std::thread;

use jiff::civil::{Weekday, date, time};

use super::*;
use crate::persistence::SCRIPTS;
use schedule_domain::FIRST_VERSION;

fn open(path: &Path) -> Connection {
    let connection = Connection::open(path).expect("open");
    connection
        .busy_timeout(std::time::Duration::from_secs(10))
        .expect("timeout");
    let has_tables: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE name = 'schedule_schedules')",
            [],
            |row| row.get(0),
        )
        .expect("probe");
    if !has_tables {
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
    }
    connection
}

fn repository_at(path: &Path) -> ScheduleRepository {
    ScheduleRepository::new(Arc::new(Mutex::new(open(path))))
}

fn memory_repository() -> ScheduleRepository {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    ScheduleRepository::new(Arc::new(Mutex::new(connection)))
}

fn cap(value: i64) -> ScheduleCap {
    ScheduleCap::new(value).expect("cap")
}

fn schedule(number: u128, name: &str, repeat: Repeat) -> Schedule {
    Schedule {
        id: ScheduleId::from_u128(number),
        name: name.to_owned(),
        text: "ship the report".to_owned(),
        target: Target::Agent(AgentId::from_u128(100 + number)),
        repeat,
        switched_on: true,
        anchor: Timestamp::from_unix_millis(1_000),
        next_due: Some(Timestamp::from_unix_millis(5_000)),
        last_handled_due: Some(Timestamp::from_unix_millis(2_000)),
        last_missed: Some(Timestamp::from_unix_millis(1_500)),
        off_reason: None,
        notified_since_success: true,
        last_temp: None,
        reviewed_scope: None,
        maker: Actor::Person,
        last_changer: Changer::Person,
        version: FIRST_VERSION,
    }
}

fn hourly(number: u128, name: &str) -> Schedule {
    schedule(number, name, Repeat::EveryHours { hours: 3 })
}

fn run(schedule_number: u128, due: i64, outcome: Option<RunOutcome>) -> NewRun {
    NewRun {
        schedule_id: ScheduleId::from_u128(schedule_number),
        due: Timestamp::from_unix_millis(due),
        started: Timestamp::from_unix_millis(due + 1),
        via: RunVia::Due,
        outcome,
    }
}

fn outcome(result: RunResult) -> RunOutcome {
    RunOutcome {
        result,
        reason: Some("because".to_owned()),
        queue_entry: None,
    }
}

#[test]
fn every_repeat_and_field_survives_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    let mut off = hourly(5, "Off");
    off.switched_on = false;
    off.off_reason = Some(OffReason::TimeMissed);
    off.next_due = None;
    off.last_handled_due = None;
    off.last_missed = None;
    let schedules = [
        schedule(
            1,
            "Once",
            Repeat::Once {
                date: date(2026, 6, 10),
                time: time(9, 30, 0, 0),
            },
        ),
        schedule(
            2,
            "Daily",
            Repeat::Daily {
                time: time(8, 0, 0, 0),
            },
        ),
        schedule(
            3,
            "Weekly",
            Repeat::Weekly {
                days: vec![Weekday::Monday, Weekday::Sunday],
                time: time(23, 59, 0, 0),
            },
        ),
        hourly(4, "Hours"),
        off,
    ];
    let first_run;
    {
        let repository = repository_at(&path);
        for schedule in &schedules {
            repository.save(schedule, cap(50)).expect("save");
        }
        first_run = repository
            .record_run(&run(1, 10, Some(outcome(RunResult::Missed))))
            .expect("run");
    }

    let repository = repository_at(&path);
    let mut expected = schedules.to_vec();
    expected.sort_by_key(|schedule| schedule.name.to_lowercase());
    assert_eq!(repository.list().expect("list"), expected);
    assert_eq!(
        repository.get(schedules[3].id).expect("get"),
        Some(schedules[3].clone())
    );
    let kept = repository.get_run(first_run).expect("run").expect("row");
    assert_eq!(kept.outcome, Some(outcome(RunResult::Missed)));
}

#[test]
fn the_template_refused_reason_survives_a_reopen() {
    let repository = memory_repository();
    let mut refused = hourly(1, "Refused");
    refused.switched_on = false;
    refused.off_reason = Some(OffReason::TemplateRefused);
    repository.save(&refused, cap(50)).expect("save");
    assert_eq!(repository.list().expect("list"), [refused]);
}

/// The repository of today names the columns of `0009_schedule_memory_reviews.sql`
/// in each statement, so a table of an older script needs them to be read.
fn add_columns_of_reviews(connection: &Connection) {
    if connection
        .prepare("SELECT reviewed_kind, reviewed_id FROM schedule_schedules")
        .is_err()
    {
        connection
            .execute_batch(
                "ALTER TABLE schedule_schedules ADD COLUMN reviewed_kind TEXT; \
                 ALTER TABLE schedule_schedules ADD COLUMN reviewed_id TEXT;",
            )
            .expect("columns of reviews");
    }
}

#[test]
fn the_script_of_the_agent_archived_reason_keeps_every_schedule_and_run() {
    assert_script_keeps_every_schedule_and_run(7);
}

#[test]
fn the_script_of_the_memory_reviews_keeps_every_schedule_and_run() {
    assert_script_keeps_every_schedule_and_run(8);
}

fn assert_script_keeps_every_schedule_and_run(script_index: usize) {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    for script in &SCRIPTS[..script_index] {
        connection.execute_batch(script).expect("older script");
    }
    add_columns_of_reviews(&connection);
    let shared = Arc::new(Mutex::new(connection));
    let repository = ScheduleRepository::new(Arc::clone(&shared));
    let mut kept = hourly(1, "Kept");
    kept.switched_on = false;
    kept.off_reason = Some(OffReason::SwitchedOffByPerson);
    repository.save(&kept, cap(50)).expect("save");
    let mut imported = hourly(2, "Imported");
    imported.switched_on = false;
    imported.off_reason = Some(OffReason::Imported);
    repository.save(&imported, cap(50)).expect("save");
    repository
        .record_run(&run(1, 10, Some(outcome(RunResult::Missed))))
        .expect("run before the script");
    let before = repository.list().expect("list");

    {
        let connection = shared.lock().expect("lock");
        connection
            .execute_batch(SCRIPTS[script_index])
            .expect("the script");
        add_columns_of_reviews(&connection);
    }

    assert_eq!(repository.list().expect("list"), before);
    assert_eq!(before.len(), 2);
    assert_eq!(
        repository
            .history(ScheduleId::from_u128(1))
            .expect("history")
            .len(),
        1
    );
}

#[test]
fn a_save_with_an_existing_id_replaces_the_row() {
    let repository = memory_repository();
    repository
        .save(&hourly(1, "Hours"), cap(50))
        .expect("insert");
    let mut changed = hourly(1, "Hours");
    changed.text = "new text".to_owned();
    changed.switched_on = false;
    repository
        .save(&changed, cap(1))
        .expect("replace at the cap");
    assert_eq!(repository.list().expect("list"), [changed]);
}

#[test]
fn a_name_is_unique_without_case() {
    let repository = memory_repository();
    repository
        .save(&hourly(1, "Nightly"), cap(50))
        .expect("first");
    assert_eq!(
        repository.save(&hourly(2, "NIGHTLY"), cap(50)),
        Err(ScheduleApplicationError::NameTaken {
            name: "NIGHTLY".to_owned()
        })
    );
    repository
        .save(&hourly(1, "nightly"), cap(50))
        .expect("own name in other case");
    assert_eq!(repository.list().expect("list").len(), 1);
}

#[test]
fn the_cap_refuses_an_insert_past_the_cap() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(2)).expect("one");
    repository.save(&hourly(2, "Two"), cap(2)).expect("two");
    assert_eq!(
        repository.save(&hourly(3, "Three"), cap(2)),
        Err(ScheduleApplicationError::CapReached { cap: 2 })
    );
    assert_eq!(repository.list().expect("list").len(), 2);
}

#[test]
fn two_saves_at_the_cap_keep_exactly_one() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    drop(open(&path));
    let barrier = Arc::new(Barrier::new(2));
    let workers: Vec<_> = (1..=2_u128)
        .map(|number| {
            let path = path.clone();
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || {
                let repository = repository_at(&path);
                barrier.wait();
                repository.save(&hourly(number, &format!("Schedule {number}")), cap(1))
            })
        })
        .collect();
    let results: Vec<_> = workers
        .into_iter()
        .map(|worker| worker.join().expect("thread"))
        .collect();

    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    assert!(results.contains(&Err(ScheduleApplicationError::CapReached { cap: 1 })));
    assert_eq!(repository_at(&path).list().expect("list").len(), 1);
}

#[test]
fn the_history_keeps_the_newest_twenty_runs_of_each_schedule() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    repository.save(&hourly(2, "Two"), cap(50)).expect("two");
    repository
        .record_run(&run(2, 0, Some(outcome(RunResult::Submitted))))
        .expect("other");
    for due in 1..=25 {
        repository
            .record_run(&run(1, due, Some(outcome(RunResult::Submitted))))
            .expect("run");
    }
    let history = repository
        .history(ScheduleId::from_u128(1))
        .expect("history");
    let dues: Vec<i64> = history.iter().map(|run| run.due.as_unix_millis()).collect();
    assert_eq!(dues, (6..=25).rev().collect::<Vec<_>>());
    assert_eq!(
        repository
            .history(ScheduleId::from_u128(2))
            .expect("other")
            .len(),
        1
    );
    let rows: i64 = repository
        .connection()
        .query_row(
            "SELECT COUNT(*) FROM schedule_runs WHERE schedule_id = ?1",
            params![ScheduleId::from_u128(1).to_string()],
            |row| row.get(0),
        )
        .expect("count");
    assert_eq!(rows, 20);
}

#[test]
fn an_open_run_settles_and_a_waiting_run_settles_again() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    let id = repository.record_run(&run(1, 1, None)).expect("open");
    assert_eq!(
        repository.get_run(id).expect("get").expect("row").outcome,
        None
    );
    let waiting = RunOutcome {
        result: RunResult::Waiting,
        reason: None,
        queue_entry: Some("entry-7".to_owned()),
    };
    assert_eq!(repository.settle_run(id, &waiting), Ok(true));
    assert_eq!(
        repository.get_run(id).expect("get").expect("row").outcome,
        Some(waiting)
    );
    assert_eq!(
        repository.settle_run(RunId(999), &outcome(RunResult::Failed)),
        Ok(false)
    );
}

#[test]
fn open_and_waiting_runs_are_failed_at_a_start_and_settled_ones_stay() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    let open = repository.record_run(&run(1, 1, None)).expect("open");
    let done = repository
        .record_run(&run(1, 2, Some(outcome(RunResult::Submitted))))
        .expect("done");
    let waiting = repository
        .record_run(&run(1, 3, Some(outcome(RunResult::Waiting))))
        .expect("waiting");

    assert_eq!(repository.fail_open_runs("the server stopped", &[]), Ok(2));

    let failed = repository
        .get_run(open)
        .expect("get")
        .expect("row")
        .outcome
        .expect("outcome");
    assert_eq!(failed.result, RunResult::Failed);
    assert_eq!(failed.reason.as_deref(), Some("the server stopped"));
    assert_eq!(
        repository.get_run(done).expect("get").expect("row").outcome,
        Some(outcome(RunResult::Submitted))
    );
    let failed_waiting = repository
        .get_run(waiting)
        .expect("get")
        .expect("row")
        .outcome
        .expect("outcome");
    assert_eq!(failed_waiting.result, RunResult::Failed);
    assert_eq!(failed_waiting.reason.as_deref(), Some("the server stopped"));
}

#[test]
fn a_kept_waiting_run_stays_waiting_at_a_start_and_the_others_fail() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    let kept = repository
        .record_run(&run(1, 1, Some(outcome(RunResult::Waiting))))
        .expect("kept");
    let lost = repository
        .record_run(&run(1, 2, Some(outcome(RunResult::Waiting))))
        .expect("lost");
    let open = repository.record_run(&run(1, 3, None)).expect("open");

    assert_eq!(
        repository.waiting_run_ids(),
        Ok(vec![kept, lost]),
        "only waiting runs are listed"
    );
    assert_eq!(
        repository.fail_open_runs("the server stopped", &[kept]),
        Ok(2)
    );

    let result_of = |id| {
        repository
            .get_run(id)
            .expect("get")
            .expect("row")
            .outcome
            .expect("outcome")
            .result
    };
    assert_eq!(result_of(kept), RunResult::Waiting);
    assert_eq!(result_of(lost), RunResult::Failed);
    assert_eq!(result_of(open), RunResult::Failed);
}

#[test]
fn the_history_trim_keeps_open_and_waiting_rows() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    let open = repository.record_run(&run(1, 1, None)).expect("open");
    let waiting = repository
        .record_run(&run(1, 2, Some(outcome(RunResult::Waiting))))
        .expect("waiting");
    for due in 3..=30 {
        repository
            .record_run(&run(1, due, Some(outcome(RunResult::Submitted))))
            .expect("run");
    }
    for id in [open, waiting] {
        assert!(repository.get_run(id).expect("get").is_some());
    }
    let rows: i64 = repository
        .connection()
        .query_row("SELECT COUNT(*) FROM schedule_runs", [], |row| row.get(0))
        .expect("count");
    assert_eq!(rows, 22);
}

#[test]
fn a_settled_run_takes_no_late_result() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    let id = repository.record_run(&run(1, 1, None)).expect("open");
    assert_eq!(
        repository.settle_run(id, &outcome(RunResult::Submitted)),
        Ok(true)
    );
    assert_eq!(
        repository.settle_run(id, &outcome(RunResult::Waiting)),
        Ok(false)
    );
    assert_eq!(
        repository.get_run(id).expect("get").expect("row").outcome,
        Some(outcome(RunResult::Submitted))
    );
}

#[test]
fn delete_removes_the_schedule_and_its_history() {
    let repository = memory_repository();
    repository.save(&hourly(1, "One"), cap(50)).expect("one");
    repository.record_run(&run(1, 1, None)).expect("run");
    assert_eq!(repository.delete(ScheduleId::from_u128(1), None), Ok(true));
    assert_eq!(repository.delete(ScheduleId::from_u128(1), None), Ok(false));
    assert_eq!(repository.list().expect("list"), []);
    assert_eq!(repository.history(ScheduleId::from_u128(1)), Ok(vec![]));
}

#[test]
fn a_damaged_row_is_a_storage_failure_not_a_schedule() {
    let repository = memory_repository();
    let daily = Repeat::Daily {
        time: time(8, 0, 0, 0),
    };
    repository
        .save(&schedule(1, "One", daily), cap(50))
        .expect("one");
    // The checks refuse a missing column; a time that no HH:MM reads still
    // reaches the decoder.
    repository
        .connection()
        .execute(
            "UPDATE schedule_schedules SET repeat_time = 'not a time'",
            [],
        )
        .expect("damage");
    assert!(matches!(
        repository.list(),
        Err(ScheduleApplicationError::Storage { .. })
    ));
}

const INSERT_DAILY: &str = "INSERT INTO schedule_schedules (id, name, name_key, text, \
    target_agent_id, repeat_kind, repeat_time, switched_on, anchor, notified_since_success) \
    VALUES ('s1', 'Nightly', 'nightly', 'go', 'a1', 'daily', '08:00', 1, 0, 0)";

#[test]
fn a_database_of_the_first_script_keeps_its_schedules_and_runs_through_the_checks() {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    connection.execute_batch(SCRIPTS[0]).expect("first script");
    connection.execute_batch(INSERT_DAILY).expect("schedule");
    connection
        .execute_batch(
            "INSERT INTO schedule_runs (schedule_id, due, started, via, result) \
             VALUES ('s1', 1, 2, 'due', 'submitted'), ('s1', 3, 4, 'now', NULL)",
        )
        .expect("runs");

    connection.execute_batch(SCRIPTS[1]).expect("second script");

    let runs: Vec<(i64, i64, Option<String>)> = connection
        .prepare("SELECT id, due, result FROM schedule_runs ORDER BY id")
        .expect("prepare")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .expect("query")
        .map(|row| row.expect("row"))
        .collect();
    assert_eq!(
        runs,
        [(1, 1, Some("submitted".to_owned())), (2, 3, None)],
        "the runs and their ids survive the rebuild"
    );
    connection
        .execute_batch("DELETE FROM schedule_schedules WHERE id = 's1'")
        .expect("delete");
    let left: i64 = connection
        .query_row("SELECT COUNT(*) FROM schedule_runs", [], |row| row.get(0))
        .expect("count");
    assert_eq!(left, 0, "the history still goes with its schedule");
}

#[test]
fn the_checks_refuse_rows_that_the_rules_never_make() {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection.execute_batch(INSERT_DAILY).expect("a good row");

    let refused = [
        ("name", "UPDATE schedule_schedules SET name = ''"),
        (
            "name length",
            &format!("UPDATE schedule_schedules SET name = '{}'", "a".repeat(101)),
        ),
        ("text", "UPDATE schedule_schedules SET text = ''"),
        (
            "text length",
            &format!(
                "UPDATE schedule_schedules SET text = '{}'",
                "a".repeat(8193)
            ),
        ),
        (
            "hours zero",
            "UPDATE schedule_schedules SET repeat_kind = 'every_hours', repeat_time = NULL, \
             repeat_hours = 0",
        ),
        (
            "hours over the range",
            "UPDATE schedule_schedules SET repeat_kind = 'every_hours', repeat_time = NULL, \
             repeat_hours = 169",
        ),
        (
            "a daily repeat without its time",
            "UPDATE schedule_schedules SET repeat_time = NULL",
        ),
        (
            "a weekly repeat without a day",
            "UPDATE schedule_schedules SET repeat_kind = 'weekly', repeat_days = ''",
        ),
        (
            "a once repeat without its date",
            "UPDATE schedule_schedules SET repeat_kind = 'once'",
        ),
        (
            "a run result that is none of the eight",
            "INSERT INTO schedule_runs (schedule_id, due, started, via, result) \
             VALUES ('s1', 1, 2, 'due', 'bogus')",
        ),
    ];
    for (what, statement) in refused {
        assert!(connection.execute_batch(statement).is_err(), "{what}");
    }
    connection
        .execute_batch(
            "UPDATE schedule_schedules SET name = 'x', repeat_kind = 'every_hours', \
             repeat_time = NULL, repeat_hours = 168",
        )
        .expect("the limits themselves are allowed");
}

#[test]
fn a_name_whose_lower_case_is_longer_than_the_name_is_stored() {
    let repository = memory_repository();
    // A capital I with a dot lower-cases to 2 code points, so the key of a
    // name of 100 of them has 200.
    let name = "\u{130}".repeat(100);

    repository
        .save(&hourly(1, &name), cap(50))
        .expect("a valid name is never a storage failure");

    assert_eq!(repository.list().expect("list")[0].name, name);
}

fn new_temp(number: u128, name: &str) -> Schedule {
    let mut schedule = hourly(number, name);
    schedule.target = Target::NewTemp(TempTemplate {
        parent: AgentId::from_u128(200 + number),
        cli_command: "claude --model fast".to_owned(),
        working_folder: "/work/reports".to_owned(),
        own_worktree: false,
    });
    schedule
}

fn last_temp(number: u128) -> LastTemp {
    LastTemp {
        id: AgentId::from_u128(300 + number),
        name: format!("Report {number}"),
    }
}

#[test]
fn both_target_kinds_survive_a_reopen_with_the_last_temp_and_the_off_reason() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    let mut ran = new_temp(1, "Ran");
    ran.last_temp = Some(last_temp(1));
    let mut worktree_on = new_temp(2, "Worktree");
    if let Target::NewTemp(template) = &mut worktree_on.target {
        template.own_worktree = true;
    }
    let mut orphan = new_temp(3, "Orphan");
    orphan.switched_on = false;
    orphan.next_due = None;
    orphan.off_reason = Some(OffReason::ParentRemoved);
    let schedules = [ran, worktree_on, orphan, hourly(4, "Agent")];
    {
        let repository = repository_at(&path);
        for schedule in &schedules {
            repository.save(schedule, cap(50)).expect("save");
        }
    }

    let repository = repository_at(&path);
    for schedule in &schedules {
        assert_eq!(
            repository.get(schedule.id).expect("get").as_ref(),
            Some(schedule)
        );
    }
    assert_eq!(repository.list().expect("list").len(), schedules.len());
}

#[test]
fn an_edit_from_a_new_temp_to_an_agent_clears_the_template_columns() {
    let repository = memory_repository();
    let mut temp = new_temp(1, "Report");
    temp.last_temp = Some(last_temp(1));
    repository.save(&temp, cap(50)).expect("save");
    let mut agent = hourly(1, "Report");
    agent.id = temp.id;
    repository.save(&agent, cap(50)).expect("edit");
    assert_eq!(repository.get(temp.id).expect("get"), Some(agent));
}

#[test]
fn rows_of_every_old_kind_and_result_load_as_agent_schedules_after_the_migration() {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    for script in &SCRIPTS[..2] {
        connection.execute_batch(script).expect("old script");
    }
    let id = |number: u128| ScheduleId::from_u128(number).to_string();
    let agent = |number: u128| AgentId::from_u128(number).to_string();
    let reasons = [None, Some("target_deleted"), Some("time_missed")];
    for (index, reason) in reasons.iter().enumerate() {
        let number = u128::try_from(index).expect("index") + 1;
        connection
            .execute(
                "INSERT INTO schedule_schedules (id, name, name_key, text, target_agent_id, \
                 repeat_kind, repeat_time, switched_on, anchor, notified_since_success, \
                 off_reason) VALUES (?1, ?2, ?2, 'go', ?3, 'daily', '08:00', 0, 0, 0, ?4)",
                params![id(number), format!("s{number}"), agent(number), reason],
            )
            .expect("old schedule");
    }
    let results = [
        None,
        Some("submitted"),
        Some("waiting"),
        Some("unsubmitted"),
        Some("withdrawn"),
        Some("refused"),
        Some("skipped"),
        Some("failed"),
        Some("missed"),
    ];
    for result in results {
        connection
            .execute(
                "INSERT INTO schedule_runs (schedule_id, due, started, via, result, reason) \
                 VALUES (?1, 1, 2, 'due', ?2, 'why')",
                params![id(1), result],
            )
            .expect("old run");
    }

    connection.execute_batch(SCRIPTS[2]).expect("third script");
    // The loader reads the columns of the newest script.
    for script in &SCRIPTS[3..] {
        connection.execute_batch(script).expect("later script");
    }

    let repository = ScheduleRepository::new(Arc::new(Mutex::new(connection)));
    let loaded = repository.list().expect("list");
    assert_eq!(loaded.len(), 3);
    for (index, schedule) in loaded.iter().enumerate() {
        let number = u128::try_from(index).expect("index") + 1;
        assert_eq!(schedule.target, Target::Agent(AgentId::from_u128(number)));
        assert_eq!(schedule.last_temp, None);
        assert_eq!(
            schedule.off_reason,
            reasons[index].and_then(OffReason::parse)
        );
    }
    let kept: Vec<Option<String>> = repository
        .history(ScheduleId::from_u128(1))
        .expect("history")
        .iter()
        .rev()
        .map(|run| {
            assert_eq!(run.temp, None);
            run.outcome
                .as_ref()
                .map(|outcome| outcome.result.as_str().to_owned())
        })
        .collect();
    let expected: Vec<Option<String>> = results
        .iter()
        .map(|result| result.map(str::to_owned))
        .collect();
    assert_eq!(kept, expected);
}

#[test]
fn the_target_check_refuses_a_half_set_kind() {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection.execute_batch(INSERT_DAILY).expect("a good row");
    let refused = [
        (
            "an agent without its agent",
            "UPDATE schedule_schedules SET target_agent_id = NULL",
        ),
        (
            "an agent that also has a parent",
            "UPDATE schedule_schedules SET temp_parent_id = 'p'",
        ),
        (
            "an agent with a last temp",
            "UPDATE schedule_schedules SET last_temp_id = 'a', last_temp_name = 'n'",
        ),
        (
            "a kind that is neither",
            "UPDATE schedule_schedules SET target_kind = 'other'",
        ),
        (
            "a new temp with no field set",
            "UPDATE schedule_schedules SET target_kind = 'new_temp', target_agent_id = NULL",
        ),
        (
            "a new temp that keeps its agent",
            "UPDATE schedule_schedules SET target_kind = 'new_temp', temp_parent_id = 'p', \
             temp_cli_command = 'c', temp_working_folder = '/w', temp_own_worktree = 1",
        ),
        (
            "a new temp without its folder",
            "UPDATE schedule_schedules SET target_kind = 'new_temp', target_agent_id = NULL, \
             temp_parent_id = 'p', temp_cli_command = 'c', temp_own_worktree = 1",
        ),
        (
            "a new temp with a blank command",
            "UPDATE schedule_schedules SET target_kind = 'new_temp', target_agent_id = NULL, \
             temp_parent_id = 'p', temp_cli_command = ' ', temp_working_folder = '/w', \
             temp_own_worktree = 1",
        ),
        (
            "a new temp with half a last temp",
            "UPDATE schedule_schedules SET target_kind = 'new_temp', target_agent_id = NULL, \
             temp_parent_id = 'p', temp_cli_command = 'c', temp_working_folder = '/w', \
             temp_own_worktree = 1, last_temp_id = 'a'",
        ),
        (
            "an off reason that is none of the three",
            "UPDATE schedule_schedules SET off_reason = 'bogus'",
        ),
    ];
    for (what, statement) in refused {
        assert!(connection.execute_batch(statement).is_err(), "{what}");
    }
    connection
        .execute_batch(
            "UPDATE schedule_schedules SET target_kind = 'new_temp', target_agent_id = NULL, \
             temp_parent_id = 'p', temp_cli_command = 'c', temp_working_folder = '/w', \
             temp_own_worktree = 0, last_temp_id = 'a', last_temp_name = 'n', \
             off_reason = 'parent_removed'",
        )
        .expect("a whole new-temp row is allowed");
}

#[test]
fn the_history_keeps_the_temp_of_a_run_across_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    let temp = last_temp(1);
    let (with_temp, without_temp);
    {
        let repository = repository_at(&path);
        repository
            .save(&new_temp(1, "Report"), cap(50))
            .expect("save");
        with_temp = repository.record_run(&run(1, 10, None)).expect("run");
        without_temp = repository
            .record_run(&run(1, 20, Some(outcome(RunResult::Failed))))
            .expect("run");
        assert!(repository.record_run_temp(with_temp, &temp).expect("temp"));
        assert!(
            repository
                .settle_run(with_temp, &outcome(RunResult::Submitted))
                .expect("settle")
        );
        assert!(
            !repository
                .record_run_temp(RunId(99), &temp)
                .expect("unknown")
        );
    }

    let repository = repository_at(&path);
    let kept = repository.get_run(with_temp).expect("get").expect("row");
    assert_eq!(kept.temp, Some(temp));
    assert_eq!(kept.outcome, Some(outcome(RunResult::Submitted)));
    let plain = repository.get_run(without_temp).expect("get").expect("row");
    assert_eq!(plain.temp, None);
    let history = repository
        .history(ScheduleId::from_u128(1))
        .expect("history");
    assert_eq!(history[1].temp, kept.temp);
}

fn lead(number: u128) -> Actor {
    Actor::Agent {
        id: AgentId::from_u128(number),
        name: format!("Lead {number}"),
    }
}

fn made_by(number: u128, name: &str, maker: &Actor) -> Schedule {
    Schedule {
        maker: maker.clone(),
        last_changer: maker.as_changer(),
        ..hourly(number, name)
    }
}

fn limits(cap_value: i64, per_agent_cap: u32) -> SaveLimits {
    SaveLimits {
        cap: cap(cap_value),
        per_agent_cap,
    }
}

fn change_of(schedule: &Schedule, kind: ChangeKind, fields: &[&str]) -> ScheduleChange {
    ScheduleChange {
        schedule_id: schedule.id,
        at: Timestamp::from_unix_millis(9_000),
        changer: schedule.last_changer.clone(),
        kind,
        fields: fields.iter().map(|field| (*field).to_owned()).collect(),
    }
}

fn make(repository: &ScheduleRepository, schedule: &Schedule) {
    repository
        .save_change(
            schedule,
            &change_of(schedule, ChangeKind::Made, &[]),
            limits(50, 10),
        )
        .expect("made");
}

fn edit(
    repository: &ScheduleRepository,
    schedule: &Schedule,
) -> Result<(), ScheduleApplicationError> {
    let change = change_of(schedule, ChangeKind::Edited, &["text"]);
    repository.save_change(schedule, &change, limits(50, 10))
}

#[test]
fn a_maker_a_last_changer_and_a_version_survive_a_reopen() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    let mut schedule = made_by(1, "One", &lead(7));
    schedule.last_changer = Changer::Office;
    schedule.version = 4;
    repository_at(&path)
        .save(&schedule, cap(50))
        .expect("saved");
    assert_eq!(repository_at(&path).get(schedule.id), Ok(Some(schedule)));
}

#[test]
fn a_run_save_never_changes_the_maker_the_last_changer_or_the_version() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    let mut after_run = Schedule {
        maker: Actor::Person,
        last_changer: Changer::Person,
        version: 1,
        next_due: None,
        ..made.clone()
    };
    after_run.notified_since_success = false;
    repository.save(&after_run, cap(50)).expect("run save");
    let stored = repository.get(made.id).expect("get").expect("there");
    assert_eq!(stored.maker, made.maker);
    assert_eq!(stored.last_changer, made.last_changer);
    assert_eq!(stored.version, FIRST_VERSION);
    assert_eq!(stored.next_due, None);
}

#[test]
fn each_kept_change_raises_the_version_and_joins_the_list() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    let mut edited = Schedule {
        version: 2,
        last_changer: Changer::Person,
        ..made.clone()
    };
    edit(&repository, &edited).expect("edit");
    edited = Schedule {
        version: 3,
        last_changer: Changer::Office,
        switched_on: false,
        ..edited
    };
    repository
        .save_change(
            &edited,
            &change_of(&edited, ChangeKind::SwitchedOff, &["switched_on"]),
            limits(50, 10),
        )
        .expect("switch");
    assert_eq!(repository.get(made.id), Ok(Some(edited.clone())));
    let kinds: Vec<_> = repository
        .changes(made.id)
        .expect("changes")
        .iter()
        .map(|change| (change.kind, change.changer.clone(), change.fields.clone()))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                ChangeKind::SwitchedOff,
                Changer::Office,
                vec!["switched_on".to_owned()]
            ),
            (ChangeKind::Edited, Changer::Person, vec!["text".to_owned()]),
            (ChangeKind::Made, made.last_changer.clone(), vec![]),
        ]
    );
}

#[test]
fn a_change_that_builds_on_an_old_version_is_a_conflict_and_keeps_nothing() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    let first = Schedule {
        version: 2,
        ..made.clone()
    };
    edit(&repository, &first).expect("first");
    let stale = Schedule {
        version: 2,
        text: "late".to_owned(),
        ..made.clone()
    };
    assert_eq!(
        edit(&repository, &stale),
        Err(ScheduleApplicationError::Conflict(ConflictReason::Changed))
    );
    assert_eq!(repository.get(made.id), Ok(Some(first)));
    assert_eq!(repository.changes(made.id).expect("changes").len(), 2);
}

#[test]
fn a_change_of_a_deleted_schedule_is_a_conflict() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    assert_eq!(repository.delete(made.id, Some(1)), Ok(true));
    let late = Schedule {
        version: 2,
        ..made.clone()
    };
    assert_eq!(
        edit(&repository, &late),
        Err(ScheduleApplicationError::Conflict(ConflictReason::Deleted))
    );
    assert_eq!(repository.list(), Ok(vec![]));
}

#[test]
fn a_delete_names_the_version_it_saw() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    assert_eq!(
        repository.delete(made.id, Some(5)),
        Err(ScheduleApplicationError::Conflict(ConflictReason::Changed))
    );
    assert_eq!(
        repository.delete(ScheduleId::from_u128(9), Some(1)),
        Ok(false)
    );
    assert_eq!(repository.list().expect("list").len(), 1);
    assert_eq!(repository.delete(made.id, Some(1)), Ok(true));
}

#[test]
fn the_list_of_changes_dies_with_its_schedule() {
    let repository = memory_repository();
    let made = made_by(1, "One", &lead(7));
    make(&repository, &made);
    repository.delete(made.id, None).expect("delete");
    assert_eq!(repository.changes(made.id), Ok(vec![]));
    let left: i64 = repository
        .connection()
        .query_row("SELECT COUNT(*) FROM schedule_changes", [], |row| {
            row.get(0)
        })
        .expect("count");
    assert_eq!(left, 0);
}

#[test]
fn the_list_keeps_the_newest_changes_only() {
    let repository = memory_repository();
    let mut schedule = made_by(1, "One", &lead(7));
    make(&repository, &schedule);
    for version in 2..=u32::try_from(CHANGES_LIMIT).expect("limit") + 5 {
        schedule.version = version;
        edit(&repository, &schedule).expect("edit");
    }
    let changes = repository.changes(schedule.id).expect("changes");
    assert_eq!(changes.len(), CHANGES_LIMIT);
    assert_eq!(changes[0].kind, ChangeKind::Edited);
}

#[test]
fn the_cap_per_agent_counts_only_that_agents_schedules() {
    let repository = memory_repository();
    let one = lead(7);
    for (number, name) in [(1, "A"), (2, "B")] {
        make(&repository, &made_by(number, name, &one));
    }
    make(&repository, &made_by(3, "Person", &Actor::Person));
    let third = made_by(4, "C", &one);
    assert_eq!(
        repository.save_change(
            &third,
            &change_of(&third, ChangeKind::Made, &[]),
            limits(50, 2)
        ),
        Err(ScheduleApplicationError::PerAgentCapReached { cap: 2 })
    );
    let other = made_by(5, "D", &lead(8));
    repository
        .save_change(
            &other,
            &change_of(&other, ChangeKind::Made, &[]),
            limits(50, 2),
        )
        .expect("another agent has its own count");
    let person = made_by(6, "E", &Actor::Person);
    repository
        .save_change(
            &person,
            &change_of(&person, ChangeKind::Made, &[]),
            limits(50, 2),
        )
        .expect("the person has no per agent cap");
    assert_eq!(repository.list().expect("list").len(), 5);
}

#[test]
fn the_schedule_cap_and_the_cap_per_agent_are_checked_in_one_lock() {
    let folder = tempfile::tempdir().expect("folder");
    let path = folder.path().join("office.db");
    drop(open(&path));
    let barrier = Arc::new(Barrier::new(4));
    let handles: Vec<_> = (1..=4)
        .map(|number| {
            let barrier = barrier.clone();
            let repository = repository_at(&path);
            thread::spawn(move || {
                let schedule = made_by(number, &format!("S{number}"), &lead(7));
                barrier.wait();
                repository.save_change(
                    &schedule,
                    &change_of(&schedule, ChangeKind::Made, &[]),
                    limits(50, 2),
                )
            })
        })
        .collect();
    let kept = handles
        .into_iter()
        .flat_map(|handle| handle.join().expect("thread"))
        .count();
    assert_eq!(kept, 2);
    assert_eq!(repository_at(&path).list().expect("list").len(), 2);
}

#[test]
fn the_schedule_cap_refuses_a_make_and_a_taken_name_is_refused() {
    let repository = memory_repository();
    make(&repository, &made_by(1, "One", &lead(7)));
    let full = made_by(2, "Two", &lead(8));
    assert_eq!(
        repository.save_change(
            &full,
            &change_of(&full, ChangeKind::Made, &[]),
            limits(1, 10)
        ),
        Err(ScheduleApplicationError::CapReached { cap: 1 })
    );
    let twin = made_by(3, "ONE", &lead(8));
    assert_eq!(
        repository.save_change(
            &twin,
            &change_of(&twin, ChangeKind::Made, &[]),
            limits(50, 10)
        ),
        Err(ScheduleApplicationError::NameTaken {
            name: "ONE".to_owned()
        })
    );
}

#[test]
fn a_new_policy_off_reason_is_stored_and_loaded() {
    let repository = memory_repository();
    for (number, reason) in [
        OffReason::AgentSwitchOff,
        OffReason::MakerGone,
        OffReason::MakerRole,
        OffReason::OutOfSubtree,
        OffReason::ChangedByAgent,
        OffReason::SwitchedOffByPerson,
        OffReason::AgentArchived,
    ]
    .into_iter()
    .enumerate()
    {
        let number = u128::try_from(number).expect("index") + 1;
        let schedule = Schedule {
            off_reason: Some(reason),
            switched_on: false,
            ..hourly(number, &format!("S{number}"))
        };
        repository.save(&schedule, cap(50)).expect("saved");
        assert_eq!(repository.get(schedule.id), Ok(Some(schedule)));
    }
}

const OLD_RESULTS: [Option<&str>; 9] = [
    None,
    Some("submitted"),
    Some("waiting"),
    Some("unsubmitted"),
    Some("withdrawn"),
    Some("refused"),
    Some("skipped"),
    Some("failed"),
    Some("missed"),
];

/// Three agent schedules (one with no off reason, two with one) and a new-temp
/// schedule with a last temp and a run of every result, as 0003 left them.
fn insert_rows_of_every_old_kind(connection: &Connection) {
    let id = |number: u128| ScheduleId::from_u128(number).to_string();
    let agent = |number: u128| AgentId::from_u128(number).to_string();
    let reasons = [None, Some("target_deleted"), Some("time_missed")];
    for (index, reason) in reasons.iter().enumerate() {
        let number = u128::try_from(index).expect("index") + 1;
        connection
            .execute(
                "INSERT INTO schedule_schedules (id, name, name_key, text, target_agent_id, \
                 repeat_kind, repeat_time, switched_on, anchor, notified_since_success, \
                 off_reason) VALUES (?1, ?2, ?2, 'go', ?3, 'daily', '08:00', 0, 0, 0, ?4)",
                params![id(number), format!("s{number}"), agent(number), reason],
            )
            .expect("old agent schedule");
    }
    connection
        .execute(
            "INSERT INTO schedule_schedules (id, name, name_key, text, target_kind, \
             temp_parent_id, temp_cli_command, temp_working_folder, temp_own_worktree, \
             last_temp_id, last_temp_name, repeat_kind, repeat_hours, switched_on, anchor, \
             off_reason, notified_since_success) VALUES (?1, 'temp', 'temp', 'go', 'new_temp', \
             ?2, 'claude', '/work', 1, ?3, 'Temp', 'every_hours', 6, 1, 0, 'parent_removed', 0)",
            params![id(4), agent(70), agent(90)],
        )
        .expect("old new-temp schedule");
    for result in OLD_RESULTS {
        connection
            .execute(
                "INSERT INTO schedule_runs (schedule_id, due, started, via, result, reason, \
                 temp_id, temp_name) VALUES (?1, 1, 2, 'due', ?2, 'why', ?3, ?4)",
                params![id(4), result, agent(90), "Temp"],
            )
            .expect("old run");
    }
}

#[test]
fn rows_of_every_old_kind_and_result_keep_through_the_maker_migration_as_the_persons() {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    for script in &SCRIPTS[..3] {
        connection.execute_batch(script).expect("old script");
    }
    insert_rows_of_every_old_kind(&connection);

    connection.execute_batch(SCRIPTS[3]).expect("maker script");
    add_columns_of_reviews(&connection);

    let repository = ScheduleRepository::new(Arc::new(Mutex::new(connection)));
    let loaded = repository.list().expect("list");
    assert_eq!(loaded.len(), 4);
    for schedule in &loaded {
        assert_eq!(schedule.maker, Actor::Person);
        assert_eq!(schedule.last_changer, Changer::Person);
        assert_eq!(schedule.version, FIRST_VERSION);
    }
    let by_name = |name: &str| {
        loaded
            .iter()
            .find(|schedule| schedule.name == name)
            .cloned()
    };
    assert_eq!(
        by_name("s2").expect("s2").off_reason,
        Some(OffReason::TargetDeleted)
    );
    assert_eq!(
        by_name("s3").expect("s3").off_reason,
        Some(OffReason::TimeMissed)
    );
    let temp = by_name("temp").expect("temp");
    assert_eq!(temp.off_reason, Some(OffReason::ParentRemoved));
    assert_eq!(
        temp.last_temp,
        Some(LastTemp {
            id: AgentId::from_u128(90),
            name: "Temp".to_owned()
        })
    );
    let kept: Vec<Option<String>> = repository
        .history(ScheduleId::from_u128(4))
        .expect("history")
        .iter()
        .rev()
        .map(|run| {
            assert_eq!(
                run.temp.as_ref().map(|temp| temp.name.as_str()),
                Some("Temp")
            );
            run.outcome
                .as_ref()
                .map(|outcome| outcome.result.as_str().to_owned())
        })
        .collect();
    let expected: Vec<Option<String>> = OLD_RESULTS
        .iter()
        .map(|result| result.map(str::to_owned))
        .collect();
    assert_eq!(kept, expected);
    assert_eq!(repository.changes(ScheduleId::from_u128(4)), Ok(vec![]));
}

#[test]
fn the_maker_and_change_checks_refuse_a_half_set_agent() {
    let connection = Connection::open_in_memory().expect("open");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    connection.execute_batch(INSERT_DAILY).expect("a good row");
    for update in [
        "UPDATE schedule_schedules SET maker_kind = 'agent'",
        "UPDATE schedule_schedules SET maker_kind = 'robot'",
        "UPDATE schedule_schedules SET changer_kind = 'agent'",
        "UPDATE schedule_schedules SET version = 0",
        "UPDATE schedule_schedules SET off_reason = 'invented'",
    ] {
        assert!(connection.execute(update, []).is_err(), "{update}");
    }
}

#[test]
fn the_person_off_reason_migration_keeps_schedules_runs_and_changes() {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    for script in &SCRIPTS[..4] {
        connection.execute_batch(script).expect("old script");
    }
    add_columns_of_reviews(&connection);
    let shared = Arc::new(Mutex::new(connection));
    let repository = ScheduleRepository::new(Arc::clone(&shared));
    let by_agent = made_by(1, "Agent made", &lead(7));
    make(&repository, &by_agent);
    let off_by_office = Schedule {
        off_reason: Some(OffReason::ChangedByAgent),
        switched_on: false,
        ..hourly(2, "Office off")
    };
    repository.save(&off_by_office, cap(50)).expect("saved");
    repository
        .record_run(&run(1, 3_000, Some(outcome(RunResult::Submitted))))
        .expect("run");
    let before = repository.list().expect("list");

    {
        let connection = shared.lock().expect("lock");
        connection
            .execute_batch(SCRIPTS[4])
            .expect("person off reason script");
        add_columns_of_reviews(&connection);
    }

    assert_eq!(repository.list().expect("list"), before);
    assert_eq!(repository.history(by_agent.id).expect("history").len(), 1);
    assert_eq!(repository.changes(by_agent.id).expect("changes").len(), 1);
    let switched_off = Schedule {
        off_reason: Some(OffReason::SwitchedOffByPerson),
        switched_on: false,
        ..by_agent
    };
    repository.save(&switched_off, cap(50)).expect("saved");
    assert_eq!(repository.get(switched_off.id), Ok(Some(switched_off)));
}

#[test]
fn the_imported_script_keeps_every_old_row_and_accepts_only_known_reasons() {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("pragma");
    // `0007_schedule_imported.sql`; a later script rebuilds the table again.
    let imported_script = 6;
    for script in &SCRIPTS[..imported_script] {
        connection.execute_batch(script).expect("older script");
    }
    add_columns_of_reviews(&connection);
    let shared = Arc::new(Mutex::new(connection));
    let repository = ScheduleRepository::new(Arc::clone(&shared));
    for (number, reason) in [
        (1, None),
        (2, Some(OffReason::TemplateRefused)),
        (3, Some(OffReason::TargetDeleted)),
    ] {
        let mut old = hourly(number, &format!("Old {number}"));
        old.switched_on = reason.is_none();
        old.off_reason = reason;
        repository.save(&old, cap(50)).expect("save");
    }
    let before = repository.list().expect("list");

    {
        let connection = shared.lock().expect("lock");
        connection
            .execute_batch(SCRIPTS[imported_script])
            .expect("imported script");
        add_columns_of_reviews(&connection);
    }

    assert_eq!(repository.list().expect("list"), before);
    let connection = shared.lock().expect("lock");
    assert_eq!(
        connection.execute(
            "UPDATE schedule_schedules SET off_reason = 'imported' WHERE id = ?1",
            [ScheduleId::from_u128(1).to_string()]
        ),
        Ok(1)
    );
    assert!(
        connection
            .execute(
                "UPDATE schedule_schedules SET off_reason = 'imported_twice'",
                []
            )
            .is_err()
    );
}
