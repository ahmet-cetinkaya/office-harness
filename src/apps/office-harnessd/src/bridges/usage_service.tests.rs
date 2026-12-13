// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage service over a real store and real record files, with the
//! waits shortened. The record reader is the real one behind a spy.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tempfile::TempDir;
use usage_application::common::interfaces::{
    ContextReading, Field, ReadingState, UsageChange, UsageListener,
};
use usage_infrastructure::persistence::{SCRIPTS, UsageRepository};
use usage_infrastructure::record_reader::project_folder_name;

use super::*;
use crate::server::{HookGateway, HookReportSink};

const WORKING_FOLDER: &str = "/home/example/project";
const NOW: &str = "2026-12-13T10:00:00Z";
const WAIT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(10);
const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;
const READ_INTERVAL: Duration = Duration::from_millis(300);
const FOLLOW_UP: Duration = Duration::from_millis(700);
const CONTEXT_WAIT: Duration = Duration::from_millis(600);
const EVENT_INTERVAL: Duration = Duration::from_millis(300);
const TOLERANCE: Duration = Duration::from_millis(15);

fn id_of(number: u32) -> String {
    format!("0a1b2c3d-0000-4000-8000-{number:012x}")
}

fn agent(number: u128) -> AgentId {
    AgentId::from_u128(number)
}

fn at(millis: i64) -> Timestamp {
    Timestamp::from_unix_millis(millis)
}

fn now_millis() -> i64 {
    NOW.parse::<jiff::Timestamp>()
        .expect("time")
        .as_millisecond()
}

fn wait_until(what: &str, mut check: impl FnMut() -> bool) {
    let deadline = Instant::now() + WAIT;
    while !check() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(POLL);
    }
}

struct FakeClock(AtomicI64);

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        at(self.0.load(Ordering::SeqCst))
    }
}

/// One read that the service asked of the record reader.
#[derive(Debug, Clone)]
struct Seen {
    at: Instant,
    cli_session_id: String,
    config_folder: PathBuf,
    ended_at: Option<Timestamp>,
}

/// The real reader, with a record of what it was asked and a way to hold it.
#[derive(Default)]
struct Spy {
    seen: Mutex<Vec<Seen>>,
    blocked: Mutex<bool>,
    unblocked: Condvar,
}

impl Spy {
    fn seen(&self) -> Vec<Seen> {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn reads_of(&self, cli_session_id: &str) -> Vec<Seen> {
        self.seen()
            .into_iter()
            .filter(|seen| seen.cli_session_id == cli_session_id)
            .collect()
    }

    fn block(&self) {
        *self.blocked.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }

    fn release(&self) {
        *self.blocked.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.unblocked.notify_all();
    }
}

impl RecordReads for Spy {
    fn read(&self, records: &mut SessionRecords, request: &RecordRequest<'_>) -> RecordRead {
        self.seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Seen {
                at: Instant::now(),
                cli_session_id: request.cli_session_id.to_owned(),
                config_folder: request.config_folder.to_path_buf(),
                ended_at: request.ended_at,
            });
        let mut blocked = self.blocked.lock().unwrap_or_else(PoisonError::into_inner);
        while *blocked {
            blocked = self
                .unblocked
                .wait_timeout(blocked, WAIT)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        drop(blocked);
        records.read(request)
    }
}

/// Keeps every change in the order the listener got it.
#[derive(Default)]
struct Recorder(Mutex<Vec<UsageChange>>);

impl Recorder {
    fn kinds(&self) -> Vec<&'static str> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|change| match change {
                UsageChange::Calls { .. } => "calls",
                UsageChange::State { .. } => "state",
                UsageChange::StatusLine { .. } => "status_line",
                UsageChange::SessionEnded { .. } => "ended",
            })
            .collect()
    }

    fn clear(&self) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }
}

impl UsageListener for Recorder {
    fn usage_changed(&self, change: &UsageChange) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(change.clone());
    }
}

struct Rig {
    service: UsageService,
    connection: Arc<Mutex<Connection>>,
    folder: TempDir,
    spy: Arc<Spy>,
    recorder: Arc<Recorder>,
    events: Arc<Mutex<Vec<(AgentId, Instant)>>>,
    failures: Arc<Mutex<Vec<String>>>,
}

impl Rig {
    fn new() -> Self {
        let connection = Connection::open_in_memory().expect("open");
        connection
            .execute_batch("PRAGMA foreign_keys = ON")
            .expect("foreign keys");
        for script in SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        let connection = Arc::new(Mutex::new(connection));
        let repository = Arc::new(UsageRepository::new(Arc::clone(&connection)));
        let clock = Arc::new(FakeClock(AtomicI64::new(now_millis())));
        let spy = Arc::new(Spy::default());
        let events: Arc<Mutex<Vec<(AgentId, Instant)>>> = Arc::default();
        let failures: Arc<Mutex<Vec<String>>> = Arc::default();
        let published = Arc::clone(&events);
        let failed = Arc::clone(&failures);
        let parts = UsageServiceParts {
            store: repository,
            clock: clock.clone(),
            zone: Arc::new(|| TimeZone::UTC),
            timing: UsageTiming {
                read_interval: READ_INTERVAL,
                stop_follow_up: FOLLOW_UP,
                context_wait: CONTEXT_WAIT,
                event_interval: EVENT_INTERVAL,
            },
            reader: spy.clone(),
            publish_changed: Arc::new(move |agent_id| {
                published
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push((agent_id, Instant::now()));
            }),
            report_failure: Arc::new(move |message| {
                failed
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(message.to_owned());
            }),
        };
        let service = UsageService::start(parts);
        let recorder = Arc::new(Recorder::default());
        service.subscribe(recorder.clone());
        Self {
            service,
            connection,
            folder: TempDir::new().expect("folder"),
            spy,
            recorder,
            events,
            failures,
        }
    }

    fn config(&self) -> PathBuf {
        self.folder.path().join("config")
    }

    fn folders(&self) -> ClaudeFolders {
        ClaudeFolders {
            plan_folder: self.config(),
            working_folder: PathBuf::from(WORKING_FOLDER),
        }
    }

    fn start(&self, agent_id: AgentId, session: &str, started_at: i64) {
        self.start_with(agent_id, session, started_at, None);
    }

    fn start_with(
        &self,
        agent_id: AgentId,
        session: &str,
        started_at: i64,
        context_reason: Option<NoReading>,
    ) {
        self.send_start(agent_id, session, started_at, context_reason);
        self.service.flush();
    }

    fn send_start(
        &self,
        agent_id: AgentId,
        session: &str,
        started_at: i64,
        context_reason: Option<NoReading>,
    ) {
        self.service.session_started(UsageSessionStart {
            session_id: session.to_owned(),
            agent_id,
            started_at: at(started_at),
            kind: UsageKind::Counted {
                folders: self.folders(),
                context_reason,
            },
        });
    }

    fn record_path(&self, cli_session_id: &str) -> PathBuf {
        self.config()
            .join("projects")
            .join(project_folder_name(Path::new(WORKING_FOLDER)))
            .join(format!("{cli_session_id}.jsonl"))
    }

    fn append(&self, cli_session_id: &str, lines: &[String]) {
        let path = self.record_path(cli_session_id);
        fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .expect("record");
        for line in lines {
            writeln!(file, "{line}").expect("line");
        }
    }

    fn report(&self, agent_id: AgentId, session: &str, kind: HookEventKind, cli: Option<&str>) {
        self.service.report(&HookReport {
            agent_id,
            session: session.to_owned(),
            kind,
            from_helper: false,
            session_title: None,
            cli_session_id: cli.map(str::to_owned),
        });
    }

    fn stop(&self, agent_id: AgentId, session: &str, cli: &str) {
        self.report(agent_id, session, HookEventKind::TurnStopped, Some(cli));
    }

    fn usage(&self, agent_id: AgentId) -> SessionUsage {
        self.service.session_usage(agent_id).expect("session")
    }

    fn wait_counted(&self, agent_id: AgentId, counted: u64) {
        wait_until("the counted tokens", || {
            self.service
                .session_usage(agent_id)
                .is_some_and(|usage| usage.counted == counted)
        });
    }

    fn count(&self, sql: &str) -> i64 {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .query_row(sql, [], |row| row.get(0))
            .expect("count")
    }

    fn run_sql(&self, sql: &str) {
        self.connection
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .execute_batch(sql)
            .expect("sql");
    }

    fn failure_count(&self) -> usize {
        self.failures
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    fn hours_total(&self) -> i64 {
        self.count("SELECT COALESCE(SUM(counted), 0) FROM usage_hours")
    }

    fn event_times(&self, agent_id: AgentId) -> Vec<Instant> {
        self.events
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|(id, _)| *id == agent_id)
            .map(|(_, at)| *at)
            .collect()
    }

    fn assert_no_failures(&self) {
        let failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
        assert!(failures.is_empty(), "store failures: {failures:?}");
    }
}

fn call(message: &str, time_millis: i64, counted: u64) -> String {
    let time = jiff::Timestamp::from_millisecond(time_millis).expect("time");
    format!(
        r#"{{"type":"assistant","timestamp":"{time}","isSidechain":false,"message":{{"id":"{message}","usage":{{"input_tokens":{counted},"output_tokens":0,"cache_creation_input_tokens":0,"cache_read_input_tokens":0}}}}}}"#
    )
}

fn unknown_form_line(time_millis: i64) -> String {
    let time = jiff::Timestamp::from_millisecond(time_millis).expect("time");
    format!(
        r#"{{"type":"assistant","timestamp":"{time}","message":{{"id":"bad","usage":"not a usage"}}}}"#
    )
}

fn share(percent: f64) -> StatusLineData {
    StatusLineData {
        cli_session_id: None,
        context_share: Field::Value(percent),
    }
}

#[test]
fn new_numbers_show_within_five_seconds_after_a_stop() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 120)]);

    rig.stop(ana, "s1", &id);

    let began = Instant::now();
    rig.wait_counted(ana, 120);
    assert!(began.elapsed() < Duration::from_secs(5));
    let usage = rig.usage(ana);
    assert_eq!(usage.state, ReadingState::Counting);
    assert_eq!(rig.hours_total(), 120);
    rig.assert_no_failures();
}

#[test]
fn an_id_carried_by_two_sessions_is_read_for_neither_until_one_ends() {
    let rig = Rig::new();
    let (honest, forger, id) = (agent(1), agent(2), id_of(1));
    rig.start(honest, "s1", now_millis());
    rig.start(forger, "s2", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 50)]);

    rig.stop(honest, "s1", &id);
    rig.stop(forger, "s2", &id);

    for agent_id in [honest, forger] {
        wait_until("the failed check", || {
            rig.usage(agent_id).state
                == ReadingState::Stale {
                    reason: NoReading::RecordCheckFailed,
                }
        });
    }
    // The first session read the id before the second one carried it.
    let counted_by_first = rig.usage(honest).counted;
    assert_eq!(rig.usage(forger).counted, 0);

    rig.append(&id, &[call("m2", now_millis() + 2000, 70)]);
    rig.service.session_ended(honest, at(now_millis() + 3000));
    wait_until("the other session to count again", || {
        rig.usage(forger).state == ReadingState::Counting
    });
    rig.wait_counted(forger, 120);
    assert!(counted_by_first <= 50);
    assert_eq!(
        rig.service.session_plans().len(),
        1,
        "only the session that is left runs"
    );
}

#[test]
fn the_session_that_reports_another_sessions_id_ends_and_the_honest_one_counts_again() {
    let rig = Rig::new();
    let (honest, forger, id) = (agent(1), agent(2), id_of(1));
    rig.start(honest, "s1", now_millis());
    rig.start(forger, "s2", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 50)]);
    rig.stop(honest, "s1", &id);
    rig.wait_counted(honest, 50);
    rig.stop(forger, "s2", &id);
    for agent_id in [honest, forger] {
        wait_until("the failed check", || {
            rig.usage(agent_id).state
                == ReadingState::Stale {
                    reason: NoReading::RecordCheckFailed,
                }
        });
    }

    rig.append(&id, &[call("m2", now_millis() + 2000, 70)]);
    rig.service.session_ended(forger, at(now_millis() + 3000));
    wait_until("the honest session to count again", || {
        rig.usage(honest).state == ReadingState::Counting
    });

    rig.wait_counted(honest, 120);
    assert!(rig.service.session_usage(forger).is_none());
    assert_eq!(rig.hours_total(), 120);
    rig.assert_no_failures();
}

#[test]
fn a_report_that_names_a_path_never_opens_it() {
    struct ToService(UsageService);
    impl HookReportSink for ToService {
        fn accept(&self, report: HookReport) {
            self.0.report(&report);
        }
    }
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 10)]);
    let secrets = access_infrastructure::services::MemoryHookSecretStore::new().expect("secrets");
    let gateway = HookGateway::new(Arc::new(secrets), Arc::new(ToService(rig.service.clone())));
    let outside = rig.folder.path().join("outside-record.jsonl");
    for session_id in [id.as_str(), "../../outside-record", "/etc/passwd"] {
        // Built as JSON so a Windows path keeps its backslashes escaped.
        let body = serde_json::json!({
            "hook_event_name": "Stop",
            "session_id": session_id,
            "transcript_path": outside,
        })
        .to_string();
        gateway.deliver(ana, "s1", body.as_bytes());
    }

    rig.wait_counted(ana, 10);

    let seen = rig.spy.seen();
    assert!(!seen.is_empty());
    for read in seen {
        assert_eq!(read.cli_session_id, id);
        assert_eq!(read.config_folder, rig.config());
    }
}

#[test]
fn the_final_read_counts_calls_written_after_the_last_stop() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 10);

    rig.append(&id, &[call("m2", now_millis() + 2000, 5)]);
    rig.service.session_ended(ana, at(now_millis() + 5000));
    rig.service.flush();

    assert_eq!(rig.hours_total(), 15);
    assert!(rig.service.session_usage(ana).is_none());
    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NOT NULL"),
        1
    );
    assert_eq!(
        rig.spy.reads_of(&id).last().expect("a read").ended_at,
        Some(at(now_millis() + 5000)),
        "a read after the end time is known carries it"
    );
}

#[cfg(unix)]
#[test]
fn a_record_that_fails_a_check_keeps_the_last_numbers_and_shows_why() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 40)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 40);

    let record = rig.record_path(&id);
    let target = rig.folder.path().join("elsewhere.jsonl");
    fs::rename(&record, &target).expect("move");
    std::os::unix::fs::symlink(&target, &record).expect("link");
    rig.stop(ana, "s1", &id);

    wait_until("the failed check", || {
        rig.usage(ana).state
            == ReadingState::Stale {
                reason: NoReading::RecordCheckFailed,
            }
    });
    assert_eq!(rig.usage(ana).counted, 40);
    assert_eq!(
        rig.service.counted_since(ana, at(now_millis())),
        Err(NoReading::RecordCheckFailed)
    );
}

#[test]
fn a_blocked_read_holds_up_no_input_and_no_reader() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 40)]);
    rig.spy.block();
    rig.stop(ana, "s1", &id);
    wait_until("the read to start", || !rig.spy.seen().is_empty());

    let began = Instant::now();
    for _ in 0..50 {
        rig.stop(ana, "s1", &id);
        rig.service.accept("s1", ana, share(10.0));
        assert!(rig.service.session_usage(ana).is_some());
        let _ = rig.service.counted_since(ana, at(0));
        let _ = rig.service.known_plan_folders();
    }
    assert!(began.elapsed() < Duration::from_secs(2));

    rig.spy.release();
    rig.wait_counted(ana, 40);
}

#[test]
fn the_listeners_get_calls_then_state_then_status_line_then_session_ended() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.service.flush();
    rig.recorder.clear();
    rig.append(&id, &[call("m1", now_millis() + 1000, 9)]);

    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 9);
    rig.service.accept("s1", ana, share(30.0));
    rig.service.flush();
    rig.service.session_ended(ana, at(now_millis() + 9000));
    rig.service.flush();

    assert_eq!(
        rig.recorder.kinds(),
        vec!["calls", "state", "status_line", "ended"]
    );
}

#[test]
fn counted_since_adds_the_sessions_of_an_agent_within_two_hours() {
    let rig = Rig::new();
    let (ana, first_id, second_id) = (agent(1), id_of(1), id_of(2));
    let now = now_millis();
    rig.start(ana, "s1", now - 200 * MINUTE);
    rig.append(
        &first_id,
        &[
            call("old", now - 150 * MINUTE, 1000),
            call("a", now - 50 * MINUTE, 100),
        ],
    );
    rig.stop(ana, "s1", &first_id);
    rig.wait_counted(ana, 1100);
    // The session continues in a new process that writes a new record.
    rig.start(ana, "s2", now - 20 * MINUTE);
    rig.append(&second_id, &[call("b", now - 10 * MINUTE, 10)]);
    rig.stop(ana, "s2", &second_id);
    rig.wait_counted(ana, 10);

    let sixty = rig.service.counted_since(ana, at(now - 60 * MINUTE));
    let all = rig.service.counted_since(ana, at(now - 24 * 60 * MINUTE));
    let recent = rig.service.counted_since(ana, at(now - 30 * MINUTE));

    assert_eq!(sixty, Ok(110));
    assert_eq!(all, Ok(110), "a call older than two hours is not kept");
    assert_eq!(recent, Ok(10));
    assert_eq!(rig.service.counted_since(agent(9), at(0)), Ok(0));
}

#[test]
fn usage_changed_comes_once_per_agent_per_interval_and_the_last_change_is_kept() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.start(ana, "s1", now_millis());
    let began = Instant::now();

    for percent in 0..40 {
        rig.service.accept("s1", ana, share(f64::from(percent)));
    }
    rig.service.flush();
    let burst = began.elapsed();
    wait_until("the trailing event", || {
        rig.event_times(ana)
            .last()
            .is_some_and(|last| *last > began + burst)
    });
    std::thread::sleep(EVENT_INTERVAL * 2);

    let times = rig.event_times(ana);
    for pair in times.windows(2) {
        assert!(pair[1] - pair[0] + TOLERANCE >= EVENT_INTERVAL);
    }
    assert!(
        times.len() >= 2 && times.len() < 12,
        "{} events",
        times.len()
    );
    assert_eq!(rig.event_times(agent(2)).len(), 0);
}

#[test]
fn a_new_start_before_the_old_exit_ends_the_old_session_and_the_new_one_counts() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&id, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 10);

    // The resumed process starts before the exit event of the old one.
    rig.start(ana, "s2", now + 5000);
    rig.append(&id, &[call("m2", now + 6000, 20)]);
    rig.stop(ana, "s2", &id);

    rig.wait_counted(ana, 20);
    assert_eq!(rig.usage(ana).session_id, "s2");
    assert_eq!(rig.usage(ana).state, ReadingState::Counting);
    assert_eq!(
        rig.count(&format!(
            "SELECT ended_at FROM usage_sessions WHERE session_id = 's1' AND ended_at = {}",
            now + 5000
        )),
        now + 5000
    );
    assert_eq!(rig.hours_total(), 30);
}

#[test]
fn a_resumed_session_that_appends_before_the_final_read_counts_each_call_once() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&id, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 10);
    rig.spy.block();
    rig.stop(ana, "s1", &id);
    wait_until("a read to wait", || rig.spy.seen().len() >= 2);

    // The new process appends before the old session's final read runs.
    rig.append(&id, &[call("m2", now + 6000, 20)]);
    rig.send_start(ana, "s2", now + 5000, None);
    rig.stop(ana, "s2", &id);
    rig.spy.release();

    rig.wait_counted(ana, 20);
    rig.service.session_ended(ana, at(now + 9000));
    rig.service.flush();
    assert_eq!(rig.hours_total(), 30, "m1 once for s1, m2 once for s2");
    rig.assert_no_failures();
}

#[test]
fn a_second_id_after_a_clear_adds_its_record_and_nothing_counts_twice() {
    let rig = Rig::new();
    let (ana, first, second) = (agent(1), id_of(1), id_of(2));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&first, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &first);
    rig.wait_counted(ana, 10);

    rig.append(&second, &[call("m2", now + 2000, 5)]);
    rig.stop(ana, "s1", &second);
    rig.wait_counted(ana, 15);
    rig.stop(ana, "s1", &first);
    rig.stop(ana, "s1", &second);
    rig.service.session_ended(ana, at(now + 9000));
    rig.service.flush();

    assert_eq!(rig.hours_total(), 15);
}

#[test]
fn a_share_outside_the_range_keeps_the_last_good_share_and_says_unknown_form() {
    let rig = Rig::new();
    let ana = agent(1);
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.service.accept("s1", ana, share(40.0));
    rig.service.flush();
    assert!(matches!(
        rig.usage(ana).context,
        ContextReading::Share { percent, .. } if (percent - 40.0).abs() < f64::EPSILON
    ));

    rig.service.accept("s1", ana, share(140.0));
    rig.service.flush();
    let usage = rig.usage(ana);
    assert!(matches!(usage.context, ContextReading::Share { percent, .. } if percent < 41.0));
    assert_eq!(usage.context_reason, Some(NoReading::UnknownForm));

    rig.service.accept(
        "s1",
        ana,
        StatusLineData {
            cli_session_id: None,
            context_share: Field::UnknownForm,
        },
    );
    rig.service.flush();
    assert_eq!(rig.usage(ana).context_reason, Some(NoReading::UnknownForm));

    rig.service.accept("s1", ana, share(55.0));
    rig.service.flush();
    assert_eq!(rig.usage(ana).context_reason, None);
}

#[test]
fn a_field_that_is_absent_changes_neither_the_share_nor_the_counted_tokens() {
    let rig = Rig::new();
    let ana = agent(1);
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.service.accept("s1", ana, share(40.0));
    rig.service.flush();
    let before = rig.usage(ana);

    rig.service.accept(
        "s1",
        ana,
        StatusLineData {
            cli_session_id: None,
            context_share: Field::Absent,
        },
    );
    rig.service.flush();

    let after = rig.usage(ana);
    assert_eq!(after.context, before.context);
    assert_eq!(after.context_reason, None);
    assert_eq!(after.counted, 0);
    assert_eq!(
        rig.service.counted_since(ana, at(0)),
        Err(NoReading::NotYet),
        "the state is the one of a session that read nothing"
    );
}

#[test]
fn the_thirty_third_id_is_not_read_and_the_session_shows_a_failed_check() {
    let rig = Rig::new();
    let ana = agent(1);
    let now = now_millis();
    rig.start(ana, "s1", now);
    for number in 1..=32 {
        rig.append(
            &id_of(number),
            &[call(&format!("m{number}"), now + 1000, 1)],
        );
        rig.report(ana, "s1", HookEventKind::TurnStarted, Some(&id_of(number)));
    }
    rig.stop(ana, "s1", &id_of(1));
    rig.wait_counted(ana, 32);

    rig.append(&id_of(33), &[call("m33", now + 2000, 100)]);
    rig.stop(ana, "s1", &id_of(33));
    wait_until("the failed check", || {
        rig.usage(ana).state
            == ReadingState::Stale {
                reason: NoReading::RecordCheckFailed,
            }
    });
    rig.stop(ana, "s1", &id_of(1));
    std::thread::sleep(READ_INTERVAL * 3);

    assert_eq!(rig.usage(ana).counted, 32);
    assert!(rig.spy.reads_of(&id_of(33)).is_empty());
}

#[test]
fn fifty_stops_in_one_burst_start_one_read_per_interval_and_the_last_gets_its_follow_up() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&id, &[call("m1", now + 1000, 1)]);

    for _ in 0..49 {
        rig.stop(ana, "s1", &id);
    }
    // Taken before the last stop is sent, so the worker cannot handle it first.
    let last_stop = Instant::now();
    rig.stop(ana, "s1", &id);
    wait_until("the trailing read", || rig.spy.reads_of(&id).len() >= 2);
    // The spy records a read before it reads the file: the flush lets the
    // trailing read end, so only the follow-up can count the line below.
    rig.service.flush();
    rig.append(&id, &[call("m2", now + 2000, 2)]);
    rig.wait_counted(ana, 3);

    let reads = rig.spy.reads_of(&id);
    for pair in reads.windows(2) {
        assert!(pair[1].at - pair[0].at + TOLERANCE >= READ_INTERVAL);
    }
    let follow_up = reads.last().expect("a read");
    assert!(
        follow_up.at + TOLERANCE >= last_stop + FOLLOW_UP,
        "follow-up {:?} after the last stop, reads at {:?}",
        follow_up.at.saturating_duration_since(last_stop),
        reads
            .iter()
            .map(|read| read.at.saturating_duration_since(last_stop))
            .collect::<Vec<_>>()
    );
    std::thread::sleep(READ_INTERVAL * 3);
    assert!(rig.spy.reads_of(&id).len() <= 4, "the burst grew no reads");
}

#[test]
fn an_agent_delete_after_a_start_leaves_no_plan_row_for_the_agent() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.send_start(ana, "s1", now_millis(), None);
    rig.service.agent_deleted(ana, "Ana".to_owned());
    rig.service.flush();

    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_agent_plans"), 0);
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_deleted_agents"), 1);
    assert_eq!(rig.service.agent_plans().len(), 0);
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_sessions"), 1);
}

#[test]
fn a_start_makes_the_plan_row_and_the_agent_plan_in_one_step() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.start(ana, "s1", now_millis());
    rig.service.flush();

    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_plans"), 1);
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_agent_plans"), 1);
    assert_eq!(rig.service.session_plans(), rig.service.agent_plans());
    assert_eq!(rig.service.known_plan_folders(), vec![rig.config()]);
}

#[test]
fn a_retention_tick_between_two_starts_keeps_the_plan_of_the_second() {
    let rig = Rig::new();
    let (old_agent, new_agent) = (agent(1), agent(2));
    let now = now_millis();
    rig.start(old_agent, "s1", now - 40 * DAY);
    rig.service
        .session_ended(old_agent, at(now - 40 * DAY + MINUTE));
    rig.service.agent_deleted(old_agent, "Old".to_owned());

    rig.service.retention_tick();
    rig.start(new_agent, "s2", now);
    rig.service.flush();

    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_sessions"), 1);
    assert_eq!(
        rig.count(
            "SELECT COUNT(*) FROM usage_sessions s JOIN usage_plans p ON p.id = s.plan_id \
             WHERE s.session_id = 's2'"
        ),
        1
    );
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_agent_plans"), 1);
    rig.assert_no_failures();
}

#[test]
fn a_session_without_a_source_keeps_its_reason_and_its_plan() {
    let rig = Rig::new();
    let (claude, other) = (agent(1), agent(2));
    rig.service.session_started(UsageSessionStart {
        session_id: "s1".to_owned(),
        agent_id: claude,
        started_at: at(now_millis()),
        kind: UsageKind::NoSource {
            folders: Some(rig.folders()),
            reason: ReasonRecord {
                code: NoReading::NoSettingsFile,
                detail: Some("hook status is off".to_owned()),
            },
        },
    });
    rig.service.session_started(UsageSessionStart {
        session_id: "s2".to_owned(),
        agent_id: other,
        started_at: at(now_millis()),
        kind: UsageKind::NoSource {
            folders: None,
            reason: ReasonRecord {
                code: NoReading::CliUnsupported,
                detail: None,
            },
        },
    });
    rig.service.flush();

    assert_eq!(
        rig.usage(claude).state,
        ReadingState::NoSource {
            reason: NoReading::NoSettingsFile
        }
    );
    assert!(rig.usage(claude).plan.is_some());
    assert!(rig.usage(other).plan.is_none());
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_plans"), 1);
    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE reason_code IS NOT NULL"),
        2
    );
    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE plan_id IS NULL"),
        1
    );
    assert_eq!(
        rig.service.counted_since(claude, at(0)),
        Err(NoReading::NoSettingsFile)
    );
    assert!(rig.spy.seen().is_empty());
}

#[test]
fn the_states_of_a_session_follow_its_reads() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    let stale = |reason| ReadingState::Stale { reason };
    rig.start(ana, "s1", now);
    rig.service.flush();
    assert_eq!(rig.usage(ana).state, stale(NoReading::NotYet));

    // A record that does not exist yet stays not yet.
    rig.stop(ana, "s1", &id);
    wait_until("a read", || !rig.spy.seen().is_empty());
    assert_eq!(rig.usage(ana).state, stale(NoReading::NotYet));

    // Known lines only: counting.
    rig.append(&id, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 10);
    assert_eq!(rig.usage(ana).state, ReadingState::Counting);
    assert!(rig.usage(ana).read_at.is_some());

    // An unknown line: the good lines count, the state says why.
    rig.append(
        &id,
        &[call("m2", now + 2000, 5), unknown_form_line(now + 3000)],
    );
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 15);
    wait_until("the unknown form", || {
        rig.usage(ana).state == stale(NoReading::UnknownForm)
    });

    // The next read with no unknown line clears it.
    rig.append(&id, &[call("m3", now + 4000, 1)]);
    rig.stop(ana, "s1", &id);
    wait_until("counting again", || {
        rig.usage(ana).state == ReadingState::Counting
    });
    assert_eq!(rig.usage(ana).counted, 16);
}

#[cfg(unix)]
#[test]
fn a_record_that_cannot_be_read_shows_record_unreadable_and_clears_at_the_next_good_read() {
    use std::os::unix::fs::PermissionsExt;
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&id, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    rig.wait_counted(ana, 10);
    let record = rig.record_path(&id);
    fs::set_permissions(&record, fs::Permissions::from_mode(0o000)).expect("chmod");
    if fs::File::open(&record).is_ok() {
        // A superuser reads any file, so there is nothing to refuse.
        return;
    }

    rig.stop(ana, "s1", &id);
    wait_until("the read error", || {
        rig.usage(ana).state
            == ReadingState::Stale {
                reason: NoReading::RecordUnreadable,
            }
    });
    fs::set_permissions(&record, fs::Permissions::from_mode(0o600)).expect("chmod");
    rig.append(&id, &[call("m2", now + 2000, 5)]);
    rig.stop(ana, "s1", &id);

    rig.wait_counted(ana, 15);
    wait_until("counting again", || {
        rig.usage(ana).state == ReadingState::Counting
    });
}

#[test]
fn a_session_that_never_read_stores_the_reason_of_its_last_state_at_its_end() {
    let rig = Rig::new();
    let (never, read, id) = (agent(1), agent(2), id_of(2));
    let now = now_millis();
    rig.start(never, "s1", now);
    rig.start(read, "s2", now);
    rig.append(&id, &[call("m1", now + 1000, 3)]);
    rig.stop(read, "s2", &id);
    rig.wait_counted(read, 3);

    rig.service.session_ended(never, at(now + 5000));
    rig.service.session_ended(read, at(now + 5000));
    rig.service.flush();

    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE session_id = 's1' AND had_reading = 0 AND reason_code = 'not_yet'"),
        1
    );
    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE session_id = 's2' AND had_reading = 1 AND reason_code IS NULL"),
        1
    );
}

#[test]
fn without_a_share_five_seconds_after_the_first_stop_the_reason_is_no_status_line_data() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.service.flush();
    assert_eq!(
        rig.usage(ana).context,
        ContextReading::None {
            reason: NoReading::NotYet
        }
    );

    rig.stop(ana, "s1", &id);
    std::thread::sleep(CONTEXT_WAIT / 3);
    assert_eq!(
        rig.usage(ana).context,
        ContextReading::None {
            reason: NoReading::NotYet
        }
    );
    wait_until("the wait to end", || {
        rig.usage(ana).context
            == ContextReading::None {
                reason: NoReading::NoStatusLineData,
            }
    });

    // A share that comes later still shows.
    rig.service.accept("s1", ana, share(12.0));
    rig.service.flush();
    assert!(matches!(
        rig.usage(ana).context,
        ContextReading::Share { .. }
    ));
}

#[test]
fn a_share_before_the_wait_ends_stops_the_timer() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.stop(ana, "s1", &id);
    rig.service.accept("s1", ana, share(12.0));

    std::thread::sleep(CONTEXT_WAIT * 2);

    assert!(matches!(
        rig.usage(ana).context,
        ContextReading::Share { .. }
    ));
}

#[test]
fn a_reason_that_the_status_line_plan_named_stays_for_the_whole_session() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start_with(ana, "s1", now_millis(), Some(NoReading::ManagedStatusLine));
    rig.stop(ana, "s1", &id);

    std::thread::sleep(CONTEXT_WAIT * 2);

    assert_eq!(
        rig.usage(ana).context,
        ContextReading::None {
            reason: NoReading::ManagedStatusLine
        }
    );
}

#[test]
fn a_report_of_an_unknown_session_or_another_agent_changes_nothing() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 10)]);

    rig.stop(agent(2), "s1", &id);
    rig.stop(ana, "unknown", &id);
    rig.service.accept("unknown", ana, share(10.0));
    rig.service.flush();
    std::thread::sleep(READ_INTERVAL);

    assert!(rig.spy.seen().is_empty());
    assert_eq!(rig.usage(ana).counted, 0);
}

#[test]
fn a_helper_report_asks_for_nothing() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    rig.start(ana, "s1", now_millis());
    rig.append(&id, &[call("m1", now_millis() + 1000, 10)]);

    rig.service.report(&HookReport {
        agent_id: ana,
        session: "s1".to_owned(),
        kind: HookEventKind::TurnStopped,
        from_helper: true,
        session_title: None,
        cli_session_id: Some(id),
    });
    rig.service.flush();
    std::thread::sleep(READ_INTERVAL);

    assert!(rig.spy.seen().is_empty());
}

#[test]
fn a_start_the_store_refuses_shows_no_reading_and_counts_nothing() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.run_sql(
        "CREATE TRIGGER store_down BEFORE INSERT ON usage_sessions \
         BEGIN SELECT RAISE(ABORT, 'down'); END",
    );
    rig.start(ana, "s1", now);
    rig.append(&id, &[call("m1", now + 1000, 5)]);
    rig.stop(ana, "s1", &id);
    rig.service.flush();
    std::thread::sleep(READ_INTERVAL);

    let not_stored = NoReading::UsageNotStored;
    assert_eq!(
        rig.usage(ana).state,
        ReadingState::NoSource { reason: not_stored }
    );
    assert_eq!(rig.service.counted_since(ana, at(now)), Err(not_stored));
    assert!(rig.spy.seen().is_empty(), "the session reads nothing");
    assert_eq!(rig.failure_count(), 1);
}

#[test]
fn the_end_of_a_session_the_store_refused_writes_nothing_and_reports_nothing_again() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.run_sql(
        "CREATE TRIGGER store_down BEFORE INSERT ON usage_sessions \
         BEGIN SELECT RAISE(ABORT, 'down'); END",
    );
    rig.start(ana, "s1", now_millis());
    // A store still down at the end would fail any write to the sessions.
    rig.run_sql("ALTER TABLE usage_sessions RENAME TO usage_sessions_away");

    rig.service.session_ended(ana, at(now_millis()));
    rig.service.flush();

    assert!(rig.service.session_usage(ana).is_none());
    assert_eq!(rig.failure_count(), 1, "only the refused start is reported");
}

#[test]
fn a_stop_writes_the_work_queued_before_it_and_nothing_after_it() {
    let rig = Rig::new();
    let ana = agent(1);
    let now = now_millis();
    rig.send_start(ana, "s1", now, None);

    rig.service.stop();
    rig.service.session_ended(ana, at(now + MINUTE));

    // The worker has ended, so no write can still be on its way.
    assert_eq!(rig.count("SELECT COUNT(*) FROM usage_sessions"), 1);
    assert_eq!(
        rig.count("SELECT COUNT(*) FROM usage_sessions WHERE ended_at IS NOT NULL"),
        0
    );
    rig.assert_no_failures();
}

#[test]
fn a_second_start_of_a_running_session_keeps_the_running_one() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.start(ana, "s1", now_millis());

    // The same office session id twice is a storage error.
    rig.start(agent(2), "s1", now_millis());

    assert!(rig.service.session_usage(agent(2)).is_none());
    assert_eq!(rig.usage(ana).session_id, "s1");
    assert_eq!(rig.failure_count(), 1);
}

#[test]
fn an_unknown_form_of_the_old_id_clears_when_the_new_id_counts_after_a_clear() {
    let rig = Rig::new();
    let (ana, first, second) = (agent(1), id_of(1), id_of(2));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.append(&first, &[unknown_form_line(now + 1000)]);
    rig.stop(ana, "s1", &first);
    wait_until("the unknown form", || {
        rig.usage(ana).state
            == ReadingState::Stale {
                reason: NoReading::UnknownForm,
            }
    });

    rig.append(&second, &[call("m1", now + 2000, 5)]);
    rig.stop(ana, "s1", &second);

    wait_until("the new id to count", || {
        rig.usage(ana).state == ReadingState::Counting
    });
    rig.wait_counted(ana, 5);
}

#[test]
fn calls_the_store_refused_are_applied_again_with_the_next_write() {
    let rig = Rig::new();
    let (ana, id) = (agent(1), id_of(1));
    let now = now_millis();
    rig.start(ana, "s1", now);
    rig.run_sql(
        "CREATE TRIGGER store_down BEFORE INSERT ON usage_hours \
         BEGIN SELECT RAISE(ABORT, 'down'); END",
    );
    rig.append(&id, &[call("m1", now + 1000, 10)]);
    rig.stop(ana, "s1", &id);
    wait_until("the failure", || rig.failure_count() == 1);
    assert_eq!(rig.usage(ana).counted, 0);

    rig.run_sql("DROP TRIGGER store_down");
    rig.append(&id, &[call("m2", now + 2000, 5)]);
    rig.stop(ana, "s1", &id);

    rig.wait_counted(ana, 15);
    assert_eq!(rig.hours_total(), 15);
    assert_eq!(rig.failure_count(), 1);
}

#[test]
fn a_status_line_body_never_replaces_a_reason_the_status_line_plan_named() {
    let rig = Rig::new();
    let ana = agent(1);
    rig.start_with(ana, "s1", now_millis(), Some(NoReading::ManagedStatusLine));

    rig.service.accept("s1", ana, share(40.0));
    rig.service.flush();

    assert_eq!(
        rig.usage(ana).context,
        ContextReading::None {
            reason: NoReading::ManagedStatusLine
        }
    );
}
