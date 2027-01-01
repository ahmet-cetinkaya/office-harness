// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The wake that a directive or a report starts for an asleep receiver
//! (0059/T4), through a real server: the runner steps of D7, the settle of D8,
//! and the records of D10. The receiver is a fake CLI that falls asleep after
//! an idle time. Tests that need a step to wait mark the receiver as going to
//! sleep, which holds the runner in its first wait until the test lets it go.

mod support;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::SleepGate;
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, DirectiveOutcome, SendDirectiveHandler, SentReport,
};
use hierarchy_application::commands::send_report::{Report, ReportDelivery};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_application::common::ports::{EntryWakeCause, ReceiverWakes};
use hierarchy_domain::{EntryId, ReportKind, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::{AgentId, ScheduleId};
use office_harnessd::bootstrap::Services;
use office_harnessd::bridges::{Claim, WakeCause, WakeStage, WakeTicket};
use office_harnessd::server::{ResumeResult, ServerOptions};
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::held_wakes;
use support::office_client::{Client, Office, error_text, recording_body, records_of};

/// One minute of the idle time setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const TICK: Duration = Duration::from_millis(50);
const IDLE_MINUTES: &str = "5";
const LONG_IDLE_MINUTES: &str = "1440";
const CHECK_PERIOD: Duration = Duration::from_millis(1500);
/// A check period that a test which holds the check open does not outlast;
/// the new session after the held one waits for its own check period.
const LONG_CHECK_PERIOD: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(25);
const LIMIT: Duration = Duration::from_secs(45);
/// How long a test watches to see that something does not happen.
const NOTHING_HAPPENS: Duration = Duration::from_millis(1200);
const WIDE_LIMIT: &str = "100";
const FILE_OF_TYPED_LINES: &str = "typed-line";
/// A run that shows its prompt and keeps what is typed to it.
const TAKES_THE_LINE: &str = "echo ready; stty raw echo; cat >> typed-line";
const ENDS_AT_ONCE: &str = "echo 'the session cannot be continued'; exit 1";
/// A continue that stays in its check period until the test creates the file
/// of `RELEASE_THE_CHECK` in its folder, and then ends.
const HOLDS_THE_CHECK: &str =
    "echo 'the session is loading'; while [ ! -e release-the-check ]; do sleep 0.05; done; exit 1";
/// The same hold, with the prompt of a CLI that a person's wake waits for.
const SHOWS_PROMPT_AND_HOLDS_THE_CHECK: &str =
    "echo ready; while [ ! -e release-the-check ]; do sleep 0.05; done; exit 1";
const RELEASE_THE_CHECK: &str = "release-the-check";
const NOT_SIGNED_IN: &str = "echo 'Not logged in.' >&2; exit 1";
const DIRECTIVE: &str = "check the build";
const SECOND_DIRECTIVE: &str = "then the tests";
const REPORT: &str = "the build is green";
const NO_ENTRY_WAITS: &str = "no entry waits for the wake";

/// An office with a boss over a lead over a member. The lead is the receiver:
/// it runs a fake CLI, falls asleep, and gets directives from the boss and
/// reports from the member. The other two never run.
struct World {
    office: Office,
    client: Client,
    boss: String,
    receiver: String,
    member: String,
    /// The `wake.result` events read so far, in order.
    results: Vec<Value>,
}

impl World {
    /// A receiver that fell asleep; its next run follows `on_resume` for a
    /// continue and `on_new` for a new session.
    async fn asleep(on_resume: &str, on_new: &str) -> Self {
        Box::pin(Self::asleep_with_check_period(
            CHECK_PERIOD,
            on_resume,
            on_new,
        ))
        .await
    }

    async fn asleep_with_check_period(
        check_period: Duration,
        on_resume: &str,
        on_new: &str,
    ) -> Self {
        let mut world = Box::pin(Self::awake(check_period, on_resume, on_new)).await;
        world
            .client
            .set_setting("idle_sleep_minutes", IDLE_MINUTES)
            .await;
        world
            .client
            .wait_for_status(&world.receiver, "asleep")
            .await;
        // A woken receiver must not fall asleep again during the checks.
        world
            .client
            .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
            .await;
        world
    }

    /// A receiver that waits for input with idle sleep off.
    async fn awake(check_period: Duration, on_resume: &str, on_new: &str) -> Self {
        let office = Box::pin(Office::open_with_options(
            FakeClis::new(),
            ServerOptions {
                resume_check_period: check_period,
                idle_sleep_tick: TICK,
                idle_sleep_minute: MINUTE,
                ..ServerOptions::default()
            },
        ))
        .await;
        let folder = office.records_path().display();
        let body = recording_body(
            office.records_path(),
            &format!(
                "cd {folder}\nif [ ! -e first-run-done ]; then : > first-run-done; echo ready; sleep 30; fi\ncase \"$1\" in --resume) {on_resume};; *) {on_new};; esac"
            ),
        );
        office.clis.add("claude", &body);
        let mut client = office.client().await;
        for key in ["limit_directives_per_agent", "limit_directives_per_target"] {
            client.set_setting(key, WIDE_LIMIT).await;
        }
        let boss = client.create_agent(&office, "Boss", "claude", None).await;
        let receiver = client.create_agent(&office, "Lead", "claude", None).await;
        let member = client.create_agent(&office, "Member", "claude", None).await;
        let world = Self {
            office,
            client,
            boss,
            receiver,
            member,
            results: Vec::new(),
        };
        world.place(&world.boss, Role::Ceo, None);
        world.place(&world.receiver, Role::Lead, Some(&world.boss));
        world.place(&world.member, Role::Member, Some(&world.receiver));
        let mut world = world;
        world.client.start(&world.receiver).await;
        world
            .client
            .wait_for_status(&world.receiver, "waiting_for_input")
            .await;
        world.client.dismiss_needs_you(&world.receiver).await;
        world
    }

    fn services(&self) -> &Services {
        &self.office.serving.office.services
    }

    fn handler(&self) -> &Arc<SendDirectiveHandler> {
        &self.services().hierarchy.send_directive
    }

    fn id_of(text: &str) -> AgentId {
        AgentId::from_uuid_text(text).expect("agent id")
    }

    fn place(&self, agent: &str, role: Role, parent: Option<&str>) {
        let connection =
            rusqlite::Connection::open(self.office.serving.office.config.database_path())
                .expect("database");
        let store: Arc<dyn HierarchyStore> = Arc::new(HierarchyRepository::new(
            SharedConnection::new(connection).handle(),
            AgentPlaces::new(),
        ));
        PlaceAgentHandler::new(store)
            .handle(PlaceAgentRequest {
                agent_id: agent.parse().expect("agent id"),
                role,
                parent_agent_id: parent.map(|id| id.parse().expect("agent id")),
                team_id: None,
            })
            .expect("placement");
    }

    /// Marks the receiver as going to sleep, so the runner of a wake waits.
    /// The sleep step that put the receiver to sleep removes its own mark
    /// after it stored the status, so the mark is set only when that is done.
    async fn hold_the_runner(&self) {
        let receiver = Self::id_of(&self.receiver);
        let sleeping = self.services().agent.sleep_gate.sleeping();
        let deadline = Instant::now() + LIMIT;
        while sleeping.contains(receiver) {
            assert!(Instant::now() < deadline, "the sleep step never ended");
            tokio::time::sleep(POLL).await;
        }
        self.services().agent.sleep_gate.begin(receiver);
    }

    /// Lets a continue that `HOLDS_THE_CHECK` end.
    fn release_the_check(&self) {
        fs::write(self.office.records_path().join(RELEASE_THE_CHECK), "")
            .expect("the check is released");
    }

    fn release_the_runner(&self) {
        self.services()
            .agent
            .sleep_gate
            .end(Self::id_of(&self.receiver));
    }

    fn send_directive(&self, text: &str) -> DirectiveOutcome {
        self.handler()
            .handle(Self::id_of(&self.boss), Self::id_of(&self.receiver), text)
            .expect("the directive is accepted")
    }

    fn send_report(&self, text: &str) -> ReportDelivery {
        self.services()
            .hierarchy
            .send_report
            .handle(&Report {
                sender: Self::id_of(&self.member),
                kind: ReportKind::Info,
                text: text.to_owned(),
                for_person: false,
                choices: Vec::new(),
                document: None,
            })
            .expect("the report is accepted")
    }

    fn typed(&self) -> String {
        fs::read_to_string(self.typed_path()).unwrap_or_default()
    }

    fn typed_path(&self) -> PathBuf {
        self.office.records_path().join(FILE_OF_TYPED_LINES)
    }

    async fn wait_for_typed(&self, text: &str) {
        let deadline = Instant::now() + LIMIT;
        while !self.typed().contains(text) {
            assert!(Instant::now() < deadline, "{text:?} was never typed");
            tokio::time::sleep(POLL).await;
        }
    }

    /// The `wake.result` events of the receiver up to and with its final one.
    async fn wake_results(&mut self) -> Vec<String> {
        loop {
            let event = tokio::time::timeout(LIMIT, self.client.next_event("wake.result"))
                .await
                .expect("a wake result");
            if event["agent_id"] != self.receiver {
                continue;
            }
            let is_final = event["is_final"] == true;
            self.results.push(event);
            if is_final {
                return self.result_names();
            }
        }
    }

    /// Reads events until the result `name` came, final or not.
    async fn wait_for_result(&mut self, name: &str) {
        while !self.result_names().iter().any(|seen| seen == name) {
            let event = tokio::time::timeout(LIMIT, self.client.next_event("wake.result"))
                .await
                .expect("a wake result");
            if event["agent_id"] == self.receiver {
                self.results.push(event);
            }
        }
    }

    fn result_names(&self) -> Vec<String> {
        self.results
            .iter()
            .filter_map(|result| result["result"].as_str().map(str::to_owned))
            .collect()
    }

    fn last_reason(&self) -> String {
        self.results
            .last()
            .and_then(|result| result["reason"].as_str())
            .expect("a reason")
            .to_owned()
    }

    /// Asserts that no `wake.result` of the receiver comes.
    async fn no_wake_result_comes(&mut self) {
        let waited = tokio::time::timeout(NOTHING_HAPPENS, async {
            loop {
                let event = self.client.next_event("wake.result").await;
                if event["agent_id"] == self.receiver {
                    return event;
                }
            }
        })
        .await;
        assert!(waited.is_err(), "a wake result came: {waited:?}");
    }

    async fn actions(&mut self, agent: &str, action: &str) -> Vec<Value> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == action)
            .cloned()
            .collect()
    }

    async fn wakes(&mut self) -> Vec<Value> {
        let receiver = self.receiver.clone();
        self.actions(&receiver, "wake").await
    }

    /// The failed attempts of the sender's directives and reports that the
    /// records of `agent` hold, with their text.
    async fn withdrawals_in(&mut self, agent: &str, text: &str) -> usize {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| {
                entry["result"]
                    .as_str()
                    .is_some_and(|result| result.contains("withdrawn") && result.contains(text))
            })
            .count()
    }

    /// The result text of the first withdrawal of `text` in the records of
    /// `agent`.
    async fn withdrawal_reason_in(&mut self, agent: &str, text: &str) -> String {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter_map(|entry| entry["result"].as_str())
            .find(|result| result.contains("withdrawn") && result.contains(text))
            .expect("a withdrawal")
            .to_owned()
    }

    async fn waiting(&mut self) -> Vec<Value> {
        let listed = self
            .client
            .ask("directive.waiting.list", json!({"agent_id": self.receiver}))
            .await;
        listed["result"]["entries"]
            .as_array()
            .expect("entries")
            .clone()
    }

    async fn withdraw_by_person(&mut self, entry: &Value) {
        let answer = self
            .client
            .ask(
                "directive.waiting.withdraw",
                json!({
                    "agent_id": self.receiver,
                    "entry_id": entry["entry_id"],
                    "version": entry["version"],
                }),
            )
            .await;
        assert_eq!(answer["result"]["withdrawn"], true, "{answer}");
    }

    async fn hold(&mut self, agent: &str) {
        let held = self
            .client
            .ask("hold.set", json!({"agent_id": agent}))
            .await;
        assert_eq!(held["ok"], true, "{held}");
    }

    async fn agent_holds(&mut self) -> usize {
        let holds = self.client.ask("hold.list", json!({})).await;
        holds["result"]["agents"].as_array().expect("holds").len()
    }

    async fn notifications_of(&mut self, event: &str) -> usize {
        let listed = self.client.ask("notification.list", json!({})).await;
        listed["result"]
            .as_array()
            .expect("notifications")
            .iter()
            .filter(|row| row["agent_id"] == self.receiver.as_str() && row["event"] == event)
            .count()
    }

    fn runs(&self) -> usize {
        records_of(self.office.records_path()).len()
    }

    fn last_run_continued(&self) -> bool {
        records_of(self.office.records_path())
            .last()
            .is_some_and(|record| {
                record
                    .arguments
                    .first()
                    .is_some_and(|arg| arg == "--resume")
            })
    }

    async fn status(&mut self) -> String {
        self.client.status_of(&self.receiver).await
    }

    /// Waits until the wake book holds no wake of the receiver.
    async fn wait_for_no_wake(&self) {
        let deadline = Instant::now() + LIMIT;
        while self
            .services()
            .hierarchy
            .wake_book
            .stage(Self::id_of(&self.receiver))
            .is_some()
        {
            assert!(Instant::now() < deadline, "the wake never ended");
            tokio::time::sleep(POLL).await;
        }
    }

    /// The person presses Wake while the wake on directive waits to start.
    async fn person_joins(&self) -> Claim {
        self.wait_for_a_wake().await;
        self.services()
            .hierarchy
            .wake_book
            .claim_for_person(Self::id_of(&self.receiver), WakeCause::Person)
            .await
    }

    /// Puts a wake of the receiver in the book at `stage`, as a runner that
    /// has not started yet would.
    async fn hold_a_wake(&self, cause: WakeCause, stage: WakeStage) -> WakeTicket {
        let book = &self.services().hierarchy.wake_book;
        let Claim::Started(ticket) = book.claim(Self::id_of(&self.receiver), cause).await else {
            panic!("the receiver has a wake already");
        };
        book.set_stage(&ticket, stage);
        ticket
    }

    /// The person presses Wake for the receiver.
    async fn press_wake(&mut self) -> Value {
        self.client
            .ask("wake.start", json!({"agent_id": self.receiver}))
            .await
    }

    /// The details of the person's entries that say the person joined a wake.
    async fn person_joins_recorded(&mut self) -> Vec<String> {
        self.wakes()
            .await
            .iter()
            .filter(|entry| entry["actor"] == "user" && detail_of(entry).starts_with("joined"))
            .map(|entry| detail_of(entry).to_owned())
            .collect()
    }

    /// Waits until the runner of the first entry waits for the sleep to end.
    async fn wait_until_held(&self) {
        self.wait_for_stage(|stage| stage == Some(WakeStage::GoingToSleep))
            .await;
    }

    /// Waits until the runner of a wake has claimed it.
    async fn wait_for_a_wake(&self) {
        self.wait_for_stage(|stage| stage.is_some()).await;
    }

    /// Waits until the stage of the wake of the receiver is as `wanted` says.
    async fn wait_for_stage(&self, wanted: impl Fn(Option<WakeStage>) -> bool) {
        let deadline = Instant::now() + LIMIT;
        while !wanted(
            self.services()
                .hierarchy
                .wake_book
                .stage(Self::id_of(&self.receiver)),
        ) {
            assert!(
                Instant::now() < deadline,
                "the wake never reached its stage"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    /// Takes the session id of the receiver away, as a store that lost it.
    fn lose_the_continuation(&self) {
        let connection =
            rusqlite::Connection::open(self.office.serving.office.config.database_path())
                .expect("database");
        connection
            .execute(
                "UPDATE agent_sessions SET cli_session_id = NULL WHERE agent_id = ?1",
                [&self.receiver],
            )
            .expect("the session id is taken away");
    }

    /// A person's entry that the wake serves: an answer for the receiver.
    fn queue_answer(&self) {
        let session = self
            .services()
            .agent
            .current_sessions
            .key_of(Self::id_of(&self.receiver))
            .unwrap_or_else(|| "session-1".to_owned());
        self.handler()
            .queue_answer(
                Self::id_of(&self.receiver),
                "use option B",
                AnswerEntry {
                    quoted: None,
                    session,
                    item_state: AnswerItemState {
                        report_id: None,
                        event_id: "event-1".to_owned(),
                    },
                },
            )
            .expect("the answer is accepted");
    }

    async fn stop(self) {
        Box::pin(self.office.serving.stop()).await;
    }
}

/// The cause of a wake that the directive of the boss makes.
fn directive_cause(world: &World) -> WakeCause {
    WakeCause::Directive {
        sender: World::id_of(&world.boss),
        sender_name: "Boss".to_owned(),
    }
}

fn actor_of(boss: &str) -> Value {
    json!(format!("agent:{boss}"))
}

fn detail_of(entry: &Value) -> &str {
    entry["detail"].as_str().expect("detail")
}

#[tokio::test]
async fn a_directive_to_an_asleep_receiver_wakes_it_and_is_typed_after_the_continue() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;

    let outcome = world.send_directive(DIRECTIVE);

    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    world.wait_for_result("checking").await;
    let waiting = world.waiting().await;
    assert_eq!(waiting.len(), 1, "{waiting:?}");
    assert_eq!(waiting[0]["reason"]["code"], "being_woken", "{waiting:?}");
    assert_eq!(waiting[0]["reason"]["stage"], "checking", "{waiting:?}");
    assert_eq!(world.typed(), "", "nothing is typed while the wake checks");
    let names = world.wake_results().await;
    assert_eq!(names, ["waking", "checking", "continued"]);
    world.wait_for_typed(DIRECTIVE).await;
    assert!(world.last_run_continued());
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.boss));
    assert_eq!(detail_of(&wakes[0]), "a directive from Boss");
    assert_eq!(world.agent_holds().await, 0);
    world.stop().await;
}

#[tokio::test]
async fn a_report_to_an_asleep_parent_wakes_it_with_the_reporter_as_actor() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;

    let delivery = world.send_report(REPORT);

    assert!(
        matches!(
            delivery,
            ReportDelivery::Parent(SentReport {
                outcome: DirectiveOutcome::WaitingForWake { position: 1 },
                has_replaced: false
            })
        ),
        "{delivery:?}"
    );
    assert_eq!(
        world.wake_results().await,
        ["waking", "checking", "continued"]
    );
    world.wait_for_typed(REPORT).await;
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.member));
    assert_eq!(detail_of(&wakes[0]), "a report from Member");
    world.stop().await;
}

#[tokio::test]
async fn a_second_entry_joins_the_wake_that_runs_and_both_are_typed_in_accept_order() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;

    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    let delivery = world.send_report(REPORT);
    world.release_the_runner();

    assert!(
        matches!(
            delivery,
            ReportDelivery::Parent(SentReport {
                outcome: DirectiveOutcome::WaitingForWake { position: 2 },
                has_replaced: false
            })
        ),
        "{delivery:?}"
    );
    assert_eq!(
        world.wake_results().await,
        ["waking", "checking", "continued"]
    );
    world.wait_for_typed(REPORT).await;
    let typed = world.typed();
    let directive_at = typed.find(DIRECTIVE).expect("the directive is typed");
    assert!(
        directive_at < typed.find(REPORT).expect("typed"),
        "{typed:?}"
    );
    assert_eq!(world.wakes().await.len(), 1, "one wake for two entries");
    world.stop().await;
}

#[tokio::test]
async fn a_wake_for_an_entry_nobody_waits_for_ends_with_no_record_and_a_later_entry_wakes_anew() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.services().hierarchy.directive_wakes.wake_for(
        World::id_of(&world.receiver),
        EntryWakeCause::Directive {
            sender: World::id_of(&world.boss),
            entry: EntryId::generate(),
        },
    );

    world.wait_for_no_wake().await;
    world.no_wake_result_comes().await;
    assert_eq!(world.wakes().await.len(), 0);

    // An entry that comes after the empty wake ended finds no wake in the book.
    let outcome = world.send_directive(DIRECTIVE);
    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    assert_eq!(
        world.wake_results().await,
        ["waking", "checking", "continued"]
    );
    world.wait_for_typed(DIRECTIVE).await;
    assert_eq!(world.wakes().await.len(), 1);
    world.stop().await;
}

#[tokio::test]
async fn a_receiver_going_to_sleep_that_stays_awake_drops_the_wake_and_keeps_the_entry() {
    let mut world = Box::pin(World::awake(CHECK_PERIOD, TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;

    let outcome = world.send_directive(DIRECTIVE);
    world.wait_until_held().await;

    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    let waiting = world.waiting().await;
    assert_eq!(waiting[0]["reason"]["code"], "being_woken", "{waiting:?}");
    assert_eq!(
        waiting[0]["reason"]["stage"], "going_to_sleep",
        "{waiting:?}"
    );
    world.wait_until_held().await;
    world.release_the_runner();
    world.wait_for_typed(DIRECTIVE).await;
    world.no_wake_result_comes().await;
    assert_eq!(world.wakes().await.len(), 0, "the agent was never woken");
    assert_eq!(world.status().await, "waiting_for_input");
    world.stop().await;
}

#[tokio::test]
async fn a_receiver_going_to_sleep_that_stays_awake_still_ends_the_wake_the_person_joined() {
    let mut world = Box::pin(World::awake(CHECK_PERIOD, TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    let claim = world.person_joins().await;
    assert!(matches!(claim, Claim::Joined { .. }), "the person joins");

    world.release_the_runner();

    assert_eq!(
        world.wake_results().await.last().map(String::as_str),
        Some("no_longer_asleep")
    );
    world.stop().await;
}

#[tokio::test]
async fn a_receiver_that_stopped_while_the_wake_waited_ends_it_with_no_longer_asleep() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    let stopped = world
        .client
        .ask("agent.stop", json!({"agent_id": world.receiver}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");

    world.release_the_runner();

    assert_eq!(world.wake_results().await, ["no_longer_asleep"]);
    assert_eq!(world.wakes().await.len(), 0);
    let receiver = world.receiver.clone();
    let boss = world.boss.clone();
    for agent in [receiver, boss] {
        let deadline = Instant::now() + LIMIT;
        while world.withdrawals_in(&agent, "no longer running").await == 0 {
            assert!(Instant::now() < deadline, "the entry was never withdrawn");
            tokio::time::sleep(POLL).await;
        }
        assert_eq!(world.withdrawals_in(&agent, DIRECTIVE).await, 1);
    }
    world.wait_for_no_wake().await;
    world.stop().await;
}

#[tokio::test]
async fn a_hold_on_the_receiver_set_after_the_accept_withdraws_every_entry_and_leaves_it_asleep() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.send_report(REPORT);
    let receiver = world.receiver.clone();
    world.hold(&receiver).await;

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(names, ["waking", "not_continued"]);
    assert!(
        world.last_reason().contains("hold"),
        "{}",
        world.last_reason()
    );
    assert_eq!(world.status().await, "asleep");
    assert_eq!(world.runs(), 1, "nothing started");
    for text in [DIRECTIVE, REPORT] {
        let boss = world.boss.clone();
        let member = world.member.clone();
        let sender = if text == DIRECTIVE { boss } else { member };
        for agent in [receiver.clone(), sender] {
            assert_eq!(
                world.withdrawals_in(&agent, text).await,
                1,
                "{text} {agent}"
            );
        }
    }
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], "office");
    assert!(
        detail_of(&wakes[0]).starts_with("a wake on directive; not continued: "),
        "{wakes:?}"
    );
    assert_eq!(world.notifications_of("resume_hold").await, 0);
    assert_eq!(world.agent_holds().await, 1, "only the person's hold");
    world.stop().await;
}

#[tokio::test]
async fn a_held_sender_loses_its_entry_and_the_wake_goes_on_for_the_rest() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_report(REPORT);
    world.wait_until_held().await;
    world.send_directive(DIRECTIVE);
    let member = world.member.clone();
    world.hold(&member).await;

    world.release_the_runner();

    assert_eq!(
        world.wake_results().await,
        ["waking", "checking", "continued"]
    );
    world.wait_for_typed(DIRECTIVE).await;
    assert!(
        !world.typed().contains(REPORT),
        "the held report is not typed"
    );
    let receiver = world.receiver.clone();
    for agent in [receiver, member] {
        assert_eq!(world.withdrawals_in(&agent, REPORT).await, 1, "{agent}");
    }
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(
        wakes[0]["actor"],
        actor_of(&world.boss),
        "never the held sender"
    );
    assert_eq!(detail_of(&wakes[0]), "a directive from Boss");
    world.stop().await;
}

#[tokio::test]
async fn the_earliest_sender_of_the_entries_that_remain_is_the_actor_of_the_wake() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_report(REPORT);
    world.wait_until_held().await;
    world.send_directive(DIRECTIVE);

    world.release_the_runner();

    world.wake_results().await;
    world.wait_for_typed(DIRECTIVE).await;
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.member));
    assert_eq!(detail_of(&wakes[0]), "a report from Member");
    world.stop().await;
}

#[tokio::test]
async fn the_person_withdraws_the_only_entry_before_the_start_and_nothing_starts() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    let waiting = world.waiting().await;
    world.withdraw_by_person(&waiting[0]).await;

    world.release_the_runner();

    assert_eq!(world.wake_results().await, ["waking", "not_continued"]);
    assert_eq!(world.last_reason(), NO_ENTRY_WAITS);
    assert_eq!(world.runs(), 1, "nothing started");
    assert_eq!(world.status().await, "asleep");
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], "office");
    assert_eq!(
        detail_of(&wakes[0]),
        format!("a wake on directive; not continued: {NO_ENTRY_WAITS}")
    );

    // An entry that comes after the end finds no wake in the book and starts
    // a new one, whose entries the first settle never saw.
    let outcome = world.send_directive(SECOND_DIRECTIVE);
    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    let names = world.wake_results().await;
    assert_eq!(names[2..], ["waking", "checking", "continued"], "{names:?}");
    world.wait_for_typed(SECOND_DIRECTIVE).await;
    assert!(!world.typed().contains(DIRECTIVE));
    assert_eq!(world.wakes().await.len(), 2, "one entry for each wake");
    world.stop().await;
}

#[tokio::test]
async fn the_person_withdraws_the_first_entry_and_one_wake_delivers_the_second() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.send_report(REPORT);
    let waiting = world.waiting().await;
    world.withdraw_by_person(&waiting[0]).await;

    world.release_the_runner();

    assert_eq!(
        world.wake_results().await,
        ["waking", "checking", "continued"]
    );
    world.wait_for_typed(REPORT).await;
    assert!(!world.typed().contains(DIRECTIVE));
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.member));
    assert_eq!(world.runs(), 2, "the first run and one continue");
    world.stop().await;
}

#[tokio::test]
async fn a_continue_that_ends_by_itself_is_not_continued_and_the_entries_go_back_once() {
    let mut world = Box::pin(World::asleep(ENDS_AT_ONCE, TAKES_THE_LINE)).await;

    world.send_directive(DIRECTIVE);
    world.send_report(REPORT);

    let names = world.wake_results().await;
    assert_eq!(names, ["waking", "checking", "not_continued"]);
    assert!(
        world
            .last_reason()
            .starts_with("the wake did not continue the session: "),
        "{}",
        world.last_reason()
    );
    assert_eq!(
        world.runs(),
        2,
        "the continue is the only start: no new session"
    );
    assert_eq!(world.agent_holds().await, 0, "no hold");
    assert_eq!(world.notifications_of("resume_hold").await, 0);
    let boss = world.boss.clone();
    let member = world.member.clone();
    let receiver = world.receiver.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&boss, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&receiver, REPORT).await, 1);
    assert_eq!(world.withdrawals_in(&member, REPORT).await, 1);
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.boss));

    world.stop().await;
}

#[tokio::test]
async fn a_sign_in_refusal_is_not_continued_and_leaves_the_agent_failed_with_one_notification() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world
        .office
        .clis
        .add_with_status_answer("claude", NOT_SIGNED_IN, TAKES_THE_LINE);

    world.send_directive(DIRECTIVE);

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("not_continued"),
        "{names:?}"
    );
    assert!(
        world
            .last_reason()
            .starts_with("the continue did not start: "),
        "{}",
        world.last_reason()
    );
    assert_eq!(world.typed(), "", "nothing is typed");
    assert_eq!(world.status().await, "failed");
    let boss = world.boss.clone();
    let receiver = world.receiver.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&boss, DIRECTIVE).await, 1);
    assert_eq!(world.notifications_of("failed").await, 1);
    assert_eq!(world.agent_holds().await, 0);
    world.stop().await;
}

#[tokio::test]
async fn a_stopping_server_finishes_the_wake_with_no_record_no_final_result_and_the_entry_kept() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world
        .services()
        .agent
        .stopping
        .store(true, Ordering::SeqCst);

    world.release_the_runner();

    world.wait_for_result("waking").await;
    world.wait_for_no_wake().await;
    world.no_wake_result_comes().await;
    assert_eq!(world.wakes().await.len(), 0, "no record");
    assert_eq!(world.waiting().await.len(), 1, "the entry is kept");
    assert_eq!(world.runs(), 1, "nothing started");
    world.stop().await;
}

#[tokio::test]
async fn a_continuation_that_vanished_after_the_accept_is_not_continued_with_one_entry_by_the_sender()
 {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.lose_the_continuation();

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(names, ["waking", "not_continued"]);
    assert!(
        world.last_reason().contains("does not guess"),
        "{}",
        world.last_reason()
    );
    assert_eq!(world.runs(), 1, "no new session");
    assert_eq!(world.status().await, "asleep");
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.boss));
    assert!(
        detail_of(&wakes[0]).starts_with("a directive from Boss; not continued: "),
        "{wakes:?}"
    );
    let boss = world.boss.clone();
    let receiver = world.receiver.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&boss, DIRECTIVE).await, 1);
    assert_eq!(world.agent_holds().await, 0);
    world.stop().await;
}

#[tokio::test]
async fn a_person_who_joined_before_the_start_gets_the_normal_wake_with_a_new_session() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.lose_the_continuation();
    let claim = world.person_joins().await;
    assert!(
        matches!(
            claim,
            Claim::Joined {
                joined_now: true,
                ..
            }
        ),
        "the person joins the wake on directive"
    );

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("new_session"),
        "{names:?}"
    );
    assert_eq!(world.runs(), 2, "one new session, no second start");
    assert_eq!(world.agent_holds().await, 0);
    let wakes = world.wakes().await;
    let boss = actor_of(&world.boss);
    let start = wakes.iter().find(|entry| entry["actor"] == boss);
    assert!(
        start.is_some_and(|entry| detail_of(entry).starts_with("a directive from Boss")),
        "the start keeps its detail: {wakes:?}"
    );
    world.stop().await;
}

#[tokio::test]
async fn a_start_that_fails_while_asleep_withdraws_the_entries_once_with_the_reason_of_the_start() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    fs::remove_dir_all(world.office.work_path()).expect("the working folder goes");

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("not_continued"),
        "{names:?}"
    );
    let reason = world.last_reason();
    assert!(
        reason.starts_with("the continue did not start: "),
        "{reason}"
    );
    assert_eq!(world.status().await, "asleep");
    let boss = world.boss.clone();
    let receiver = world.receiver.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&boss, DIRECTIVE).await, 1);
    let wakes = world.wakes().await;
    assert_eq!(wakes.len(), 1, "one entry by the start: {wakes:?}");
    assert_eq!(wakes[0]["actor"], actor_of(&world.boss));
    world.stop().await;
}

#[tokio::test]
async fn the_same_failed_start_with_the_person_joined_says_the_wake_did_not_start() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    fs::remove_dir_all(world.office.work_path()).expect("the working folder goes");
    let claim = world.person_joins().await;
    assert!(matches!(
        claim,
        Claim::Joined {
            joined_now: true,
            ..
        }
    ));

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("not_continued"),
        "{names:?}"
    );
    assert!(
        world.last_reason().starts_with("the wake did not start: "),
        "{}",
        world.last_reason()
    );
    let receiver = world.receiver.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    world.stop().await;
}

#[tokio::test]
async fn an_answer_pushed_before_the_sweep_makes_the_wake_the_persons_and_stays_under_a_hold() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.queue_answer();
    let receiver = world.receiver.clone();
    world.hold(&receiver).await;

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("continued"),
        "{names:?}"
    );
    world.wait_for_typed("use option B").await;
    let joins: Vec<Value> = world
        .wakes()
        .await
        .into_iter()
        .filter(|entry| entry["actor"] == "user" && detail_of(entry).starts_with("joined"))
        .collect();
    assert_eq!(joins.len(), 1, "one person entry: {joins:?}");
    assert_eq!(
        detail_of(&joins[0]),
        "joined the wake of a directive from Boss"
    );
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    world.stop().await;
}

#[tokio::test]
async fn an_answer_pushed_after_the_sweep_turns_a_continue_that_ends_into_the_persons_wake() {
    let mut world = Box::pin(World::asleep(ENDS_AT_ONCE, TAKES_THE_LINE)).await;
    // The answer waits in the queue while the continue runs, as one that its
    // own claim has not reached yet.
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    world.release_the_runner();
    world.wait_for_result("waking").await;
    world.queue_answer();

    let names = world.wake_results().await;

    assert!(
        !names.iter().any(|name| name == "not_continued"),
        "{names:?}"
    );
    assert_eq!(
        names.last().map(String::as_str),
        Some("new_session"),
        "{names:?}"
    );
    let joins: Vec<Value> = world
        .wakes()
        .await
        .into_iter()
        .filter(|entry| {
            entry["actor"] == "user"
                && entry["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.starts_with("joined the wake"))
        })
        .collect();
    assert_eq!(joins.len(), 1, "one person entry: {joins:?}");
    assert_eq!(
        world.agent_holds().await,
        0,
        "the fallback of the person's wake"
    );
    world.stop().await;
}

/// The person's Wake joins a wake on directive in `stage` that has no runner
/// of its own: the answer says `joined`, and the join is one person entry.
async fn press_joins_a_wake_on_directive_at(stage: WakeStage) {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    let ticket = world.hold_a_wake(directive_cause(&world), stage).await;

    let pressed = world.press_wake().await;

    assert_eq!(pressed["result"]["joined"], true, "{pressed}");
    let joins = world.person_joins_recorded().await;
    assert_eq!(joins, ["joined the wake of a directive from Boss"]);
    let second = world.press_wake().await;
    assert_eq!(error_text(&second).0, "conflict", "{second}");
    ticket.finish(None);
    assert_eq!(world.runs(), 1, "the press started no second session");
    world.stop().await;
}

#[tokio::test]
async fn the_persons_wake_before_the_start_joins_the_wake_on_directive_once() {
    Box::pin(press_joins_a_wake_on_directive_at(WakeStage::Waking)).await;
}

#[tokio::test]
async fn the_persons_wake_during_the_going_to_sleep_wait_joins_and_the_second_press_is_refused() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;

    let first = world.press_wake().await;
    let second = world.press_wake().await;
    world.release_the_runner();

    assert_eq!(first["result"]["joined"], true, "{first}");
    assert_eq!(
        error_text(&second),
        ("conflict", "the agent is already being woken")
    );
    let names = world.wake_results().await;
    assert_eq!(names.last().map(String::as_str), Some("continued"));
    assert_eq!(world.runs(), 2, "one wake: the first run and one continue");
    assert_eq!(world.person_joins_recorded().await.len(), 1);
    world.stop().await;
}

#[tokio::test]
async fn the_persons_wake_during_the_check_period_joins_and_a_continue_that_ends_falls_back_once() {
    let mut world = Box::pin(World::asleep_with_check_period(
        LONG_CHECK_PERIOD,
        HOLDS_THE_CHECK,
        TAKES_THE_LINE,
    ))
    .await;
    world.send_directive(DIRECTIVE);
    world.wait_for_result("checking").await;

    let first = world.press_wake().await;
    let second = world.press_wake().await;
    world.release_the_check();

    assert_eq!(first["result"]["joined"], true, "{first}");
    assert_eq!(
        error_text(&second),
        ("conflict", "the agent is no longer asleep"),
        "the second press while the wake checks"
    );
    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("new_session"),
        "{names:?}"
    );
    assert_eq!(world.person_joins_recorded().await.len(), 1);
    assert_eq!(world.runs(), 3, "the first run, the continue, one fallback");
    assert_eq!(world.agent_holds().await, 0);
    world.stop().await;
}

#[tokio::test]
async fn the_persons_wake_during_a_wake_of_the_person_an_answer_or_a_schedule_is_refused() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    let causes = [
        WakeCause::Person,
        WakeCause::Answer,
        WakeCause::Schedule(ScheduleId::generate()),
    ];
    for cause in causes {
        let ticket = world.hold_a_wake(cause, WakeStage::Waking).await;

        let pressed = world.press_wake().await;

        assert_eq!(
            error_text(&pressed),
            ("conflict", "the agent is already being woken"),
            "{pressed}"
        );
        ticket.finish(None);
    }
    assert_eq!(world.runs(), 1);
    world.stop().await;
}

#[tokio::test]
async fn the_persons_wake_at_checking_of_a_wake_that_is_not_a_wake_on_directive_says_no_longer_asleep()
 {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    let ticket = world
        .hold_a_wake(WakeCause::Person, WakeStage::Checking)
        .await;

    let pressed = world.press_wake().await;

    assert_eq!(
        error_text(&pressed),
        ("conflict", "the agent is no longer asleep")
    );
    ticket.finish(None);
    world.stop().await;
}

#[tokio::test]
async fn an_answer_to_an_asleep_agent_with_no_wake_waits_is_not_drained_and_shows_the_wake_wait() {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;

    world.queue_answer();
    tokio::time::sleep(NOTHING_HAPPENS).await;

    let waiting = world.waiting().await;
    assert_eq!(waiting.len(), 1, "an asleep target drains nothing");
    let listed = world
        .handler()
        .waiting_list(World::id_of(&world.receiver))
        .expect("the list");
    assert!(listed.entries[0].waits_for_wake);
    assert_eq!(world.typed(), "");
    assert_eq!(world.status().await, "asleep");
    world.stop().await;
}

#[tokio::test]
async fn a_directive_during_the_persons_wake_joins_it_and_is_withdrawn_once_when_the_wake_ends_on_hold()
 {
    let mut world = Box::pin(World::asleep(TAKES_THE_LINE, TAKES_THE_LINE)).await;
    let ticket = world
        .hold_a_wake(WakeCause::Person, WakeStage::Waking)
        .await;

    let outcome = world.send_directive(DIRECTIVE);
    // The directive joined the wake of the person: no second wake is claimed.
    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(
        world.wakes().await.len(),
        0,
        "the directive started nothing"
    );
    let reason = "the wake ended on hold: the new session ended";
    held_wakes::settle_and_finish(
        world.services(),
        World::id_of(&world.receiver),
        ticket,
        reason,
        ResumeResult::Held {
            reason: reason.to_owned(),
        },
    );

    let receiver = world.receiver.clone();
    let boss = world.boss.clone();
    assert_eq!(world.withdrawals_in(&receiver, DIRECTIVE).await, 1);
    assert_eq!(world.withdrawals_in(&boss, DIRECTIVE).await, 1);
    assert!(
        world
            .withdrawal_reason_in(&receiver, DIRECTIVE)
            .await
            .contains(reason),
    );
    assert_eq!(world.typed(), "");
    world.stop().await;
}

#[tokio::test]
async fn a_directive_during_the_persons_wake_that_falls_back_to_a_new_session_is_typed_there() {
    let mut world = Box::pin(World::asleep_with_check_period(
        LONG_CHECK_PERIOD,
        SHOWS_PROMPT_AND_HOLDS_THE_CHECK,
        TAKES_THE_LINE,
    ))
    .await;
    let pressed = world.press_wake().await;
    assert_eq!(pressed["ok"], true, "{pressed}");
    world
        .wait_for_stage(|stage| stage == Some(WakeStage::Checking))
        .await;

    world.send_directive(DIRECTIVE);
    world.release_the_check();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("new_session"),
        "{names:?}"
    );
    world.wait_for_typed(DIRECTIVE).await;
    world.stop().await;
}

#[tokio::test]
async fn an_answer_pushed_before_a_failed_start_is_withdrawn_once_with_the_wakes_reason() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    world.hold_the_runner().await;
    world.send_directive(DIRECTIVE);
    world.wait_until_held().await;
    fs::remove_dir_all(world.office.work_path()).expect("the working folder goes");
    world.queue_answer();

    world.release_the_runner();

    let names = world.wake_results().await;
    assert_eq!(
        names.last().map(String::as_str),
        Some("not_continued"),
        "{names:?}"
    );
    tokio::time::sleep(NOTHING_HAPPENS).await;
    let receiver = world.receiver.clone();
    let answer = world
        .client
        .ask("agent.actions", json!({"agent_id": receiver}))
        .await;
    let withdrawn = answer["result"]
        .as_array()
        .expect("entries")
        .iter()
        .filter(|entry| {
            entry["action"] == "answer"
                && entry["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.starts_with("answer withdrawn"))
        })
        .count();
    assert_eq!(withdrawn, 1, "{answer}");
    assert_eq!(world.typed(), "");
    world.stop().await;
}
