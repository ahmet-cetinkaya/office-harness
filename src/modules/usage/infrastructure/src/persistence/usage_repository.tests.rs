// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::{Date, date};

use super::*;
use crate::persistence::SCRIPTS;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn repository() -> UsageRepository {
    let connection = Connection::open_in_memory().expect("open");
    connection
        .execute_batch("PRAGMA foreign_keys = ON")
        .expect("foreign keys");
    for script in SCRIPTS {
        connection.execute_batch(script).expect("migrate");
    }
    UsageRepository::new(Arc::new(Mutex::new(connection)))
}

fn no_plans() -> Vec<(AgentId, PlanKey)> {
    Vec::new()
}

fn zone() -> TimeZone {
    TimeZone::get("America/New_York").expect("zone")
}

fn agent(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn local(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    let zoned = date(year, month, day)
        .at(hour, minute, 0, 0)
        .to_zoned(zone())
        .expect("in range");
    at(zoned.timestamp().as_millisecond())
}

fn claude_start(
    session_id: &str,
    agent_id: AgentId,
    folder: &str,
    started_at: Timestamp,
) -> SessionStart {
    SessionStart {
        session_id: session_id.to_owned(),
        agent_id,
        plan: Some(PlanKey::claude(folder)),
        started_at,
        no_reading: None,
    }
}

fn hour(hour_start: Timestamp, counted: i64, cache_read: i64) -> HourDelta {
    HourDelta {
        hour_start,
        counted_delta: counted,
        cache_read_delta: cache_read,
    }
}

fn count(repository: &UsageRepository, sql: &str) -> i64 {
    repository
        .connection()
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

fn hour_cells(repository: &UsageRepository, hour_start: Timestamp) -> (i64, i64) {
    repository
        .connection()
        .query_row(
            "SELECT counted, cache_read FROM usage_hours WHERE hour_start = ?1",
            params![hour_start.as_unix_millis()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("hour")
}

#[test]
fn a_plan_is_made_once_for_one_cli_and_folder() {
    let repository = repository();
    let key = PlanKey::claude("/home/a/.claude");

    let first = repository.get_or_create_plan(&key).expect("first");
    let second = repository.get_or_create_plan(&key).expect("second");
    let other = repository
        .get_or_create_plan(&PlanKey::claude("/home/b/.claude"))
        .expect("other");

    assert_eq!(first, second);
    assert_ne!(first, other);
}

#[test]
fn a_claude_session_start_writes_plan_session_and_agent_plan_together() {
    let repository = repository();
    let start = claude_start("s1", agent(1), "/home/a/.claude", at(1_000));

    let plan_id = repository
        .start_session(&start)
        .expect("start")
        .expect("plan");

    assert_eq!(count(&repository, "SELECT COUNT(*) FROM usage_sessions"), 1);
    assert_eq!(
        repository.agent_plans().expect("plans"),
        vec![(agent(1), PlanKey::claude("/home/a/.claude"))]
    );
    assert_eq!(
        repository
            .get_or_create_plan(&PlanKey::claude("/home/a/.claude"))
            .expect("plan"),
        plan_id
    );
}

#[test]
fn a_session_of_another_cli_has_no_plan_and_keeps_its_reason() {
    let repository = repository();
    let start = SessionStart {
        plan: None,
        no_reading: Some(ReasonRecord {
            code: NoReading::CliUnsupported,
            detail: None,
        }),
        ..claude_start("s1", agent(1), "", at(1_000))
    };

    assert_eq!(repository.start_session(&start).expect("start"), None);

    assert_eq!(count(&repository, "SELECT COUNT(*) FROM usage_plans"), 0);
    assert_eq!(repository.agent_plans().expect("plans"), no_plans());
    let usage = repository.period_usage(at(0)).expect("usage");
    assert_eq!(
        usage[0].latest_reason.as_ref().map(|reason| reason.code),
        Some(NoReading::CliUnsupported)
    );
    assert_eq!(usage[0].sessions_without_reading, 1);
}

#[test]
fn a_session_reason_is_read_with_its_text_and_is_none_for_a_session_with_a_reading() {
    let repository = repository();
    let reason = ReasonRecord {
        code: NoReading::NoSettingsFile,
        detail: Some("a fixed office text".to_owned()),
    };
    let without_source = SessionStart {
        no_reading: Some(reason.clone()),
        ..claude_start("s1", agent(1), "/plan", at(1_000))
    };
    repository.start_session(&without_source).expect("start");
    repository
        .start_session(&claude_start("s2", agent(2), "/plan", at(1_000)))
        .expect("start");

    assert_eq!(
        repository.session_reason("s1").expect("reason"),
        Some(reason)
    );
    assert_eq!(repository.session_reason("s2").expect("reason"), None);
    assert_eq!(repository.session_reason("none").expect("reason"), None);
}

#[test]
fn an_hour_is_upserted_by_delta_and_a_negative_delta_lowers_it() {
    let repository = repository();
    let plan = repository
        .get_or_create_plan(&PlanKey::claude("/p"))
        .expect("plan");
    let start = at(10 * HOUR);

    repository
        .add_hour_delta(agent(1), plan, &hour(start, 100, 7))
        .expect("first");
    repository
        .add_hour_delta(agent(1), plan, &hour(start, 50, 3))
        .expect("second");
    repository
        .add_hour_delta(agent(1), plan, &hour(start, -30, -2))
        .expect("negative");

    assert_eq!(hour_cells(&repository, start), (120, 8));
    assert_eq!(count(&repository, "SELECT COUNT(*) FROM usage_hours"), 1);
}

#[test]
fn hours_and_sums_past_the_largest_integer_stay_at_it() {
    let repository = repository();
    let now = local(2025, 6, 15, 14, 30);
    let plan = repository
        .start_session(&claude_start(
            "s1",
            agent(1),
            "/p",
            local(2025, 6, 15, 8, 0),
        ))
        .expect("start")
        .expect("plan");
    let same_hour = local(2025, 6, 15, 9, 0);
    let later_hours = [local(2025, 6, 15, 10, 0), local(2025, 6, 15, 11, 0)];
    for hour_start in [same_hour, same_hour, later_hours[0], later_hours[1]] {
        repository
            .add_hour_delta(agent(1), plan, &hour(hour_start, i64::MAX, i64::MAX))
            .expect("added");
    }

    assert_eq!(hour_cells(&repository, same_hour), (i64::MAX, i64::MAX));
    let start = Period::Today.start(now, &zone()).expect("start");
    let usage = repository.period_usage(start).expect("usage");
    assert_eq!(
        (usage[0].counted, usage[0].cache_read),
        (i64::MAX.unsigned_abs(), i64::MAX.unsigned_abs())
    );
    let days = repository
        .days_of_agent(agent(1), now, &zone())
        .expect("days");
    assert_eq!(days[0].counted, u64::MAX, "three full hours pass u64");
}

#[test]
fn a_batch_of_hours_the_session_time_and_the_reading_mark_are_applied_together() {
    let repository = repository();
    let plan = repository
        .start_session(&claude_start("s1", agent(1), "/p", at(1_000)))
        .expect("start")
        .expect("plan");

    repository
        .apply_calls(&AppliedCalls {
            session_id: "s1".to_owned(),
            agent_id: agent(1),
            plan_id: plan,
            deltas: vec![hour(at(HOUR), 10, 1), hour(at(2 * HOUR), 20, 2)],
            last_at: at(2 * HOUR + 5),
            marks_reading: true,
        })
        .expect("apply");

    assert_eq!(count(&repository, "SELECT COUNT(*) FROM usage_hours"), 2);
    assert_eq!(
        count(&repository, "SELECT last_at FROM usage_sessions"),
        2 * HOUR + 5
    );
    assert_eq!(
        count(&repository, "SELECT had_reading FROM usage_sessions"),
        1
    );
}

#[test]
fn period_sums_follow_each_period_code() {
    let repository = repository();
    let now = local(2025, 6, 15, 14, 30);
    let plan = repository
        .start_session(&claude_start(
            "s1",
            agent(1),
            "/p",
            local(2025, 5, 20, 9, 0),
        ))
        .expect("start")
        .expect("plan");
    let seeded = [
        (local(2025, 6, 15, 14, 0), 1),
        (local(2025, 6, 15, 10, 0), 10),
        (local(2025, 6, 15, 8, 0), 100),
        (local(2025, 6, 14, 12, 0), 1_000),
        (local(2025, 6, 5, 12, 0), 10_000),
        (local(2025, 4, 5, 12, 0), 100_000),
    ];
    for (hour_start, counted) in seeded {
        repository
            .add_hour_delta(agent(1), plan, &hour(hour_start, counted, counted * 2))
            .expect("seed");
    }

    let sum_of = |period: Period| {
        let start = period.start(now, &zone()).expect("start");
        let usage = repository.period_usage(start).expect("usage");
        (usage[0].counted, usage[0].cache_read)
    };

    assert_eq!(sum_of(Period::Hours6), (11, 22));
    assert_eq!(sum_of(Period::Today), (111, 222));
    assert_eq!(sum_of(Period::Days7), (1_111, 2_222));
    assert_eq!(sum_of(Period::Days30), (11_111, 22_222));
}

#[test]
fn the_period_list_has_agents_with_an_overlapping_session_and_their_latest_reason() {
    let repository = repository();
    let start = at(10 * DAY);
    repository
        .start_session(&claude_start("old", agent(1), "/p", at(DAY)))
        .expect("old");
    repository
        .end_session("old", at(2 * DAY), None)
        .expect("end old");
    repository
        .start_session(&claude_start("first", agent(2), "/p", at(10 * DAY + 1)))
        .expect("first");
    repository.set_had_reading("first").expect("had reading");
    repository
        .end_session("first", at(11 * DAY), None)
        .expect("end first");
    repository
        .start_session(&claude_start("second", agent(2), "/p", at(12 * DAY)))
        .expect("second");
    repository
        .end_session(
            "second",
            at(13 * DAY),
            Some(&ReasonRecord {
                code: NoReading::NotYet,
                detail: Some("fixed text".to_owned()),
            }),
        )
        .expect("end second");
    repository
        .start_session(&claude_start("running", agent(3), "/p", at(14 * DAY)))
        .expect("running");

    let usage = repository.period_usage(start).expect("usage");

    let agents: Vec<AgentId> = usage.iter().map(|row| row.agent_id).collect();
    assert_eq!(agents, [agent(2), agent(3)]);
    assert_eq!(usage[0].sessions_with_reading, 1);
    assert_eq!(usage[0].sessions_without_reading, 1);
    assert_eq!(usage[0].latest_session_id, "second");
    assert!(!usage[0].latest_session_is_open);
    assert_eq!(
        usage[0].latest_reason,
        Some(ReasonRecord {
            code: NoReading::NotYet,
            detail: Some("fixed text".to_owned())
        })
    );
    assert!(usage[1].latest_session_is_open);
    assert_eq!(usage[1].latest_plan, Some(PlanKey::claude("/p")));
}

#[test]
fn a_later_session_without_a_plan_keeps_the_plan_of_the_counted_session_on_the_row() {
    let repository = repository();
    repository
        .start_session(&claude_start("claude", agent(1), "/p", at(DAY)))
        .expect("claude");
    repository.set_had_reading("claude").expect("had reading");
    repository
        .end_session("claude", at(2 * DAY), None)
        .expect("end claude");
    repository
        .start_session(&SessionStart {
            plan: None,
            no_reading: Some(ReasonRecord {
                code: NoReading::CliUnsupported,
                detail: None,
            }),
            ..claude_start("codex", agent(1), "", at(3 * DAY))
        })
        .expect("codex");

    let usage = repository.period_usage(at(0)).expect("usage");

    assert_eq!(usage[0].latest_session_id, "codex");
    assert_eq!(usage[0].latest_plan, Some(PlanKey::claude("/p")));
}

#[test]
fn days_group_by_local_day_newest_first_and_skip_days_without_use() {
    let repository = repository();
    let now = local(2025, 6, 15, 14, 30);
    let plan = repository
        .get_or_create_plan(&PlanKey::claude("/p"))
        .expect("plan");
    for (hour_start, counted) in [
        (local(2025, 6, 15, 9, 0), 5),
        (local(2025, 6, 14, 23, 0), 7),
        (local(2025, 6, 14, 0, 0), 3),
        (local(2025, 6, 13, 12, 0), 0),
        (local(2025, 6, 12, 12, 0), 9),
        (local(2025, 5, 1, 12, 0), 99),
    ] {
        repository
            .add_hour_delta(agent(1), plan, &hour(hour_start, counted, 0))
            .expect("seed");
    }

    let days = repository
        .days_of_agent(agent(1), now, &zone())
        .expect("days");

    let shown: Vec<(Date, u64)> = days.iter().map(|day| (day.date, day.counted)).collect();
    assert_eq!(
        shown,
        [
            (date(2025, 6, 15), 5),
            (date(2025, 6, 14), 10),
            (date(2025, 6, 12), 9)
        ]
    );
}

#[test]
fn a_delete_keeps_the_last_name_and_removes_the_agent_plan_row() {
    let repository = repository();
    repository
        .start_session(&claude_start("s1", agent(1), "/p", at(1_000)))
        .expect("start");

    repository
        .record_deleted_agent(agent(1), "Ada", at(2_000))
        .expect("delete");

    assert_eq!(
        repository.deleted_agent_names().expect("names"),
        vec![(agent(1), "Ada".to_owned())]
    );
    assert_eq!(repository.agent_plans().expect("plans"), no_plans());
}

#[test]
fn open_sessions_end_at_their_last_time_at_start() {
    let repository = repository();
    repository
        .start_session(&claude_start("open", agent(1), "/p", at(1_000)))
        .expect("open");
    execute_one(
        &repository.connection(),
        SET_LAST_AT,
        params!["open", at(5_000).as_unix_millis()],
    )
    .expect("last");
    repository
        .start_session(&claude_start("done", agent(2), "/p", at(1_000)))
        .expect("done");
    repository
        .end_session("done", at(2_000), None)
        .expect("end");

    assert_eq!(repository.close_open_sessions().expect("close"), 1);

    assert_eq!(
        count(
            &repository,
            "SELECT ended_at FROM usage_sessions WHERE session_id = 'open'"
        ),
        5_000
    );
    assert_eq!(
        count(
            &repository,
            "SELECT ended_at FROM usage_sessions WHERE session_id = 'done'"
        ),
        2_000
    );
}

/// 30 days after the epoch plus two days, so every cutoff is positive.
const NOW: i64 = 32 * DAY;
const CUTOFF: i64 = NOW - 30 * DAY;

#[test]
fn an_hour_leaves_only_once_its_end_is_30_days_old() {
    let repository = repository();
    let plan = repository
        .get_or_create_plan(&PlanKey::claude("/p"))
        .expect("plan");
    let leaving = at(CUTOFF - HOUR);
    let staying = at(CUTOFF - HOUR + 1);
    repository
        .add_hour_delta(agent(1), plan, &hour(leaving, 1, 1))
        .expect("leaving");
    repository
        .add_hour_delta(agent(1), plan, &hour(staying, 2, 2))
        .expect("staying");

    let report = repository.run_retention(at(NOW)).expect("retention");

    assert_eq!(report.hours, 1);
    assert_eq!(
        count(&repository, "SELECT hour_start FROM usage_hours"),
        staying.as_unix_millis()
    );
}

#[test]
fn retention_removes_ended_old_sessions_then_orphan_names_and_plans() {
    let repository = repository();
    repository
        .start_session(&claude_start(
            "gone",
            agent(1),
            "/gone",
            at(CUTOFF - 5 * DAY),
        ))
        .expect("gone");
    repository
        .end_session("gone", at(CUTOFF - 1), None)
        .expect("end gone");
    repository
        .record_deleted_agent(agent(1), "Ada", at(CUTOFF))
        .expect("name gone");
    repository
        .start_session(&claude_start(
            "recent",
            agent(2),
            "/recent",
            at(CUTOFF + DAY),
        ))
        .expect("recent");
    repository
        .end_session("recent", at(CUTOFF + 2 * DAY), None)
        .expect("end recent");
    repository
        .record_deleted_agent(agent(2), "Bo", at(CUTOFF + 3 * DAY))
        .expect("name kept");
    repository
        .start_session(&claude_start(
            "open",
            agent(3),
            "/open",
            at(CUTOFF - 9 * DAY),
        ))
        .expect("open");

    let report = repository.run_retention(at(NOW)).expect("retention");

    assert_eq!((report.sessions, report.deleted_names), (1, 1));
    assert_eq!(report.plans, 1);
    assert_eq!(
        repository.deleted_agent_names().expect("names"),
        vec![(agent(2), "Bo".to_owned())]
    );
    let folders: Vec<String> = {
        let connection = repository.connection();
        let mut statement = connection
            .prepare("SELECT folder FROM usage_plans ORDER BY folder")
            .expect("prepare");
        statement
            .query_map([], |row| row.get(0))
            .expect("query")
            .map(|row| row.expect("row"))
            .collect()
    };
    assert_eq!(folders, ["/open", "/recent"]);
}

#[test]
fn an_existing_agent_keeps_its_plan_after_30_days_without_a_session() {
    let repository = repository();
    repository
        .start_session(&claude_start("old", agent(1), "/p", at(CUTOFF - 10 * DAY)))
        .expect("start");
    repository
        .end_session("old", at(CUTOFF - 9 * DAY), None)
        .expect("end");

    let report = repository.run_retention(at(NOW)).expect("retention");

    assert_eq!(report.sessions, 1);
    assert_eq!(report.plans, 0);
    assert_eq!(
        repository.agent_plans().expect("plans"),
        vec![(agent(1), PlanKey::claude("/p"))]
    );
}

#[test]
fn a_plan_that_a_later_table_restricts_stays_and_the_rest_still_goes() {
    let repository = repository();
    repository
        .connection()
        .execute_batch(
            "CREATE TABLE usage_scratch (
                plan_id INTEGER NOT NULL REFERENCES usage_plans (id) ON DELETE RESTRICT
            )",
        )
        .expect("scratch");
    let plan = repository
        .start_session(&claude_start(
            "old",
            agent(1),
            "/held",
            at(CUTOFF - 10 * DAY),
        ))
        .expect("start")
        .expect("plan");
    repository
        .end_session("old", at(CUTOFF - 9 * DAY), None)
        .expect("end");
    repository
        .add_hour_delta(agent(1), plan, &hour(at(CUTOFF - 5 * DAY), 1, 1))
        .expect("hour");
    repository
        .record_deleted_agent(agent(1), "Ada", at(CUTOFF))
        .expect("delete");
    repository
        .connection()
        .execute(
            "INSERT INTO usage_scratch (plan_id) VALUES (?1)",
            params![plan.0],
        )
        .expect("reference");
    repository
        .get_or_create_plan(&PlanKey::claude("/loose"))
        .expect("loose");

    let report = repository.run_retention(at(NOW)).expect("retention");

    assert_eq!(
        (report.hours, report.sessions, report.deleted_names),
        (1, 1, 1)
    );
    assert_eq!(report.plans, 1);
    let folders: Vec<String> = {
        let connection = repository.connection();
        let mut statement = connection
            .prepare("SELECT folder FROM usage_plans")
            .expect("prepare");
        statement
            .query_map([], |row| row.get(0))
            .expect("query")
            .map(|row| row.expect("row"))
            .collect()
    };
    assert_eq!(folders, ["/held"]);
}
