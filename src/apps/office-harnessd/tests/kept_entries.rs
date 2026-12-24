// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The waiting entries across an end of the server (0063, plan T7), through
//! real offices with fake CLIs on scratch data folders. A normal stop runs
//! the stop path of the process; a crash is the data folder as a kill leaves
//! it (`CrashImage`). The fake clock of the plan is the stored stamps:
//! `kept_since` and `counted_ms` are what the office wrote before the end,
//! and a test sets them to the value that the wait of hours or minutes would
//! have left. The 60 seconds between two groups of entries (SC-001) are
//! replaced by a raised rate limit, which the SC allows.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{Origin, Sender};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{HoldScope, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::AgentId;
use office_harnessd::server::ServerOptions;
use rusqlite::{Connection, params};
use schedule_domain::Target as ScheduleTarget;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::kept_lab::{
    CUT_OFF_REASON, CUT_OFF_TEXT, LOST_REASON, Lab, QUEUE_LIMIT, any_says, assert_nothing, entry,
};
use support::office_client::{Client, Leave, Office};
use support::running_office::{CrashImage, ServingOffice};
use support::wire_client::WireClient;
use tokio::time::sleep;

const LIST: &str = "directive.waiting.list";
const WITHDRAW: &str = "directive.waiting.withdraw";
const EDIT: &str = "directive.waiting.edit";

const POLL: Duration = Duration::from_millis(25);
const WAIT_LIMIT: Duration = Duration::from_secs(60);
/// How long a test watches for something that must not happen.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
const SHORT_TYPING_PAUSE: Duration = Duration::from_secs(1);
const SCHEDULE_TICK: Duration = Duration::from_millis(50);
/// The check period of a bulk resume and its fallback start in these tests.
const CHECK_PERIOD: Duration = Duration::from_secs(2);
/// The same for five starts at once. On a busy machine the end of a refused
/// continue is known only after more than 2 seconds, and after the check it
/// counts as the end of a session that ran.
const CHECK_PERIOD_OF_FIVE: Duration = Duration::from_secs(10);
const WIDE_LIMIT: &str = "100";
const SECONDS_PER_HOUR: i64 = 3600;
const MILLIS_PER_SECOND: i64 = 1000;
const MILLIS_PER_MINUTE: i64 = 60 * MILLIS_PER_SECOND;
const PERSON_ENTER: &str = "DQ==";

// The restart of the server in these tests ends the same way every time.
fn options() -> ServerOptions {
    ServerOptions {
        schedule_tick: SCHEDULE_TICK,
        person_typing_pause: SHORT_TYPING_PAUSE,
        resume_check_period: CHECK_PERIOD,
        ..ServerOptions::default()
    }
}

/// The fake `claude` of every target, told apart by the name of its working
/// folder. `mode-<name>` picks how a start behaves: `busy` prints a new line
/// without end, so the target works and takes no entry (each line differs,
/// so the screen never stops changing); `held` works the same until
/// `release-<name>` exists, then waits for input but shows no typed text, so
/// an entry stays in its typing window; `exit` ends at once with success, so
/// the target shows `exited`; anything else is ready and shows what it is
/// typed. A start with `--resume` ends at once when `refuse-resume-<name>`
/// exists. What it is typed goes to `typed-<generation>-<name>`, and the
/// generation grows at each end of the server, so a test sees what a later
/// server typed apart from what an earlier one did.
fn target_cli(records: &Path) -> String {
    let folder = records.display();
    format!(
        "R={folder}\nname=$(basename \"$PWD\")\ngen=$(cat \"$R/generation\" 2>/dev/null || echo 0)\nmode=$(cat \"$R/mode-$name\" 2>/dev/null || echo ready)\nif [ \"$1\" = --resume ] && [ -e \"$R/refuse-resume-$name\" ]; then echo 'the session cannot be continued'; exit 1; fi\ncase \"$mode\" in\nbusy) i=0; while :; do i=$((i+1)); echo \"tick $i\"; sleep 0.1; done;;\nheld) i=0; while [ ! -e \"$R/release-$name\" ]; do i=$((i+1)); echo \"tick $i\"; sleep 0.1; done; echo ready; stty raw -echo; cat >> \"$R/typed-$gen-$name\";;\nexit) echo ended; exit 0;;\n*) echo ready; stty raw echo; cat >> \"$R/typed-$gen-$name\";;\nesac\n"
    )
}

/// One member of the lead and what the test knows of its session.
struct Target {
    name: String,
    id: String,
    session: String,
}

/// An office with a lead that never runs and members with the fake CLI.
struct World {
    office: Office,
    client: Client,
    lead: String,
    targets: Vec<Target>,
    generation: u32,
    /// The options of every server of this office, the restarted ones too.
    options: ServerOptions,
}

impl World {
    async fn open() -> Self {
        let office = Box::pin(Office::open_with_options(FakeClis::new(), options())).await;
        Self::open_on(office).await
    }

    /// As `open`, with targets that count as waiting only after
    /// `quiet_period_ms` without output, for a test whose `busy` targets
    /// must take no entry for minutes: a loaded runner can stall their
    /// output for seconds, and a target that looks idle gets its entry typed.
    async fn open_with_quiet_period(quiet_period_ms: u64) -> Self {
        let office = Box::pin(Office::open_with_options_and_quiet_period(
            FakeClis::new(),
            options(),
            quiet_period_ms,
        ))
        .await;
        Self::open_on(office).await
    }

    async fn open_on(office: Office) -> Self {
        office
            .clis
            .add("claude", &target_cli(office.records_path()));
        let mut client = office.client().await;
        for setting in ["limit_directives_per_agent", "limit_directives_per_target"] {
            client.set_setting(setting, WIDE_LIMIT).await;
        }
        let lead = client.create_agent(&office, "Lead", "claude", None).await;
        let world = Self {
            office,
            client,
            lead,
            targets: Vec::new(),
            generation: 0,
            options: options(),
        };
        world.set_status(&world.lead.clone(), AgentStatus::Stopped);
        world.place(&world.lead.clone(), Role::Ceo, None);
        world
    }

    /// A member in `mode`, started: its session is the one that a later
    /// continue resumes.
    async fn add_target(&mut self, name: &str, mode: &str) -> usize {
        self.set_mode(name, mode);
        let folder = self.office.work_folder.path().join(name);
        fs::create_dir_all(&folder).expect("work folder");
        let created = self
            .client
            .ask(
                "agent.create",
                json!({"name": name, "command": "claude", "working_folder": folder}),
            )
            .await;
        assert_eq!(created["ok"], true, "{created}");
        let id = created["result"]["id"].as_str().expect("id").to_owned();
        self.place(&id, Role::Lead, Some(&self.lead.clone()));
        let session = self.client.start(&id).await["id"]
            .as_str()
            .expect("session id")
            .to_owned();
        self.client
            .wait_for_status(&id, expected_status(mode))
            .await;
        self.targets.push(Target {
            name: name.to_owned(),
            id,
            session,
        });
        self.targets.len() - 1
    }

    fn set_mode(&self, name: &str, mode: &str) {
        fs::write(
            self.office.records_path().join(format!("mode-{name}")),
            mode,
        )
        .expect("mode");
    }

    /// Lets a `held` target end its work and wait for input.
    fn release(&self, name: &str) {
        fs::write(
            self.office.records_path().join(format!("release-{name}")),
            "",
        )
        .expect("release");
    }

    fn refuse_resume(&self, name: &str) {
        fs::write(
            self.office
                .records_path()
                .join(format!("refuse-resume-{name}")),
            "",
        )
        .expect("refusal");
    }

    fn database(&self) -> Connection {
        open_database(self.office.serving.office.config.database_path())
    }

    fn set_status(&self, agent: &str, status: AgentStatus) {
        self.office
            .serving
            .office
            .services
            .agents
            .update_status(agent_id(agent), status)
            .expect("status");
    }

    fn place(&self, agent: &str, role: Role, parent: Option<&str>) {
        let connection = open_database(self.office.serving.office.config.database_path());
        let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
            SharedConnection::new(connection).handle(),
            AgentPlaces::new(),
        ));
        PlaceAgentHandler::new(store)
            .handle(PlaceAgentRequest {
                agent_id: agent_id(agent),
                role,
                parent_agent_id: parent.map(agent_id),
                team_id: None,
            })
            .expect("placement");
    }

    /// The lead sends a directive to the target, which waits.
    fn send(&self, target: usize, text: &str) {
        self.office
            .serving
            .office
            .services
            .hierarchy
            .send_directive
            .handle(
                agent_id(&self.lead),
                agent_id(&self.targets[target].id),
                text,
            )
            .expect("the directive is accepted");
    }

    async fn list(&mut self, target: usize) -> Value {
        let agent = self.targets[target].id.clone();
        let answer = self.client.ask(LIST, json!({"agent_id": agent})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    async fn waiting_texts(&mut self, target: usize) -> Vec<String> {
        texts_of(&self.list(target).await)
    }

    async fn act(&mut self, kind: &str, target: usize, entry: &Value, text: Option<&str>) -> Value {
        let mut fields = json!({
            "agent_id": self.targets[target].id,
            "entry_id": entry["entry_id"],
            "version": entry["version"],
        });
        if let Some(text) = text {
            fields["text"] = json!(text);
        }
        let answer = self.client.ask(kind, fields).await;
        let records = self.audit(&self.targets[target].id, "directive");
        assert_eq!(answer["ok"], true, "{answer} {records:?}");
        answer["result"].clone()
    }

    /// What the fake CLIs of the current generation were typed for `name`.
    fn typed(&self, name: &str) -> String {
        fs::read_to_string(
            self.office
                .records_path()
                .join(format!("typed-{}-{name}", self.generation)),
        )
        .unwrap_or_default()
    }

    /// Whether any generation of the fake CLI of `name` was typed anything.
    /// A start creates its file empty, so only a byte counts.
    fn typed_ever(&self, name: &str) -> bool {
        fs::read_dir(self.office.records_path())
            .expect("records")
            .flatten()
            .any(|file| {
                let file_name = file.file_name().to_string_lossy().into_owned();
                file_name.starts_with("typed-")
                    && file_name.ends_with(&format!("-{name}"))
                    && file.metadata().is_ok_and(|metadata| metadata.len() > 0)
            })
    }

    /// Ends the server the way `how` says and starts it again on the same
    /// data.
    async fn restart(self, how: Leave) -> Self {
        Box::pin(self.restart_editing(how, |_| {})).await
    }

    /// As `restart`, and `edit` changes the database file between the end
    /// and the start.
    async fn restart_editing(self, how: Leave, edit: impl FnOnce(&Path)) -> Self {
        let Self {
            office,
            client,
            lead,
            targets,
            generation,
            options,
        } = self;
        drop(client);
        let generation = generation + 1;
        fs::write(
            office.records_path().join("generation"),
            generation.to_string(),
        )
        .expect("generation");
        let office = office.restart_editing(how, options, edit).await;
        let client = office.client().await;
        Self {
            office,
            client,
            lead,
            targets,
            generation,
            options,
        }
    }

    /// The person continues the target in its last session.
    async fn continue_target(&mut self, target: usize, mode: &str) {
        self.set_mode(&self.targets[target].name.clone(), mode);
        let continued = self
            .client
            .ask(
                "session.continue",
                json!({"session_id": self.targets[target].session}),
            )
            .await;
        assert_eq!(continued["ok"], true, "{continued}");
    }

    fn audit(&self, target: &str, action: &str) -> Vec<AuditRow> {
        audit_rows(&self.database(), Some(target), action)
    }

    fn kept_rows(&self) -> i64 {
        kept_row_count(&self.database())
    }

    /// Withdrawal records written at `target`: the office's own and a
    /// person's.
    fn withdrawn_records(&self, target: &str) -> usize {
        ["directive", "entry_withdrawn"]
            .iter()
            .flat_map(|action| self.audit(target, action))
            .filter(|row| row.says("withdrawn"))
            .count()
    }

    /// Boxed whole, because the world it moves in makes a future larger
    /// than the lint allows in every test that awaits it.
    fn stop(self) -> std::pin::Pin<Box<impl std::future::Future<Output = ()>>> {
        Box::pin(async move {
            drop(self.client);
            self.office.serving.stop().await;
        })
    }
}

fn expected_status(mode: &str) -> &'static str {
    if mode == "busy" || mode == "held" {
        "working"
    } else {
        "waiting_for_input"
    }
}

fn agent_id(text: &str) -> AgentId {
    AgentId::from_uuid_text(text).expect("agent id")
}

fn open_database(path: std::path::PathBuf) -> Connection {
    let connection = Connection::open(path).expect("database");
    connection
        .busy_timeout(Duration::from_secs(5))
        .expect("busy timeout");
    connection
}

fn texts_of(list: &Value) -> Vec<String> {
    list["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .map(|entry| entry["text"].as_str().expect("text").to_owned())
        .collect()
}

/// One row of `audit_actions`.
#[derive(Debug)]
struct AuditRow {
    result: String,
    detail: Option<String>,
}

impl AuditRow {
    fn says(&self, needle: &str) -> bool {
        self.result.contains(needle)
            || self
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(needle))
    }
}

fn audit_rows(database: &Connection, target: Option<&str>, action: &str) -> Vec<AuditRow> {
    database
        .prepare(
            "SELECT result, detail FROM audit_actions \
             WHERE target_agent_id IS ?1 AND action = ?2 ORDER BY id",
        )
        .expect("prepare")
        .query_map(params![target, action], |row| {
            Ok(AuditRow {
                result: row.get(0)?,
                detail: row.get(1)?,
            })
        })
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("rows")
}

fn kept_row_count(database: &Connection) -> i64 {
    database
        .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
            row.get(0)
        })
        .expect("count")
}

fn typing_begun_count(database: &Connection) -> i64 {
    database
        .query_row(
            "SELECT COUNT(*) FROM hierarchy_kept_entries WHERE typing_begun = 1",
            [],
            |row| row.get(0),
        )
        .expect("count")
}

async fn wait_until(what: &str, condition: impl FnMut() -> bool) {
    wait_until_by(what, Instant::now() + WAIT_LIMIT, condition).await;
}

async fn wait_until_by(what: &str, deadline: Instant, mut condition: impl FnMut() -> bool) {
    while !condition() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        sleep(POLL).await;
    }
}

/// A client of a server that was started on a crash image.
async fn client_of(serving: &ServingOffice) -> Client {
    Client::new(WireClient::authenticate_ok(serving.office.port, &serving.office.token()).await)
}

/// The texts that one target is sent: `count` entries named for it.
fn entry_texts(target: usize, count: usize) -> Vec<String> {
    (0..count).map(|n| format!("entry-{target}-{n}")).collect()
}

/// The bytes that a CLI is typed for these entries, in order, each once.
fn typed_form(texts: &[String]) -> String {
    texts.iter().fold(String::new(), |mut typed, text| {
        typed.push_str(text);
        typed.push('\r');
        typed
    })
}

// SC-001, US1 scenarios 1, 2, 3, 8: three targets with five entries each,
// accepted in two groups, survive the end of the server, wait while the
// targets do not run, and are typed once and in order after each is continued.
async fn five_entries_of_three_targets_survive_one_end(how: Leave) {
    let mut world = World::open().await;
    for n in 0..3 {
        world.add_target(&format!("member{n}"), "busy").await;
    }
    for group in [0..3, 3..5] {
        for target in 0..3 {
            for text in &entry_texts(target, 5)[group.clone()] {
                world.send(target, text);
            }
        }
    }

    let mut world = Box::pin(world.restart(how)).await;

    for target in 0..3 {
        let list = world.list(target).await;
        assert_eq!(texts_of(&list), entry_texts(target, 5), "{how:?}");
        // Scenario 8: the head says that the agent does not run.
        assert_eq!(
            list["entries"][0]["reason"],
            json!({"code": "not_running", "status": "interrupted"}),
            "{how:?}"
        );
    }
    sleep(NOTHING_MORE_WAIT).await;
    for target in 0..3 {
        let name = world.targets[target].name.clone();
        assert!(!world.typed_ever(&name), "typed before it runs: {name}");
    }
    for target in 0..3 {
        world.continue_target(target, "ready").await;
    }
    for target in 0..3 {
        let name = world.targets[target].name.clone();
        let expected = typed_form(&entry_texts(target, 5));
        wait_until("the five entries to be typed", || {
            world.typed(&name) == expected
        })
        .await;
    }
    sleep(NOTHING_MORE_WAIT).await;
    for target in 0..3 {
        let name = world.targets[target].name.clone();
        assert_eq!(world.typed(&name), typed_form(&entry_texts(target, 5)));
        assert_eq!(world.withdrawn_records(&world.targets[target].id), 0);
    }
    assert_eq!(world.kept_rows(), 0);
    world.stop().await;
}

const RESTARTS_PER_WAY: usize = 5;

#[tokio::test]
async fn five_normal_stops_keep_fifteen_entries_each_and_type_them_once_in_order() {
    for _ in 0..RESTARTS_PER_WAY {
        Box::pin(five_entries_of_three_targets_survive_one_end(
            Leave::Normally,
        ))
        .await;
    }
}

#[tokio::test]
async fn five_crashes_keep_fifteen_entries_each_and_type_them_once_in_order() {
    for _ in 0..RESTARTS_PER_WAY {
        Box::pin(five_entries_of_three_targets_survive_one_end(
            Leave::ByCrash,
        ))
        .await;
    }
}

/// An entry whose typing has begun, in a target that shows no typed text:
/// the window of two seconds in which a stop or a kill finds it mid-typing.
async fn world_with_entry_in_typing_window(text: &str) -> World {
    let mut world = World::open().await;
    world.add_target("member", "held").await;
    // A send to a ready target types at once and keeps no row, so the entry
    // waits while the target works and is typed from the queue once the
    // target is released.
    world.send(0, text);
    world.release("member");
    let database = world.database();
    wait_until("the typing to begin", || typing_begun_count(&database) == 1).await;
    drop(database);
    world
}

// SC-002, US1 scenario 4: a kill during the typing of an entry cuts it off
// at the next start, and nothing types it again.
#[tokio::test]
async fn ten_crashes_during_typing_record_ten_cut_off_entries_and_type_none_again() {
    for round in 0..10 {
        let text = format!("typed when killed {round}");
        let world = Box::pin(world_with_entry_in_typing_window(&text)).await;

        let mut world = Box::pin(world.restart(Leave::ByCrash)).await;

        let member = world.targets[0].id.clone();
        let cut_off: Vec<_> = world
            .audit(&member, "directive")
            .into_iter()
            .filter(|row| row.result.contains(CUT_OFF_TEXT) && row.result.contains(&text))
            .collect();
        assert_eq!(cut_off.len(), 1, "round {round}: {cut_off:?}");
        assert_eq!(world.kept_rows(), 0, "round {round}");
        assert_eq!(world.waiting_texts(0).await, Vec::<String>::new());
        world.continue_target(0, "ready").await;
        world
            .client
            .wait_for_status(&member, "waiting_for_input")
            .await;
        sleep(NOTHING_MORE_WAIT).await;
        assert_eq!(world.typed("member"), "", "round {round}: typed again");
        world.stop().await;
    }
}

// SC-003, US1 scenario 6: five starts, each with unreadable rows among them
// runs of two schedules.
#[tokio::test]
async fn five_starts_with_unreadable_rows_tell_once_and_leave_no_waiting_run() {
    for round in 0..5 {
        let lab = Lab::new();
        let seed = lab.seed();
        let first = seed.schedule("Zeta report", ScheduleTarget::Agent(seed.member));
        let second = seed.schedule("Alpha report", ScheduleTarget::Agent(seed.member));
        let runs = [seed.waiting_run(&first), seed.waiting_run(&second)];
        let lost = [
            scheduled(&first, runs[0], seed.member),
            scheduled(&second, runs[1], seed.member),
        ];
        for entry in &lost {
            seed.keep(entry, false);
            seed.damage(entry);
        }
        let healthy = seed.keep_directive("still fine");
        let member = seed.member;
        drop(seed);

        let restarted = lab.restart().await;

        assert_eq!(
            restarted.waiting_texts(member),
            std::slice::from_ref(&healthy.text),
            "round {round}"
        );
        let lost_record = lab.records(Some(member), "entries_lost");
        assert_eq!(lost_record.len(), 1, "round {round}");
        assert_eq!(
            lost_record[0].detail.as_deref(),
            Some("lost at the server start: 2 waiting entries could not be read")
        );
        let notifications = lab.notifications();
        assert_eq!(notifications.len(), 1, "round {round}: {notifications:?}");
        assert_eq!(notifications[0].0, "waiting_entries_lost");
        assert_eq!(notifications[0].2, None, "no schedule notification");
        for run in runs {
            assert_eq!(
                lab.run_result(run),
                ("withdrawn".to_owned(), Some(LOST_REASON.to_owned()))
            );
        }
        assert_eq!(lab.kept_row_count(), 1, "only the readable row stays");
    }
}

fn scheduled(
    schedule: &schedule_domain::Schedule,
    run: schedule_application::common::models::RunId,
    target: AgentId,
) -> hierarchy_application::commands::send_directive::WaitingDirective {
    entry(
        Sender::Schedule(schedule.id),
        target,
        &schedule.text,
        Origin::Scheduled {
            run_id: run.0,
            objective: false,
        },
    )
}

// SC-004, US1 scenario 5: ten targets that do not run again have their
// entries withdrawn once 24 hours passed, and no entry before. The fake wall
// clock is the stored `kept_since`, which the start keeps when it is set.
#[tokio::test]
async fn ten_targets_that_never_run_have_their_entries_withdrawn_after_twenty_four_hours() {
    const TARGETS: usize = 10;
    const MARGIN_SECONDS: i64 = 120;
    let lab = Lab::new();
    let seed = lab.seed();
    let now = now_millis();
    let due = now - (24 * SECONDS_PER_HOUR + MARGIN_SECONDS) * MILLIS_PER_SECOND;
    let not_due = now - (24 * SECONDS_PER_HOUR - MARGIN_SECONDS) * MILLIS_PER_SECOND;
    let mut due_runs = Vec::new();
    let mut due_targets = Vec::new();
    let mut fresh_targets = Vec::new();
    for number in 0..TARGETS {
        let overdue = seed.add_interrupted_member(&format!("Overdue {number}"));
        let schedule = seed.schedule(&format!("Overdue {number}"), ScheduleTarget::Agent(overdue));
        let run = seed.waiting_run(&schedule);
        seed.keep(&scheduled(&schedule, run, overdue), false);
        seed.keep(
            &entry(
                Sender::Agent(seed.lead),
                overdue,
                "overdue",
                Origin::Directive,
            ),
            false,
        );
        due_runs.push(run);
        due_targets.push(overdue);
        let fresh = seed.add_interrupted_member(&format!("Fresh {number}"));
        seed.keep(
            &entry(Sender::Agent(seed.lead), fresh, "fresh", Origin::Directive),
            false,
        );
        fresh_targets.push(fresh);
    }
    for (targets, stamp) in [(&due_targets, due), (&fresh_targets, not_due)] {
        for target in targets {
            seed.connection()
                .execute(
                    "UPDATE hierarchy_kept_entries SET kept_since = ?2 WHERE target_id = ?1",
                    params![target.to_string(), stamp],
                )
                .expect("stamp");
        }
    }
    drop(seed);

    let restarted = lab.restart().await;

    let started = Instant::now();
    wait_until("every overdue target to be drained", || {
        due_targets
            .iter()
            .all(|target| restarted.waiting_count(*target) == 0)
    })
    .await;
    assert!(
        started.elapsed() < Duration::from_secs(60),
        "withdrawn within one minute"
    );
    sleep(NOTHING_MORE_WAIT).await;
    for target in &fresh_targets {
        assert_eq!(restarted.waiting_count(*target), 1, "none before 24 hours");
    }
    for (target, run) in due_targets.iter().zip(&due_runs) {
        assert!(
            any_says(
                &lab.records(Some(*target), "directive"),
                "the target did not run again within 24 hours"
            ),
            "{target}"
        );
        let (result, reason) = lab.run_result(*run);
        assert_eq!(result, "withdrawn");
        assert_eq!(
            reason.as_deref(),
            Some("the target did not run again within 24 hours")
        );
    }
    assert_eq!(lab.kept_row_count(), i64::try_from(TARGETS).expect("count"));
}

fn now_millis() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("time")
            .as_millis(),
    )
    .expect("millis")
}

#[tokio::test]
async fn a_kept_row_with_null_entry_id_is_removed_at_start_and_reported_no_more() {
    let lab = Lab::new();
    let seed = lab.seed();
    let member = seed.member;
    seed.connection()
        .execute(
            "INSERT INTO hierarchy_kept_entries (entry_id, target_id, seq, body) VALUES (NULL, ?1, 1, 'invalid')",
            params![member.to_string()],
        )
        .expect("insert null id");
    drop(seed);

    let _restarted = lab.restart().await;
    assert_eq!(lab.kept_row_count(), 0);

    let _restarted_again = lab.restart().await;
    assert_eq!(lab.kept_row_count(), 0);
}

/// What a person or sender does to a waiting entry just before a kill.
#[derive(Debug, Clone, Copy)]
enum Step {
    Accept,
    Withdraw,
    Edit,
}

// SC-005 and US1 scenarios 7 and 10: the data folder at the instant after an
// accept answer, a withdrawal, or an edit holds exactly the entries that the
// sender and the person were told of.
struct Expected {
    texts: Vec<String>,
    old_texts: Vec<String>,
}

impl World {
    /// Does `step`, takes the crash image at once, starts a server on it,
    /// and says what that server's queue for the target holds.
    async fn queue_after_crash_following(
        &mut self,
        step: Step,
        number: usize,
        expected: &mut Expected,
    ) -> Vec<String> {
        match step {
            Step::Accept => {
                let text = format!("accepted {number}");
                self.send(0, &text);
                expected.texts.push(text);
            }
            Step::Withdraw => {
                let list = self.list(0).await;
                let first = list["entries"][0].clone();
                let answer = self.act(WITHDRAW, 0, &first, None).await;
                assert_eq!(answer["withdrawn"], true, "{answer}");
                let text = expected.texts.remove(0);
                expected.old_texts.push(text);
            }
            Step::Edit => {
                let list = self.list(0).await;
                let first = list["entries"][0].clone();
                let new_text = format!("edited {number}");
                let answer = self.act(EDIT, 0, &first, Some(&new_text)).await;
                assert_eq!(answer["edited"], true, "{answer}");
                let old = std::mem::replace(&mut expected.texts[0], new_text);
                expected.old_texts.push(old);
            }
        }
        let image = CrashImage::of(&self.office.serving.office);
        let image_office = image
            .serve(self.office.clis.login_setup(), self.options)
            .await;
        let mut client = client_of(&image_office).await;
        let answer = client
            .ask(LIST, json!({"agent_id": self.targets[0].id}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        let texts = texts_of(&answer["result"]);
        drop(client);
        Box::pin(image_office.stop()).await;
        texts
    }
}

async fn crashes_after(steps: &[Step]) {
    let mut world = World::open().await;
    world.add_target("member", "busy").await;
    let mut expected = Expected {
        texts: Vec::new(),
        old_texts: Vec::new(),
    };
    for (number, step) in steps.iter().enumerate() {
        // An edit or a withdrawal needs an entry to act on.
        if matches!(step, Step::Withdraw | Step::Edit) && expected.texts.is_empty() {
            let text = format!("seed {number}");
            world.send(0, &text);
            expected.texts.push(text);
        }
        let found = world
            .queue_after_crash_following(*step, number, &mut expected)
            .await;
        let records = world.audit(&world.targets[0].id, "directive");
        assert_eq!(
            found, expected.texts,
            "after {step:?} number {number}: {records:?}"
        );
        for old in &expected.old_texts {
            assert!(!found.contains(old), "an old text came back: {old}");
        }
    }
    world.stop().await;
}

#[tokio::test]
async fn twenty_crashes_after_an_accept_a_withdrawal_or_an_edit_lose_and_revive_nothing() {
    let steps: Vec<Step> = [Step::Accept, Step::Withdraw, Step::Edit]
        .into_iter()
        .cycle()
        .take(20)
        .collect();
    Box::pin(crashes_after(&steps)).await;
}

#[tokio::test]
async fn a_crash_right_after_the_accept_answer_leaves_the_entry_in_the_queue() {
    Box::pin(crashes_after(&[Step::Accept])).await;
}

#[tokio::test]
async fn a_crash_right_after_a_withdrawal_does_not_bring_the_entry_back() {
    Box::pin(crashes_after(&[Step::Accept, Step::Accept, Step::Withdraw])).await;
}

// US1 scenario 8 at host level.
#[tokio::test]
async fn the_list_of_a_kept_target_says_the_agent_does_not_run_interrupted() {
    let mut world = World::open().await;
    world.add_target("member", "busy").await;
    for text in ["first", "second"] {
        world.send(0, text);
    }

    let mut world = Box::pin(world.restart(Leave::Normally)).await;

    let list = world.list(0).await;
    assert_eq!(texts_of(&list), ["first", "second"]);
    assert_eq!(
        list["entries"][0]["reason"],
        json!({"code": "not_running", "status": "interrupted"})
    );
    sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.waiting_texts(0).await, ["first", "second"]);
    assert_eq!(world.withdrawn_records(&world.targets[0].id), 0);
    world.stop().await;
}

// SC-006, US1 scenario 9: a normal stop that begins while an entry is typed
// lets the typing end, and the entry is not cut off.
#[tokio::test]
async fn ten_normal_stops_during_typing_end_the_typing_first_and_cut_off_nothing() {
    for round in 0..10 {
        let text = format!("typed at the stop {round}");
        let world = Box::pin(world_with_entry_in_typing_window(&text)).await;
        let stop_began = Instant::now();

        let mut world = Box::pin(world.restart(Leave::Normally)).await;

        // The stop waited for the typing window to end.
        assert!(stop_began.elapsed() >= Duration::from_millis(500));
        let member = world.targets[0].id.clone();
        assert_nothing(
            &world
                .audit(&member, "directive")
                .into_iter()
                .filter(|row| row.says("cut off"))
                .collect::<Vec<_>>(),
        );
        let outcome: Vec<_> = world
            .audit(&member, "directive")
            .into_iter()
            .filter(|row| row.says(&text))
            .collect();
        assert_eq!(outcome.len(), 1, "round {round}: the outcome is recorded");
        assert_eq!(world.kept_rows(), 0, "round {round}");
        assert_eq!(world.waiting_texts(0).await, Vec::<String>::new());
        world.stop().await;
    }
}

// SC-007, US1 scenario 3 with the count: five targets with eight minutes
// counted when the server was killed, which run again an hour later. The
// stored count and stamp are what a checkpoint and the first start wrote.
#[tokio::test]
async fn five_targets_with_eight_minutes_counted_are_withdrawn_two_minutes_after_they_run() {
    const TARGETS: usize = 5;
    const COUNTED_MINUTES: i64 = 8;
    const LOWER_BOUND: Duration = Duration::from_secs(60);
    const UPPER_BOUND: Duration = Duration::from_secs(180);
    const CHECK_MARGIN: Duration = Duration::from_secs(5);
    const BUSY_QUIET_PERIOD_MS: u64 = 30_000;
    let mut world = World::open_with_quiet_period(BUSY_QUIET_PERIOD_MS).await;
    for n in 0..TARGETS {
        world.add_target(&format!("member{n}"), "busy").await;
        world.send(n, &format!("counted {n}"));
    }
    let hour_ago = now_millis() - SECONDS_PER_HOUR * MILLIS_PER_SECOND;
    let mut world = Box::pin(world.restart_editing(Leave::ByCrash, |database| {
        open_database(database.to_path_buf())
            .execute(
                "UPDATE hierarchy_kept_entries SET counted_ms = ?1, kept_since = ?2",
                params![COUNTED_MINUTES * MILLIS_PER_MINUTE, hour_ago],
            )
            .expect("stored count");
    }))
    .await;
    for n in 0..TARGETS {
        assert_eq!(world.waiting_texts(n).await, [format!("counted {n}")]);
    }

    let ran_again = Instant::now();
    for n in 0..TARGETS {
        world.continue_target(n, "busy").await;
    }
    // Just before the lower bound, so the check itself ends within it.
    let early = ran_again + LOWER_BOUND.saturating_sub(CHECK_MARGIN);
    sleep(early.saturating_duration_since(Instant::now())).await;
    for n in 0..TARGETS {
        let list = world.list(n).await;
        assert_eq!(
            texts_of(&list).len(),
            1,
            "none before a minute: {list} {:?}",
            world.audit(&world.targets[n].id, "directive")
        );
    }
    let database = world.database();
    wait_until_by(
        "every entry to be withdrawn",
        ran_again + UPPER_BOUND,
        || kept_row_count(&database) == 0,
    )
    .await;
    let waited = ran_again.elapsed();
    assert!(
        (LOWER_BOUND..UPPER_BOUND).contains(&waited),
        "withdrawn after {waited:?}"
    );
    // Each record follows the removal of its own row, so the record of the
    // last target withdrawn may come just after the rows are all gone.
    for target in &world.targets {
        wait_until_by(
            &format!("the withdrawal record of {}", target.name),
            Instant::now() + WAIT_LIMIT,
            || {
                world
                    .audit(&target.id, "directive")
                    .iter()
                    .any(|row| row.says("not typed within 10 minutes"))
            },
        )
        .await;
    }
    drop(database);
    world.stop().await;
}

// SC-008, US1 scenario 11: five targets resumed in bulk whose continue the
// CLI refuses keep their entries until the new session runs.
#[tokio::test]
async fn five_bulk_resumes_with_a_refused_continue_keep_every_entry_until_the_new_session() {
    const TARGETS: usize = 5;
    let mut world = World::open().await;
    for n in 0..TARGETS {
        world.add_target(&format!("member{n}"), "busy").await;
        world.refuse_resume(&format!("member{n}"));
        for text in entry_texts(n, 2) {
            world.send(n, &text);
        }
    }
    world.options.resume_check_period = CHECK_PERIOD_OF_FIVE;
    let mut world = Box::pin(world.restart(Leave::Normally)).await;
    for n in 0..TARGETS {
        world.set_mode(&format!("member{n}"), "ready");
    }
    let ids: Vec<String> = world
        .targets
        .iter()
        .map(|target| target.id.clone())
        .collect();

    let request = world
        .client
        .send("resume.start", json!({"agent_ids": ids}))
        .await;
    let started = Instant::now();
    // While the refused continue and the new session are checked, nothing
    // is typed and nothing is withdrawn.
    while started.elapsed() < CHECK_PERIOD_OF_FIVE {
        for n in 0..TARGETS {
            assert!(!world.typed_ever(&format!("member{n}")), "typed too early");
            assert_eq!(world.withdrawn_records(&world.targets[n].id), 0);
        }
        sleep(POLL * 4).await;
    }
    let answer = world.client.answer_of(request).await;
    assert_eq!(answer["ok"], true, "{answer}");
    for n in 0..TARGETS {
        let name = format!("member{n}");
        let expected = typed_form(&entry_texts(n, 2));
        wait_until("the entries to be typed in the new session", || {
            world.typed(&name) == expected
        })
        .await;
    }
    sleep(NOTHING_MORE_WAIT).await;
    for n in 0..TARGETS {
        assert_eq!(
            world.typed(&format!("member{n}")),
            typed_form(&entry_texts(n, 2))
        );
        let target = world.targets[n].id.clone();
        assert_eq!(world.withdrawn_records(&target), 0);
        assert_nothing(
            &world
                .audit(&target, "directive")
                .into_iter()
                .filter(|row| row.says("no longer running"))
                .collect::<Vec<_>>(),
        );
    }
    world.stop().await;
}

// 0063/D4, documented: a target that shows `exited` while a bulk resume still
// checks it is not kept across a stop. The new session that ends by itself
// puts the agent on hold (0013/FR-005), which withdraws the entry at once;
// when the stop comes first, the next start drains it. Either way the entry
// leaves once and is never typed.
#[tokio::test]
async fn a_target_that_exited_during_a_guarded_check_is_never_kept() {
    let mut world = World::open().await;
    world.add_target("member", "busy").await;
    world.refuse_resume("member");
    world.send(0, "waits for a session");
    let mut world = Box::pin(world.restart(Leave::Normally)).await;
    world.set_mode("member", "exit");
    let member = world.targets[0].id.clone();
    world
        .client
        .send("resume.start", json!({"agent_ids": [member]}))
        .await;
    world.client.wait_for_status(&member, "exited").await;

    let world = Box::pin(world.restart(Leave::Normally)).await;

    let target = world.targets[0].id.clone();
    wait_until("the entry to be drained", || {
        world.withdrawn_records(&target) == 1
    })
    .await;
    let records = world.audit(&target, "directive");
    assert!(
        records
            .iter()
            .any(|row| row.says("is no longer running") || row.says("is on hold")),
        "{records:?}"
    );
    assert_eq!(world.kept_rows(), 0);
    assert!(!world.typed_ever("member"));
    world.stop().await;
}

// US1 scenario 12 context: kept entries that a hold refuses leave at once,
// with the target still showing `interrupted`.
#[tokio::test]
async fn a_hold_set_while_the_target_is_interrupted_withdraws_its_kept_entry_at_once() {
    let mut world = World::open().await;
    world.add_target("member", "busy").await;
    world.send(0, "held back");
    let mut world = Box::pin(world.restart(Leave::Normally)).await;
    assert_eq!(world.waiting_texts(0).await, ["held back"]);

    world
        .office
        .serving
        .office
        .services
        .hierarchy
        .holds
        .set_hold(HoldScope::Office)
        .expect("hold");

    let target = world.targets[0].id.clone();
    wait_until("the entry to be withdrawn", || {
        world.withdrawn_records(&target) == 1
    })
    .await;
    assert_eq!(world.kept_rows(), 0);
    world.stop().await;
}

// The 0052 start prompt: a kept directive to a target that starts in a new
// session waits until the startup prompt of that session is submitted.
#[tokio::test]
async fn a_kept_directive_waits_for_the_startup_prompt_of_a_new_session_to_be_submitted() {
    const PROMPT: &str = "review me";
    let mut world = World::open().await;
    world.add_target("member", "ready").await;
    let member = world.targets[0].id.clone();
    let set = world
        .client
        .ask(
            "agent.additions.set",
            json!({"agent_id": member, "additions": {"startup_prompt": PROMPT}}),
        )
        .await;
    assert_eq!(set["ok"], true, "{set}");
    // The member shows the prompt of its first run only after a restart of
    // the run, so the entry is kept for a target that does not run.
    world.set_mode("member", "busy");
    world
        .client
        .ask("agent.stop", json!({"agent_id": member}))
        .await;
    world.client.wait_for_status(&member, "stopped").await;
    world.set_status(&member, AgentStatus::Working);
    world.send(0, "after the prompt");
    let mut world = Box::pin(world.restart(Leave::Normally)).await;
    world.set_mode("member", "ready");

    world.client.start(&member).await;
    wait_until("the startup prompt to be typed", || {
        world.typed("member").contains(PROMPT)
    })
    .await;
    sleep(NOTHING_MORE_WAIT).await;

    assert_eq!(
        world.typed("member"),
        PROMPT,
        "the directive waits for the prompt"
    );
    let answer = world
        .client
        .ask(
            "terminal.input",
            json!({"agent_id": member, "data": PERSON_ENTER}),
        )
        .await;
    assert_eq!(answer["ok"], true, "{answer}");
    wait_until("the directive to be typed", || {
        world.typed("member") == format!("{PROMPT}\rafter the prompt\r")
    })
    .await;
    world.stop().await;
}

/// The JSON form in which a kept row's body holds `text`. The action records
/// hold the texts too, but as plain words, so this form is found only in a
/// kept row or in a page or log frame that a removed row left.
fn kept_body_form(text: &str) -> String {
    format!("\"text\":\"{text}\"")
}

/// The database file with the suffix of one of its SQLite companions.
fn companion_of(database: &Path, suffix: &str) -> PathBuf {
    let mut name = database.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

impl World {
    /// Whether `office.db` or `office.db-wal` holds the kept body of `text`.
    fn files_hold_kept_text(&self, text: &str) -> bool {
        let database = self.office.serving.office.config.database_path();
        let form = kept_body_form(text);
        [database.clone(), companion_of(&database, WRITE_LOG_SUFFIX)]
            .iter()
            .filter_map(|file| fs::read(file).ok())
            .any(|bytes| {
                bytes
                    .windows(form.len())
                    .any(|window| window == form.as_bytes())
            })
    }

    /// Asserts that the database and its existing companions are owner-only.
    fn assert_database_files_owner_only(&self) {
        let database = self.office.serving.office.config.database_path();
        let files = [
            database.clone(),
            companion_of(&database, WRITE_LOG_SUFFIX),
            companion_of(&database, SHARED_MEMORY_SUFFIX),
        ];
        for file in files.iter().filter(|file| file.exists()) {
            let mode = fs::metadata(file).expect("metadata").permissions().mode();
            assert_eq!(mode & PERMISSION_BITS, OWNER_ONLY, "{}", file.display());
        }
    }
}

const WRITE_LOG_SUFFIX: &str = "-wal";
const SHARED_MEMORY_SUFFIX: &str = "-shm";
const PERMISSION_BITS: u32 = 0o777;
const OWNER_ONLY: u32 = 0o600;

// SC-009: the database and its write-log files are owner-only, and after each
// way an entry leaves the queue (withdrawn, cut off, lost, typed) and the next
// 30-second checkpoint tick, its kept body is in neither `office.db` nor
// `office.db-wal`. The texts hold no secret value: agent text is replaced at
// the agent call frame before it reaches the queue, and a person's edit text
// is kept as typed (A5), so plain words stand in for both.
#[tokio::test]
async fn kept_texts_are_owner_only_and_leave_the_files_after_each_way_out() {
    const TYPED: &str = "leaves typed";
    const WITHDRAWN: &str = "leaves withdrawn";
    const CUT_OFF: &str = "leaves cut off";
    const LOST: &str = "leaves lost";
    let mut world = World::open().await;
    world.add_target("member", "busy").await;
    for text in [TYPED, WITHDRAWN, CUT_OFF, LOST] {
        world.send(0, text);
    }
    for text in [TYPED, WITHDRAWN, CUT_OFF, LOST] {
        assert!(world.files_hold_kept_text(text), "kept before: {text}");
    }
    let list = world.list(0).await;
    let withdrawn = list["entries"][1].clone();
    assert_eq!(withdrawn["text"], WITHDRAWN, "{list}");
    let answer = world.act(WITHDRAW, 0, &withdrawn, None).await;
    assert_eq!(answer["withdrawn"], true, "{answer}");

    let mut world = Box::pin(world.restart_editing(Leave::Normally, |database| {
        let connection = open_database(database.to_path_buf());
        connection
            .execute(
                "UPDATE hierarchy_kept_entries SET typing_begun = 1 \
                     WHERE json_extract(body, '$.text') = ?1",
                [CUT_OFF],
            )
            .expect("typing begun");
        connection
            .execute(
                "UPDATE hierarchy_kept_entries SET body = json_set(body, '$.v', 2) \
                     WHERE json_extract(body, '$.text') = ?1",
                [LOST],
            )
            .expect("unreadable version");
    }))
    .await;

    world.assert_database_files_owner_only();
    wait_until(
        "the texts that left at the start to leave the files",
        || {
            [WITHDRAWN, CUT_OFF, LOST]
                .iter()
                .all(|text| !world.files_hold_kept_text(text))
        },
    )
    .await;
    assert!(world.files_hold_kept_text(TYPED), "the kept entry stays");
    world.continue_target(0, "ready").await;
    wait_until("the kept entry to be typed", || {
        world.typed("member") == typed_form(&[TYPED.to_owned()])
    })
    .await;
    wait_until("the typed text to leave the files", || {
        !world.files_hold_kept_text(TYPED)
    })
    .await;
    assert_eq!(world.kept_rows(), 0);
    world.assert_database_files_owner_only();
    world.stop().await;
}

const _: () = assert!(QUEUE_LIMIT >= 5);
const _: &str = CUT_OFF_REASON;
