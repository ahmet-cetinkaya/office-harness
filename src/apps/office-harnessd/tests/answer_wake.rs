// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The wake of an answer to an asleep agent through a real server (0055, T8a,
//! D7): the answer waits for the wake, is typed after the session continued,
//! and goes back when the wake gives the agent a new session. The agents are
//! fake CLIs that sleep through an idle time and then take the typed line.

mod support;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use agent_application::common::interfaces::SleepGate;
use kernel::{AgentId, Timestamp};
use notification_domain::ItemReport;
use office_harnessd::server::ServerOptions;
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::office_client::{Client, Office, recording_body};

const ANSWER: &str = "needs_you.answer";
const ANSWER_TEXT: &str = "use option B";
const REPORT_TEXT: &str = "Use option A or B?";
const REPORT_AT_MILLIS: i64 = 1_700_000_000_000;
/// One minute of the setting; 5 minutes pass in half a second.
const MINUTE: Duration = Duration::from_millis(100);
const TICK: Duration = Duration::from_millis(50);
const IDLE_MINUTES: u32 = 5;
const LONG_IDLE_MINUTES: u32 = 1440;
const CHECK_PERIOD: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(25);
const LIMIT: Duration = Duration::from_secs(45);
/// How long a test watches to see that nothing happens.
/// How long before the end of the check period the late look is taken.
const LATE_LOOK_MARGIN: Duration = Duration::from_millis(600);
const NOTHING_HAPPENS: Duration = Duration::from_millis(900);
const FILE_OF_TYPED_LINES: &str = "typed-line";
/// A run that shows its prompt and keeps what is typed to it.
const TAKES_THE_LINE: &str = "echo ready; stty raw echo; cat >> typed-line";
const ENDS_AT_ONCE: &str = "echo 'the session cannot be continued'; exit 1";
const WITHDRAWN_FOR_SESSION: &str = "the agent started a new session";

struct World {
    office: Office,
    client: Client,
    agent: String,
}

impl World {
    /// An agent that fell asleep; its next run follows `on_resume` for a
    /// continue and `on_new` for a new session.
    async fn asleep(on_resume: &str, on_new: &str) -> Self {
        let office = Box::pin(Office::open_with_options(
            FakeClis::new(),
            ServerOptions {
                resume_check_period: CHECK_PERIOD,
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
        let agent = client.create_agent(&office, "Ana", "claude", None).await;
        client.start(&agent).await;
        client.wait_for_status(&agent, "waiting_for_input").await;
        client.dismiss_needs_you(&agent).await;
        client
            .set_setting("idle_sleep_minutes", &IDLE_MINUTES.to_string())
            .await;
        client.wait_for_status(&agent, "asleep").await;
        // A woken agent must not fall asleep again during the checks.
        client
            .set_setting("idle_sleep_minutes", &LONG_IDLE_MINUTES.to_string())
            .await;
        let world = Self {
            office,
            client,
            agent,
        };
        world.record_report();
        world
    }

    fn agent_id(&self) -> AgentId {
        AgentId::from_uuid_text(&self.agent).expect("agent id")
    }

    fn record_report(&self) {
        let report = ItemReport::new(
            "question".to_owned(),
            REPORT_TEXT.to_owned(),
            Timestamp::from_unix_millis(REPORT_AT_MILLIS),
        );
        self.office
            .serving
            .office
            .services
            .needs_you_bridge
            .record_report(self.agent_id(), report, None, || {});
    }

    async fn item(&mut self) -> Option<Value> {
        let listed = self.client.ask("needs_you.list", json!({})).await;
        listed["result"]["items"]
            .as_array()
            .expect("items")
            .iter()
            .find(|item| item["agent_id"] == self.agent)
            .cloned()
    }

    async fn fields_of_send(&mut self) -> Value {
        let item = self.item().await.expect("the agent has an item");
        json!({
            "agent_id": self.agent,
            "text": ANSWER_TEXT,
            "report_id": item["report"]["id"],
            "event_id": item["event_id"],
        })
    }

    async fn send_answer(&mut self) -> u32 {
        let fields = self.fields_of_send().await;
        self.client.send(ANSWER, fields).await
    }

    async fn answer(&mut self) -> Value {
        let request = self.send_answer().await;
        self.client.answer_of(request).await
    }

    fn typed(&self) -> String {
        fs::read_to_string(self.typed_path()).unwrap_or_default()
    }

    fn typed_path(&self) -> PathBuf {
        self.office.records_path().join(FILE_OF_TYPED_LINES)
    }

    async fn wait_until(&mut self, what: &str, matches: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + LIMIT;
        loop {
            if let Some(item) = self.item().await.filter(&matches) {
                return item;
            }
            assert!(Instant::now() < deadline, "timed out waiting for {what}");
            tokio::time::sleep(POLL).await;
        }
    }

    async fn wait_for_typed_line(&self) {
        let deadline = Instant::now() + LIMIT;
        while !self.typed().ends_with('\r') {
            assert!(Instant::now() < deadline, "the answer was never typed");
            tokio::time::sleep(POLL).await;
        }
    }

    async fn records(&mut self, action: &str) -> Vec<Value> {
        let answer = self
            .client
            .ask("agent.actions", json!({"agent_id": self.agent}))
            .await;
        answer["result"]
            .as_array()
            .expect("entries")
            .iter()
            .filter(|entry| entry["action"] == action)
            .cloned()
            .collect()
    }

    fn sleep_gate(&self) -> &office_harnessd::bridges::IdleSleepGate {
        &self.office.serving.office.services.agent.sleep_gate
    }

    async fn stop(self) {
        Box::pin(self.office.serving.stop()).await;
    }
}

/// Holds `StatusOrder` on another thread, as the sleep step does, until the
/// sender is dropped. Waits until the lock is taken.
fn has_accept_record(records: &[Value]) -> bool {
    records.iter().any(|record| {
        record["detail"]
            .as_str()
            .is_some_and(|detail| detail.starts_with("answer accepted"))
    })
}

fn hold_status_order(world: &World) -> (Sender<()>, JoinHandle<()>) {
    let status_order = Arc::clone(&world.office.serving.office.services.agent.status_order);
    let (release, released) = channel::<()>();
    let (taken_sender, taken) = channel::<()>();
    let holder = std::thread::spawn(move || {
        let _held = status_order.lock().expect("status order");
        taken_sender.send(()).expect("taken");
        let _ = released.recv();
    });
    taken.recv().expect("lock taken");
    (release, holder)
}

#[tokio::test]
async fn an_answer_to_an_asleep_agent_wakes_it_as_the_person_and_is_typed_after_the_wake_continued()
{
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;

    let accepted = world.answer().await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    assert_eq!(accepted["result"]["waits_for_wake"], true, "{accepted}");
    let checking = world
        .wait_until("the wake result on the item", |item| {
            item["answer"]["wake_result"] == "checking"
        })
        .await;
    assert_eq!(checking["answer"]["state"], "waits", "{checking}");
    assert_eq!(world.typed(), "", "nothing is typed while the wake checks");
    tokio::time::sleep(CHECK_PERIOD.saturating_sub(LATE_LOOK_MARGIN)).await;
    assert_eq!(
        world.typed(),
        "",
        "nothing is typed late in the check period"
    );
    world.wait_for_typed_line().await;
    assert!(world.typed().contains(ANSWER_TEXT), "{:?}", world.typed());
    let wakes = world.records("wake").await;
    assert_eq!(wakes.len(), 1, "{wakes:?}");
    assert_eq!(wakes[0]["actor"], "user");
    world.stop().await;
}

#[tokio::test]
async fn a_wake_that_gives_a_new_session_withdraws_the_answer_with_its_reason_once() {
    let mut world = World::asleep(ENDS_AT_ONCE, TAKES_THE_LINE).await;

    let accepted = world.answer().await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    let item = world
        .wait_until("the answer to come back", |item| {
            item["answer"]["state"] == "not_delivered"
        })
        .await;
    assert_eq!(item["answer"]["reason"], WITHDRAWN_FOR_SESSION, "{item}");
    assert_eq!(item["answer"]["undelivered_text"], ANSWER_TEXT, "{item}");
    tokio::time::sleep(CHECK_PERIOD + NOTHING_HAPPENS).await;
    assert_eq!(world.typed(), "", "the answer belongs to the old session");
    let withdrawn: Vec<Value> = world
        .records("answer")
        .await
        .into_iter()
        .filter(|record| {
            record["detail"]
                .as_str()
                .is_some_and(|detail| detail.starts_with("answer withdrawn"))
        })
        .collect();
    assert_eq!(withdrawn.len(), 1, "{withdrawn:?}");
    world.stop().await;
}

#[tokio::test]
async fn an_answer_to_an_agent_going_to_sleep_waits_for_the_end_of_the_sleep_and_then_wakes_it() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    world.sleep_gate().begin(world.agent_id());

    let accepted = world.answer().await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    assert_eq!(accepted["result"]["waits_for_wake"], true, "{accepted}");
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(
        world.records("wake").await.len(),
        0,
        "no wake during the sleep"
    );
    world.sleep_gate().end(world.agent_id());
    world.wait_for_typed_line().await;
    assert_eq!(world.records("wake").await.len(), 1);
    world.stop().await;
}

#[tokio::test]
async fn an_answer_sent_while_the_agent_holds_the_status_order_is_accepted_after_it_and_wakes() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    let (release, holder) = hold_status_order(&world);

    let request = world.send_answer().await;
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(world.records("wake").await.len(), 0);
    assert!(
        !has_accept_record(&world.records("answer").await),
        "no answer is accepted while the lock is held"
    );
    drop(release);
    holder.join().expect("holder");
    let accepted = world.client.answer_of(request).await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    assert_eq!(accepted["result"]["waits_for_wake"], true, "{accepted}");
    world.wait_for_typed_line().await;
    world.stop().await;
}
