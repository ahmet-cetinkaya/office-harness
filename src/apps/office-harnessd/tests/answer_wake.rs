// SPDX-License-Identifier: AGPL-3.0-or-later

#![cfg(unix)]
#![allow(clippy::expect_used, reason = "tests fail by panicking")]

//! The wake of an answer to an asleep agent through a real server (0055, T8a,
//! D7; 0059/D9): the answer waits for the wake, is typed after the session
//! continued, joins the wake that already runs, and goes back when the wake
//! gives the agent a new session. The agents are
//! fake CLIs that sleep through an idle time and then take the typed line.

mod support;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use kernel::{AgentId, Timestamp};
use notification_domain::ItemReport;
use office_harnessd::bridges::{WakeBook, WakeStage, WakeTicket};
use office_harnessd::server::{ResumeResult, ServerOptions};
use serde_json::{Value, json};
use support::fake_cli::FakeClis;
use support::held_wakes;
use support::office_client::{Client, Office, recording_body, records_of};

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
const SENDER_NAME: &str = "Lena";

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

/// A wake on directive of the agent, held in `stage`.
async fn hold_wake_on_directive(world: &World, stage: WakeStage) -> WakeTicket {
    held_wakes::hold_wake_on_directive(
        &world.office.serving.office.services,
        world.agent_id(),
        SENDER_NAME,
        stage,
    )
    .await
}

/// An answer that is accepted while a wake on directive runs joins it: it
/// starts no second wake and writes the one entry of the person's join.
async fn an_answer_joins_a_wake_on_directive_at(stage: WakeStage) {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    let ticket = hold_wake_on_directive(&world, stage).await;

    let accepted = world.answer().await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    assert_eq!(accepted["result"]["waits_for_wake"], true, "{accepted}");
    let deadline = Instant::now() + LIMIT;
    while world.records("wake").await.is_empty() {
        assert!(Instant::now() < deadline, "the join was never recorded");
        tokio::time::sleep(POLL).await;
    }
    tokio::time::sleep(NOTHING_HAPPENS).await;
    let wakes = world.records("wake").await;
    assert_eq!(
        wakes.len(),
        1,
        "one person entry and no second start: {wakes:?}"
    );
    assert_eq!(wakes[0]["actor"], "user");
    assert_eq!(
        wakes[0]["detail"],
        format!("joined the wake of a directive from {SENDER_NAME}")
    );
    assert_eq!(world.client.status_of(&world.agent).await, "asleep");
    assert_eq!(world.typed(), "", "nothing is typed while the wake runs");

    ticket.finish(Some(ResumeResult::Continued));
    tokio::time::sleep(NOTHING_HAPPENS).await;
    let item = world.item().await.expect("the item");
    assert_eq!(item["answer"]["state"], "waits", "{item}");
    world.stop().await;
}

#[tokio::test]
async fn an_answer_accepted_while_a_wake_on_directive_is_at_waking_joins_it() {
    Box::pin(an_answer_joins_a_wake_on_directive_at(WakeStage::Waking)).await;
}

#[tokio::test]
async fn an_answer_accepted_while_a_wake_on_directive_is_at_checking_joins_it() {
    Box::pin(an_answer_joins_a_wake_on_directive_at(WakeStage::Checking)).await;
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

impl World {
    fn book(&self) -> &WakeBook {
        &self.office.serving.office.services.hierarchy.wake_book
    }

    async fn wait_for_join_record(&mut self) {
        let deadline = Instant::now() + LIMIT;
        while self.records("wake").await.is_empty() {
            assert!(Instant::now() < deadline, "the join was never recorded");
            tokio::time::sleep(POLL).await;
        }
    }

    fn settle_and_finish(&self, ticket: WakeTicket, reason: &str, result: ResumeResult) {
        held_wakes::settle_and_finish(
            &self.office.serving.office.services,
            self.agent_id(),
            ticket,
            reason,
            result,
        );
    }

    async fn withdrawn_answer_records(&mut self) -> usize {
        self.records("answer")
            .await
            .iter()
            .filter(|record| {
                record["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.starts_with("answer withdrawn"))
            })
            .count()
    }
}

/// A joined answer whose wake ends with `reason` is withdrawn once by the
/// settle step, and the answer flow withdraws nothing more.
async fn a_joined_answer_is_withdrawn_once_with(reason: &str, result: ResumeResult) {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    let ticket = hold_wake_on_directive(&world, WakeStage::Waking).await;
    let accepted = world.answer().await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    world.wait_for_join_record().await;

    world.settle_and_finish(ticket, reason, result);

    let item = world
        .wait_until("the answer to come back", |item| {
            item["answer"]["state"] == "not_delivered"
        })
        .await;
    assert_eq!(item["answer"]["reason"], reason, "{item}");
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(world.withdrawn_answer_records().await, 1);
    assert_eq!(world.typed(), "");
    world.stop().await;
}

#[tokio::test]
async fn a_joined_answer_whose_wake_ends_on_hold_is_withdrawn_once_by_the_settle_step() {
    let reason = "the wake ended on hold: the new session ended";
    Box::pin(a_joined_answer_is_withdrawn_once_with(
        reason,
        ResumeResult::Held {
            reason: reason.to_owned(),
        },
    ))
    .await;
}

#[tokio::test]
async fn a_joined_answer_whose_first_start_fails_while_asleep_is_withdrawn_once_by_the_settle_step()
{
    let reason = "the wake did not start: the working folder is gone";
    Box::pin(a_joined_answer_is_withdrawn_once_with(
        reason,
        ResumeResult::NotContinued {
            reason: reason.to_owned(),
        },
    ))
    .await;
}

#[tokio::test]
async fn an_answer_that_the_person_withdrew_before_its_claim_starts_no_wake() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    // A settling wake holds every claim until it ends.
    let ticket = hold_wake_on_directive(&world, WakeStage::Waking).await;
    assert!(world.book().mark_settling(&ticket));
    let accepted = world.answer().await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    let listed = world
        .client
        .ask("directive.waiting.list", json!({"agent_id": world.agent}))
        .await;
    let entry = listed["result"]["entries"][0].clone();
    let withdrawn = world
        .client
        .ask(
            "directive.waiting.withdraw",
            json!({
                "agent_id": world.agent,
                "entry_id": entry["entry_id"],
                "version": entry["version"],
            }),
        )
        .await;
    assert_eq!(withdrawn["result"]["withdrawn"], true, "{withdrawn}");

    ticket.finish(None);
    tokio::time::sleep(NOTHING_HAPPENS).await;

    assert_eq!(world.records("wake").await.len(), 0, "no wake started");
    assert_eq!(world.client.status_of(&world.agent).await, "asleep");
    assert_eq!(records_of(world.office.records_path()).len(), 1);
    assert!(world.book().stage(world.agent_id()).is_none());
    world.stop().await;
}

#[tokio::test]
async fn an_answers_own_wake_that_cannot_start_withdraws_it_once_and_types_nothing() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    fs::remove_dir_all(world.office.work_path()).expect("the working folder goes");

    let accepted = world.answer().await;

    assert_eq!(accepted["ok"], true, "{accepted}");
    let item = world
        .wait_until("the answer to come back", |item| {
            item["answer"]["state"] == "not_delivered"
        })
        .await;
    let reason = item["answer"]["reason"].as_str().expect("reason");
    assert!(reason.starts_with("the wake did not start: "), "{reason}");
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(world.withdrawn_answer_records().await, 1);
    assert_eq!(world.typed(), "");
    assert_eq!(world.client.status_of(&world.agent).await, "asleep");
    world.stop().await;
}

#[tokio::test]
async fn an_answers_own_wake_that_finds_the_agent_no_longer_asleep_starts_nothing() {
    let mut world = World::asleep(TAKES_THE_LINE, TAKES_THE_LINE).await;
    // A settling wake holds the claim of the answer until it ends.
    let ticket = hold_wake_on_directive(&world, WakeStage::Waking).await;
    assert!(world.book().mark_settling(&ticket));
    let accepted = world.answer().await;
    assert_eq!(accepted["ok"], true, "{accepted}");
    world.client.start(&world.agent).await;
    world
        .client
        .wait_for_status(&world.agent, "waiting_for_input")
        .await;

    ticket.finish(None);

    // The new session of the agent is not the session of the answer, so the
    // answer is withdrawn there; what matters is that no wake starts.
    tokio::time::sleep(NOTHING_HAPPENS).await;
    assert_eq!(world.records("wake").await.len(), 0, "no wake started");
    assert!(world.book().stage(world.agent_id()).is_none());
    world.stop().await;
}
