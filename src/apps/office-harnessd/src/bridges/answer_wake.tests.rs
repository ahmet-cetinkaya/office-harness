// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::json;

use super::*;

const STEP: Duration = Duration::from_millis(20);
const REASON: &str = "the wake failed: the new session ended";

fn agent() -> AgentId {
    AgentId::from_u128(7)
}

fn entry() -> EntryId {
    EntryId::from_u128(9)
}

/// What the flow asked the host to do, in order.
#[derive(Clone, Default)]
struct Calls {
    calls: Arc<Mutex<Vec<String>>>,
}

impl Calls {
    fn push(&self, call: impl Into<String>) {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(call.into());
    }

    fn all(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The calls that change the answer: a clear or a withdrawal.
    fn changes(&self) -> Vec<String> {
        self.all()
            .into_iter()
            .filter(|call| call == "clear" || call.starts_with("withdraw"))
            .collect()
    }
}

struct FakeParts {
    calls: Calls,
    /// How many more looks find the agent going to sleep.
    going_to_sleep_looks: AtomicUsize,
    is_asleep: Mutex<bool>,
    events: broadcast::Sender<Arc<str>>,
    wake: Mutex<Option<Result<oneshot::Receiver<WakeResult>, WakeRefusal>>>,
}

impl FakeParts {
    fn new(wake: Result<oneshot::Receiver<WakeResult>, WakeRefusal>) -> Self {
        Self {
            calls: Calls::default(),
            going_to_sleep_looks: AtomicUsize::new(0),
            is_asleep: Mutex::new(true),
            events: broadcast::channel(2).0,
            wake: Mutex::new(Some(wake)),
        }
    }

    fn asleep_after(self, is_asleep: bool) -> Self {
        *self.is_asleep.lock().expect("asleep") = is_asleep;
        self
    }

    fn going_to_sleep_for(self, looks: usize) -> Self {
        self.going_to_sleep_looks.store(looks, Ordering::SeqCst);
        self
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "the fake host answers at once, as the trait asks for futures"
)]
impl WakeParts for FakeParts {
    fn is_going_to_sleep(&self, _agent_id: AgentId) -> bool {
        self.going_to_sleep_looks
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |looks| {
                looks.checked_sub(1)
            })
            .is_ok()
    }

    async fn is_asleep(&self, _agent_id: AgentId) -> bool {
        *self.is_asleep.lock().expect("asleep")
    }

    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.events.subscribe()
    }

    async fn wake(&self, _agent_id: AgentId) -> Result<oneshot::Receiver<WakeResult>, WakeRefusal> {
        self.calls.push("wake");
        self.wake.lock().expect("wake").take().expect("woken once")
    }

    async fn end_wake_wait(&self, _agent_id: AgentId, _entry_id: EntryId) {
        self.calls.push("clear");
    }

    async fn withdraw(&self, _agent_id: AgentId, _entry_id: EntryId, reason: String) {
        self.calls.push(format!("withdraw {reason}"));
    }

    async fn show_stage(&self, _agent_id: AgentId, entry_id: EntryId, stage: Option<&'static str>) {
        self.calls.push(format!(
            "stage {} of {}",
            stage.unwrap_or("none"),
            entry_id.as_uuid_text()
        ));
    }
}

fn wake_frame(result: &str) -> Arc<str> {
    Arc::from(
        json!({"type": "wake.result", "agent_id": agent().to_string(), "result": result})
            .to_string(),
    )
}

/// Runs the flow on a task and gives the sender of the wake result.
fn started() -> (
    Arc<FakeParts>,
    oneshot::Sender<WakeResult>,
    tokio::task::JoinHandle<()>,
) {
    started_with(|parts| parts)
}

fn started_with(
    setup: impl FnOnce(FakeParts) -> FakeParts,
) -> (
    Arc<FakeParts>,
    oneshot::Sender<WakeResult>,
    tokio::task::JoinHandle<()>,
) {
    let (sender, receiver) = oneshot::channel();
    let parts = Arc::new(setup(FakeParts::new(Ok(receiver))));
    let flow = Arc::clone(&parts);
    let task = tokio::spawn(async move { wake_for_answer(flow.as_ref(), agent(), entry()).await });
    (parts, sender, task)
}

fn refused_wake(reason: &str) -> FakeParts {
    FakeParts::new(Err(WakeRefusal {
        reason: reason.to_owned(),
        is_server_stopping: false,
    }))
}

fn stopping_wake() -> FakeParts {
    FakeParts::new(Err(WakeRefusal {
        reason: "the server is stopping".to_owned(),
        is_server_stopping: true,
    }))
}

/// How the flow records a stage of the entry of these tests.
fn staged(stage: &str) -> String {
    format!("stage {stage} of {}", entry().as_uuid_text())
}

async fn run_to_end(parts: &FakeParts) {
    wake_for_answer(parts, agent(), entry()).await;
}

#[tokio::test]
async fn the_answer_types_nothing_while_the_wake_checks_and_is_released_when_it_continued() {
    let (parts, sender, task) = started();
    tokio::time::sleep(STEP).await;
    parts.events.send(wake_frame("checking")).expect("event");
    tokio::time::sleep(STEP).await;

    assert!(parts.calls.changes().is_empty(), "{:?}", parts.calls.all());
    assert!(parts.calls.all().contains(&staged("checking")));

    sender.send(WakeResult::Continued).expect("result");
    task.await.expect("flow");
    assert_eq!(parts.calls.changes(), ["clear"]);
    assert!(parts.calls.all().contains(&staged("continued")));
}

#[tokio::test]
async fn a_new_session_withdraws_the_answer_with_the_session_reason() {
    let (parts, sender, task) = started();
    sender.send(WakeResult::NewSession).expect("result");
    task.await.expect("flow");

    assert_eq!(
        parts.calls.changes(),
        ["withdraw the agent started a new session"]
    );
}

#[tokio::test]
async fn a_wake_that_ends_on_hold_withdraws_the_answer_with_the_hold_reason() {
    let (parts, sender, task) = started();
    sender
        .send(WakeResult::Held(REASON.to_owned()))
        .expect("result");
    task.await.expect("flow");

    assert_eq!(parts.calls.changes(), [format!("withdraw {REASON}")]);
}

#[tokio::test]
async fn a_refusal_of_an_agent_that_is_still_asleep_withdraws_the_answer_with_the_reason() {
    let (parts, sender, task) = started();
    sender
        .send(WakeResult::Refused(REASON.to_owned()))
        .expect("result");
    task.await.expect("flow");

    assert_eq!(parts.calls.changes(), [format!("withdraw {REASON}")]);
}

#[tokio::test]
async fn a_refusal_of_an_agent_that_another_route_woke_lets_the_answer_wait_as_usual() {
    let (parts, sender, task) = started_with(|parts| parts.asleep_after(false));
    sender
        .send(WakeResult::Refused(REASON.to_owned()))
        .expect("result");
    task.await.expect("flow");

    assert_eq!(parts.calls.changes(), ["clear"]);
}

#[tokio::test]
async fn a_wake_that_cannot_start_takes_the_refused_branch() {
    let still_asleep = refused_wake("the agent is no longer asleep");
    run_to_end(&still_asleep).await;
    assert_eq!(
        still_asleep.calls.changes(),
        ["withdraw the agent is no longer asleep"]
    );

    let woken_elsewhere = refused_wake("the agent is no longer asleep").asleep_after(false);
    run_to_end(&woken_elsewhere).await;
    assert_eq!(woken_elsewhere.calls.changes(), ["clear"]);
}

#[tokio::test]
async fn a_watch_that_ends_without_a_result_withdraws_nothing_and_ends_the_wait() {
    let (parts, sender, task) = started();
    drop(sender);
    task.await.expect("flow");

    assert_eq!(parts.calls.changes(), ["clear"]);
}

#[tokio::test]
async fn a_lagging_broadcast_changes_nothing_until_the_watch_ends_with_its_result() {
    let (parts, sender, task) = started();
    tokio::time::sleep(STEP).await;
    // The channel holds 2 events: ten events lag the subscriber of the flow.
    for _ in 0..10 {
        parts.events.send(wake_frame("checking")).expect("event");
    }
    tokio::time::sleep(STEP).await;

    assert!(parts.calls.changes().is_empty(), "{:?}", parts.calls.all());

    sender.send(WakeResult::Continued).expect("result");
    task.await.expect("flow");
    assert_eq!(parts.calls.changes(), ["clear"]);
}

#[tokio::test]
async fn events_of_other_agents_and_other_events_show_no_stage() {
    let (parts, sender, task) = started();
    tokio::time::sleep(STEP).await;
    let other = json!({"type": "wake.result", "agent_id": AgentId::from_u128(8).to_string(), "result": "held"});
    parts
        .events
        .send(Arc::from(other.to_string()))
        .expect("event");
    parts
        .events
        .send(Arc::from("{\"type\":\"agent.status\"}"))
        .expect("event");
    tokio::time::sleep(STEP).await;

    assert_eq!(parts.calls.all(), [staged("none"), "wake".to_owned()]);
    sender.send(WakeResult::Unfinished).expect("result");
    task.await.expect("flow");
}

#[tokio::test]
async fn an_agent_going_to_sleep_is_woken_when_the_sleep_has_ended() {
    let (parts, sender, task) = started_with(|parts| parts.going_to_sleep_for(2));
    tokio::time::sleep(STEP).await;
    assert!(!parts.calls.all().contains(&"wake".to_owned()));

    tokio::time::sleep(GOING_TO_SLEEP_POLL * 3).await;
    assert!(parts.calls.all().contains(&"wake".to_owned()));
    sender.send(WakeResult::Continued).expect("result");
    task.await.expect("flow");
    assert_eq!(parts.calls.changes(), ["clear"]);
}

#[tokio::test]
async fn an_agent_that_did_not_fall_asleep_ends_the_wait_without_a_wake() {
    let parts = refused_wake("unused")
        .going_to_sleep_for(1)
        .asleep_after(false);
    run_to_end(&parts).await;

    assert_eq!(parts.calls.all(), [staged("none"), "clear".to_owned()]);
}

#[tokio::test]
async fn a_wake_refused_because_the_server_stops_leaves_the_answer_for_the_next_start() {
    let parts = stopping_wake();
    run_to_end(&parts).await;

    assert!(parts.calls.changes().is_empty(), "{:?}", parts.calls.all());
}

#[test]
fn a_stage_is_kept_per_entry_and_cleared() {
    let stages = WakeStages::default();
    let newer = EntryId::from_u128(10);
    stages.put(entry(), Some("checking"));
    assert_eq!(stages.of(entry()), Some("checking"));
    assert_eq!(stages.of(newer), None, "a newer answer shows no old stage");

    stages.put(newer, Some("held"));
    stages.clear(entry());
    assert_eq!(stages.of(entry()), None);
    assert_eq!(stages.of(newer), Some("held"));
}
