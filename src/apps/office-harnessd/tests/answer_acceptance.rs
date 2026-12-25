// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The acceptance of an answer from Needs you through a real server (0055,
//! T6): the refusals in the order of the contract, the accept with its record,
//! and the store failures after the checks. The agents never run: a status in
//! the store and a session key are all that an answer needs to be checked.

mod support;

use std::sync::Arc;
use std::time::Duration;

use agent_application::common::interfaces::SessionKeys;
use agent_domain::enums::AgentStatus;
use agent_infrastructure::persistence::SharedConnection;
use agent_presentation::agent_status_event;
use hierarchy_application::commands::place_agent::{PlaceAgentHandler, PlaceAgentRequest};
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_application::common::interfaces::HierarchyStore;
use hierarchy_domain::{EntryId, Role};
use hierarchy_infrastructure::persistence::repositories::hierarchy_repository::HierarchyRepository;
use hierarchy_infrastructure::services::agent_places::AgentPlaces;
use kernel::{AgentId, Timestamp};
use notification_application::commands::needs_you::NeedsYouClearReason;
use notification_application::common::interfaces::NeedsYouStore;
use notification_domain::{AnswerState, AttentionEvent, AttentionKind, ItemReport, NeedsYouItem};
use notification_infrastructure::persistence::NeedsYouRepository;
use notification_presentation::NeedsYouUseCases;
use office_harnessd::bootstrap::Services;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, error_text, wait_for};
use tokio::sync::broadcast::error::TryRecvError;

const ANSWER: &str = "needs_you.answer";
const SESSION: &str = "session-1";
const REPORT_TEXT: &str = "Use option A or B?";
const ANSWER_TEXT: &str = "use option B";
const REPORT_AT_MILLIS: i64 = 1_700_000_000_000;
const EVENT_AT_MILLIS: i64 = 1_700_000_100_000;
const TEXT_LIMIT: usize = 8_192;
const WIDE_LIMIT: &str = "100";
const QUEUE_LIMIT: usize = 20;
/// How long a blocked request is given to reach its lock before the test
/// changes what it checks.
const REQUEST_REACHES_LOCK: Duration = Duration::from_millis(300);
/// How soon a window must see a change of the item (0055 SC-004).
const SHOWN_WITHIN: Duration = Duration::from_secs(2);

const REASON_BLANK: &str = "the answer is blank";
const REASON_TOO_LONG: &str = "the answer has more than 8,192 characters";
const REASON_CONTROL: &str = "the answer holds a line break or another control character";
const REASON_GONE: &str = "the item is gone";
const REASON_NOT_ANSWERABLE: &str = "the item is no longer answerable";
const REASON_CHANGED: &str = "the item changed";
const REASON_OTHER_SESSION: &str = "the agent shows another session";
const REASON_ANSWER_WAITS: &str =
    "an answer waits for this agent; edit or withdraw it in the waiting list";
const REASON_TYPED_NOT_SENT: &str = "an answer was typed but not sent; open the terminal";
const COULD_NOT_KEEP: &str = "the office could not keep the answer";

/// An office with a client of the person and one agent with an item.
struct World {
    office: Office,
    client: Client,
    agent: String,
}

impl World {
    /// An agent of `status` in session `SESSION`, whose item holds a question
    /// report.
    async fn open(status: AgentStatus) -> Self {
        let world = Self::open_without_item(status).await;
        world.record_report("question");
        world
    }

    async fn open_without_item(status: AgentStatus) -> Self {
        let office = Box::pin(Office::open_with_options(
            FakeClis::new(),
            ServerOptions::default(),
        ))
        .await;
        let mut client = office.client().await;
        let agent = client.create_agent(&office, "Member", "claude", None).await;
        let world = Self {
            office,
            client,
            agent,
        };
        world.set_status(status);
        world
            .sessions()
            .stored(world.agent_id(), SESSION.to_owned());
        world
    }

    fn services(&self) -> &Services {
        &self.office.serving.office.services
    }

    fn handler(&self) -> &Arc<SendDirectiveHandler> {
        &self.services().hierarchy.send_directive
    }

    fn sessions(&self) -> &office_harnessd::bridges::CurrentSessions {
        &self.services().agent.current_sessions
    }

    fn agent_id(&self) -> AgentId {
        agent_id(&self.agent)
    }

    fn set_status(&self, status: AgentStatus) {
        self.services()
            .agents
            .update_status(self.agent_id(), status)
            .expect("status");
    }

    fn record_report(&self, kind: &str) {
        let report = ItemReport::new(
            kind.to_owned(),
            REPORT_TEXT.to_owned(),
            Timestamp::from_unix_millis(REPORT_AT_MILLIS),
        );
        self.services()
            .needs_you_bridge
            .record_report(self.agent_id(), report, None, || {});
    }

    fn record_bell(&self) {
        let bell = AttentionEvent {
            kind: AttentionKind::Bell,
            detail: None,
            at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
        };
        self.services()
            .needs_you_bridge
            .record(self.agent_id(), bell, None, || {});
    }

    fn item(&self) -> Option<NeedsYouItem> {
        self.services()
            .needs_you_bridge
            .list()
            .expect("list")
            .into_iter()
            .find(|item| item.agent_id == self.agent_id())
    }

    /// The fields of a Send that shows the item as it is now.
    fn shown(&self, text: &str) -> Value {
        let item = self.item().expect("the agent has an item");
        json!({
            "agent_id": self.agent,
            "text": text,
            "report_id": item.report.map(|report| report.id),
            "event_id": item.latest_id,
        })
    }

    async fn answer(&mut self, text: &str) -> Value {
        let fields = self.shown(text);
        self.client.ask(ANSWER, fields).await
    }

    /// Sends and expects the refusal `reason` as the wire error `refused`;
    /// checks that nothing waits and one refusal was recorded.
    async fn assert_refused(&mut self, fields: Value, reason: &str) {
        let record = format!("answer refused: {reason}");
        let before = self.count_records(&record).await;
        let answer = self.client.ask(ANSWER, fields).await;
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(error_text(&answer), ("refused", reason), "{answer}");
        assert_eq!(self.waiting(), 0, "nothing waits after a refusal");
        assert_eq!(self.count_records(&record).await, before + 1);
    }

    async fn count_records(&mut self, detail: &str) -> usize {
        let records = self.records().await;
        records.iter().filter(|record| *record == detail).count()
    }

    fn waiting(&self) -> usize {
        self.handler().waiting_count(self.agent_id())
    }

    /// The details of the answer records of the agent.
    async fn records(&mut self) -> Vec<String> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": self.agent}))
            .await;
        assert_eq!(answer["ok"], true, "{answer}");
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == "answer")
            .map(|entry| entry["detail"].as_str().expect("detail").to_owned())
            .collect()
    }

    /// Makes every insert or replace of `table`, or every delete when
    /// `event` says so, fail in the store.
    fn break_store(&self, table: &str, event: &str) {
        let database =
            rusqlite::Connection::open(self.office.serving.office.config.database_path())
                .expect("database");
        database
            .execute_batch(&format!(
                "CREATE TRIGGER broken_{table}_{event} BEFORE {event} ON {table} \
                 BEGIN SELECT RAISE(ABORT, 'disk is gone'); END;"
            ))
            .expect("trigger");
    }

    fn kept_rows(&self) -> i64 {
        let database =
            rusqlite::Connection::open(self.office.serving.office.config.database_path())
                .expect("database");
        database
            .query_row("SELECT COUNT(*) FROM hierarchy_kept_entries", [], |row| {
                row.get(0)
            })
            .expect("count")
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

    async fn stop(self) {
        Box::pin(self.office.serving.stop()).await;
    }

    /// The agent's item as `needs_you.list` shows it.
    async fn listed_item(&mut self) -> Option<Value> {
        let listed = self.client.ask("needs_you.list", json!({})).await;
        assert_eq!(listed["ok"], true, "{listed}");
        listed["result"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|item| item["agent_id"] == self.agent)
            .cloned()
    }

    /// Waits for a `needs_you.changed` whose item of this agent satisfies
    /// `matches`, within the time that a window may take to show a change
    /// (0055 SC-004).
    async fn changed_item_where(&mut self, matches: impl Fn(&Value) -> bool) -> Value {
        let agent = self.agent.clone();
        tokio::time::timeout(SHOWN_WITHIN, async {
            loop {
                let event = self.client.next_event("needs_you.changed").await;
                let item = event["items"]
                    .as_array()
                    .expect("items")
                    .iter()
                    .find(|item| item["agent_id"] == agent.as_str())
                    .cloned();
                if let Some(item) = item.filter(|item| matches(item)) {
                    return item;
                }
            }
        })
        .await
        .expect("the item shows the change within the time of a window")
    }

    /// The person withdraws the waiting answer in the waiting list.
    async fn withdraw_waiting_answer(&mut self) {
        let request = self.send_withdrawal().await;
        self.finish_withdrawal(request).await;
    }

    /// Sends the withdrawal without waiting for its answer, so a test can
    /// watch the events that it brings; `ask` skips the events that come
    /// before an answer.
    async fn send_withdrawal(&mut self) -> u32 {
        let listed = self
            .client
            .ask("directive.waiting.list", json!({"agent_id": self.agent}))
            .await;
        let entry = listed["result"]["entries"][0].clone();
        self.client
            .send(
                "directive.waiting.withdraw",
                json!({
                    "agent_id": self.agent,
                    "entry_id": entry["entry_id"],
                    "version": entry["version"],
                }),
            )
            .await
    }

    async fn finish_withdrawal(&mut self, request: u32) {
        let withdrawn = self.client.answer_of(request).await;
        assert_eq!(withdrawn["ok"], true, "{withdrawn}");
    }

    /// An agent of `status` whose item is a wait with no report.
    async fn open_waiting(status: AgentStatus) -> Self {
        let world = Self::open_without_item(status).await;
        let wait = AttentionEvent {
            kind: AttentionKind::WaitingForInput,
            detail: None,
            at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
        };
        world
            .services()
            .needs_you_bridge
            .record(world.agent_id(), wait, None, || {});
        world
    }

    /// What a status frame of a start or a turn does to the item.
    fn resumed(&self) {
        self.services()
            .needs_you_bridge
            .clear(self.agent_id(), NeedsYouClearReason::Resumed);
    }
}

/// Holds `StatusOrder` on another thread, as a start of a new task does, until
/// the sender is dropped. Waits until the lock is taken.
fn hold_status_order(world: &World) -> (std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let status_order = Arc::clone(&world.services().agent.status_order);
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (taken_sender, taken) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn(move || {
        let _held = status_order.lock().expect("status order");
        taken_sender.send(()).expect("taken");
        let _ = released.recv();
    });
    taken.recv().expect("lock taken");
    (release, holder)
}

fn agent_id(text: &str) -> AgentId {
    AgentId::from_uuid_text(text).expect("agent id")
}

fn long_text(characters: usize) -> String {
    "a".repeat(characters)
}

fn drain_alerts(
    alerts: &mut tokio::sync::broadcast::Receiver<office_harnessd::bootstrap::StorageAlert>,
) -> usize {
    let mut count = 0;
    loop {
        match alerts.try_recv() {
            Ok(_) | Err(TryRecvError::Lagged(_)) => count += 1,
            Err(TryRecvError::Empty | TryRecvError::Closed) => return count,
        }
    }
}

// The refusals, in the order of contracts section 2.

#[tokio::test]
async fn a_blank_answer_is_refused_and_nothing_waits() {
    let mut world = World::open(AgentStatus::Stopped).await;
    let fields = world.shown("   ");

    world.assert_refused(fields, REASON_BLANK).await;
    world.stop().await;
}

#[tokio::test]
async fn an_answer_of_8193_characters_is_refused_and_one_of_8192_is_accepted() {
    let mut world = World::open(AgentStatus::Working).await;
    let fields = world.shown(&long_text(TEXT_LIMIT + 1));
    world.assert_refused(fields, REASON_TOO_LONG).await;

    let answer = world.answer(&long_text(TEXT_LIMIT)).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(world.waiting(), 1);
    world.stop().await;
}

#[tokio::test]
async fn the_limit_counts_characters_not_bytes() {
    let mut world = World::open(AgentStatus::Working).await;

    let answer = world.answer(&"\u{e9}".repeat(TEXT_LIMIT)).await;

    assert_eq!(answer["ok"], true, "{answer}");
    world.stop().await;
}

#[tokio::test]
async fn an_answer_with_a_line_break_or_another_control_character_is_refused() {
    let mut world = World::open(AgentStatus::Working).await;
    for text in [
        "one\ntwo",
        "tab\there",
        "bell\u{7}",
        "del\u{7f}",
        "c1\u{85}",
    ] {
        let fields = world.shown(text);
        world.assert_refused(fields, REASON_CONTROL).await;
    }
    world.stop().await;
}

#[tokio::test]
async fn an_agent_without_an_item_is_refused_with_the_item_is_gone() {
    let mut world = World::open_without_item(AgentStatus::Working).await;
    let fields = json!({
        "agent_id": world.agent,
        "text": ANSWER_TEXT,
        "report_id": null,
        "event_id": "event",
    });

    world.assert_refused(fields, REASON_GONE).await;
    world.stop().await;
}

#[tokio::test]
async fn an_agent_that_does_not_exist_is_refused_with_the_item_is_gone() {
    let mut world = World::open(AgentStatus::Working).await;
    let fields = json!({
        "agent_id": AgentId::from_u128(77).to_string(),
        "text": ANSWER_TEXT,
        "report_id": null,
        "event_id": "event",
    });

    let answer = world.client.ask(ANSWER, fields).await;

    assert_eq!(error_text(&answer), ("refused", REASON_GONE), "{answer}");
    world.stop().await;
}

#[tokio::test]
async fn an_agent_that_cannot_take_input_is_refused_with_its_status() {
    for (status, word) in [
        (AgentStatus::Stopped, "stopped"),
        (AgentStatus::Interrupted, "interrupted"),
        (AgentStatus::Exited, "exited"),
        (AgentStatus::Failed, "failed"),
    ] {
        let mut world = World::open(AgentStatus::Working).await;
        world.set_status(status);
        let fields = world.shown(ANSWER_TEXT);

        world
            .assert_refused(fields, &format!("the agent is {word}"))
            .await;
        world.stop().await;
    }
}

#[tokio::test]
async fn an_item_that_is_not_a_report_or_a_wait_is_refused_as_no_longer_answerable() {
    let mut world = World::open_without_item(AgentStatus::Working).await;
    world.record_bell();
    let fields = world.shown(ANSWER_TEXT);

    world.assert_refused(fields, REASON_NOT_ANSWERABLE).await;
    world.stop().await;
}

#[tokio::test]
async fn an_item_that_changed_since_the_list_is_refused_with_the_item_changed() {
    let mut world = World::open(AgentStatus::Working).await;
    let shown = world.shown(ANSWER_TEXT);
    world.record_report("blocked");

    world.assert_refused(shown, REASON_CHANGED).await;

    let mut other_event = world.shown(ANSWER_TEXT);
    other_event["event_id"] = json!("not-the-latest-event");
    world.assert_refused(other_event, REASON_CHANGED).await;
    let mut other_report = world.shown(ANSWER_TEXT);
    other_report["report_id"] = Value::Null;
    world.assert_refused(other_report, REASON_CHANGED).await;
    world.stop().await;
}

#[tokio::test]
async fn an_answer_to_another_session_or_with_no_known_session_is_refused() {
    let mut world = World::open(AgentStatus::Working).await;
    world
        .sessions()
        .stored(world.agent_id(), "session-2".to_owned());
    let fields = world.shown(ANSWER_TEXT);
    world
        .assert_refused(fields.clone(), REASON_OTHER_SESSION)
        .await;

    world.sessions().starting(world.agent_id(), false);
    world.assert_refused(fields, REASON_OTHER_SESSION).await;
    world.stop().await;
}

#[tokio::test]
async fn a_second_answer_is_refused_while_the_first_waits() {
    let mut world = World::open(AgentStatus::Working).await;
    let first = world.answer(ANSWER_TEXT).await;
    assert_eq!(first["ok"], true, "{first}");
    // The first answer changed the item, so the second shows its new state.
    let fields = world.shown("again");

    let before = world.records().await.len();
    let second = world.client.ask(ANSWER, fields).await;

    assert_eq!(
        error_text(&second),
        ("refused", REASON_ANSWER_WAITS),
        "{second}"
    );
    assert_eq!(world.waiting(), 1);
    assert_eq!(world.records().await.len(), before + 1);
    world.stop().await;
}

#[tokio::test]
async fn an_item_that_shows_an_answer_typed_but_not_sent_is_refused() {
    let mut world = World::open(AgentStatus::Working).await;
    let accepted = world.answer(ANSWER_TEXT).await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    // The delivery typed the answer and the outcome saved this state on the
    // item; the queue holds nothing of it any more.
    let mut item = world.item().expect("item");
    let entry = item.answer.as_ref().expect("answer").entry.clone();
    assert!(item.answer_unsubmitted(&entry, "the text did not show".to_owned()));
    world.save_item(&item);
    assert_eq!(
        world.handler().take_back_answer(
            world.agent_id(),
            EntryId::from_uuid_text(&entry).expect("entry id")
        ),
        Ok(())
    );
    let fields = world.shown("again");

    world.assert_refused(fields, REASON_TYPED_NOT_SENT).await;
    world.stop().await;
}

#[tokio::test]
async fn an_answer_that_waits_is_reported_before_an_item_that_shows_typed_but_not_sent() {
    let mut world = World::open(AgentStatus::Working).await;
    let accepted = world.answer(ANSWER_TEXT).await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    // The queue still holds the entry while the item already shows this
    // state, as it does between the outcome and the end of the typing.
    let mut item = world.item().expect("item");
    let entry = item.answer.as_ref().expect("answer").entry.clone();
    assert!(item.answer_unsubmitted(&entry, "the text did not show".to_owned()));
    world.save_item(&item);
    let fields = world.shown("again");

    let second = world.client.ask(ANSWER, fields).await;

    assert_eq!(
        error_text(&second),
        ("refused", REASON_ANSWER_WAITS),
        "{second}"
    );
    assert_eq!(world.waiting(), 1, "the first answer still waits");
    world.stop().await;
}

#[tokio::test]
async fn an_item_with_no_session_is_refused_when_no_session_is_known_either() {
    let mut world = World::open(AgentStatus::Working).await;
    let mut item = world.item().expect("item");
    if let Some(report) = item.report.as_mut() {
        report.session = None;
    }
    item.latest_session = None;
    world.save_item(&item);
    world.sessions().starting(world.agent_id(), false);
    let fields = world.shown(ANSWER_TEXT);

    world.assert_refused(fields, REASON_OTHER_SESSION).await;
    world.stop().await;
}

impl World {
    fn save_item(&self, item: &NeedsYouItem) {
        let connection =
            rusqlite::Connection::open(self.office.serving.office.config.database_path())
                .expect("database");
        let store = NeedsYouRepository::new(SharedConnection::new(connection).handle());
        store.save(item).expect("save");
    }
}

// The accept.

#[tokio::test]
async fn an_accepted_answer_waits_at_a_place_with_a_reason_and_sets_the_item_to_waits() {
    let mut world = World::open(AgentStatus::Working).await;

    let answer = world.answer(ANSWER_TEXT).await;

    assert_eq!(answer["ok"], true, "{answer}");
    let result = &answer["result"];
    assert_eq!(result["result"], "accepted", "{result}");
    assert_eq!(result["place"], 1, "{result}");
    assert_eq!(result["waits_for_wake"], false, "{result}");
    assert!(result["wait_reason"]["code"].is_string(), "{result}");
    assert_eq!(world.waiting(), 1);
    let item = world.item().expect("item");
    let kept = item.answer.expect("answer");
    assert_eq!(kept.state, AnswerState::Waits);
    assert_eq!(kept.quoted_kind.as_deref(), Some("question"));
    assert_eq!(
        kept.quoted_at,
        Some(Timestamp::from_unix_millis(REPORT_AT_MILLIS))
    );
    world.stop().await;
}

#[tokio::test]
async fn an_accepted_answer_gives_one_accepted_record_with_the_quoted_kind_and_time() {
    let mut world = World::open(AgentStatus::Working).await;

    world.answer(ANSWER_TEXT).await;

    let records = world.records().await;
    assert_eq!(records.len(), 1, "{records:?}");
    assert!(
        records[0].starts_with("answer accepted at place 1, to the question report of "),
        "{records:?}"
    );
    assert!(
        records[0].ends_with(&format!(": {ANSWER_TEXT}")),
        "{records:?}"
    );
    world.stop().await;
}

#[tokio::test]
async fn an_answer_to_a_wait_without_a_report_is_accepted_without_a_quote() {
    let mut world = World::open_without_item(AgentStatus::WaitingForInput).await;
    let wait = AttentionEvent {
        kind: AttentionKind::WaitingForInput,
        detail: None,
        at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
    };
    world
        .services()
        .needs_you_bridge
        .record(world.agent_id(), wait, None, || {});

    let answer = world.answer(ANSWER_TEXT).await;

    assert_eq!(answer["ok"], true, "{answer}");
    let records = world.records().await;
    assert_eq!(
        records,
        [format!("answer accepted at place 1: {ANSWER_TEXT}")]
    );
    world.stop().await;
}

#[tokio::test]
async fn a_send_moves_no_idle_since_moment_and_sets_no_person_input() {
    let mut world = World::open(AgentStatus::Working).await;
    let input = world.services().terminal.person_input.clone();
    assert!(input.had_no_typing(world.agent_id()));

    world.answer(ANSWER_TEXT).await;

    assert!(input.had_no_typing(world.agent_id()));
    assert_eq!(input.since_last_input(world.agent_id()), None);
    world.stop().await;
}

#[tokio::test]
async fn two_sends_at_once_give_one_accept_and_one_refusal_that_an_answer_waits() {
    let mut world = World::open(AgentStatus::Working).await;
    let fields = world.shown(ANSWER_TEXT);
    let mut second_client = world.office.client().await;

    let (first, second) = tokio::join!(
        world.client.ask(ANSWER, fields.clone()),
        second_client.ask(ANSWER, fields),
    );

    let answers = [first, second];
    let accepted = answers.iter().filter(|answer| answer["ok"] == true).count();
    assert_eq!(accepted, 1, "{answers:?}");
    let refused = answers
        .iter()
        .find(|answer| answer["ok"] == false)
        .expect("one refusal");
    assert_eq!(
        error_text(refused),
        ("refused", REASON_ANSWER_WAITS),
        "{refused}"
    );
    assert_eq!(world.waiting(), 1);
    world.stop().await;
}

#[tokio::test]
async fn a_send_that_races_a_new_task_start_is_checked_against_the_new_state() {
    let mut world = World::open(AgentStatus::Working).await;
    let fields = world.shown(ANSWER_TEXT);
    let (locked, hold_until_released) = hold_status_order(&world);

    let id = world.client.send(ANSWER, fields).await;
    tokio::time::sleep(REQUEST_REACHES_LOCK).await;
    world.sessions().starting(world.agent_id(), false);
    drop(locked);
    hold_until_released.join().expect("holder");
    let answer = world.client.answer_of(id).await;

    assert_eq!(
        error_text(&answer),
        ("refused", REASON_OTHER_SESSION),
        "{answer}"
    );
    assert_eq!(world.waiting(), 0);
    world.stop().await;
}

#[tokio::test]
async fn an_item_with_no_report_is_removed_at_a_start_and_its_send_is_refused_as_gone() {
    let mut world = World::open_without_item(AgentStatus::WaitingForInput).await;
    let wait = AttentionEvent {
        kind: AttentionKind::WaitingForInput,
        detail: None,
        at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
    };
    world
        .services()
        .needs_you_bridge
        .record(world.agent_id(), wait, None, || {});
    let fields = world.shown(ANSWER_TEXT);
    world.services().events.publish(&agent_status_event(
        world.agent_id(),
        AgentStatus::Starting,
        None,
    ));
    wait_for("the item to go", || world.item().is_none().then_some(())).await;

    world.assert_refused(fields, REASON_GONE).await;
    world.stop().await;
}

#[tokio::test]
async fn after_a_switch_to_another_task_session_a_send_from_an_item_with_a_report_is_refused() {
    let mut world = World::open(AgentStatus::Working).await;
    let fields = world.shown(ANSWER_TEXT);
    world
        .sessions()
        .stored(world.agent_id(), "task-session".to_owned());

    world.assert_refused(fields, REASON_OTHER_SESSION).await;
    world.stop().await;
}

#[tokio::test]
async fn nineteen_directives_and_an_answer_leave_room_for_a_directive() {
    let mut world = World::open(AgentStatus::Working).await;
    let lead = world
        .client
        .create_agent(&world.office, "Lead", "claude", None)
        .await;
    world.place(&lead, Role::Ceo, None);
    world.place(&world.agent.clone(), Role::Lead, Some(&lead));
    world
        .client
        .set_setting("limit_directives_per_agent", WIDE_LIMIT)
        .await;
    world
        .client
        .set_setting("limit_directives_per_target", WIDE_LIMIT)
        .await;
    for number in 0..QUEUE_LIMIT - 1 {
        world
            .handler()
            .handle(agent_id(&lead), world.agent_id(), &format!("task {number}"))
            .expect("directive accepted");
    }

    let answer = world.answer(ANSWER_TEXT).await;
    let directive = world
        .handler()
        .handle(agent_id(&lead), world.agent_id(), "one more");

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(answer["result"]["place"], QUEUE_LIMIT, "{answer}");
    assert!(directive.is_ok(), "{directive:?}");
    assert_eq!(world.waiting(), QUEUE_LIMIT + 1);
    world.stop().await;
}

// The store failures after the checks.

#[tokio::test]
async fn a_push_that_the_store_refuses_leaves_nothing_and_answers_internal_with_the_fixed_words() {
    let mut world = World::open(AgentStatus::Working).await;
    world.break_store("hierarchy_kept_entries", "INSERT");
    let mut alerts = world.services().storage_alerts.subscribe();

    let answer = world.answer(ANSWER_TEXT).await;

    assert_eq!(
        error_text(&answer),
        ("internal", COULD_NOT_KEEP),
        "{answer}"
    );
    assert_eq!(world.waiting(), 0);
    assert_eq!(world.kept_rows(), 0);
    assert!(world.item().expect("item").answer.is_none());
    assert_eq!(
        world.records().await,
        [format!("answer refused: {COULD_NOT_KEEP}")]
    );
    assert_eq!(drain_alerts(&mut alerts), 1);
    world.stop().await;
}

#[tokio::test]
async fn an_item_save_that_fails_after_the_push_takes_the_answer_back_and_answers_internal() {
    let mut world = World::open(AgentStatus::Working).await;
    world.break_store("notification_needs_you", "INSERT");
    let mut alerts = world.services().storage_alerts.subscribe();

    let answer = world.answer(ANSWER_TEXT).await;

    assert_eq!(
        error_text(&answer),
        ("internal", COULD_NOT_KEEP),
        "{answer}"
    );
    assert_eq!(world.waiting(), 0);
    assert_eq!(world.kept_rows(), 0);
    assert!(world.item().expect("item").answer.is_none());
    assert_eq!(
        world.records().await,
        [format!("answer refused: {COULD_NOT_KEEP}")]
    );
    assert_eq!(drain_alerts(&mut alerts), 1);
    world.stop().await;
}

// The item shows what became of the answer (0055 T7).

#[tokio::test]
async fn the_list_gives_each_item_an_answer_object_with_its_place_reason_and_quoted_report() {
    let mut world = World::open(AgentStatus::Working).await;
    let before = world.listed_item().await.expect("item");
    assert_eq!(before["answer"]["state"], "none");
    assert_eq!(before["answer"]["offered"], true);

    world.answer(ANSWER_TEXT).await;

    let item = world.listed_item().await.expect("item");
    let answer = &item["answer"];
    assert_eq!(answer["state"], "waits", "{item}");
    assert_eq!(answer["offered"], true, "{item}");
    assert_eq!(answer["place"], 1, "{item}");
    assert!(answer["wait_reason"]["code"].is_string(), "{item}");
    assert_eq!(answer["waits_for_wake"], false, "{item}");
    assert_eq!(answer["wake_result"], Value::Null, "{item}");
    assert_eq!(
        answer["quoted"],
        json!({ "kind": "question", "at": REPORT_AT_MILLIS }),
        "{item}"
    );
    assert!(item["event_id"].is_string(), "{item}");
    assert!(item["report"]["id"].is_string(), "{item}");
    world.stop().await;
}

#[tokio::test]
async fn the_changed_event_and_the_dismiss_answer_carry_the_answer_object() {
    let mut world = World::open(AgentStatus::Working).await;

    let fields = world.shown(ANSWER_TEXT);
    let request = world.client.send(ANSWER, fields).await;

    let shown = world
        .changed_item_where(|item| item["answer"]["state"] == "waits")
        .await;
    let accepted = world.client.answer_of(request).await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    assert_eq!(shown["answer"]["place"], 1, "{shown}");
    let other = AgentId::generate();
    let bell = AttentionEvent {
        kind: AttentionKind::Bell,
        detail: None,
        at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
    };
    world
        .services()
        .needs_you_bridge
        .record(other, bell, None, || {});
    let dismissed = world
        .client
        .ask("needs_you.dismiss", json!({"agent_id": other.to_string()}))
        .await;
    assert_eq!(dismissed["ok"], true, "{dismissed}");
    let left = &dismissed["result"]["items"][0];
    assert_eq!(left["agent_id"], world.agent.as_str());
    assert_eq!(left["answer"]["state"], "waits", "{dismissed}");
    world.stop().await;
}

#[tokio::test]
async fn a_status_change_of_an_agent_with_a_waiting_answer_republishes_its_reason_with_the_status()
{
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    world.set_status(AgentStatus::Starting);

    let shown = world
        .changed_item_where(|item| item["answer"]["wait_reason"]["code"] == "not_running")
        .await;
    assert_eq!(
        shown["answer"]["wait_reason"]["status"], "starting",
        "{shown}"
    );
    assert_eq!(shown["answer"]["state"], "waits");
    world.stop().await;
}

#[tokio::test]
async fn the_item_republishes_its_new_place_when_an_entry_ahead_leaves() {
    let mut world = World::open(AgentStatus::Working).await;
    let lead = world
        .client
        .create_agent(&world.office, "Lead", "claude", None)
        .await;
    world.place(&lead, Role::Ceo, None);
    world.place(&world.agent.clone(), Role::Lead, Some(&lead));
    world
        .handler()
        .handle(agent_id(&lead), world.agent_id(), "task ahead")
        .expect("directive accepted");
    world.answer(ANSWER_TEXT).await;
    let behind = world
        .changed_item_where(|item| item["answer"]["place"] == 2)
        .await;
    assert_eq!(behind["answer"]["state"], "waits", "{behind}");

    let request = world.send_withdrawal().await;
    world.finish_withdrawal(request).await;

    let ahead = world
        .changed_item_where(|item| item["answer"]["place"] == 1)
        .await;
    assert_eq!(ahead["answer"]["state"], "waits", "{ahead}");
    world.stop().await;
}

#[tokio::test]
async fn a_session_change_republishes_an_item_without_an_answer_with_no_offer() {
    let mut world = World::open(AgentStatus::Working).await;

    world
        .sessions()
        .stored(world.agent_id(), "session-2".to_owned());

    let shown = world
        .changed_item_where(|item| item["answer"]["offered"] == false)
        .await;
    assert_eq!(shown["answer"]["state"], "none", "{shown}");
    world.stop().await;
}

#[tokio::test]
async fn a_new_session_withdraws_the_answer_and_the_item_shows_it_not_delivered_with_its_text() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    world
        .sessions()
        .stored(world.agent_id(), "session-2".to_owned());

    let shown = world
        .changed_item_where(|item| item["answer"]["state"] == "not_delivered")
        .await;
    let answer = &shown["answer"];
    assert_eq!(answer["reason"], "the agent started a new session");
    assert_eq!(answer["undelivered_text"], ANSWER_TEXT);
    assert_eq!(answer["offered"], false, "the item is of another session");
    assert_eq!(world.waiting(), 0);
    world.stop().await;
}

#[tokio::test]
async fn an_item_with_no_report_keeps_its_undelivered_answer_when_the_start_frame_comes_first() {
    let mut world = World::open_waiting(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    world.resumed();
    assert_eq!(
        world.item().and_then(|item| item.answer).map(|a| a.state),
        Some(AnswerState::Waits)
    );
    world.sessions().starting(world.agent_id(), false);
    world
        .changed_item_where(|item| item["answer"]["state"] == "not_delivered")
        .await;
    world.resumed();
    world.resumed();

    let item = world.listed_item().await.expect("the item stays");
    assert_eq!(item["answer"]["state"], "not_delivered");
    assert_eq!(item["answer"]["undelivered_text"], ANSWER_TEXT);
    world.stop().await;
}

#[tokio::test]
async fn an_item_with_no_report_keeps_its_undelivered_answer_when_the_withdrawal_comes_first() {
    let mut world = World::open_waiting(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    world.sessions().starting(world.agent_id(), false);
    world
        .changed_item_where(|item| item["answer"]["state"] == "not_delivered")
        .await;
    world.resumed();
    world.resumed();

    let item = world.listed_item().await.expect("the item stays");
    assert_eq!(item["answer"]["state"], "not_delivered");
    assert_eq!(item["answer"]["undelivered_text"], ANSWER_TEXT);
    world.stop().await;
}

#[tokio::test]
async fn a_withdrawal_in_the_waiting_list_shows_not_delivered_with_the_text_and_one_record() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    let request = world.send_withdrawal().await;

    let shown = world
        .changed_item_where(|item| item["answer"]["state"] == "not_delivered")
        .await;
    world.finish_withdrawal(request).await;
    assert_eq!(shown["answer"]["reason"], "withdrawn by the person");
    assert_eq!(shown["answer"]["undelivered_text"], ANSWER_TEXT);
    assert_eq!(world.waiting(), 0);
    let records = world.records().await;
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(
        records[1],
        format!("answer withdrawn: withdrawn by the person: {ANSWER_TEXT}")
    );
    world.stop().await;
}

#[tokio::test]
async fn the_answer_of_a_dismissed_item_still_waits_and_its_result_changes_no_later_item() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;
    let agent = world.agent.clone();
    world.client.dismiss_needs_you(&agent).await;
    assert_eq!(world.item(), None);
    assert_eq!(world.waiting(), 1, "the answer still waits");
    world.record_report("done");

    world.withdraw_waiting_answer().await;

    let later = world.item().expect("the later item");
    assert_eq!(later.answer, None);
    assert_eq!(world.waiting(), 0);
    world.stop().await;
}

#[tokio::test]
async fn a_terminal_open_keeps_a_question_whose_answer_waits() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    let read = world
        .client
        .ask("notification.read_agent", json!({"agent_id": world.agent}))
        .await;

    assert_eq!(read["ok"], true, "{read}");
    let item = world.item().expect("an open answers no question");
    assert!(item.answer.is_some(), "{item:?}");
    assert_eq!(world.waiting(), 1);
    world.stop().await;
}

#[tokio::test]
async fn a_stop_removes_an_item_whose_answer_waits() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;

    world
        .services()
        .needs_you_bridge
        .clear(world.agent_id(), NeedsYouClearReason::Stopped);

    assert_eq!(world.item(), None);
    world.stop().await;
}

#[tokio::test]
async fn a_hold_release_and_a_resume_leave_an_item_whose_answer_waits() {
    let mut world = World::open_waiting(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;
    let hold = AttentionEvent {
        kind: AttentionKind::AutoHold,
        detail: None,
        at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
    };
    world
        .services()
        .needs_you_bridge
        .record(world.agent_id(), hold, None, || {});

    world.resumed();
    world
        .services()
        .needs_you_bridge
        .clear(world.agent_id(), NeedsYouClearReason::HoldReleased);

    let item = world.item().expect("the item stays");
    assert_eq!(
        item.answer.map(|answer| answer.state),
        Some(AnswerState::Waits)
    );
    world.stop().await;
}

#[tokio::test]
async fn an_item_whose_answer_waits_goes_with_the_archive_and_the_deletion_of_its_agent() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;
    world.set_status(AgentStatus::Stopped);

    let archived = world.client.archive(&world.agent).await;

    assert_eq!(archived["ok"], true, "{archived}");
    assert_eq!(world.item(), None, "the archive takes the item");
    let deleted = world
        .client
        .ask("agent.delete", json!({"agent_id": world.agent}))
        .await;
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(world.item(), None);
    world.stop().await;
}

#[tokio::test]
async fn an_item_whose_agent_exited_keeps_its_undelivered_answer_and_offers_none() {
    let mut world = World::open(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;
    world.withdraw_waiting_answer().await;
    let exited = AttentionEvent {
        kind: AttentionKind::Exited,
        detail: None,
        at: Timestamp::from_unix_millis(EVENT_AT_MILLIS),
    };
    world
        .services()
        .needs_you_bridge
        .record(world.agent_id(), exited, None, || {});

    let item = world.listed_item().await.expect("the item stays");

    assert_eq!(item["answer"]["state"], "not_delivered");
    assert_eq!(item["answer"]["offered"], false);
    world.stop().await;
}

#[tokio::test]
async fn an_item_that_shows_answer_not_delivered_stays_while_the_agent_keeps_working() {
    let mut world = World::open_waiting(AgentStatus::Working).await;
    world.answer(ANSWER_TEXT).await;
    world.withdraw_waiting_answer().await;

    world.resumed();
    world.set_status(AgentStatus::Working);
    world.resumed();

    let item = world.item().expect("the item stays");
    assert_eq!(
        item.answer.map(|answer| answer.state),
        Some(AnswerState::NotDelivered)
    );
    world.stop().await;
}

#[tokio::test]
async fn an_item_save_failure_whose_take_back_also_fails_is_accepted_with_one_alert() {
    let mut world = World::open(AgentStatus::Working).await;
    world.break_store("notification_needs_you", "INSERT");
    world.break_store("hierarchy_kept_entries", "DELETE");
    let mut alerts = world.services().storage_alerts.subscribe();

    let answer = world.answer(ANSWER_TEXT).await;

    assert_eq!(answer["ok"], true, "{answer}");
    assert_eq!(world.waiting(), 1, "the answer stays and is typed once");
    assert_eq!(world.kept_rows(), 1);
    assert!(world.item().expect("item").answer.is_none());
    let records = world.records().await;
    assert_eq!(records.len(), 1, "{records:?}");
    assert!(
        records[0].starts_with("answer accepted at place 1"),
        "{records:?}"
    );
    assert_eq!(drain_alerts(&mut alerts), 1);
    world.stop().await;
}
