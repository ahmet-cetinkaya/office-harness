// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The waiting list of an agent through a real server (0058, plan T5): the
//! three person requests, their refusals, and the change event. Targets that
//! only need a status stand on a status written to the store; the ones whose
//! typed bytes matter run a fake CLI.

mod support;

use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::SessionKeys;
use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::SharedConnection;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::{
    AnswerEntry, AnswerItemState, QuotedAnswer, SendDirectiveHandler, TaskRequest,
};
use hierarchy_application::commands::send_report::Report;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{ReportKind, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::{Actor, AgentId, Timestamp};
use office_harnessd::bootstrap::{self, Services};
use office_harnessd::bridges::spawn_waiting_list_watch;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::{CliShape, FakeClis};
use support::office_client::{Client, Office, error_text, wait_for};
use tokio::time::{sleep, timeout};

/// The real server binary that the fake CLIs run as the helper.
const HELPER: &str = env!("CARGO_BIN_EXE_office-harnessd");

const LIST: &str = "directive.waiting.list";
const WITHDRAW: &str = "directive.waiting.withdraw";
const EDIT: &str = "directive.waiting.edit";
const CHANGED_EVENT: &str = "directive.waiting.changed";

/// How soon a window must see a change (spec SC-001).
const SEEN_WITHIN: Duration = Duration::from_secs(2);
/// More than one pass of the watch, so the events of the setup are over.
const WATCH_QUIET: Duration = Duration::from_millis(700);
const POLL: Duration = Duration::from_millis(25);
const WAIT_LIMIT: Duration = Duration::from_secs(45);
/// How long a test watches a terminal to see that nothing more arrives.
const NOTHING_MORE_WAIT: Duration = Duration::from_millis(1500);
/// A short typing pause for the test office, so a hold ends in seconds.
const SHORT_TYPING_PAUSE: Duration = Duration::from_secs(1);
/// A quiet period long enough that a test acts between two steps of a task
/// delivery, however slow the runner is.
const SLOW_QUIET_PERIOD_MS: u64 = 2500;
const SCHEDULE_TICK: Duration = Duration::from_millis(50);
/// The rate limit of directives to one target that SC-001 sets (0007 A3).
const TARGET_LIMIT: &str = "10";
const WIDE_LIMIT: &str = "100";
const LEAD_LIFETIME_SECONDS: u32 = 600;
/// A person's draft "p" and Enter, as `terminal.input` takes them in base64.
const PERSON_LINE: &str = "eA0=";
const PERSON_DRAFT: &str = "cA==";
const PERSON_ENTER: &str = "DQ==";

fn options() -> ServerOptions {
    ServerOptions {
        schedule_tick: SCHEDULE_TICK,
        person_typing_pause: SHORT_TYPING_PAUSE,
        ..ServerOptions::default()
    }
}

/// An office with a client of the person.
struct World {
    office: Office,
    client: Client,
    /// Reads the events and asks nothing. `client` reads past each event that
    /// comes before the answer to its request, so it can miss the event that
    /// the request caused.
    window: Client,
}

impl World {
    /// Boxed, because the world is large and the lint for large futures
    /// would otherwise ask for a box at each call.
    fn open() -> Pin<Box<dyn Future<Output = Self>>> {
        Box::pin(Self::open_with(FakeClis::new(), options(), None))
    }

    async fn open_with(
        clis: FakeClis,
        options: ServerOptions,
        quiet_period_ms: Option<u64>,
    ) -> Self {
        let office = match quiet_period_ms {
            Some(quiet) => {
                Box::pin(Office::open_with_options_and_quiet_period(
                    clis, options, quiet,
                ))
                .await
            }
            None => Box::pin(Office::open_with_options(clis, options)).await,
        };
        let client = office.client().await;
        let window = office.client().await;
        Self {
            office,
            client,
            window,
        }
    }

    fn services(&self) -> &Services {
        &self.office.serving.office.services
    }

    fn handler(&self) -> &Arc<SendDirectiveHandler> {
        &self.services().hierarchy.send_directive
    }

    /// The flag file that frees the busy fake CLIs.
    fn flag(&self) -> PathBuf {
        self.office.records_path().join("go")
    }

    fn release_busy_clis(&self) {
        fs::write(self.flag(), "").expect("flag");
    }

    /// What the fake CLI of `name` was typed.
    fn typed(&self, name: &str) -> String {
        fs::read_to_string(self.office.records_path().join(format!("typed-{name}")))
            .unwrap_or_default()
    }

    /// An agent that is never started: a status in the store is all it has.
    async fn stored_agent(&mut self, name: &str, status: AgentStatus) -> String {
        let id = self
            .client
            .create_agent(&self.office, name, "claude", None)
            .await;
        self.set_status(&id, status);
        id
    }

    fn set_status(&self, agent: &str, status: AgentStatus) {
        self.services()
            .agents
            .update_status(agent_id(agent), status)
            .expect("status");
    }

    /// An agent that works on a turn until the flag exists, then keeps what
    /// it is typed in `typed-<name>`.
    async fn busy_agent(&mut self, name: &str) -> String {
        let records = self.office.records_path().display().to_string();
        let flag = self.flag().display().to_string();
        let body = format!(
            "while [ ! -e {flag} ]; do n=$((n+1)); echo tick $n; sleep 0.1; done\necho ready\nstty raw echo\ncat >> {records}/typed-{name}"
        );
        let command = format!("cli-{name}");
        self.office.clis.add(&command, &body);
        let agent = self
            .client
            .create_agent(&self.office, name, &command, None)
            .await;
        self.client.start(&agent).await;
        self.client.wait_for_status(&agent, "working").await;
        agent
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

    /// A lead over one stored member, both placed.
    async fn lead_and_stored_member(&mut self) -> (String, String) {
        let lead = self.stored_agent("Lead", AgentStatus::Stopped).await;
        let member = self.stored_agent("Member", AgentStatus::Working).await;
        self.place(&lead, Role::Ceo, None);
        self.place(&member, Role::Lead, Some(&lead));
        self.client
            .set_setting("limit_directives_per_agent", WIDE_LIMIT)
            .await;
        self.client
            .set_setting("limit_directives_per_target", WIDE_LIMIT)
            .await;
        (lead, member)
    }

    fn send(&self, lead: &str, member: &str, text: &str) {
        self.handler()
            .handle(agent_id(lead), agent_id(member), text)
            .expect("the directive is accepted");
    }

    async fn list(&mut self, agent: &str) -> Value {
        let answer = self.client.ask(LIST, json!({"agent_id": agent})).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    async fn withdraw(&mut self, agent: &str, entry: &Value) -> Value {
        self.act(WITHDRAW, agent, entry, json!({})).await
    }

    async fn edit(&mut self, agent: &str, entry: &Value, text: &str) -> Value {
        self.act(EDIT, agent, entry, json!({"text": text})).await
    }

    async fn act(&mut self, kind: &str, agent: &str, entry: &Value, extra: Value) -> Value {
        let mut fields = json!({
            "agent_id": agent,
            "entry_id": entry["entry_id"],
            "version": entry["version"],
        });
        for (key, value) in extra.as_object().expect("fields") {
            fields[key] = value.clone();
        }
        let answer = self.client.ask(kind, fields).await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"].clone()
    }

    async fn actions_of(&mut self, agent: &str, action: &str) -> Vec<Value> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": agent}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        let mut entries = answer["result"].as_array().expect("entries").clone();
        entries.retain(|entry| entry["action"] == action);
        entries
    }

    /// Reads the change events until none came for a while, so the status
    /// hook and the watch pass of the setup are over and an event read later
    /// was caused by the next change, not buffered before it.
    async fn quiet(&mut self) {
        while timeout(WATCH_QUIET, self.window.next_event(CHANGED_EVENT))
            .await
            .is_ok()
        {}
    }

    /// Waits for the change event of `agent`. The unit tests of the watch hold
    /// the two seconds of SC-001; a clock here would measure the machine.
    async fn changed(&mut self, agent: &str) {
        timeout(WAIT_LIMIT, async {
            loop {
                let event = self.window.next_event(CHANGED_EVENT).await;
                if event["agent_id"] == agent {
                    return;
                }
            }
        })
        .await
        .expect("the change event came");
    }

    fn stop(self) -> Pin<Box<dyn Future<Output = ()>>> {
        Box::pin(async move {
            self.office.serving.stop().await;
        })
    }
}

fn agent_id(text: &str) -> AgentId {
    AgentId::from_uuid_text(text).expect("agent id")
}

fn entries(list: &Value) -> &Vec<Value> {
    list["entries"].as_array().expect("entries")
}

fn texts(list: &Value) -> Vec<&str> {
    entries(list)
        .iter()
        .map(|entry| entry["text"].as_str().expect("text"))
        .collect()
}

// SC-001 and SC-002: twenty entries of five kinds across targets.

/// The entries that SC-001 sets up and the agents that hold them.
struct Twenty {
    lead: String,
    member: String,
    reporters: Vec<String>,
    ended_temps: Vec<String>,
    temps: Vec<String>,
    schedules: Vec<String>,
}

const KIND_COUNT: usize = 4;
const REPORT_KINDS: [ReportKind; KIND_COUNT] = [
    ReportKind::Done,
    ReportKind::Question,
    ReportKind::Blocked,
    ReportKind::Info,
];

impl World {
    /// 4 directives and 4 scheduled directives wait for the member, 4 reports
    /// and 4 end notices wait for the lead, and 4 temps each hold their
    /// objective. Both the member and the lead work on a turn.
    async fn queue_twenty(&mut self) -> Twenty {
        self.client
            .set_setting("limit_directives_per_target", TARGET_LIMIT)
            .await;
        self.client
            .set_setting("limit_directives_per_agent", WIDE_LIMIT)
            .await;
        let lead = self.busy_agent("Lead").await;
        let member = self.busy_agent("Member").await;
        self.place(&lead, Role::Ceo, None);
        self.place(&member, Role::Lead, Some(&lead));
        let mut twenty = Twenty {
            lead,
            member,
            reporters: Vec::new(),
            ended_temps: Vec::new(),
            temps: Vec::new(),
            schedules: Vec::new(),
        };
        for number in 0..KIND_COUNT {
            self.queue_kinds_of(&mut twenty, number).await;
        }
        twenty
    }

    /// The `number`th entry of each of the five kinds.
    async fn queue_kinds_of(&mut self, twenty: &mut Twenty, number: usize) {
        let handler = Arc::clone(self.handler());
        let lead = agent_id(&twenty.lead);
        self.send(&twenty.lead, &twenty.member, &format!("directive-{number}"));

        let schedule = self.schedule_of(&twenty.member, number).await;
        twenty.schedules.push(schedule);

        let reporter = self
            .stored_agent(&format!("Reporter{number}"), AgentStatus::Stopped)
            .await;
        self.place(&reporter, Role::Lead, Some(&twenty.lead));
        self.services()
            .hierarchy
            .send_report
            .handle(&Report {
                sender: agent_id(&reporter),
                kind: REPORT_KINDS[number],
                text: format!("report-{number}"),
                for_person: false,
                choices: Vec::new(),
                document: None,
            })
            .expect("the report is accepted");
        twenty.reporters.push(reporter);

        let ended = self
            .stored_agent(&format!("Ended{number}"), AgentStatus::Stopped)
            .await;
        assert!(handler.push_end_notice(agent_id(&ended), lead, &format!("ended-{number}")));
        twenty.ended_temps.push(ended);

        let temp = self
            .stored_agent(&format!("Temp{number}"), AgentStatus::Starting)
            .await;
        handler
            .queue_objective(agent_id(&temp), &format!("objective-{number}"), Actor::User)
            .expect("the objective is accepted");
        twenty.temps.push(temp);
    }

    /// A schedule for the target whose Run now waits behind the busy target.
    async fn schedule_of(&mut self, target: &str, number: usize) -> String {
        let saved = self
            .client
            .ask(
                "schedule.save",
                json!({
                    "name": format!("schedule-{number}"),
                    "text": format!("scheduled-{number}"),
                    "target_agent_id": target,
                    "repeat": {"kind": "every_hours", "hours": 24},
                    "on": true,
                }),
            )
            .await;
        assert_eq!(saved["ok"], true, "{saved}");
        let id = saved["result"]["schedule"]["id"]
            .as_str()
            .expect("id")
            .to_owned();
        let started = self
            .client
            .ask("schedule.run_now", json!({"schedule_id": id}))
            .await;
        assert_eq!(started["ok"], true, "{started}");
        self.wait_for_run(&id, "waiting").await;
        id
    }

    async fn wait_for_run(&mut self, schedule: &str, result: &str) -> Value {
        let deadline = Instant::now() + WAIT_LIMIT;
        loop {
            let history = self
                .client
                .ask("schedule.history", json!({"schedule_id": schedule}))
                .await;
            let runs = history["result"]["runs"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            if let Some(run) = runs.iter().find(|run| run["result"] == result) {
                return run.clone();
            }
            assert!(
                Instant::now() < deadline,
                "{schedule}: no {result}: {runs:?}"
            );
            sleep(POLL).await;
        }
    }
}

impl Twenty {
    /// Every target with entries, with the number of entries it must list.
    fn targets(&self) -> Vec<(&str, usize)> {
        let mut targets = vec![(self.member.as_str(), 8), (self.lead.as_str(), 8)];
        targets.extend(self.temps.iter().map(|temp| (temp.as_str(), 1)));
        targets
    }

    fn agents(&self) -> Vec<&String> {
        [&self.lead, &self.member]
            .into_iter()
            .chain(&self.reporters)
            .chain(&self.ended_temps)
            .chain(&self.temps)
            .collect()
    }
}

#[tokio::test]
async fn twenty_entries_of_five_kinds_show_in_their_lists_with_place_kind_sender_age_and_reason() {
    let mut world = World::open().await;
    let twenty = world.queue_twenty().await;
    let pushed = Instant::now();

    let mut shown = 0;
    for (target, count) in twenty.targets() {
        let list = world.list(target).await;
        assert_eq!(list["agent_id"], target);
        assert_eq!(entries(&list).len(), count, "{list}");
        shown += count;
        for (index, entry) in entries(&list).iter().enumerate() {
            assert_eq!(entry["place"], index + 1, "{entry}");
            assert!(entry["accepted_at"].as_i64().expect("time") > 0, "{entry}");
            assert_eq!(entry["being_typed"], false, "{entry}");
            let reason = &entry["reason"];
            if index > 0 {
                assert_eq!(
                    *reason,
                    json!({"code": "behind", "count": index}),
                    "{entry}"
                );
            }
        }
    }
    assert_eq!(shown, 20);
    assert!(pushed.elapsed() < SEEN_WITHIN, "read within 2 seconds");

    let member = world.list(&twenty.member).await;
    let kinds: Vec<_> = entries(&member)
        .iter()
        .map(|entry| entry["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds,
        [
            "directive",
            "scheduled_directive",
            "directive",
            "scheduled_directive",
            "directive",
            "scheduled_directive",
            "directive",
            "scheduled_directive"
        ]
    );
    let directive = &entries(&member)[0];
    assert_eq!(
        directive["sender"],
        json!({"kind": "agent", "id": twenty.lead, "name": "Lead"})
    );
    assert_eq!(directive["editable"], true);
    let scheduled = &entries(&member)[1];
    assert_eq!(scheduled["sender"]["kind"], "schedule");
    assert_eq!(scheduled["sender"]["name"], "schedule-0");

    let lead = world.list(&twenty.lead).await;
    let report = entries(&lead)
        .iter()
        .find(|entry| entry["kind"] == "report")
        .expect("a report");
    assert_eq!(report["report_kind"], "done");
    assert!(
        report["text"]
            .as_str()
            .expect("text")
            .starts_with("report-")
    );
    assert_eq!(report["editable"], false, "{report}");
    let notice = entries(&lead)
        .iter()
        .find(|entry| entry["kind"] == "end_notice")
        .expect("an end notice");
    assert_eq!(notice["editable"], false, "{notice}");

    let temp = world.list(&twenty.temps[0]).await;
    let objective = &entries(&temp)[0];
    assert_eq!(objective["kind"], "temp_objective");
    assert_eq!(
        objective["sender"],
        json!({"kind": "person", "id": null, "name": ""})
    );
    assert_eq!(
        objective["reason"],
        json!({"code": "not_running", "status": "starting"})
    );
    world.stop().await;
}

#[tokio::test]
async fn withdrawing_all_twenty_types_nothing_records_each_and_settles_four_runs_withdrawn() {
    let mut world = World::open().await;
    let twenty = world.queue_twenty().await;

    for (target, _) in twenty.targets() {
        let list = world.list(target).await;
        for entry in entries(&list) {
            let answer = world.withdraw(target, entry).await;
            assert_eq!(answer["withdrawn"], true, "{answer}");
        }
        let after = world.list(target).await;
        assert!(entries(&after).is_empty(), "{after}");
    }

    let mut recorded = 0;
    for agent in twenty.agents() {
        for entry in world.actions_of(agent, "entry_withdrawn").await {
            assert_eq!(entry["actor"], "user", "{entry}");
            let detail = entry["detail"].as_str().expect("detail");
            assert!(detail.starts_with("withdrawn by the person"), "{entry}");
            recorded += 1;
        }
    }
    // Directives and reports show for the sender and the target; the other
    // three kinds show for one agent each.
    assert_eq!(recorded, 4 * 2 + 4 + 4 * 2 + 4 + 4);
    for schedule in &twenty.schedules {
        let run = world.wait_for_run(schedule, "withdrawn").await;
        assert_eq!(run["reason"], "withdrawn by the person");
    }
    let notices = world.client.ask("notification.list", json!({})).await;
    let schedule_notices = notices["result"]
        .as_array()
        .expect("notifications")
        .iter()
        .filter(|notice| notice["event"] == "schedule")
        .count();
    assert_eq!(schedule_notices, 0);
    world.release_busy_clis();
    world
        .client
        .wait_for_status(&twenty.member, "waiting_for_input")
        .await;
    world
        .client
        .wait_for_status(&twenty.lead, "waiting_for_input")
        .await;
    sleep(NOTHING_MORE_WAIT).await;
    assert_eq!(world.typed("Member"), "");
    assert_eq!(world.typed("Lead"), "");
    world.stop().await;
}

// 0055/FR-006: an answer in the list, and the records of its withdraw and edit.

const QUOTED_AT_MILLIS: i64 = 1_700_000_000_000;

fn answer_entry() -> AnswerEntry {
    AnswerEntry {
        quoted: Some(QuotedAnswer {
            report_id: "report-1".to_owned(),
            kind: ReportKind::Question,
            at: Timestamp::from_unix_millis(QUOTED_AT_MILLIS),
            quote: "Use option A or B?".to_owned(),
        }),
        session: "session-1".to_owned(),
        item_state: AnswerItemState {
            report_id: Some("report-1".to_owned()),
            event_id: "event-1".to_owned(),
        },
    }
}

#[tokio::test]
async fn an_answer_is_listed_as_the_persons_editable_entry_and_its_edit_and_withdrawal_are_recorded()
 {
    let mut world = World::open().await;
    let (_lead, member) = world.lead_and_stored_member().await;
    // The stored agent has no session row, so the key that the answer
    // carries is set as a start would set it.
    world
        .services()
        .agent
        .current_sessions
        .stored(agent_id(&member), answer_entry().session);
    world
        .handler()
        .queue_answer(agent_id(&member), "use option B", answer_entry())
        .expect("accepted");

    let list = world.list(&member).await;

    let shown = &entries(&list)[0];
    assert_eq!(shown["kind"], "answer", "{shown}");
    assert_eq!(shown["report_kind"], "question", "{shown}");
    assert_eq!(shown["quoted_at"], QUOTED_AT_MILLIS, "{shown}");
    assert_eq!(
        shown["sender"],
        json!({ "kind": "person", "id": null, "name": "" })
    );
    assert_eq!(shown["editable"], true, "{shown}");
    assert_eq!(shown["text"], "use option B", "{shown}");

    let edited = world.edit(&member, shown, "use option C").await;
    assert_eq!(edited["edited"], true, "{edited}");
    let edits = world.actions_of(&member, "entry_edited").await;
    assert_eq!(edits.len(), 1, "{edits:?}");
    let detail = edits[0]["detail"].as_str().expect("detail");
    assert!(detail.contains("edited by the person: answer"), "{detail}");

    let list = world.list(&member).await;
    let withdrawn = world.withdraw(&member, &entries(&list)[0]).await;
    assert_eq!(withdrawn["withdrawn"], true, "{withdrawn}");
    let entry_records = world.actions_of(&member, "entry_withdrawn").await;
    assert!(entry_records.is_empty(), "{entry_records:?}");
    let answers = world.actions_of(&member, "answer").await;
    assert_eq!(answers.len(), 1, "{answers:?}");
    assert_eq!(answers[0]["actor"], "user", "{answers:?}");
    assert_eq!(
        answers[0]["detail"],
        "answer withdrawn: withdrawn by the person: use option C"
    );
    world.stop().await;
}

// 0055/FR-003, FR-004: the delivery of an answer.

const ANSWER_LINE_START: &str = "[answer from the person to your question report of ";
const ANSWER_LINE_END: &str = "\"Use option A or B?\"] use option B\r";
const RACE_ROUNDS: usize = 100;
const RACE_LIMIT: Duration = Duration::from_secs(60);

impl World {
    /// The key of the agent's conversation, once its session row is stored.
    async fn session_key_of(&self, agent: &str) -> String {
        wait_for("the session key of the agent", || {
            self.services()
                .agent
                .current_sessions
                .key_of(agent_id(agent))
        })
        .await
    }

    fn queue_answer_of_session(&self, agent: &str, session: &str) {
        let answer = AnswerEntry {
            session: session.to_owned(),
            ..answer_entry()
        };
        self.handler()
            .queue_answer(agent_id(agent), "use option B", answer)
            .expect("accepted");
    }

    async fn answer_details(&mut self, agent: &str) -> Vec<String> {
        self.actions_of(agent, "answer")
            .await
            .iter()
            .map(|record| record["detail"].as_str().expect("detail").to_owned())
            .collect()
    }
}

#[tokio::test]
async fn an_answer_is_typed_as_one_line_with_its_heading_and_reported_submitted_once() {
    let mut world = World::open().await;
    let member = world.busy_agent("Member").await;
    let session = world.session_key_of(&member).await;
    world.queue_answer_of_session(&member, &session);

    world.release_busy_clis();
    wait_for("the answer line to be typed", || {
        world.typed("Member").ends_with('\r').then_some(())
    })
    .await;

    let typed = world.typed("Member");
    assert!(typed.starts_with(ANSWER_LINE_START), "{typed:?}");
    assert!(typed.ends_with(ANSWER_LINE_END), "{typed:?}");
    assert_eq!(typed.matches('\r').count(), 1, "{typed:?}");
    wait_for("the submitted record", || {
        (world.handler().waiting_count(agent_id(&member)) == 0).then_some(())
    })
    .await;
    assert_eq!(world.answer_details(&member).await, ["answer submitted"]);
    world.stop().await;
}

#[tokio::test]
async fn an_answer_of_another_session_is_withdrawn_with_its_reason_and_nothing_is_typed() {
    let mut world = World::open().await;
    let member = world.busy_agent("Member").await;
    let session = world.session_key_of(&member).await;
    world.queue_answer_of_session(&member, &format!("not-{session}"));

    world.release_busy_clis();
    wait_for("the withdrawal", || {
        (world.handler().waiting_count(agent_id(&member)) == 0).then_some(())
    })
    .await;
    sleep(NOTHING_MORE_WAIT).await;

    assert_eq!(world.typed("Member"), "");
    assert_eq!(
        world.answer_details(&member).await,
        ["answer withdrawn: the agent started a new session: use option B"]
    );
    world.stop().await;
}

/// Changes the key of one agent while answers are accepted and delivery
/// rounds run: the session hook, an accept, and a round never deadlock, and
/// each accepted answer has exactly one record. It takes no `StatusOrder`.
#[tokio::test]
async fn session_changes_racing_acceptances_and_delivery_rounds_end_with_one_record_per_answer() {
    let mut world = World::open().await;
    let (_lead, member) = world.lead_and_stored_member().await;
    let handler = Arc::clone(world.handler());
    let sessions = Arc::clone(&world.services().agent.current_sessions);
    let agent = agent_id(&member);
    let accepted = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (finished, finish_events) = std::sync::mpsc::channel();

    let changer = {
        let (sessions, finished) = (Arc::clone(&sessions), finished.clone());
        std::thread::spawn(move || {
            for _ in 0..RACE_ROUNDS {
                sessions.stored(agent, "race-session".to_owned());
                sessions.starting(agent, false);
            }
            finished.send(()).expect("finish event");
        })
    };
    let acceptor = {
        let (handler, accepted, finished) = (
            Arc::clone(&handler),
            Arc::clone(&accepted),
            finished.clone(),
        );
        std::thread::spawn(move || {
            for _ in 0..RACE_ROUNDS {
                let answer = AnswerEntry {
                    session: "race-session".to_owned(),
                    ..answer_entry()
                };
                if handler.queue_answer(agent, "use option B", answer).is_ok() {
                    accepted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                }
            }
            finished.send(()).expect("finish event");
        })
    };
    let deliverer = {
        let handler = Arc::clone(&handler);
        std::thread::spawn(move || {
            for _ in 0..RACE_ROUNDS {
                handler.deliver_waiting();
            }
            finished.send(()).expect("finish event");
        })
    };
    for _ in 0..3 {
        finish_events
            .recv_timeout(RACE_LIMIT)
            .expect("a thread ended without a deadlock");
    }
    for thread in [changer, acceptor, deliverer] {
        thread.join().expect("thread");
    }
    handler.session_changed(agent);
    handler.deliver_waiting();

    assert_eq!(handler.waiting_count(agent), 0);
    let records = world.answer_details(&member).await;
    assert_eq!(
        records.len(),
        accepted.load(std::sync::atomic::Ordering::SeqCst),
        "{records:?}"
    );
    world.stop().await;
}

// SC-003: ten edits are typed with the new text only.

#[tokio::test]
async fn ten_edited_directives_are_typed_with_the_new_text_only_and_recorded_with_both() {
    let mut world = World::open().await;
    world
        .client
        .set_setting("limit_directives_per_agent", WIDE_LIMIT)
        .await;
    world
        .client
        .set_setting("limit_directives_per_target", WIDE_LIMIT)
        .await;
    let lead = world.stored_agent("Lead", AgentStatus::Stopped).await;
    world.place(&lead, Role::Ceo, None);
    let mut members = Vec::new();
    for number in 0..5 {
        let member = world.busy_agent(&format!("Member{number}")).await;
        world.place(&member, Role::Lead, Some(&lead));
        for round in 0..2 {
            world.send(&lead, &member, &format!("old-{number}-{round}"));
        }
        members.push(member);
    }

    for (number, member) in members.iter().enumerate() {
        let list = world.list(member).await;
        for (round, entry) in entries(&list).iter().enumerate() {
            let answer = world
                .edit(member, entry, &format!("new-{number}-{round}"))
                .await;
            assert_eq!(answer["edited"], true, "{answer}");
            assert_eq!(answer["version"], 2);
        }
    }
    world.release_busy_clis();

    for number in 0..5 {
        let expected = format!("new-{number}-0\rnew-{number}-1\r");
        let name = format!("Member{number}");
        wait_for("the edited text to be typed", || {
            (world.typed(&name) == expected).then_some(())
        })
        .await;
    }
    sleep(NOTHING_MORE_WAIT).await;
    for number in 0..5 {
        let expected = format!("new-{number}-0\rnew-{number}-1\r");
        assert_eq!(world.typed(&format!("Member{number}")), expected);
    }
    let mut edit_records = 0;
    for member in &members {
        for entry in world.actions_of(member, "entry_edited").await {
            let detail = entry["detail"].as_str().expect("detail");
            assert!(
                detail.contains("\"old-") && detail.contains("\"new-"),
                "{entry}"
            );
            edit_records += 1;
        }
    }
    assert_eq!(edit_records, 10);
    world.stop().await;
}

// SC-004: fifteen refused actions change no entry.

#[tokio::test]
async fn five_actions_on_entries_that_left_the_queue_are_refused_and_change_nothing() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.send(&lead, &member, "gone");
    world.send(&lead, &member, "stays");
    let list = world.list(&member).await;
    let gone = entries(&list)[0].clone();
    assert_eq!(world.withdraw(&member, &gone).await["withdrawn"], true);
    let before = world.list(&member).await;

    for _ in 0..3 {
        let answer = world.withdraw(&member, &gone).await;
        assert_eq!(answer["withdrawn"], false);
        assert_eq!(answer["refusal"], "left_queue", "{answer}");
        assert_eq!(answer["list"], before);
    }
    for _ in 0..2 {
        let answer = world.edit(&member, &gone, "too late").await;
        assert_eq!(answer["edited"], false);
        assert_eq!(answer["refusal"], "left_queue", "{answer}");
        assert_eq!(answer["rule"], Value::Null);
        assert_eq!(answer["list"], before);
    }
    assert_eq!(world.list(&member).await, before);
    world.stop().await;
}

#[tokio::test]
async fn five_actions_on_an_entry_that_a_second_window_changed_are_refused_and_change_nothing() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    for number in 0..5 {
        world.send(&lead, &member, &format!("first-{number}"));
    }
    let stale = world.list(&member).await;
    let mut second = world.office.client().await;
    for (number, entry) in entries(&stale).iter().enumerate() {
        let changed = second
            .ask(
                EDIT,
                json!({
                    "agent_id": member,
                    "entry_id": entry["entry_id"],
                    "version": entry["version"],
                    "text": format!("second-{number}"),
                }),
            )
            .await;
        assert_eq!(changed["result"]["edited"], true, "{changed}");
    }
    let before = world.list(&member).await;
    assert_eq!(
        texts(&before),
        ["second-0", "second-1", "second-2", "second-3", "second-4"]
    );

    for (index, entry) in entries(&stale).iter().enumerate() {
        let answer = if index < 3 {
            world.edit(&member, entry, "first window").await
        } else {
            world.withdraw(&member, entry).await
        };
        assert_eq!(answer["refusal"], "changed", "{answer}");
        assert_eq!(answer["list"], before);
    }
    assert_eq!(world.list(&member).await, before);
    world.stop().await;
}

#[tokio::test]
async fn five_actions_on_a_task_directive_between_its_steps_are_refused_as_typing_begun() {
    // The CLI keeps sessions, and the quiet period is long, so the test acts
    // between the two steps of the task delivery.
    let clis = FakeClis::new();
    let records = tempfile::tempdir().expect("records");
    clis.add_session_cli(CliShape::Claude, records.path());
    let mut world = World::open_with(clis, options(), Some(SLOW_QUIET_PERIOD_MS)).await;
    let lead = world.stored_agent("Lead", AgentStatus::Stopped).await;
    let member = world
        .client
        .create_agent(&world.office, "Member", CliShape::Claude.program(), None)
        .await;
    world.place(&lead, Role::Ceo, None);
    world.place(&member, Role::Lead, Some(&lead));
    world.client.start(&member).await;
    world
        .client
        .wait_for_status(&member, "waiting_for_input")
        .await;
    // The person's first line, so the task opens a run of its own.
    person_types(&mut world, &member, PERSON_LINE).await;
    wait_for("the person's line", || {
        typed_runs(records.path())
            .first()
            .is_some_and(|typed| typed.ends_with("x\r"))
            .then_some(())
    })
    .await;
    world
        .handler()
        .handle_task(
            agent_id(&lead),
            agent_id(&member),
            "fix the login form",
            &TaskRequest {
                name: Some("fix login".to_owned()),
                task_id: None,
            },
        )
        .expect("the task directive is accepted");
    wait_for("the task run to be ready", || {
        (typed_runs(records.path()).len() >= 2).then_some(())
    })
    .await;
    // A draft in the new run holds the submit, so the directive stays at the
    // head with its typing begun.
    person_types(&mut world, &member, PERSON_DRAFT).await;
    let held = wait_for_held_head(&mut world, &member).await;
    assert_eq!(held["kind"], "task_directive");
    assert_eq!(held["reason"], json!({"code": "being_typed"}));
    assert_eq!(held["editable"], false);
    let before = world.list(&member).await;

    for _ in 0..3 {
        let answer = world.withdraw(&member, &held).await;
        assert_eq!(answer["refusal"], "typing_begun", "{answer}");
        assert_eq!(answer["list"], before);
    }
    for _ in 0..2 {
        let answer = world.edit(&member, &held, "other text").await;
        assert_eq!(answer["refusal"], "typing_begun", "{answer}");
        assert_eq!(answer["list"], before);
    }
    person_types(&mut world, &member, PERSON_ENTER).await;
    wait_for("the task to be typed after the draft", || {
        typed_runs(records.path())
            .get(1)
            .is_some_and(|typed| typed == "p\rfix the login form\r")
            .then_some(())
    })
    .await;
    world.stop().await;
}

/// The bytes that each start of the member's fake CLI received, oldest first.
fn typed_runs(records: &Path) -> Vec<String> {
    let mut files: Vec<_> = fs::read_dir(records)
        .expect("records")
        .flatten()
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("typed-"))
        .map(|entry| {
            let modified = entry.metadata().and_then(|meta| meta.modified());
            (modified.expect("mtime"), entry.path())
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|(_, path)| fs::read_to_string(path).unwrap_or_default())
        .collect()
}

async fn person_types(world: &mut World, agent: &str, data: &str) {
    let typed = world
        .client
        .ask("terminal.input", json!({"agent_id": agent, "data": data}))
        .await;
    assert_eq!(typed["ok"], true, "{typed}");
}

/// The head of the list once its typing has begun.
async fn wait_for_held_head(world: &mut World, agent: &str) -> Value {
    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        let list = world.list(agent).await;
        if let Some(head) = entries(&list).first()
            && head["being_typed"] == true
        {
            return head.clone();
        }
        assert!(Instant::now() < deadline, "the typing never began: {list}");
        sleep(POLL).await;
    }
}

// SC-006: an agent may not read, withdraw, or edit a waiting entry.

#[tokio::test]
async fn ten_agent_requests_of_the_three_kinds_are_refused_recorded_and_change_nothing() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.send(&lead, &member, "waits");
    let before = world.list(&member).await;
    let entry = entries(&before)[0].clone();
    let records = world.office.records_path().to_path_buf();
    let folder = records.display();
    world.office.clis.add(
        "cli-agent-lead",
        &format!(
            "env > {folder}/env.part\nmv {folder}/env.part {folder}/env\nsleep {LEAD_LIFETIME_SECONDS}\n"
        ),
    );
    let started_lead = world
        .client
        .create_agent(&world.office, "Caller", "cli-agent-lead", None)
        .await;
    world.client.start(&started_lead).await;
    let (credential, server_file) = session_environment(&records).await;

    let requests = [
        (LIST, json!({"agent_id": member})),
        (LIST, json!({"agent_id": member})),
        (LIST, json!({"agent_id": member})),
        (LIST, json!({"agent_id": member})),
        (WITHDRAW, act_fields(&member, &entry)),
        (WITHDRAW, act_fields(&member, &entry)),
        (WITHDRAW, act_fields(&member, &entry)),
        (EDIT, edit_fields(&member, &entry)),
        (EDIT, edit_fields(&member, &entry)),
        (EDIT, edit_fields(&member, &entry)),
    ];
    for (kind, body) in &requests {
        let answer = call_as_session(&credential, &server_file, kind, body).await;
        assert_eq!(answer["ok"], false, "{kind}: {answer}");
    }

    let refusals = world.actions_of(&started_lead, "refused").await;
    assert_eq!(refusals.len(), requests.len(), "{refusals:?}");
    assert_eq!(world.list(&member).await, before);
    world.stop().await;
}

fn act_fields(agent: &str, entry: &Value) -> Value {
    json!({"agent_id": agent, "entry_id": entry["entry_id"], "version": entry["version"]})
}

fn edit_fields(agent: &str, entry: &Value) -> Value {
    let mut fields = act_fields(agent, entry);
    fields["text"] = json!("changed by an agent");
    fields
}

async fn session_environment(records: &Path) -> (String, String) {
    let env = wait_for("the session's environment", || {
        fs::read_to_string(records.join("env")).ok()
    })
    .await;
    let value = |name: &str| {
        env.lines()
            .find_map(|line| line.strip_prefix(&format!("{name}=")))
            .expect(name)
            .to_owned()
    };
    (
        value("OFFICE_HARNESS_AGENT_TOKEN"),
        value("OFFICE_HARNESS_SERVER_FILE"),
    )
}

/// Runs the helper with a live session's own credential, on a blocking
/// thread: waiting for it on the runtime thread would stop the server.
async fn call_as_session(credential: &str, server_file: &str, kind: &str, body: &Value) -> Value {
    let (credential, server_file, kind, body) = (
        credential.to_owned(),
        server_file.to_owned(),
        kind.to_owned(),
        body.to_string(),
    );
    let output = tokio::task::spawn_blocking(move || {
        Command::new(HELPER)
            .args(["agent-call", &kind, &body])
            .env("OFFICE_HARNESS_AGENT_TOKEN", credential)
            .env("OFFICE_HARNESS_SERVER_FILE", server_file)
            .output()
            .expect("helper")
    })
    .await
    .expect("helper task");
    serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json")
}

// The change event and the watch thread.

#[tokio::test]
async fn a_push_an_edit_and_a_withdraw_each_bring_the_change_event() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.quiet().await;

    world.send(&lead, &member, "first");
    world.changed(&member).await;
    world.quiet().await;

    let list = world.list(&member).await;
    let entry = entries(&list)[0].clone();
    assert_eq!(world.edit(&member, &entry, "second").await["edited"], true);
    world.changed(&member).await;
    assert_eq!(texts(&world.list(&member).await), ["second"]);
    world.quiet().await;

    let list = world.list(&member).await;
    let edited = entries(&list)[0].clone();
    assert_eq!(world.withdraw(&member, &edited).await["withdrawn"], true);
    world.changed(&member).await;
    let after = world.list(&member).await;
    assert!(entries(&after).is_empty(), "{after}");
    world.stop().await;
}

#[tokio::test]
async fn a_take_of_the_head_brings_the_change_event_and_an_empty_list() {
    let mut world = World::open().await;
    let lead = world.stored_agent("Lead", AgentStatus::Stopped).await;
    let member = world.busy_agent("Member").await;
    world.place(&lead, Role::Ceo, None);
    world.place(&member, Role::Lead, Some(&lead));
    world.send(&lead, &member, "taken");
    world.quiet().await;

    world.release_busy_clis();
    wait_for("the text to be typed", || {
        (world.typed("Member") == "taken\r").then_some(())
    })
    .await;

    let deadline = Instant::now() + WAIT_LIMIT;
    loop {
        world.changed(&member).await;
        if entries(&world.list(&member).await).is_empty() {
            break;
        }
        assert!(Instant::now() < deadline, "the list never emptied");
    }
    world.stop().await;
}

#[tokio::test]
async fn a_change_of_status_brings_the_change_event_with_the_new_reason() {
    let mut world = World::open().await;
    let temp = world.stored_agent("Temp", AgentStatus::Starting).await;
    world
        .handler()
        .queue_objective(agent_id(&temp), "objective", Actor::User)
        .expect("the objective is accepted");
    let list = world.list(&temp).await;
    assert_eq!(
        entries(&list)[0]["reason"],
        json!({"code": "not_running", "status": "starting"})
    );
    world.quiet().await;

    world.set_status(&temp, AgentStatus::Working);
    world.changed(&temp).await;
    let list = world.list(&temp).await;
    assert_eq!(
        entries(&list)[0]["reason"],
        json!({"code": "working_on_turn"})
    );
    world.quiet().await;

    // An interrupted agent has no session, so the delivery loop drains its
    // queue; the two writes follow each other at once, as a resume does, and
    // either way the list differs from the last one sent.
    world.set_status(&temp, AgentStatus::Interrupted);
    world.set_status(&temp, AgentStatus::Starting);
    world.changed(&temp).await;
    world.stop().await;
}

#[test]
fn the_watch_thread_ends_soon_after_the_handler_is_dropped() {
    let folder = tempfile::tempdir().expect("folder");
    let config = support::config_in(&folder);
    let log = bootstrap::open_log(&config).expect("log");
    let services = bootstrap::start(&config, &log).expect("start");
    let watch = spawn_waiting_list_watch(
        &services.hierarchy.send_directive,
        services.events.clone(),
        Vec::new(),
    );
    assert!(!watch.is_finished(), "it runs while the handler lives");

    drop(services);

    let deadline = Instant::now() + SEEN_WITHIN * 2;
    while !watch.is_finished() {
        assert!(Instant::now() < deadline, "the watch thread kept running");
        std::thread::sleep(POLL);
    }
    watch.join().expect("the watch thread ended");
}

// Errors.

#[tokio::test]
async fn a_status_that_cannot_be_read_gives_internal_with_the_list_could_not_be_read() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.send(&lead, &member, "waits");
    corrupt_statuses(&world);

    let answer = world.client.ask(LIST, json!({"agent_id": member})).await;

    assert_eq!(answer["ok"], false, "{answer}");
    let (code, message) = error_text(&answer);
    assert_eq!(code, "internal");
    assert!(
        message.starts_with("the waiting list could not be read: "),
        "{message}"
    );
    world.stop().await;
}

fn corrupt_statuses(world: &World) {
    let connection = rusqlite::Connection::open(world.office.serving.office.config.database_path())
        .expect("database");
    connection
        .execute("UPDATE agent_agents SET status = 'broken'", [])
        .expect("status");
}

#[tokio::test]
async fn a_withdraw_that_succeeds_while_the_fresh_list_cannot_be_read_answers_list_null() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.send(&lead, &member, "head");
    world.send(&lead, &member, "second");
    let list = world.list(&member).await;
    let entry = entries(&list)[1].clone();
    // The record of the withdrawal breaks the statuses, so the list that
    // follows it cannot read the reason of the head that remains.
    let connection = rusqlite::Connection::open(world.office.serving.office.config.database_path())
        .expect("database");
    connection
        .execute_batch(
            "CREATE TRIGGER break_statuses AFTER INSERT ON audit_actions \
             BEGIN UPDATE agent_agents SET status = 'broken'; END;",
        )
        .expect("trigger");

    let answer = world.withdraw(&member, &entry).await;

    assert_eq!(answer, json!({"withdrawn": true, "list": null}));
    world.stop().await;
}

#[tokio::test]
async fn a_malformed_request_is_invalid_and_an_unknown_agent_is_not_found_and_nothing_changes() {
    let mut world = World::open().await;
    let (lead, member) = world.lead_and_stored_member().await;
    world.send(&lead, &member, "waits");
    let before = world.list(&member).await;
    let entry = entries(&before)[0].clone();
    let stranger = AgentId::generate().to_string();
    let beyond_u32 = u64::from(u32::MAX) + 1;

    let invalid = [
        (
            WITHDRAW,
            json!({"agent_id": member, "entry_id": "not-a-uuid", "version": 1}),
        ),
        (
            WITHDRAW,
            json!({"agent_id": member, "entry_id": entry["entry_id"], "version": beyond_u32}),
        ),
        (
            WITHDRAW,
            json!({"agent_id": member, "entry_id": entry["entry_id"], "version": -1}),
        ),
        (
            EDIT,
            json!({"agent_id": member, "entry_id": "not-a-uuid", "version": 1, "text": "x"}),
        ),
        (
            EDIT,
            json!({"agent_id": member, "entry_id": entry["entry_id"], "version": beyond_u32, "text": "x"}),
        ),
        (
            EDIT,
            json!({"agent_id": member, "entry_id": entry["entry_id"], "version": 1}),
        ),
        (LIST, json!({"agent_id": "not-an-agent"})),
    ];
    for (kind, fields) in invalid {
        let answer = world.client.ask(kind, fields).await;
        assert_eq!(answer["ok"], false, "{kind}: {answer}");
        assert_eq!(error_text(&answer).0, "invalid", "{kind}: {answer}");
    }
    let unknown = [
        (LIST, json!({"agent_id": stranger})),
        (
            WITHDRAW,
            json!({"agent_id": stranger, "entry_id": entry["entry_id"], "version": 1}),
        ),
        (
            EDIT,
            json!({"agent_id": stranger, "entry_id": entry["entry_id"], "version": 1, "text": "x"}),
        ),
    ];
    for (kind, fields) in unknown {
        let answer = world.client.ask(kind, fields).await;
        assert_eq!(error_text(&answer).0, "not_found", "{kind}: {answer}");
    }

    assert_eq!(world.list(&member).await, before);
    world.stop().await;
}
