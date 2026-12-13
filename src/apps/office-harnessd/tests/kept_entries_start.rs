// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The start step of the kept waiting entries (0063/D9, D10, FR-001 to
//! FR-003) through the real services and the real schedule bridge on a
//! scratch data folder. Each test seeds the folder the way an end of the
//! server leaves it, starts the server again, and reads the office database.
//! The typing itself needs a CLI and is the restart tests' business (T7);
//! here the queue's own word to the schedule module is sent through the same
//! port the delivery thread uses.

mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{
    Origin, QueuedTask, Sender, WaitingDirective,
};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_application::common::ports::{ScheduledOutcome, ScheduledOutcomes};
use hierarchy_domain::{EntryId, HoldScope, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::{AgentId, ScheduleId, Timestamp};
use office_harnessd::bootstrap::{self, Services, StorageAlert};
use office_harnessd::bridges::take_recorded_events;
use office_harnessd::config::Config;
use office_harnessd::server::{Server, ServerOptions};
use rusqlite::{Connection, params};
use schedule_application::common::errors::ScheduleApplicationError;
use schedule_application::common::interfaces::{SaveLimits, ScheduleStore};
use schedule_application::common::models::{
    NewRun, RunId, RunOutcome, RunResult, RunVia, ScheduleRun,
};
use schedule_application::services::RunBook;
use schedule_domain::{
    Actor as ScheduleMaker, Changer, FIRST_VERSION, LastTemp, Repeat, Schedule, ScheduleCap,
    ScheduleChange, Target, TempTemplate,
};
use support::{agent_named, config_in};
use tempfile::TempDir;
use tokio::sync::broadcast::{Receiver, error::TryRecvError};

const NOW_MILLIS: i64 = 1_700_000_000_000;
const FAR_FUTURE_MILLIS: i64 = 4_000_000_000_000;
const LOST_REASON: &str = "the entry could not be read at the server start";
const CUT_OFF_REASON: &str = "the background server ended during typing";
const CUT_OFF_TEXT: &str = "cut off: the background server ended during typing";
const DEAD_BODY: &str = "this is not json";
const SCHEDULE_CAP: i64 = 50;
const QUEUE_LIMIT: usize = 20;

/// The office folder of one test, seeded before a start and read after it.
struct Lab {
    _folder: TempDir,
    config: Config,
}

impl Lab {
    fn new() -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = config_in(&folder);
        Self {
            _folder: folder,
            config,
        }
    }

    /// Starts the services once, with a lead over a member whose status is
    /// `interrupted`, as the stop of a server leaves them.
    fn seed(&self) -> Seed {
        let log = bootstrap::open_log(&self.config).expect("log");
        let services = bootstrap::start(&self.config, &log).expect("start");
        let lead = agent_named(services.machine.id, "Lead");
        let member = agent_named(services.machine.id, "Member");
        let other = agent_named(services.machine.id, "Other");
        for agent in [&lead, &member, &other] {
            services.agents.insert(agent).expect("agent");
        }
        let seed = Seed {
            services,
            config: self.config.clone(),
            lead: lead.id,
            member: member.id,
            other: other.id,
        };
        seed.place(seed.lead, Role::Ceo, None);
        seed.place(seed.member, Role::Lead, Some(seed.lead));
        seed.place(seed.other, Role::Lead, Some(seed.lead));
        seed.interrupt(seed.member);
        seed
    }

    /// Starts the server again on the folder, as a restart of the process
    /// does, and keeps what the test listens to from before the bind.
    async fn restart(&self) -> Restarted {
        let log = bootstrap::open_log(&self.config).expect("log");
        let services = bootstrap::start(&self.config, &log).expect("restart");
        let events = services.events.subscribe();
        let alerts = services.storage_alerts.subscribe();
        drop(take_recorded_events());
        let server = Box::pin(Server::bind(
            &self.config,
            &services,
            &log,
            ServerOptions::default(),
        ))
        .await
        .expect("bind");
        Restarted {
            services,
            events,
            alerts,
            _server: server,
        }
    }

    fn database(&self) -> Connection {
        Connection::open(self.config.database_path()).expect("database")
    }

    fn records(&self, target: Option<AgentId>, action: &str) -> Vec<Record> {
        self.database()
            .prepare(
                "SELECT actor, result, detail FROM audit_actions \
                 WHERE target_agent_id IS ?1 AND action = ?2 ORDER BY id",
            )
            .expect("prepare")
            .query_map(
                params![target.map(|agent| agent.to_string()), action],
                |row| {
                    Ok(Record {
                        actor: row.get(0)?,
                        result: row.get(1)?,
                        detail: row.get(2)?,
                    })
                },
            )
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    fn run_result(&self, run: RunId) -> (String, Option<String>) {
        self.database()
            .query_row(
                "SELECT result, reason FROM schedule_runs WHERE id = ?1",
                [run.0],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("run row")
    }

    fn notifications(&self) -> Vec<(String, Option<String>, Option<String>)> {
        self.database()
            .prepare(
                "SELECT event, detail, agent_id FROM notification_notifications ORDER BY created_at",
            )
            .expect("prepare")
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    fn kept_row_count(&self) -> i64 {
        self.database()
            .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
                row.get(0)
            })
            .expect("count")
    }

    fn kept_since_of_all_rows(&self) -> Vec<Option<i64>> {
        self.database()
            .prepare("SELECT kept_since FROM hierarchy_kept_entries ORDER BY seq")
            .expect("prepare")
            .query_map([], |row| row.get(0))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    fn delivery_end(&self, delivery_id: &str) -> Option<String> {
        self.database()
            .query_row(
                "SELECT end_reason FROM agent_task_deliveries WHERE id = ?1",
                [delivery_id],
                |row| row.get(0),
            )
            .expect("delivery row")
    }
}

#[derive(Debug)]
struct Record {
    actor: String,
    result: String,
    detail: Option<String>,
}

/// The services of the first start, which only seed the folder.
struct Seed {
    services: Services,
    config: Config,
    lead: AgentId,
    member: AgentId,
    other: AgentId,
}

impl Seed {
    fn place(&self, agent: AgentId, role: Role, parent: Option<AgentId>) {
        let connection = Connection::open(self.config.database_path()).expect("database");
        let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
            agent_infrastructure::persistence::SharedConnection::new(connection).handle(),
            AgentPlaces::new(),
        ));
        PlaceAgentHandler::new(store)
            .handle(PlaceAgentRequest {
                agent_id: agent,
                role,
                parent_agent_id: parent,
                team_id: None,
            })
            .expect("placement");
    }

    fn interrupt(&self, agent: AgentId) {
        self.services
            .agents
            .update_status(agent, AgentStatus::Interrupted)
            .expect("status");
    }

    /// A schedule whose next run is far away, so no run starts in a test.
    fn schedule(&self, name: &str, target: Target) -> Schedule {
        let schedule = Schedule {
            id: ScheduleId::generate(),
            name: name.to_owned(),
            text: "ship the report".to_owned(),
            target,
            repeat: Repeat::EveryHours { hours: 3 },
            switched_on: true,
            anchor: Timestamp::from_unix_millis(NOW_MILLIS),
            next_due: Some(Timestamp::from_unix_millis(FAR_FUTURE_MILLIS)),
            last_handled_due: None,
            last_missed: None,
            off_reason: None,
            notified_since_success: false,
            last_temp: None,
            maker: ScheduleMaker::Person,
            last_changer: Changer::Person,
            version: FIRST_VERSION,
        };
        self.services
            .schedule
            .store
            .save(&schedule, ScheduleCap::new(SCHEDULE_CAP).expect("cap"))
            .expect("schedule");
        schedule
    }

    fn run_of(&self, schedule: &Schedule, result: Option<RunResult>) -> RunId {
        self.services
            .schedule
            .store
            .record_run(&NewRun {
                schedule_id: schedule.id,
                due: Timestamp::from_unix_millis(NOW_MILLIS),
                started: Timestamp::from_unix_millis(NOW_MILLIS),
                via: RunVia::Due,
                outcome: result.map(|result| RunOutcome {
                    result,
                    reason: None,
                    queue_entry: None,
                }),
            })
            .expect("run")
    }

    fn waiting_run(&self, schedule: &Schedule) -> RunId {
        self.run_of(schedule, Some(RunResult::Waiting))
    }

    /// Keeps an entry as the queue does at its accept; with `typed`, as it
    /// stands once its typing began.
    fn keep(&self, entry: &WaitingDirective, typed: bool) {
        let store = &self.services.hierarchy.kept_store;
        store.insert(entry).expect("insert");
        if typed {
            store.mark_typing(entry.entry_id, true).expect("mark");
        }
    }

    fn keep_directive(&self, text: &str) -> WaitingDirective {
        let entry = entry(
            Sender::Agent(self.lead),
            self.member,
            text,
            Origin::Directive,
        );
        self.keep(&entry, false);
        entry
    }

    /// A task directive with its open delivery, as the accept leaves it.
    fn task_entry(&self, text: &str) -> (WaitingDirective, String) {
        let registry = &self.services.hierarchy.task_registry;
        let task = registry.register("T-1", "fix login").expect("task");
        let delivery_id = registry
            .accepted(&task.task_id, self.lead, self.member)
            .expect("delivery");
        let entry = entry(
            Sender::Agent(self.lead),
            self.member,
            text,
            Origin::TaskDirective(QueuedTask {
                task_id: task.task_id,
                name: task.name,
                delivery_id: delivery_id.clone(),
            }),
        );
        (entry, delivery_id)
    }

    /// Damages the body of a stored row, so it cannot be read but its
    /// columns still name its target, run, and delivery.
    fn damage(&self, entry: &WaitingDirective) {
        self.connection()
            .execute(
                "UPDATE hierarchy_kept_entries SET body = ?2 WHERE entry_id = ?1",
                params![entry.entry_id.as_uuid_text(), DEAD_BODY],
            )
            .expect("damage");
    }

    fn connection(&self) -> Connection {
        Connection::open(self.config.database_path()).expect("database")
    }
}

/// The services after the restart, with the listeners that were set before
/// the bind.
struct Restarted {
    services: Services,
    events: Receiver<Arc<str>>,
    alerts: Receiver<StorageAlert>,
    _server: Server,
}

impl Restarted {
    fn waiting_texts(&self, target: AgentId) -> Vec<String> {
        self.services
            .hierarchy
            .send_directive
            .waiting_list(target)
            .expect("list")
            .entries
            .into_iter()
            .map(|entry| entry.text)
            .collect()
    }

    fn waiting_count(&self, target: AgentId) -> usize {
        self.services.hierarchy.send_directive.waiting_count(target)
    }

    /// The `action.recorded` events that reached the hub during the bind.
    fn recorded_events(&mut self) -> usize {
        let mut count = 0;
        loop {
            match self.events.try_recv() {
                Ok(event) if event.contains("action.recorded") => count += 1,
                Ok(_) | Err(TryRecvError::Lagged(_)) => {}
                Err(TryRecvError::Empty | TryRecvError::Closed) => return count,
            }
        }
    }

    fn alert_messages(&mut self) -> Vec<String> {
        let mut messages = Vec::new();
        while let Ok(alert) = self.alerts.try_recv() {
            messages.push(alert.message);
        }
        messages
    }

    /// The queue's word to the schedule module, as the delivery thread
    /// sends it once the entry is typed.
    fn settled(&self, run: RunId, outcome: ScheduledOutcome) -> bool {
        self.services
            .hierarchy
            .scheduled_outcomes
            .settled(run.0, outcome)
    }

    fn skip_reason(&self, schedule: &Schedule) -> Option<&'static str> {
        RunBook::new(Arc::clone(&self.services.schedule.store))
            .skip_reason(schedule.id)
            .expect("skip reason")
    }
}

fn entry(sender: Sender, target: AgentId, text: &str, origin: Origin) -> WaitingDirective {
    WaitingDirective {
        entry_id: EntryId::generate(),
        version: 1,
        sender,
        sender_name: String::new(),
        target,
        text: text.to_owned(),
        counted: Duration::ZERO,
        count_from: None,
        kept_since: None,
        accepted_wall: Timestamp::from_unix_millis(NOW_MILLIS),
        origin,
        from_temp: false,
        typing_begun: false,
    }
}

/// Whether any record of `records` has `needle` in its failure or detail.
fn any_says(records: &[Record], needle: &str) -> bool {
    records.iter().any(|record| {
        record.result.contains(needle)
            || record
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains(needle))
    })
}

fn scheduled_entry(schedule: &Schedule, run: RunId, target: AgentId) -> WaitingDirective {
    entry(
        Sender::Schedule(schedule.id),
        target,
        &schedule.text,
        Origin::Scheduled {
            run_id: run.0,
            objective: matches!(schedule.target, Target::NewTemp(_)),
        },
    )
}

/// Fails with what was found when `found` is not empty.
fn assert_nothing<T: std::fmt::Debug>(found: &[T]) {
    assert!(found.is_empty(), "{found:?}");
}

fn task_cut_off_records(lab: &Lab, agent: AgentId) -> usize {
    lab.records(Some(agent), "task_cut_off").len()
}

// Empty row: nothing kept, nothing said.
#[tokio::test]
async fn a_start_with_no_row_records_and_notifies_nothing() {
    let lab = Lab::new();
    drop(lab.seed());

    let _restarted = lab.restart().await;

    for action in ["entries_kept", "entries_lost"] {
        assert_nothing(&lab.records(None, action));
    }
    assert_nothing(&lab.notifications());
    assert_eq!(lab.kept_row_count(), 0);
}

// Scenario 1, SC-001 start side, SC-004: kept_since is the first start.
#[tokio::test]
async fn three_kept_entries_come_back_in_order_with_one_kept_record_and_a_start_stamp() {
    let lab = Lab::new();
    let seed = lab.seed();
    for text in ["one", "two", "three"] {
        seed.keep_directive(text);
    }
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    let mut restarted = lab.restart().await;

    assert_eq!(restarted.waiting_texts(member), ["one", "two", "three"]);
    let kept = lab.records(Some(member), "entries_kept");
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].detail.as_deref(),
        Some("kept across the server restart: 3 waiting entries")
    );
    assert!(kept[0].actor.contains("office"), "{}", kept[0].actor);
    assert_nothing(&lab.records(Some(lead), "entries_kept"));
    let stamps = lab.kept_since_of_all_rows();
    assert_eq!(stamps.len(), 3);
    assert!(stamps.iter().all(Option::is_some));
    assert_nothing(&lab.notifications());
    // The records of the start reached the hub and none stayed in the
    // thread's buffer.
    assert!(restarted.recorded_events() >= 1);
    assert_nothing(&take_recorded_events());
}

// SC-004: the 24 hours count from the first start, also after another one.
#[tokio::test]
async fn kept_since_stays_the_time_of_the_first_start_through_a_second_restart() {
    let lab = Lab::new();
    let seed = lab.seed();
    seed.keep_directive("one");
    let member = seed.member;
    drop(seed);
    drop(lab.restart().await);
    let first = lab.kept_since_of_all_rows();
    assert!(first[0].is_some());

    let restarted = lab.restart().await;

    assert_eq!(lab.kept_since_of_all_rows(), first);
    assert_eq!(restarted.waiting_count(member), 1);
}

// Scenario 4, SC-002: cut off, with the text in the record of each kind.
#[tokio::test]
async fn a_row_with_typing_begun_is_recorded_once_as_cut_off_at_each_target_and_never_kept() {
    let lab = Lab::new();
    let seed = lab.seed();
    let typed = entry(
        Sender::Agent(seed.lead),
        seed.member,
        "half typed",
        Origin::Directive,
    );
    seed.keep(&typed, true);
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, run, seed.member), true);
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    let restarted = lab.restart().await;

    for agent in [lead, member] {
        let records = lab.records(Some(agent), "directive");
        let cut_off: Vec<_> = records
            .iter()
            .filter(|record| {
                record.result.contains(CUT_OFF_TEXT) && record.result.contains("half typed")
            })
            .collect();
        assert_eq!(cut_off.len(), 1, "{agent}");
    }
    // The scheduled entry is written once at the target, with the schedule as
    // actor.
    let scheduled = lab.records(Some(member), "directive");
    assert!(
        scheduled
            .iter()
            .any(|record| record.actor.contains(&schedule.id.to_string())
                && record.result.contains(CUT_OFF_TEXT))
    );
    assert_eq!(
        lab.run_result(run),
        ("unsubmitted".to_owned(), Some(CUT_OFF_REASON.to_owned()))
    );
    assert_eq!(restarted.waiting_count(member), 0);
    assert_eq!(lab.kept_row_count(), 0);
    assert_nothing(&lab.records(Some(member), "entries_kept"));
}

// The records land per kind as for any office change of a kept entry: an
// agent's temp objective at its creator and at the temp, not at the temp alone.
#[tokio::test]
async fn a_cut_off_temp_objective_of_an_agent_is_recorded_at_the_creator_and_the_temp() {
    let lab = Lab::new();
    let seed = lab.seed();
    let objective = entry(
        Sender::Agent(seed.member),
        seed.member,
        "the objective",
        Origin::Objective {
            by: kernel::Actor::Agent(seed.lead),
        },
    );
    seed.keep(&objective, true);
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    drop(lab.restart().await);

    for agent in [lead, member] {
        let records = lab.records(Some(agent), "directive");
        let cut_off = records
            .iter()
            .filter(|record| record.result.contains(CUT_OFF_TEXT))
            .count();
        assert_eq!(cut_off, 1, "{agent}");
    }
}

// A crash after the typing and its settle leaves no cut-off record.
#[tokio::test]
async fn an_entry_typed_and_settled_before_the_crash_leaves_no_cut_off_record() {
    let lab = Lab::new();
    let seed = lab.seed();
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let settled_run = seed.run_of(&schedule, Some(RunResult::Submitted));
    seed.keep(&scheduled_entry(&schedule, settled_run, seed.member), true);
    let (task, delivery_id) = seed.task_entry("task text");
    seed.keep(&task, true);
    seed.services
        .hierarchy
        .task_registry
        .submitted(&delivery_id);
    let member = seed.member;
    drop(seed);

    drop(lab.restart().await);

    assert!(
        !any_says(&lab.records(Some(member), "directive"), CUT_OFF_TEXT),
        "no cut-off record"
    );
    assert_eq!(lab.kept_row_count(), 0);
    assert_eq!(lab.run_result(settled_run).0, "submitted");
    assert_eq!(lab.delivery_end(&delivery_id).as_deref(), Some("submitted"));
}

// Scenario 4 for a task directive: one record per action record, and the
// delivery ends cut_off without the 0052 sweep record.
#[tokio::test]
async fn a_cut_off_task_directive_gets_one_record_per_action_record_and_no_task_cut_off() {
    let lab = Lab::new();
    let seed = lab.seed();
    let (task, delivery_id) = seed.task_entry("write the tests");
    seed.keep(&task, true);
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    drop(lab.restart().await);

    for agent in [lead, member] {
        let records = lab.records(Some(agent), "directive");
        assert_eq!(records.len(), 1, "{agent}");
        assert!(records[0].result.contains("task T-1: cut off:"));
        assert!(records[0].result.contains("write the tests"));
        assert_eq!(task_cut_off_records(&lab, agent), 0);
    }
    assert_eq!(lab.delivery_end(&delivery_id).as_deref(), Some("cut_off"));
}

// A kept untyped task directive keeps its delivery open.
#[tokio::test]
async fn a_kept_untyped_task_directive_keeps_its_delivery_open_and_is_not_swept() {
    let lab = Lab::new();
    let seed = lab.seed();
    let (task, delivery_id) = seed.task_entry("write the tests");
    seed.keep(&task, false);
    // An open delivery that no kept entry names is still swept as before.
    let registry = &seed.services.hierarchy.task_registry;
    let other_delivery = registry
        .accepted("T-1", seed.lead, seed.member)
        .expect("other delivery");
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(lab.delivery_end(&delivery_id), None);
    assert_eq!(restarted.waiting_count(member), 1);
    assert_eq!(
        lab.delivery_end(&other_delivery).as_deref(),
        Some("cut_off")
    );
    assert_eq!(task_cut_off_records(&lab, member), 1);
    assert_eq!(task_cut_off_records(&lab, lead), 1);
}

// Scenario 6, SC-003: unreadable rows.
#[tokio::test]
async fn unreadable_rows_are_counted_removed_and_told_once_with_the_schedule_names() {
    let lab = Lab::new();
    let seed = lab.seed();
    let first = seed.schedule("Zeta report", Target::Agent(seed.member));
    let second = seed.schedule("Alpha report", Target::Agent(seed.member));
    let first_run = seed.waiting_run(&first);
    let second_run = seed.waiting_run(&second);
    let lost_scheduled = [
        scheduled_entry(&first, first_run, seed.member),
        scheduled_entry(&second, second_run, seed.member),
    ];
    let (task, delivery_id) = seed.task_entry("write the tests");
    let plain = entry(
        Sender::Agent(seed.lead),
        seed.member,
        "plain",
        Origin::Directive,
    );
    let nowhere = entry(
        Sender::Agent(seed.lead),
        seed.other,
        "nowhere",
        Origin::Directive,
    );
    for lost in lost_scheduled.iter().chain([&task, &plain, &nowhere]) {
        seed.keep(lost, false);
        seed.damage(lost);
    }
    // A row whose target id cannot be read counts in the office record.
    seed.connection()
        .execute(
            "UPDATE hierarchy_kept_entries SET target_id = 'not an id' WHERE entry_id = ?1",
            [nowhere.entry_id.as_uuid_text()],
        )
        .expect("target");
    let kept = seed.keep_directive("still fine");
    let (member, lead) = (seed.member, seed.lead);
    drop(seed);

    let restarted = lab.restart().await;

    // Four rows of the member are lost, one has no readable target.
    let lost_at_member = lab.records(Some(member), "entries_lost");
    assert_eq!(lost_at_member.len(), 1);
    assert_eq!(
        lost_at_member[0].detail.as_deref(),
        Some("lost at the server start: 4 waiting entries could not be read")
    );
    let office = lab.records(None, "entries_lost");
    assert_eq!(office.len(), 1);
    assert_eq!(
        office[0].detail.as_deref(),
        Some("lost at the server start: 1 waiting entry could not be read")
    );
    assert_eq!(lab.kept_row_count(), 1);
    assert_eq!(
        restarted.waiting_texts(member),
        std::slice::from_ref(&kept.text)
    );
    for run in [first_run, second_run] {
        assert_eq!(
            lab.run_result(run),
            ("withdrawn".to_owned(), Some(LOST_REASON.to_owned()))
        );
    }
    // The delivery of the lost task directive ends withdrawn, with no sweep.
    assert_eq!(lab.delivery_end(&delivery_id).as_deref(), Some("withdrawn"));
    assert_eq!(task_cut_off_records(&lab, member), 0);
    assert_eq!(task_cut_off_records(&lab, lead), 0);
    // No schedule notification, and one notification for the whole start.
    let notifications = lab.notifications();
    assert_eq!(notifications.len(), 1, "{notifications:?}");
    assert_eq!(notifications[0].0, "waiting_entries_lost");
    assert_eq!(notifications[0].2, None);
    assert_eq!(
        notifications[0].1.as_deref(),
        Some(
            "5 waiting entries could not be read at the server start. \
             Lost schedule runs: Alpha report, Zeta report."
        )
    );
}

// The run of a lost row is adopted before step 3, so that step does not fail
// it, and a waiting run without a row fails as today.
#[tokio::test]
async fn a_waiting_run_without_a_row_fails_as_today_and_a_kept_run_stays_waiting() {
    let lab = Lab::new();
    let seed = lab.seed();
    let kept_schedule = seed.schedule("Kept", Target::Agent(seed.member));
    let kept_run = seed.waiting_run(&kept_schedule);
    seed.keep(
        &scheduled_entry(&kept_schedule, kept_run, seed.member),
        false,
    );
    let rowless = seed.schedule("Rowless", Target::Agent(seed.member));
    let rowless_run = seed.waiting_run(&rowless);
    let open_run = seed.run_of(&rowless, None);
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(lab.run_result(kept_run).0, "waiting");
    assert_eq!(
        lab.run_result(rowless_run),
        ("failed".to_owned(), Some("the server stopped".to_owned()))
    );
    assert_eq!(lab.run_result(open_run).0, "failed");
    // A later run of the kept run's schedule is skipped; the rowless one is not.
    assert_eq!(
        restarted.skip_reason(&kept_schedule),
        Some("previous run still waiting")
    );
    assert_eq!(restarted.skip_reason(&rowless), None);
    assert_nothing(&lab.notifications());
}

// A kept scheduled run settles submitted when typed, and the next run of its
// schedule is then not skipped.
#[tokio::test]
async fn a_kept_scheduled_run_settles_submitted_and_the_next_run_is_not_skipped() {
    let lab = Lab::new();
    let seed = lab.seed();
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, run, seed.member), false);
    let member = seed.member;
    drop(seed);
    let restarted = lab.restart().await;
    assert_eq!(
        restarted.skip_reason(&schedule),
        Some("previous run still waiting")
    );

    assert!(restarted.settled(run, ScheduledOutcome::Submitted));

    assert_eq!(lab.run_result(run).0, "submitted");
    assert_eq!(restarted.skip_reason(&schedule), None);
    let typed: Vec<_> = lab
        .records(Some(member), "directive")
        .into_iter()
        .filter(|record| record.actor.contains(&schedule.id.to_string()))
        .collect();
    assert_eq!(
        typed.len(),
        1,
        "one submitted record with the schedule as actor"
    );
    assert_eq!(typed[0].result, "ok");
}

// A 0034 objective run: its record lands at the temp, not at the parent, and
// the run keeps its schedule from running again until it settles.
#[tokio::test]
async fn a_kept_temp_objective_writes_its_submitted_record_at_the_temp_not_the_parent() {
    let lab = Lab::new();
    let seed = lab.seed();
    let temp = agent_named(seed.services.machine.id, "Nightly temp");
    seed.services.agents.insert(&temp).expect("temp");
    let template = TempTemplate {
        parent: seed.member,
        cli_command: "claude".to_owned(),
        working_folder: "/tmp".to_owned(),
        own_worktree: false,
    };
    let schedule = seed.schedule("Nightly temp", Target::NewTemp(template));
    let run = seed.waiting_run(&schedule);
    seed.services
        .schedule
        .store
        .record_run_temp(
            run,
            &LastTemp {
                id: temp.id,
                name: temp.name.to_string(),
            },
        )
        .expect("temp of the run");
    seed.keep(&scheduled_entry(&schedule, run, temp.id), false);
    let (member, temp_id) = (seed.member, temp.id);
    drop(seed);
    let restarted = lab.restart().await;
    assert_eq!(restarted.waiting_count(temp_id), 1);
    assert_eq!(
        restarted.skip_reason(&schedule),
        Some("previous run still waiting")
    );

    assert!(restarted.settled(run, ScheduledOutcome::Submitted));

    let at_temp: Vec<_> = lab
        .records(Some(temp_id), "directive")
        .into_iter()
        .filter(|record| record.actor.contains(&schedule.id.to_string()))
        .collect();
    assert_eq!(at_temp.len(), 1);
    assert!(
        lab.records(Some(member), "directive").is_empty(),
        "nothing lands at the parent"
    );
    assert_eq!(restarted.skip_reason(&schedule), None);
}

// A scheduled entry whose schedule was deleted before the restart is kept
// (untyped) or cut off with its record and no settle (typed), never lost.
#[tokio::test]
async fn a_scheduled_entry_whose_schedule_was_deleted_is_kept_or_cut_off_never_lost() {
    let lab = Lab::new();
    let seed = lab.seed();
    let schedule = seed.schedule("Gone", Target::Agent(seed.member));
    let untyped_run = seed.waiting_run(&schedule);
    let typed_run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, untyped_run, seed.member), false);
    seed.keep(&scheduled_entry(&schedule, typed_run, seed.member), true);
    seed.services
        .schedule
        .store
        .delete(schedule.id, None)
        .expect("delete");
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), 1);
    assert_nothing(&lab.records(Some(member), "entries_lost"));
    assert_nothing(&lab.records(None, "entries_lost"));
    assert_nothing(&lab.notifications());
    assert!(any_says(
        &lab.records(Some(member), "directive"),
        CUT_OFF_TEXT
    ));
    let kept = lab.records(Some(member), "entries_kept");
    assert_eq!(
        kept[0].detail.as_deref(),
        Some("kept across the server restart: 1 waiting entry")
    );
    assert_eq!(lab.kept_row_count(), 1);
}

// D9 step 7: the cap per target, after the cut-off step.
#[tokio::test]
async fn rows_beyond_the_first_twenty_are_lost_and_a_typed_row_is_not_among_them() {
    let lab = Lab::new();
    let seed = lab.seed();
    let typed = entry(
        Sender::Agent(seed.lead),
        seed.member,
        "typed",
        Origin::Directive,
    );
    seed.keep(&typed, true);
    for number in 0..QUEUE_LIMIT + 2 {
        seed.keep_directive(&format!("waiting {number}"));
    }
    let member = seed.member;
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), QUEUE_LIMIT);
    let kept = lab.records(Some(member), "entries_kept");
    assert_eq!(kept.len(), 1);
    assert_eq!(
        kept[0].detail.as_deref(),
        Some("kept across the server restart: 20 waiting entries")
    );
    let lost = lab.records(Some(member), "entries_lost");
    assert_eq!(lost.len(), 1, "one record per target with the total");
    assert_eq!(
        lost[0].detail.as_deref(),
        Some("lost at the server start: 2 waiting entries could not be read")
    );
    assert!(any_says(
        &lab.records(Some(member), "directive"),
        CUT_OFF_TEXT
    ));
    let notifications = lab.notifications();
    assert_eq!(notifications.len(), 1);
    assert_eq!(
        notifications[0].1.as_deref(),
        Some("2 waiting entries could not be read at the server start.")
    );
}

// Edge rows: a hold set before the end and a sender out of the tree.
#[tokio::test]
async fn a_hold_and_a_moved_sender_withdraw_at_the_start_with_their_reasons() {
    let lab = Lab::new();
    let seed = lab.seed();
    let moved = entry(
        Sender::Agent(seed.other),
        seed.member,
        "from a moved sender",
        Origin::Directive,
    );
    seed.keep(&moved, false);
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, run, seed.member), false);
    seed.services
        .hierarchy
        .holds
        .set_hold(HoldScope::Office)
        .expect("hold");
    let (member, other) = (seed.member, seed.other);
    drop(seed);

    let restarted = lab.restart().await;

    assert_eq!(restarted.waiting_count(member), 0);
    assert_eq!(lab.kept_row_count(), 0);
    for agent in [member, other] {
        assert!(
            any_says(
                &lab.records(Some(agent), "directive"),
                "withdrawn before typing:"
            ),
            "{agent}"
        );
    }
    let (result, reason) = lab.run_result(run);
    assert_eq!(result, "withdrawn");
    assert_eq!(reason.as_deref(), Some("the office is on hold"));
    assert_nothing(&lab.records(Some(member), "entries_kept"));
}

/// Renames the body column, so the table cannot be read as a whole.
fn make_table_unreadable(connection: &Connection) {
    connection
        .execute_batch("ALTER TABLE hierarchy_kept_entries RENAME COLUMN body TO body_hidden")
        .expect("rename");
}

fn make_table_readable(connection: &Connection) {
    connection
        .execute_batch("ALTER TABLE hierarchy_kept_entries RENAME COLUMN body_hidden TO body")
        .expect("rename back");
}

// FR-003, OD-14: a table that cannot be read at all.
#[tokio::test]
async fn a_table_that_cannot_be_read_gives_one_office_record_and_one_notification_after_the_runs_settle()
 {
    let lab = Lab::new();
    let seed = lab.seed();
    let first = seed.schedule("Zeta report", Target::Agent(seed.member));
    let second = seed.schedule("Alpha report", Target::Agent(seed.member));
    let first_run = seed.waiting_run(&first);
    let second_run = seed.waiting_run(&second);
    seed.keep(&scheduled_entry(&first, first_run, seed.member), false);
    seed.keep_directive("plain");
    // An open delivery that no row can name: the 0052 sweep ends it.
    let (_, delivery_id) = seed.task_entry("write the tests");
    make_table_unreadable(&seed.connection());
    let (lead, member) = (seed.lead, seed.member);
    drop(seed);

    let mut restarted = lab.restart().await;

    let office = lab.records(None, "entries_lost");
    assert_eq!(office.len(), 1);
    assert_eq!(
        office[0].detail.as_deref(),
        Some("lost at the server start: an unknown number of waiting entries could not be read")
    );
    assert_nothing(&lab.records(Some(member), "entries_lost"));
    for run in [first_run, second_run] {
        assert_eq!(
            lab.run_result(run),
            ("withdrawn".to_owned(), Some(LOST_REASON.to_owned()))
        );
    }
    let notifications = lab.notifications();
    assert_eq!(notifications.len(), 1, "{notifications:?}");
    assert_eq!(notifications[0].0, "waiting_entries_lost");
    assert_eq!(
        notifications[0].1.as_deref(),
        Some(
            "An unknown number of waiting entries could not be read at the server start. \
             Lost schedule runs: Alpha report, Zeta report."
        )
    );
    assert_eq!(lab.kept_row_count(), 0, "the table is empty afterwards");
    assert_eq!(restarted.waiting_count(member), 0);
    // After a read failure no row names a delivery, so the sweep cuts it off.
    assert_eq!(lab.delivery_end(&delivery_id).as_deref(), Some("cut_off"));
    assert_eq!(task_cut_off_records(&lab, member), 1);
    assert_eq!(task_cut_off_records(&lab, lead), 1);
    assert_nothing(&restarted.alert_messages());
}

/// A schedule store that cannot list the waiting runs, and otherwise is the
/// real one.
struct WaitingListFails(Arc<dyn ScheduleStore>);

impl ScheduleStore for WaitingListFails {
    fn list(&self) -> Result<Vec<Schedule>, ScheduleApplicationError> {
        self.0.list()
    }

    fn get(&self, id: ScheduleId) -> Result<Option<Schedule>, ScheduleApplicationError> {
        self.0.get(id)
    }

    fn save(&self, schedule: &Schedule, cap: ScheduleCap) -> Result<(), ScheduleApplicationError> {
        self.0.save(schedule, cap)
    }

    fn save_change(
        &self,
        schedule: &Schedule,
        change: &ScheduleChange,
        limits: SaveLimits,
    ) -> Result<(), ScheduleApplicationError> {
        self.0.save_change(schedule, change, limits)
    }

    fn changes(&self, id: ScheduleId) -> Result<Vec<ScheduleChange>, ScheduleApplicationError> {
        self.0.changes(id)
    }

    fn delete(
        &self,
        id: ScheduleId,
        expected_version: Option<u32>,
    ) -> Result<bool, ScheduleApplicationError> {
        self.0.delete(id, expected_version)
    }

    fn record_run(&self, run: &NewRun) -> Result<RunId, ScheduleApplicationError> {
        self.0.record_run(run)
    }

    fn get_run(&self, id: RunId) -> Result<Option<ScheduleRun>, ScheduleApplicationError> {
        self.0.get_run(id)
    }

    fn settle_run(
        &self,
        id: RunId,
        outcome: &RunOutcome,
    ) -> Result<bool, ScheduleApplicationError> {
        self.0.settle_run(id, outcome)
    }

    fn record_run_temp(
        &self,
        id: RunId,
        temp: &LastTemp,
    ) -> Result<bool, ScheduleApplicationError> {
        self.0.record_run_temp(id, temp)
    }

    fn history(&self, id: ScheduleId) -> Result<Vec<ScheduleRun>, ScheduleApplicationError> {
        self.0.history(id)
    }

    fn fail_open_runs(
        &self,
        reason: &str,
        keep: &[RunId],
    ) -> Result<usize, ScheduleApplicationError> {
        self.0.fail_open_runs(reason, keep)
    }

    fn waiting_run_ids(&self) -> Result<Vec<RunId>, ScheduleApplicationError> {
        Err(ScheduleApplicationError::Storage {
            message: "the runs cannot be listed".to_owned(),
            is_disk_failure: false,
        })
    }
}

#[tokio::test]
async fn with_the_waiting_runs_unlisted_too_every_waiting_run_fails_as_today_and_an_alert_is_raised()
 {
    let lab = Lab::new();
    let seed = lab.seed();
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, run, seed.member), false);
    make_table_unreadable(&seed.connection());
    drop(seed);
    let log = bootstrap::open_log(&lab.config).expect("log");
    let mut services = bootstrap::start(&lab.config, &log).expect("start");
    let alerts = services.storage_alerts.subscribe();
    services.schedule.store = Arc::new(WaitingListFails(Arc::clone(&services.schedule.store)));
    let mut restarted = Restarted {
        events: services.events.subscribe(),
        alerts,
        _server: Box::pin(Server::bind(
            &lab.config,
            &services,
            &log,
            ServerOptions::default(),
        ))
        .await
        .expect("bind"),
        services,
    };

    assert_eq!(
        lab.run_result(run),
        ("failed".to_owned(), Some("the server stopped".to_owned()))
    );
    let alerts = restarted.alert_messages();
    assert!(
        alerts
            .iter()
            .any(|message| message.contains("the waiting schedule runs were not listed")),
        "{alerts:?}"
    );
    assert_eq!(lab.kept_row_count(), 0);
}

// OD-14 residual risk: the clear fails too, and a later start that can read
// the table restores no row whose run or delivery an earlier start ended.
#[tokio::test]
async fn when_the_clear_fails_too_an_alert_is_raised_and_a_later_start_counts_the_rows_lost_once() {
    let lab = Lab::new();
    let seed = lab.seed();
    let schedule = seed.schedule("Nightly", Target::Agent(seed.member));
    let run = seed.waiting_run(&schedule);
    seed.keep(&scheduled_entry(&schedule, run, seed.member), false);
    let (task, delivery_id) = seed.task_entry("write the tests");
    seed.keep(&task, false);
    let plain = seed.keep_directive("plain");
    let connection = seed.connection();
    make_table_unreadable(&connection);
    connection
        .execute_batch(
            "CREATE TRIGGER keep_rows BEFORE DELETE ON hierarchy_kept_entries \
             BEGIN SELECT RAISE(ABORT, 'delete refused'); END",
        )
        .expect("trigger");
    let member = seed.member;
    drop(connection);
    drop(seed);

    let mut second = lab.restart().await;

    let alerts = second.alert_messages();
    assert!(
        alerts
            .iter()
            .any(|message| message.contains("could not be read or cleared")),
        "{alerts:?}"
    );
    assert_eq!(lab.kept_row_count(), 3, "the rows stay");
    assert_eq!(
        lab.run_result(run),
        ("withdrawn".to_owned(), Some(LOST_REASON.to_owned()))
    );
    drop(second);
    let connection = lab.database();
    connection
        .execute_batch("DROP TRIGGER keep_rows")
        .expect("drop trigger");
    make_table_readable(&connection);
    drop(connection);

    let third = lab.restart().await;

    // The run ended and the delivery closed, so these rows are lost and never
    // restored; the plain directive has neither and is kept.
    assert_eq!(third.waiting_texts(member), [plain.text]);
    let lost = lab.records(Some(member), "entries_lost");
    assert_eq!(lost.len(), 1);
    assert_eq!(
        lost[0].detail.as_deref(),
        Some("lost at the server start: 2 waiting entries could not be read")
    );
    assert_eq!(
        lab.run_result(run),
        ("withdrawn".to_owned(), Some(LOST_REASON.to_owned())),
        "nothing settles twice"
    );
    assert_eq!(lab.delivery_end(&delivery_id).as_deref(), Some("cut_off"));
    assert_eq!(lab.kept_row_count(), 1);
    let notifications = lab.notifications();
    assert_eq!(notifications.len(), 2, "{notifications:?}");
}
