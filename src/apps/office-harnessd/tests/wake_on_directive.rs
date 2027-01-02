// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The success criteria of 0059 (SC-001 to SC-010), its user stories, and its
//! edge rows, through a real server: directives and reports to asleep
//! receivers whose fake CLI continues or ends, counted over many receivers.
//! The runner steps and the records of one wake are proved in
//! `directive_wake.rs`; the tests here cite that file where it proves a row.
//!
//! Every fake CLI keeps its own files under the value of `OFFICE_KEY` (the
//! name of the agent), shows no input prompt before it ends (0003/FR-006),
//! and writes what its terminal received to `typed-<name>`.

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::SleepGate;
use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::SharedConnection;
use agent_infrastructure::services::find_program;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{
    DirectiveOutcome, SendDirectiveHandler, SentReport, TaskRequest,
};
use hierarchy_application::commands::send_report::{Report, ReportDelivery};
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{ReportKind, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::AgentId;
use office_harnessd::bootstrap::Services;
use office_harnessd::bridges::WakeStage;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::office_client::{Client, Office, Record, recording_body, records_of, wait_for};

/// The real server binary that the fake CLIs run as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

/// One minute of the idle time setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const TICK: Duration = Duration::from_millis(50);
const IDLE_MINUTES: &str = "5";
const LONG_IDLE_MINUTES: &str = "1440";
const SHORT_CHECK_PERIOD: Duration = Duration::from_millis(1500);
/// The check period of the tests whose continue ends by itself: wide enough
/// that a starved process still ends inside it, so the end is seen as an end.
const ENDING_CHECK_PERIOD: Duration = Duration::from_secs(15);
const POLL: Duration = Duration::from_millis(25);
const LIMIT: Duration = Duration::from_secs(90);
/// How long a test watches to see that something does not happen.
const NOTHING_HAPPENS: Duration = Duration::from_millis(1200);
const WIDE_LIMIT: &str = "100";
/// SC-001 and SC-002: the time from sending to the typed entry.
const SECONDS_TO_TYPE: Duration = Duration::from_secs(60);
/// SC-003: the time in which the senders send.
const SECONDS_TO_SEND: Duration = Duration::from_secs(5);
/// A run that shows its prompt and keeps what is typed to it.
const TAKES_THE_LINE: &str = "echo ready; stty raw echo; cat >> typed-$OFFICE_KEY";
/// A run that ends within a second and never shows an input prompt. Until it
/// ends it keeps what is typed to it, so a check of `typed-<name>` can fail.
const ENDS_AT_ONCE: &str = "echo 'the session cannot be continued'; stty raw -echo; exec 3<&0; cat <&3 >> typed-$OFFICE_KEY & recorder=$!; sleep 0.2; kill $recorder 2>/dev/null; exit 1";
const NOT_SIGNED_IN: &str = "echo 'Not logged in.' >&2; exit 1";
const CONTINUE_ARGUMENT: &str = "--resume";
const SESSION_NOT_CONTINUED: &str = "the wake did not continue the session";
const CONTINUE_NOT_STARTED: &str = "the continue did not start";
const IDLE_END_REASON: &str = "no output for 5 minutes";
const TEMP_CAP: &str = "20";

/// A boss over leads over members, none of which runs until a test starts it.
/// The fake CLI of every agent is the command `claude`, which continues a
/// session with `--resume`.
struct Harness {
    office: Office,
    client: Client,
    root: String,
    script: String,
}

/// A lead and its member.
struct Pair {
    lead: String,
    member: String,
    lead_name: String,
    member_name: String,
}

impl Pair {
    fn directive(&self, round: &str) -> String {
        format!("directive-{round}-{}", self.member_name)
    }
}

/// The script of the command `claude`: the first start prints `ready` and
/// waits, a continue follows `on_resume`, and any later start `on_new`.
fn claude_script(records: &Path, on_resume: &str, on_new: &str) -> String {
    let folder = records.display();
    recording_body(
        records,
        &format!(
            "cd {folder}\nif [ ! -e first-$OFFICE_KEY ]; then : > first-$OFFICE_KEY; echo ready; sleep 30; fi\ncase \"$1\" in --resume) {on_resume};; *) {on_new};; esac"
        ),
    )
}

fn short_options() -> ServerOptions {
    ServerOptions {
        resume_check_period: SHORT_CHECK_PERIOD,
        ..idle_sleep_options()
    }
}

/// The options for a continue that ends by itself within a fraction of a second.
fn ending_options() -> ServerOptions {
    ServerOptions {
        resume_check_period: ENDING_CHECK_PERIOD,
        ..idle_sleep_options()
    }
}

/// The options with the real check period of 20 seconds.
fn real_options() -> ServerOptions {
    idle_sleep_options()
}

fn idle_sleep_options() -> ServerOptions {
    ServerOptions {
        idle_sleep_tick: TICK,
        idle_sleep_minute: MINUTE,
        ..ServerOptions::default()
    }
}

fn id_of(text: &str) -> AgentId {
    AgentId::from_uuid_text(text).expect("agent id")
}

fn actor_of(agent: &str) -> Value {
    json!(format!("agent:{agent}"))
}

impl Harness {
    async fn open(options: ServerOptions, on_resume: &str, on_new: &str) -> Self {
        let office = Box::pin(Office::open_with_options(FakeClis::new(), options)).await;
        let script = claude_script(office.records_path(), on_resume, on_new);
        Box::pin(Self::open_with_script(office, script)).await
    }

    async fn open_with_script(office: Office, script: String) -> Self {
        office.clis.add("claude", &script);
        let mut client = office.client().await;
        for key in [
            "limit_directives_per_agent",
            "limit_directives_per_target",
            "limit_reports_per_agent",
        ] {
            client.set_setting(key, WIDE_LIMIT).await;
        }
        let root = client.create_agent(&office, "Boss", "claude", None).await;
        let harness = Self {
            office,
            client,
            root,
            script,
        };
        harness.place(&harness.root, Role::Ceo, None);
        harness
    }

    fn services(&self) -> &Services {
        &self.office.serving.office.services
    }

    fn handler(&self) -> &Arc<SendDirectiveHandler> {
        &self.services().hierarchy.send_directive
    }

    fn database(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.office.serving.office.config.database_path())
            .expect("database")
    }

    fn place(&self, agent: &str, role: Role, parent: Option<&str>) {
        place_in(&self.office, agent, role, parent);
    }

    /// An agent that keeps its files under its own name.
    async fn agent(&mut self, name: &str, role: Role, parent: &str) -> String {
        let additions = json!({"env": [{"name": "OFFICE_KEY", "value": name}]});
        let id = self
            .client
            .create_agent(&self.office, name, "claude", Some(additions))
            .await;
        self.place(&id, role, Some(parent));
        id
    }

    /// `count` leads under the boss, each with one member.
    async fn pairs(&mut self, count: usize) -> Vec<Pair> {
        let mut pairs = Vec::new();
        for index in 0..count {
            let lead_name = format!("Lead-{index:02}");
            let member_name = format!("Member-{index:02}");
            let root = self.root.clone();
            let lead = self.agent(&lead_name, Role::Lead, &root).await;
            let member = self.agent(&member_name, Role::Member, &lead).await;
            pairs.push(Pair {
                lead,
                member,
                lead_name,
                member_name,
            });
        }
        pairs
    }

    /// Starts each agent, waits until it idles, and lets idle sleep put it to
    /// sleep. A woken agent must not fall asleep again during a test.
    async fn put_to_sleep(&mut self, agents: &[&str]) {
        for agent in agents {
            self.client.start(agent).await;
        }
        for agent in agents {
            self.client
                .wait_for_status(agent, "waiting_for_input")
                .await;
            self.client.dismiss_needs_you(agent).await;
        }
        self.client
            .set_setting("idle_sleep_minutes", IDLE_MINUTES)
            .await;
        for agent in agents {
            self.client.wait_for_status(agent, "asleep").await;
        }
        self.client
            .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
            .await;
    }

    fn send_directive(&self, sender: &str, target: &str, text: &str) -> DirectiveOutcome {
        self.handler()
            .handle(id_of(sender), id_of(target), text)
            .expect("the directive is accepted")
    }

    fn send_report(&self, sender: &str, text: &str) -> ReportDelivery {
        self.services()
            .hierarchy
            .send_report
            .handle(&Report {
                sender: id_of(sender),
                kind: ReportKind::Info,
                text: text.to_owned(),
                for_person: false,
                choices: Vec::new(),
                document: None,
            })
            .expect("the report is accepted")
    }

    /// Marks the agent as going to sleep, so the runner of a wake waits.
    /// The sleep step that put the agent to sleep removes its own mark after
    /// it stored the status, so the mark is set only when that is done.
    async fn hold_the_runner(&self, agent: &str) {
        let sleeping = self.services().agent.sleep_gate.sleeping();
        let deadline = Instant::now() + LIMIT;
        while sleeping.contains(id_of(agent)) {
            assert!(Instant::now() < deadline, "the sleep step never ended");
            tokio::time::sleep(POLL).await;
        }
        self.services().agent.sleep_gate.begin(id_of(agent));
    }

    fn release_the_runner(&self, agent: &str) {
        self.services().agent.sleep_gate.end(id_of(agent));
    }

    fn stage_of(&self, agent: &str) -> Option<WakeStage> {
        self.services().hierarchy.wake_book.stage(id_of(agent))
    }

    async fn wait_for_stage(&self, agent: &str, wanted: impl Fn(Option<WakeStage>) -> bool) {
        let deadline = Instant::now() + LIMIT;
        while !wanted(self.stage_of(agent)) {
            assert!(
                Instant::now() < deadline,
                "the wake never reached its stage"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    async fn wait_until_held(&self, agent: &str) {
        self.wait_for_stage(agent, |stage| stage == Some(WakeStage::GoingToSleep))
            .await;
    }

    async fn wait_for_no_wake(&self, agent: &str) {
        self.wait_for_stage(agent, |stage| stage.is_none()).await;
    }

    fn typed(&self, name: &str) -> String {
        fs::read_to_string(self.office.records_path().join(format!("typed-{name}")))
            .unwrap_or_default()
    }

    async fn wait_typed(&self, name: &str, text: &str) {
        let deadline = Instant::now() + LIMIT;
        while !self.typed(name).contains(text) {
            assert!(
                Instant::now() < deadline,
                "{text:?} was never typed to {name}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    /// The starts of the fake CLI of the agent called `name`, oldest first.
    fn runs_of(&self, name: &str) -> Vec<Record> {
        records_of(self.office.records_path())
            .into_iter()
            .filter(|record| record.key == name)
            .collect()
    }

    fn continues_in(runs: &[Record]) -> usize {
        runs.iter()
            .filter(|run| {
                run.arguments
                    .first()
                    .is_some_and(|arg| arg == CONTINUE_ARGUMENT)
            })
            .count()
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

    /// The failed attempts of directives and reports with `text` that the
    /// record of `agent` holds.
    async fn withdrawals_in(&mut self, agent: &str, text: &str) -> Vec<String> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter_map(|entry| entry["result"].as_str())
            .filter(|result| result.contains("withdrawn") && result.contains(text))
            .map(str::to_owned)
            .collect()
    }

    async fn wait_withdrawn(&mut self, agent: &str, text: &str) {
        let deadline = Instant::now() + LIMIT;
        while self.withdrawals_in(agent, text).await.is_empty() {
            assert!(
                Instant::now() < deadline,
                "{text:?} was never withdrawn in the record of {agent}"
            );
            tokio::time::sleep(POLL).await;
        }
    }

    fn count_rows(&self, sql: &str, parameters: impl rusqlite::Params) -> usize {
        let count: i64 = self
            .database()
            .query_row(sql, parameters, |row| row.get(0))
            .expect("count");
        usize::try_from(count).expect("a count")
    }

    /// The withdrawals of `text` in the audit rows that name `agent` as the
    /// target, for an agent that no longer exists.
    fn withdrawals_of_removed(&self, agent: &str, text: &str) -> usize {
        self.count_rows(
            "SELECT COUNT(*) FROM audit_actions WHERE target_agent_id = ?1 \
             AND result LIKE '%withdrawn%' AND result LIKE ?2",
            rusqlite::params![agent, format!("%{text}%")],
        )
    }

    /// The notifications of `agent` but its `waiting_for_input` ones: a CLI
    /// that prints and then stays silent for a quiet period before it ends, as
    /// on a slow machine, counts as waiting and gets that one as well.
    fn end_notifications_of(&self, agent: &str) -> usize {
        self.count_rows(
            "SELECT COUNT(*) FROM notification_notifications WHERE agent_id = ?1 AND event <> 'waiting_for_input'",
            [agent],
        )
    }

    fn notifications_with_event(&self, event: &str) -> usize {
        self.count_rows(
            "SELECT COUNT(*) FROM notification_notifications WHERE event = ?1",
            [event],
        )
    }

    async fn agent_holds(&mut self) -> usize {
        let holds = self.client.ask("hold.list", json!({})).await;
        holds["result"]["agents"].as_array().expect("holds").len()
    }

    async fn waiting_of(&mut self, agent: &str) -> Vec<Value> {
        let listed = self
            .client
            .ask("directive.waiting.list", json!({"agent_id": agent}))
            .await;
        listed["result"]["entries"]
            .as_array()
            .expect("entries")
            .clone()
    }

    /// Asserts that the wake of each receiver ended with no word typed and
    /// no start but its continue (SC-004, SC-009).
    fn assert_untyped_with_runs(&self, receivers: &[&str], runs: usize) {
        for name in receivers {
            assert_eq!(self.typed(name), "", "{name}: nothing is typed");
            let starts = self.runs_of(name);
            assert_eq!(starts.len(), runs, "{name}: {starts:?}");
        }
    }

    async fn stop(self) {
        Box::pin(self.office.serving.stop()).await;
    }
}

#[tokio::test]
async fn sc_001_twenty_directives_to_twenty_asleep_members_are_submitted_in_the_last_session_at_the_real_check_period()
 {
    let mut harness = Box::pin(Harness::open(
        real_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(20).await;
    let members: Vec<&str> = pairs.iter().map(|pair| pair.member.as_str()).collect();
    harness.put_to_sleep(&members).await;

    let sent_at = Instant::now();
    for pair in &pairs {
        let outcome = harness.send_directive(&pair.lead, &pair.member, &pair.directive("one"));
        assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    }
    for pair in &pairs {
        harness
            .wait_typed(&pair.member_name, &pair.directive("one"))
            .await;
    }

    assert!(
        sent_at.elapsed() < SECONDS_TO_TYPE,
        "{:?}",
        sent_at.elapsed()
    );
    for pair in &pairs {
        let runs = harness.runs_of(&pair.member_name);
        assert_eq!(
            runs.len(),
            2,
            "{}: the first run and one continue",
            pair.member_name
        );
        assert_eq!(Harness::continues_in(&runs), 1, "{}", pair.member_name);
        let wakes = harness.actions(&pair.member, "wake").await;
        assert_eq!(wakes.len(), 1, "{wakes:?}");
        assert_eq!(wakes[0]["actor"], actor_of(&pair.lead), "no person action");
    }
    harness.stop().await;
}

#[tokio::test]
async fn sc_002_ten_reports_to_ten_asleep_leads_are_typed_in_the_last_session() {
    let mut harness = Box::pin(Harness::open(
        short_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(10).await;
    let leads: Vec<&str> = pairs.iter().map(|pair| pair.lead.as_str()).collect();
    harness.put_to_sleep(&leads).await;

    let sent_at = Instant::now();
    for pair in &pairs {
        let delivery = harness.send_report(&pair.member, &pair.directive("report"));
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
    }
    for pair in &pairs {
        harness
            .wait_typed(&pair.lead_name, &pair.directive("report"))
            .await;
    }

    assert!(
        sent_at.elapsed() < SECONDS_TO_TYPE,
        "{:?}",
        sent_at.elapsed()
    );
    for pair in &pairs {
        let runs = harness.runs_of(&pair.lead_name);
        assert_eq!(
            runs.len(),
            2,
            "{}: the first run and one continue",
            pair.lead_name
        );
        assert_eq!(Harness::continues_in(&runs), 1);
        let wakes = harness.actions(&pair.lead, "wake").await;
        assert_eq!(wakes.len(), 1, "{wakes:?}");
        assert_eq!(
            wakes[0]["actor"],
            actor_of(&pair.member),
            "no person action"
        );
    }
    harness.stop().await;
}

#[tokio::test]
async fn sc_003_three_directives_and_two_reports_in_five_seconds_make_one_wake_and_arrive_in_accept_order()
 {
    let mut harness = Box::pin(Harness::open(
        short_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let root = harness.root.clone();
    let lead = harness.agent("Lead", Role::Lead, &root).await;
    let first = harness.agent("First", Role::Member, &lead).await;
    let second = harness.agent("Second", Role::Member, &lead).await;
    harness.put_to_sleep(&[&lead]).await;

    let sent_at = Instant::now();
    harness.send_directive(&root, &lead, "entry-1");
    harness.send_report(&first, "entry-2");
    harness.send_directive(&root, &lead, "entry-3");
    harness.send_report(&second, "entry-4");
    harness.send_directive(&root, &lead, "entry-5");
    assert!(
        sent_at.elapsed() < SECONDS_TO_SEND,
        "{:?}",
        sent_at.elapsed()
    );

    harness.wait_typed("Lead", "entry-5").await;
    let typed = harness.typed("Lead");
    let places: Vec<usize> = (1..=5)
        .map(|number| {
            typed
                .find(&format!("entry-{number}"))
                .expect("every entry is typed")
        })
        .collect();
    assert!(places.is_sorted(), "accept order: {typed:?}");
    let wakes = harness.actions(&lead, "wake").await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(harness.runs_of("Lead").len(), 2, "one wake, one continue");
    harness.stop().await;
}

#[tokio::test]
async fn sc_004_ten_ends_and_ten_sign_in_refusals_withdraw_forty_directives_with_one_notification_per_failed_wake()
 {
    let mut harness = Box::pin(Harness::open(
        ending_options(),
        ENDS_AT_ONCE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(20).await;
    let members: Vec<&str> = pairs.iter().map(|pair| pair.member.as_str()).collect();
    harness.put_to_sleep(&members).await;
    let (ending, refused) = pairs.split_at(10);
    let notifications_before =
        harness.notifications_with_event("failed") + harness.notifications_with_event("exited");
    let baselines: Vec<usize> = pairs
        .iter()
        .map(|pair| harness.end_notifications_of(&pair.member))
        .collect();

    for pair in ending {
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("a"));
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("b"));
    }
    for pair in ending {
        harness
            .wait_withdrawn(&pair.member, &pair.directive("b"))
            .await;
    }
    harness
        .office
        .clis
        .add_with_status_answer("claude", NOT_SIGNED_IN, &harness.script);
    for pair in refused {
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("a"));
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("b"));
    }
    for pair in refused {
        harness
            .wait_withdrawn(&pair.member, &pair.directive("b"))
            .await;
    }

    let mut withdrawn = 0;
    for (batch, reason) in [
        (ending, SESSION_NOT_CONTINUED),
        (refused, CONTINUE_NOT_STARTED),
    ] {
        for pair in batch {
            for round in ["a", "b"] {
                let text = pair.directive(round);
                for agent in [&pair.member, &pair.lead] {
                    let seen = harness.withdrawals_in(agent, &text).await;
                    assert_eq!(seen.len(), 1, "{text} in the record of {agent}: {seen:?}");
                    assert!(seen[0].contains(reason), "{}", seen[0]);
                }
                withdrawn += 1;
            }
        }
    }
    assert_eq!(withdrawn, 40);
    let names_of = |batch: &[Pair]| -> Vec<String> {
        batch.iter().map(|pair| pair.member_name.clone()).collect()
    };
    let ending_names = names_of(ending);
    let refused_names = names_of(refused);
    harness.assert_untyped_with_runs(
        &ending_names.iter().map(String::as_str).collect::<Vec<_>>(),
        2,
    );
    harness.assert_untyped_with_runs(
        &refused_names.iter().map(String::as_str).collect::<Vec<_>>(),
        1,
    );
    for name in &ending_names {
        let runs = harness.runs_of(name);
        assert_eq!(
            Harness::continues_in(&runs),
            1,
            "the continue is the only start"
        );
    }
    for (pair, before) in pairs.iter().zip(&baselines) {
        let added = harness.end_notifications_of(&pair.member) - before;
        assert_eq!(
            added, 1,
            "{}: one notification for the failed wake",
            pair.member_name
        );
    }
    let notifications_after =
        harness.notifications_with_event("failed") + harness.notifications_with_event("exited");
    assert_eq!(notifications_after - notifications_before, 20);
    assert_eq!(harness.agent_holds().await, 0);
    harness.stop().await;
}

#[tokio::test]
async fn sc_005_twenty_entries_to_agents_that_do_not_run_are_refused_and_no_agent_starts() {
    let mut harness = Box::pin(Harness::open(
        short_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let statuses = [
        AgentStatus::Stopped,
        AgentStatus::Exited,
        AgentStatus::Failed,
        AgentStatus::Interrupted,
    ];
    let mut receivers = Vec::new();
    for (pair, status) in harness
        .pairs(20)
        .await
        .into_iter()
        .zip(statuses.iter().flat_map(|status| [status; 5]))
    {
        harness
            .services()
            .agents
            .update_status(id_of(&pair.lead), *status)
            .expect("status");
        receivers.push((pair, *status));
    }

    let mut refusals = 0;
    for (index, (pair, _)) in receivers.iter().enumerate() {
        let refusal = if index % 5 < 3 {
            harness
                .handler()
                .handle(id_of(&harness.root), id_of(&pair.lead), "do it")
                .expect_err("a directive to an agent that does not run is refused")
                .to_string()
        } else {
            harness
                .services()
                .hierarchy
                .send_report
                .handle(&Report {
                    sender: id_of(&pair.member),
                    kind: ReportKind::Info,
                    text: "done".to_owned(),
                    for_person: false,
                    choices: Vec::new(),
                    document: None,
                })
                .expect_err("a report to a parent that does not run is refused")
                .to_string()
        };
        assert!(refusal.contains("is not running"), "{refusal}");
        assert!(!refusal.contains("asleep"), "{refusal}");
        refusals += 1;
    }

    assert_eq!(refusals, 20);
    assert_eq!(
        records_of(harness.office.records_path()).len(),
        0,
        "nothing starts"
    );
    for (pair, status) in &receivers {
        assert_eq!(
            harness.client.status_of(&pair.lead).await,
            status.to_string()
        );
    }
    harness.stop().await;
}

#[tokio::test]
async fn sc_006_ten_wakes_that_the_person_joins_fall_back_once_to_a_new_session_with_the_person_as_actor()
 {
    let mut harness = Box::pin(Harness::open(
        ending_options(),
        ENDS_AT_ONCE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(10).await;
    let members: Vec<&str> = pairs.iter().map(|pair| pair.member.as_str()).collect();
    harness.put_to_sleep(&members).await;
    for pair in &pairs {
        harness.hold_the_runner(&pair.member).await;
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("one"));
    }
    for pair in &pairs {
        harness.wait_until_held(&pair.member).await;
        let pressed = harness
            .client
            .ask("wake.start", json!({"agent_id": pair.member}))
            .await;
        assert_eq!(pressed["result"]["joined"], true, "{pressed}");
    }

    for pair in &pairs {
        harness.release_the_runner(&pair.member);
    }
    for pair in &pairs {
        wait_for("the new session", || {
            (harness.runs_of(&pair.member_name).len() == 3).then_some(())
        })
        .await;
    }

    tokio::time::sleep(NOTHING_HAPPENS).await;
    for pair in &pairs {
        let runs = harness.runs_of(&pair.member_name);
        assert_eq!(
            runs.len(),
            3,
            "first run, one continue, one new session: {runs:?}"
        );
        assert_eq!(Harness::continues_in(&runs), 1);
        let wakes = harness.actions(&pair.member, "wake").await;
        assert!(
            wakes.iter().any(|entry| entry["actor"] == "user"),
            "{}: {wakes:?}",
            pair.member_name
        );
    }
    harness.stop().await;
}

#[tokio::test]
async fn sc_007_ten_directives_accepted_while_the_receiver_goes_to_sleep_are_submitted_after_one_wake()
 {
    let mut harness = Box::pin(Harness::open(
        short_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(10).await;
    let members: Vec<&str> = pairs.iter().map(|pair| pair.member.as_str()).collect();
    harness.put_to_sleep(&members).await;

    // The sleep step is still marked as running when the directive comes: the
    // checks of the sleep are past, so the entry is accepted and waits.
    for pair in &pairs {
        harness.hold_the_runner(&pair.member).await;
        let outcome = harness.send_directive(&pair.lead, &pair.member, &pair.directive("one"));
        assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
        harness.wait_until_held(&pair.member).await;
    }
    for pair in &pairs {
        harness.release_the_runner(&pair.member);
    }

    for pair in &pairs {
        harness
            .wait_typed(&pair.member_name, &pair.directive("one"))
            .await;
        assert_eq!(harness.actions(&pair.member, "wake").await.len(), 1);
        assert!(
            harness
                .withdrawals_in(&pair.member, &pair.directive("one"))
                .await
                .is_empty(),
            "nothing is withdrawn because of the sleep"
        );
        assert_eq!(harness.runs_of(&pair.member_name).len(), 2);
    }
    harness.stop().await;
}

/// The helper that an agent runs with its call credential, on a blocking
/// thread: waiting for it on the runtime thread would stop the server.
async fn call_helper(kind: &str, credential: &str, server_file: &str, request: &Value) -> Value {
    let kind = kind.to_owned();
    let credential = credential.to_owned();
    let server_file = server_file.to_owned();
    let request = request.to_string();
    let outcome: Output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &request])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&outcome.stdout).trim()).expect("json")
}

/// The call credential and server file of the live session that dumped its
/// environment as `<name>.env`.
async fn credential_of(records: &Path, name: &str) -> (String, String) {
    let path = records.join(format!("{name}.env"));
    let env = wait_for("the environment of the sender", || {
        fs::read_to_string(&path).ok()
    })
    .await;
    let value = |variable: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{variable}=")))
            .expect(variable)
            .to_owned()
    };
    (
        value("OFFICE_HARNESS_AGENT_TOKEN"),
        value("OFFICE_HARNESS_SERVER_FILE"),
    )
}

/// A fake CLI that records its start, hands its environment to
/// `<name>.env`, runs `rest`, and stays alive.
fn dumping_body(records: &Path, name: &str, rest: &str) -> String {
    let folder = records.display();
    recording_body(
        records,
        &format!(
            "env > {folder}/{name}.part\nmv {folder}/{name}.part {folder}/{name}.env\n{rest}\nsleep 600"
        ),
    )
}

#[tokio::test]
async fn sc_008_ten_directives_to_asleep_members_that_cannot_continue_are_refused_and_recorded_and_no_agent_starts()
 {
    let mut harness = Box::pin(Harness::open(
        short_options(),
        TAKES_THE_LINE,
        TAKES_THE_LINE,
    ))
    .await;
    let records = harness.office.records_path().to_owned();
    harness.office.clis.add(
        "sender-cli",
        &dumping_body(&records, "sender", "echo ready"),
    );
    harness.office.clis.add(
        "plain-cli",
        &recording_body(&records, "echo ready; sleep 30"),
    );
    let root = harness.root.clone();
    let sender = harness
        .client
        .create_agent(&harness.office, "Sender", "sender-cli", None)
        .await;
    harness.place(&sender, Role::Lead, Some(&root));
    let mut members = Vec::new();
    for index in 0..10 {
        let member = harness
            .client
            .create_agent(
                &harness.office,
                &format!("Plain-{index:02}"),
                "plain-cli",
                None,
            )
            .await;
        harness.place(&member, Role::Member, Some(&sender));
        members.push(member);
    }
    let member_ids: Vec<&str> = members.iter().map(String::as_str).collect();
    harness.put_to_sleep(&member_ids).await;
    harness.client.start(&sender).await;
    let (credential, server_file) = credential_of(&records, "sender").await;
    let starts_before = records_of(&records).len();

    for (index, member) in members.iter().enumerate() {
        let request = json!({"target_agent_id": member, "text": format!("task {index}")});
        let answer = call_helper("directive.send", &credential, &server_file, &request).await;
        assert_eq!(answer["error"]["code"], "refused", "{answer}");
        let message = answer["error"]["message"].as_str().expect("message");
        assert!(
            message.contains("the agent is asleep and its session cannot be continued: Plain-"),
            "{message}"
        );
        assert!(message.contains("does not support continuing"), "{message}");
    }

    let refusals = harness
        .actions(&sender, "directive")
        .await
        .iter()
        .filter(|entry| entry["result"] != "ok")
        .count();
    assert_eq!(refusals, 10, "ten refusals in the record of the sender");
    for member in &members {
        let refused = harness.actions(member, "directive").await;
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(harness.client.status_of(member).await, "asleep");
    }
    assert_eq!(records_of(&records).len(), starts_before, "0 agents start");
    harness.stop().await;
}

#[tokio::test]
async fn sc_009_a_continue_that_ends_in_a_second_types_no_character_and_starts_no_new_session() {
    let mut harness = Box::pin(Harness::open(
        ending_options(),
        ENDS_AT_ONCE,
        TAKES_THE_LINE,
    ))
    .await;
    let pairs = harness.pairs(10).await;
    let members: Vec<&str> = pairs.iter().map(|pair| pair.member.as_str()).collect();
    harness.put_to_sleep(&members).await;

    for pair in &pairs {
        harness.send_directive(&pair.lead, &pair.member, &pair.directive("one"));
    }
    for pair in &pairs {
        harness
            .wait_withdrawn(&pair.member, &pair.directive("one"))
            .await;
    }

    let names: Vec<&str> = pairs.iter().map(|pair| pair.member_name.as_str()).collect();
    tokio::time::sleep(NOTHING_HAPPENS).await;
    harness.assert_untyped_with_runs(&names, 2);
    for name in &names {
        assert_eq!(Harness::continues_in(&harness.runs_of(name)), 1, "{name}");
    }
    harness.stop().await;
}

/// A repository with one commit, for the worktrees of temps.
fn make_repository(folder: &Path) {
    fs::create_dir_all(folder).expect("repository folder");
    let home = folder.parent().expect("parent").join("home");
    fs::create_dir_all(&home).expect("home");
    fs::write(folder.join("a.txt"), "a\n").expect("file");
    for arguments in [
        &["init", "--quiet", "--initial-branch=main"][..],
        &["add", "--all"],
        &["commit", "--quiet", "-m", "first"],
    ] {
        let output = Command::new("git")
            .args(["-c", "commit.gpgsign=false", "-c", "user.name=Test"])
            .args(["-c", "user.email=test@example.com", "-C"])
            .arg(folder)
            .args(arguments)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", &home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .expect("git runs");
        assert!(output.status.success(), "git {arguments:?}");
    }
}

/// An office with a lead that creates temps whose fake CLI is `claude`: the
/// first start waits for its objective, a continue follows `on_resume`.
struct TempOffice {
    harness: Harness,
    repository: tempfile::TempDir,
    lead: String,
    credential: String,
    server_file: String,
}

impl TempOffice {
    async fn open(on_resume: &str) -> Self {
        let clis = FakeClis::new();
        let environment = std::env::vars().collect();
        let git = find_program("git", &environment, Path::new("/")).expect("git is installed");
        clis.add("git", &format!("exec '{}' \"$@\"", git.display()));
        let options = ServerOptions {
            temp_tick: TICK,
            temp_minute: MINUTE,
            ..short_options()
        };
        let office = Box::pin(Office::open_with_options(clis, options)).await;
        let records = office.records_path().to_owned();
        let script = recording_body(
            &records,
            &format!(
                "cd {}\ncase \"$1\" in --resume) {on_resume};; *) echo ready; read line; sleep 30;; esac",
                records.display()
            ),
        );
        let mut harness = Box::pin(Harness::open_with_script(office, script)).await;
        let repository = tempfile::tempdir().expect("repository folder");
        make_repository(&repository.path().join("repo"));
        harness
            .office
            .clis
            .add("lead-cli", &dumping_body(&records, "lead", "echo ready"));
        for (key, value) in [
            ("temp_idle_minutes", LONG_IDLE_MINUTES),
            ("temp_cap", TEMP_CAP),
            ("limit_creates_per_agent", WIDE_LIMIT),
        ] {
            harness.client.set_setting(key, value).await;
        }
        let root = harness.root.clone();
        let lead = harness
            .client
            .create_agent(&harness.office, "Lead", "lead-cli", None)
            .await;
        harness.place(&lead, Role::Lead, Some(&root));
        hierarchy_application::CreateTeamHandler::new(
            Arc::new(HierarchyRepository::new(
                SharedConnection::new(harness.database()).handle(),
                AgentPlaces::new(),
            )),
            Arc::new(office_harnessd::bridges::SystemClock),
        )
        .handle(
            &hierarchy_application::commands::create_team::CreateTeamRequest {
                name: "Lead team".to_owned(),
                project_id: None,
                lead_agent_id: lead.parse().expect("agent id"),
            },
        )
        .expect("team");
        harness.client.start(&lead).await;
        let (credential, server_file) = credential_of(&records, "lead").await;
        Self {
            harness,
            repository,
            lead,
            credential,
            server_file,
        }
    }

    /// A temp of the lead whose first start takes its objective.
    async fn temp(&self, name: &str) -> String {
        let created = call_helper(
            "agent.create",
            &self.credential,
            &self.server_file,
            &json!({
                "name": name,
                "command": "claude",
                "working_folder": self.repository.path().join("repo"),
                "temp": true,
                "objective": "wait for a directive",
            }),
        )
        .await;
        assert_eq!(created["ok"], true, "{created}");
        created["result"]["id"].as_str().expect("id").to_owned()
    }

    /// The lead and the temps fall asleep.
    async fn put_to_sleep(&mut self, temps: &[String]) {
        for temp in temps {
            self.harness
                .client
                .wait_for_status(temp, "waiting_for_input")
                .await;
            self.harness.client.dismiss_needs_you(temp).await;
        }
        self.harness
            .client
            .wait_for_status(&self.lead, "waiting_for_input")
            .await;
        self.harness.client.dismiss_needs_you(&self.lead).await;
        self.harness
            .client
            .set_setting("idle_sleep_minutes", IDLE_MINUTES)
            .await;
        for agent in temps.iter().chain([&self.lead]) {
            self.harness.client.wait_for_status(agent, "asleep").await;
        }
        // The objective makes a temp wait again after its first item went:
        // an item keeps a temp from the idle end until the person dismisses
        // it, and it stays when the agent falls asleep.
        for temp in temps {
            let _ = self
                .harness
                .client
                .ask("needs_you.dismiss", json!({"agent_id": temp}))
                .await;
        }
        self.harness
            .client
            .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
            .await;
    }

    async fn finished_temps(&mut self, count: usize) -> Vec<Value> {
        let deadline = Instant::now() + LIMIT;
        loop {
            let listed = self.harness.client.ask("temp.list", json!({})).await;
            let finished = listed["result"]["finished"]
                .as_array()
                .expect("finished")
                .clone();
            if finished.len() >= count {
                return finished;
            }
            assert!(
                Instant::now() < deadline,
                "only {} temps ended",
                finished.len()
            );
            tokio::time::sleep(POLL).await;
        }
    }

    async fn stop(self) {
        self.harness.stop().await;
    }
}

#[tokio::test]
async fn sc_010_five_asleep_temps_whose_wake_is_not_continued_end_as_the_temp_rules_say_and_set_no_hold()
 {
    let mut office = Box::pin(TempOffice::open("exit 1")).await;
    let mut temps = Vec::new();
    for index in 0..5 {
        temps.push(office.temp(&format!("Temp-{index}")).await);
    }
    office.put_to_sleep(&temps).await;
    let lead = office.lead.clone();

    for (index, temp) in temps.iter().enumerate() {
        office
            .harness
            .send_directive(&lead, temp, &format!("job-{index}"));
    }

    let finished = office.finished_temps(5).await;
    assert!(
        finished
            .iter()
            .all(|entry| entry["reason"] == "exited with code 1"),
        "{finished:?}"
    );
    for (index, temp) in temps.iter().enumerate() {
        let text = format!("job-{index}");
        office.harness.wait_withdrawn(&lead, &text).await;
        assert_eq!(office.harness.withdrawals_in(&lead, &text).await.len(), 1);
        assert_eq!(
            office.harness.withdrawals_of_removed(temp, &text),
            1,
            "{temp}"
        );
    }
    assert_eq!(office.harness.agent_holds().await, 0, "no hold");
    Box::pin(office.stop()).await;
}

#[tokio::test]
async fn an_asleep_temp_that_reaches_its_idle_limit_while_its_entry_waits_ends_and_the_entry_is_withdrawn_once()
 {
    let mut office = Box::pin(TempOffice::open(TAKES_THE_LINE)).await;
    let temp = office.temp("Quiet").await;
    office.put_to_sleep(std::slice::from_ref(&temp)).await;
    let lead = office.lead.clone();
    office.harness.hold_the_runner(&temp).await;
    office.harness.send_directive(&lead, &temp, "job-quiet");
    office.harness.wait_until_held(&temp).await;

    office
        .harness
        .client
        .set_setting("temp_idle_minutes", IDLE_MINUTES)
        .await;

    let finished = office.finished_temps(1).await;
    assert_eq!(finished[0]["reason"], IDLE_END_REASON, "{finished:?}");
    office.harness.release_the_runner(&temp);
    office.harness.wait_withdrawn(&lead, "job-quiet").await;
    office.harness.wait_for_no_wake(&temp).await;
    assert_eq!(
        office
            .harness
            .withdrawals_in(&lead, "job-quiet")
            .await
            .len(),
        1
    );
    assert_eq!(office.harness.withdrawals_of_removed(&temp, "job-quiet"), 1);
    Box::pin(office.stop()).await;
}

#[tokio::test]
async fn pb_5_the_end_notice_of_a_temp_wakes_no_asleep_parent() {
    let mut office = Box::pin(Box::pin(TempOffice::open(TAKES_THE_LINE))).await;
    let temp = office.temp("Quiet").await;
    office.put_to_sleep(std::slice::from_ref(&temp)).await;
    let lead = office.lead.clone();
    let starts_before = records_of(office.harness.office.records_path()).len();

    office
        .harness
        .client
        .set_setting("temp_idle_minutes", IDLE_MINUTES)
        .await;

    office.finished_temps(1).await;
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(office.harness.client.status_of(&lead).await, "asleep");
    assert_eq!(office.harness.actions(&lead, "wake").await.len(), 0);
    assert!(office.harness.stage_of(&lead).is_none());
    assert_eq!(
        records_of(office.harness.office.records_path()).len(),
        starts_before
    );
    assert_eq!(
        office.harness.notifications_with_event("temp_ended"),
        1,
        "the person hears of the end instead"
    );
    Box::pin(office.stop()).await;
}

/// Places an agent through the store the server built.
fn place_in(office: &Office, agent: &str, role: Role, parent: Option<&str>) {
    let connection =
        rusqlite::Connection::open(office.serving.office.config.database_path()).expect("database");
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

/// The starts of the session fake CLI, oldest first, with their arguments and
/// every byte their terminal received.
fn typed_runs(records: &Path) -> Vec<(Vec<String>, String)> {
    let mut starts: Vec<_> = fs::read_dir(records)
        .expect("records")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("args-"))
        .map(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            (modified.expect("mtime"), entry.path())
        })
        .collect();
    starts.sort();
    starts
        .into_iter()
        .map(|(_, path)| {
            let typed = fs::read_to_string(path.to_string_lossy().replace("args-", "typed-"))
                .unwrap_or_default();
            let mut arguments = fs::read_to_string(&path)
                .expect("arguments")
                .lines()
                .map(str::to_owned)
                .collect();
            support::drop_briefing(&mut arguments);
            (arguments, typed)
        })
        .collect()
}

async fn wait_typed_in_run(records: &Path, index: usize, text: &str) {
    wait_for("the typed task text", || {
        typed_runs(records)
            .get(index)
            .is_some_and(|(_, typed)| typed.contains(text))
            .then_some(())
    })
    .await;
}

#[tokio::test]
async fn us1_scenario_6_a_task_directive_for_t_3_continues_the_session_of_t_2_and_then_opens_a_new_task_session()
 {
    let options = ServerOptions {
        person_typing_pause: Duration::from_secs(1),
        ..short_options()
    };
    let office = Box::pin(Office::open_with_options_and_quiet_period(
        FakeClis::new(),
        options,
        400,
    ))
    .await;
    office
        .clis
        .add_session_cli(CliShape::Claude, office.records_path());
    let mut client = office.client().await;
    let boss = client.create_agent(&office, "Boss", "lead-cli", None).await;
    let member = client
        .create_agent(&office, "Member", CliShape::Claude.program(), None)
        .await;
    place_in(&office, &boss, Role::Ceo, None);
    place_in(&office, &member, Role::Lead, Some(&boss));
    client.start(&member).await;
    client.wait_for_status(&member, "waiting_for_input").await;
    let handler = office
        .serving
        .office
        .services
        .hierarchy
        .send_directive
        .clone();
    let send_task = |text: &str, name: &str| {
        handler
            .handle_task(
                id_of(&boss),
                id_of(&member),
                text,
                &TaskRequest {
                    name: Some(name.to_owned()),
                    task_id: None,
                },
            )
            .expect("the task directive is accepted")
    };
    // A person types first, so the task directives open runs of their own.
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": member, "data": "eA0="}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    wait_typed_in_run(office.records_path(), 0, "x\r").await;
    send_task("first task", "task one");
    wait_typed_in_run(office.records_path(), 1, "first task").await;
    send_task("second task", "task two");
    wait_typed_in_run(office.records_path(), 2, "second task").await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.dismiss_needs_you(&member).await;
    let runs_before = typed_runs(office.records_path()).len();
    client.set_setting("idle_sleep_minutes", IDLE_MINUTES).await;
    client.wait_for_status(&member, "asleep").await;
    client
        .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
        .await;

    let answer = send_task("third task", "task three");

    assert_eq!(
        answer.outcome,
        DirectiveOutcome::WaitingForWake { position: 1 }
    );
    assert_eq!(answer.task_id, "T-3");
    wait_typed_in_run(office.records_path(), runs_before + 1, "third task").await;
    let runs = typed_runs(office.records_path());
    assert_eq!(
        runs.len(),
        runs_before + 2,
        "one continue and one new task session"
    );
    assert!(
        runs[runs_before]
            .0
            .iter()
            .any(|argument| argument == CONTINUE_ARGUMENT),
        "the wake continues the session of T-2: {:?}",
        runs[runs_before]
    );
    assert!(
        !runs[runs_before].1.contains("third task"),
        "the continued session holds nothing of T-3"
    );
    assert!(
        !runs[runs_before + 1]
            .0
            .iter()
            .any(|argument| argument == CONTINUE_ARGUMENT),
        "T-3 gets a new session: {:?}",
        runs[runs_before + 1]
    );
    drop(client);
    Box::pin(office.serving.stop()).await;
}

/// 0057 D11 with 0059: a directive that wakes a `codex` agent continues its
/// task session. When `codex` ends that continue early because of the status
/// options, the continue is started once more without them and the wake
/// ends continued, as for any continue.
#[tokio::test]
async fn a_wake_that_continues_a_codex_task_session_is_retried_without_the_options() {
    const OPTION: &str = "-c";
    const REFUSAL_LINE: &str = "Error loading config.toml: invalid hooks";
    let options = ServerOptions {
        person_typing_pause: Duration::from_secs(1),
        resume_check_period: ENDING_CHECK_PERIOD,
        ..idle_sleep_options()
    };
    let office = Box::pin(Office::open_with_options_and_quiet_period(
        FakeClis::new().with_cli_version("0.166.0"),
        options,
        400,
    ))
    .await;
    office
        .clis
        .add_session_cli(CliShape::Codex, office.records_path());
    let mut client = office.client().await;
    let boss = client.create_agent(&office, "Boss", "lead-cli", None).await;
    let member = client
        .create_agent(&office, "Member", CliShape::Codex.program(), None)
        .await;
    place_in(&office, &boss, Role::Ceo, None);
    place_in(&office, &member, Role::Lead, Some(&boss));
    client.start(&member).await;
    client.wait_for_status(&member, "waiting_for_input").await;
    let handler = office
        .serving
        .office
        .services
        .hierarchy
        .send_directive
        .clone();
    let send_task = |text: &str, task_id: Option<&str>| {
        handler
            .handle_task(
                id_of(&boss),
                id_of(&member),
                text,
                &TaskRequest {
                    name: Some("task one".to_owned()),
                    task_id: task_id.map(str::to_owned),
                },
            )
            .expect("the task directive is accepted")
    };
    let typed = client
        .ask(
            "terminal.input",
            json!({"agent_id": member, "data": "eA0="}),
        )
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
    wait_typed_in_run(office.records_path(), 0, "x\r").await;
    send_task("first task", None);
    wait_typed_in_run(office.records_path(), 1, "first task").await;
    client.wait_for_status(&member, "waiting_for_input").await;
    client.dismiss_needs_you(&member).await;
    let runs_before = typed_runs(office.records_path()).len();
    client.set_setting("idle_sleep_minutes", IDLE_MINUTES).await;
    client.wait_for_status(&member, "asleep").await;
    client
        .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
        .await;
    office
        .clis
        .add_codex_refusing_options(office.records_path(), Some(REFUSAL_LINE));

    send_task("more on the first task", Some("T-1"));

    wait_typed_in_run(
        office.records_path(),
        runs_before + 1,
        "more on the first task",
    )
    .await;
    let runs = typed_runs(office.records_path());
    assert_eq!(
        runs.len(),
        runs_before + 2,
        "the refused continue and its retry"
    );
    assert!(
        runs[runs_before]
            .0
            .iter()
            .any(|argument| argument == OPTION)
    );
    assert!(
        !runs[runs_before + 1]
            .0
            .iter()
            .any(|argument| argument == OPTION)
    );
    assert!(
        runs[runs_before + 1]
            .0
            .iter()
            .any(|argument| argument == "resume")
    );
    assert_ne!(client.status_of(&member).await, "failed");
    drop(client);
    Box::pin(office.serving.stop()).await;
}

/// A receiver that fell asleep, with a harness whose members never run.
async fn one_asleep_lead(options: ServerOptions) -> (Harness, Pair) {
    let mut harness = Box::pin(Harness::open(options, TAKES_THE_LINE, TAKES_THE_LINE)).await;
    let pair = harness.pairs(1).await.remove(0);
    harness.put_to_sleep(&[&pair.lead]).await;
    (harness, pair)
}

#[tokio::test]
async fn edge_a_stop_during_the_wake_ends_it_and_withdraws_the_entry_once_see_directive_wake() {
    let (mut harness, pair) = Box::pin(one_asleep_lead(short_options())).await;
    harness.hold_the_runner(&pair.lead).await;
    harness.send_directive(&harness.root.clone(), &pair.lead, "job-stopped");
    harness.wait_until_held(&pair.lead).await;
    let stopped = harness
        .client
        .ask("agent.stop", json!({"agent_id": pair.lead}))
        .await;
    assert_eq!(stopped["ok"], true, "{stopped}");

    harness.release_the_runner(&pair.lead);

    harness.wait_for_no_wake(&pair.lead).await;
    harness.wait_withdrawn(&pair.lead, "job-stopped").await;
    assert_eq!(
        harness
            .withdrawals_in(&pair.lead, "job-stopped")
            .await
            .len(),
        1
    );
    assert_eq!(harness.runs_of(&pair.lead_name).len(), 1, "nothing started");
    assert_eq!(harness.client.status_of(&pair.lead).await, "stopped");
    harness.stop().await;
}

#[tokio::test]
async fn edge_a_delete_during_the_wake_withdraws_the_entry_once() {
    let (mut harness, pair) = Box::pin(one_asleep_lead(short_options())).await;
    harness.hold_the_runner(&pair.lead).await;
    let root = harness.root.clone();
    harness.send_directive(&root, &pair.lead, "job-deleted");
    harness.wait_until_held(&pair.lead).await;
    // A lead with a member cannot be deleted first: the member goes.
    for agent in [&pair.member, &pair.lead] {
        let archived = harness.client.archive(agent).await;
        assert_eq!(archived["ok"], true, "{archived}");
        let deleted = harness
            .client
            .ask("agent.delete", json!({"agent_id": agent}))
            .await;
        assert_eq!(deleted["ok"], true, "{deleted}");
    }

    harness.release_the_runner(&pair.lead);

    harness.wait_for_no_wake(&pair.lead).await;
    harness.wait_withdrawn(&root, "job-deleted").await;
    assert_eq!(harness.withdrawals_in(&root, "job-deleted").await.len(), 1);
    assert_eq!(harness.runs_of(&pair.lead_name).len(), 1, "nothing started");
    harness.stop().await;
}

#[tokio::test]
async fn edge_a_newer_report_replaces_the_waiting_one_in_the_same_place_and_makes_one_wake() {
    let (mut harness, pair) = Box::pin(one_asleep_lead(short_options())).await;
    harness.hold_the_runner(&pair.lead).await;
    harness.send_report(&pair.member, "report-old");
    harness.wait_until_held(&pair.lead).await;

    let delivery = harness.send_report(&pair.member, "report-new");

    assert!(
        matches!(
            delivery,
            ReportDelivery::Parent(SentReport {
                outcome: DirectiveOutcome::WaitingForWake { position: 1 },
                has_replaced: true
            })
        ),
        "{delivery:?}"
    );
    assert_eq!(harness.waiting_of(&pair.lead).await.len(), 1, "same place");
    harness.release_the_runner(&pair.lead);
    harness.wait_typed(&pair.lead_name, "report-new").await;
    assert!(!harness.typed(&pair.lead_name).contains("report-old"));
    assert_eq!(harness.actions(&pair.lead, "wake").await.len(), 1);
    assert_eq!(harness.runs_of(&pair.lead_name).len(), 2);
    harness.stop().await;
}

#[tokio::test]
async fn a3_a_directive_wakes_an_agent_that_stays_asleep_after_idle_sleep_was_turned_off() {
    let (mut harness, pair) = Box::pin(one_asleep_lead(short_options())).await;
    harness.client.set_setting("idle_sleep_minutes", "0").await;
    assert_eq!(harness.client.status_of(&pair.lead).await, "asleep");

    let root = harness.root.clone();
    let outcome = harness.send_directive(&root, &pair.lead, "job-off");

    assert_eq!(outcome, DirectiveOutcome::WaitingForWake { position: 1 });
    harness.wait_typed(&pair.lead_name, "job-off").await;
    assert_eq!(harness.actions(&pair.lead, "wake").await.len(), 1);
    harness.stop().await;
}

#[tokio::test]
async fn edge_a_server_end_before_the_wake_keeps_the_entry_starts_no_wake_and_a_later_directive_makes_it()
 {
    let (harness, pair) = Box::pin(one_asleep_lead(short_options())).await;
    let root = harness.root.clone();
    harness.hold_the_runner(&pair.lead).await;
    harness.send_directive(&root, &pair.lead, "job-before");
    harness.wait_until_held(&pair.lead).await;
    let Harness { office, client, .. } = harness;
    drop(client);

    let office = Box::pin(office.restart_editing(
        support::office_client::Leave::Normally,
        short_options(),
        |_| {},
    ))
    .await;

    let mut harness = Harness {
        client: office.client().await,
        office,
        root: root.clone(),
        script: String::new(),
    };
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert!(
        harness.stage_of(&pair.lead).is_none(),
        "no wake at the start"
    );
    assert_eq!(harness.runs_of(&pair.lead_name).len(), 1, "nothing started");
    assert_eq!(harness.client.status_of(&pair.lead).await, "asleep");
    assert_eq!(
        harness.waiting_of(&pair.lead).await.len(),
        1,
        "the entry is kept"
    );

    harness.send_directive(&root, &pair.lead, "job-after");

    harness.wait_typed(&pair.lead_name, "job-after").await;
    harness.wait_typed(&pair.lead_name, "job-before").await;
    let typed = harness.typed(&pair.lead_name);
    assert!(
        typed.find("job-before") < typed.find("job-after"),
        "{typed:?}"
    );
    assert_eq!(harness.actions(&pair.lead, "wake").await.len(), 1);
    harness.stop().await;
}

/// An office whose fake CLI also writes the folder that it starts in to
/// `pwd-<name>`, and a project with the folder `old` beside a folder `new`.
struct MovedProject {
    harness: Harness,
    project: String,
    old: String,
    new: String,
}

impl MovedProject {
    async fn open() -> Self {
        let office = Box::pin(Office::open_with_options(FakeClis::new(), short_options())).await;
        let records = office.records_path().to_owned();
        let script = claude_script(&records, TAKES_THE_LINE, TAKES_THE_LINE).replacen(
            "\ncd ",
            &format!("\npwd >> {}/pwd-$OFFICE_KEY\ncd ", records.display()),
            1,
        );
        let mut harness = Box::pin(Harness::open_with_script(office, script)).await;
        let folder = |name: &str| {
            let path = Path::new(harness.office.work_path()).join(name);
            fs::create_dir(&path).expect("project folder");
            fs::canonicalize(path)
                .expect("canonical")
                .display()
                .to_string()
        };
        let (old, new) = (folder("old-site"), folder("new-site"));
        let created = harness
            .client
            .ask("project.create", json!({"name": "Site", "folder": old}))
            .await;
        let project = created["result"]["id"].as_str().expect("id").to_owned();
        Self {
            harness,
            project,
            old,
            new,
        }
    }

    /// An agent that starts in the folder of the project.
    async fn folder_agent(
        &mut self,
        name: &str,
        command: &str,
        role: Role,
        parent: &str,
    ) -> String {
        let answer = self
            .harness
            .client
            .ask(
                "agent.create",
                json!({
                    "name": name,
                    "command": command,
                    "project_id": self.project,
                    "additions": {"env": [{"name": "OFFICE_KEY", "value": name}]},
                }),
            )
            .await;
        let id = answer["result"]["id"].as_str().expect("id").to_owned();
        self.harness.place(&id, role, Some(parent));
        id
    }

    async fn move_folder(&mut self) {
        let moved = self
            .harness
            .client
            .ask(
                "project.set_folder",
                json!({
                    "project_id": self.project,
                    "folder": self.new,
                    "expected_folder": self.old,
                }),
            )
            .await;
        assert_eq!(moved["result"]["folder"], self.new.as_str(), "{moved}");
    }

    fn folders_of(&self, name: &str) -> Vec<String> {
        fs::read_to_string(
            self.harness
                .office
                .records_path()
                .join(format!("pwd-{name}")),
        )
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
    }

    /// Asserts that the agent called `name` started once in the old folder
    /// and then once, in a new session, in the new one.
    async fn assert_woken_in_the_new_folder(&mut self, name: &str, agent: &str) {
        self.harness
            .client
            .wait_for_status(agent, "waiting_for_input")
            .await;
        assert_eq!(
            self.folders_of(name),
            [self.old.clone(), self.new.clone()],
            "{name}"
        );
        let runs = self.harness.runs_of(name);
        assert_eq!(Harness::continues_in(&runs), 0, "{name}: {runs:?}");
        let wakes = self.harness.actions(agent, "wake").await;
        assert_eq!(wakes.len(), 1, "{name}: {wakes:?}");
        let detail = wakes[0]["reason"].to_string() + &wakes[0]["detail"].to_string();
        assert!(detail.contains("new session: "), "{name}: {wakes:?}");
    }
}

#[tokio::test]
async fn change_0097_every_waker_starts_an_agent_of_a_moved_project_in_a_new_session_there() {
    let mut site = Box::pin(MovedProject::open()).await;
    let records = site.harness.office.records_path().to_owned();
    site.harness
        .office
        .clis
        .add("ceo-cli", &dumping_body(&records, "ceo", "echo ready"));
    let root = site.harness.root.clone();
    let lead = site.folder_agent("Lead", "claude", Role::Lead, &root).await;
    let by_directive = site
        .folder_agent("Directed", "claude", Role::Member, &lead)
        .await;
    let by_person = site
        .folder_agent("Person", "claude", Role::Member, &lead)
        .await;
    let by_ceo = site
        .folder_agent("Ceo", "claude", Role::Member, &lead)
        .await;
    let by_schedule = site
        .folder_agent("Schedule", "claude", Role::Member, &lead)
        .await;
    let asleep = [&lead, &by_directive, &by_person, &by_ceo, &by_schedule];
    site.harness.put_to_sleep(&asleep.map(String::as_str)).await;

    site.move_folder().await;

    let directive = site
        .harness
        .send_directive(&lead, &by_directive, "directive-0097");
    assert_eq!(directive, DirectiveOutcome::WaitingForWake { position: 1 });
    let report = site.harness.send_report(&by_person, "report-0097");
    assert!(
        matches!(
            report,
            ReportDelivery::Parent(SentReport {
                outcome: DirectiveOutcome::WaitingForWake { position: 1 },
                has_replaced: false
            })
        ),
        "{report:?}"
    );
    let woken = site
        .harness
        .client
        .ask("wake.start", json!({"agent_id": by_person}))
        .await;
    assert_eq!(woken["ok"], true, "{woken}");
    let scheduled = site
        .harness
        .client
        .ask(
            "schedule.save",
            json!({
                "name": "hourly",
                "text": "schedule-0097",
                "target_agent_id": by_schedule,
                "repeat": {"kind": "every_hours", "hours": 1},
                "on": true,
            }),
        )
        .await;
    let schedule = scheduled["result"]["schedule"]["id"].clone();
    site.harness
        .client
        .ask("schedule.run_now", json!({"schedule_id": schedule}))
        .await;
    wake_as_ceo(&mut site.harness, &records, &by_ceo).await;

    site.harness.wait_typed("Directed", "directive-0097").await;
    site.harness.wait_typed("Lead", "report-0097").await;
    site.harness.wait_typed("Schedule", "schedule-0097").await;
    for (name, agent) in [
        ("Directed", &by_directive),
        ("Lead", &lead),
        ("Schedule", &by_schedule),
        ("Person", &by_person),
        ("Ceo", &by_ceo),
    ] {
        site.assert_woken_in_the_new_folder(name, agent).await;
    }
    site.harness.stop().await;
}

/// The boss wakes `agent` from inside its own session (0088/FR-008).
async fn wake_as_ceo(harness: &mut Harness, records: &Path, agent: &str) {
    let root = harness.root.clone();
    let changed = harness
        .client
        .ask(
            "agent.update",
            json!({"agent_id": root, "command": "ceo-cli"}),
        )
        .await;
    assert_eq!(changed["ok"], true, "{changed}");
    harness.client.start(&root).await;
    let (credential, server_file) = credential_of(records, "ceo").await;
    let answer = call_helper(
        "agent.wake",
        &credential,
        &server_file,
        &json!({"agent_id": agent}),
    )
    .await;
    assert_eq!(answer["ok"], true, "{answer}");
}

#[tokio::test]
async fn change_0097_an_agent_that_ran_during_the_move_and_slept_later_is_woken_in_the_new_folder()
{
    let mut site = Box::pin(MovedProject::open()).await;
    let root = site.harness.root.clone();
    let lead = site.folder_agent("Lead", "claude", Role::Lead, &root).await;
    let member = site
        .folder_agent("Member", "claude", Role::Member, &lead)
        .await;
    site.harness.client.start(&member).await;
    site.harness
        .client
        .wait_for_status(&member, "waiting_for_input")
        .await;

    site.move_folder().await;
    assert_eq!(
        site.harness.client.status_of(&member).await,
        "waiting_for_input"
    );
    site.harness.client.dismiss_needs_you(&member).await;
    site.harness
        .client
        .set_setting("idle_sleep_minutes", IDLE_MINUTES)
        .await;
    site.harness.client.wait_for_status(&member, "asleep").await;
    site.harness
        .client
        .set_setting("idle_sleep_minutes", LONG_IDLE_MINUTES)
        .await;
    site.harness
        .send_directive(&lead, &member, "directive-0097");

    site.harness.wait_typed("Member", "directive-0097").await;
    site.assert_woken_in_the_new_folder("Member", &member).await;
    site.harness.stop().await;
}
