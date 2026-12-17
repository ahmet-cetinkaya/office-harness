// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use serde_json::json;
use tokio::sync::oneshot;

use super::*;

const STEP: Duration = Duration::from_millis(20);
const REASON: &str = "the wake ended on hold: the new session ended";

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

    fn assert_no_withdrawal(&self) {
        assert_eq!(self.withdrawals(), Vec::<String>::new(), "{:?}", self.all());
    }

    /// The calls that change the answer: a withdrawal.
    fn withdrawals(&self) -> Vec<String> {
        self.all()
            .into_iter()
            .filter(|call| call.starts_with("withdraw"))
            .collect()
    }
}

struct FakeParts {
    calls: Calls,
    events: broadcast::Sender<Arc<str>>,
    wake: Mutex<Option<WakeWait>>,
}

impl FakeParts {
    /// A host whose wake ends with what the returned sender sends.
    fn with_wake() -> (Arc<Self>, oneshot::Sender<WakeResult>) {
        let (sender, receiver) = oneshot::channel();
        let wait: WakeWait =
            Box::pin(async move { receiver.await.unwrap_or(WakeResult::Unfinished) });
        (Arc::new(Self::new(Some(wait))), sender)
    }

    /// A host with no wake to wait for.
    fn without_wake() -> Self {
        Self::new(None)
    }

    fn new(wait: Option<WakeWait>) -> Self {
        Self {
            calls: Calls::default(),
            events: broadcast::channel(2).0,
            wake: Mutex::new(wait),
        }
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "the fake host answers at once, as the trait asks for futures"
)]
impl WakeParts for FakeParts {
    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.events.subscribe()
    }

    async fn wake(&self, _agent_id: AgentId) -> Option<WakeWait> {
        self.calls.push("wake");
        self.wake.lock().expect("wake").take()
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

/// Runs the flow on a task.
fn started(parts: &Arc<FakeParts>) -> tokio::task::JoinHandle<()> {
    let flow = Arc::clone(parts);
    tokio::spawn(async move { wake_for_answer(flow.as_ref(), agent(), entry()).await })
}

/// How the flow records a stage of the entry of these tests.
fn staged(stage: &str) -> String {
    format!("stage {stage} of {}", entry().as_uuid_text())
}

#[tokio::test]
async fn the_answer_shows_the_stages_while_the_wake_runs_and_nothing_is_withdrawn_when_it_continued()
 {
    let (parts, sender) = FakeParts::with_wake();
    let task = started(&parts);
    tokio::time::sleep(STEP).await;
    parts.events.send(wake_frame("waking")).expect("event");
    parts.events.send(wake_frame("checking")).expect("event");
    tokio::time::sleep(STEP).await;

    parts.calls.assert_no_withdrawal();
    assert!(parts.calls.all().contains(&staged("waking")));
    assert!(parts.calls.all().contains(&staged("checking")));

    sender.send(WakeResult::Continued).expect("result");
    task.await.expect("flow");
    parts.calls.assert_no_withdrawal();
    assert!(parts.calls.all().contains(&staged("continued")));
}

#[tokio::test]
async fn a_new_session_withdraws_the_answer_with_the_session_reason() {
    let (parts, sender) = FakeParts::with_wake();
    let task = started(&parts);
    sender.send(WakeResult::NewSession).expect("result");
    task.await.expect("flow");

    assert_eq!(
        parts.calls.withdrawals(),
        ["withdraw the agent started a new session"]
    );
}

#[tokio::test]
async fn every_other_final_result_withdraws_nothing_because_the_settle_step_owns_it() {
    for result in [
        WakeResult::Held(REASON.to_owned()),
        WakeResult::Refused(REASON.to_owned()),
        WakeResult::NotContinued(REASON.to_owned()),
        WakeResult::Unfinished,
    ] {
        let (parts, sender) = FakeParts::with_wake();
        let task = started(&parts);
        sender.send(result.clone()).expect("result");
        task.await.expect("flow");

        parts.calls.assert_no_withdrawal();
    }
}

#[tokio::test]
async fn an_agent_with_no_wake_to_wait_for_shows_no_stage_and_withdraws_nothing() {
    let parts = Arc::new(FakeParts::without_wake());
    started(&parts).await.expect("flow");

    assert_eq!(parts.calls.all(), [staged("none"), "wake".to_owned()]);
}

#[tokio::test]
async fn a_watch_that_ends_without_a_result_withdraws_nothing() {
    let (parts, sender) = FakeParts::with_wake();
    let task = started(&parts);
    drop(sender);
    task.await.expect("flow");

    parts.calls.assert_no_withdrawal();
}

#[tokio::test]
async fn events_of_other_agents_and_other_events_show_no_stage() {
    let (parts, sender) = FakeParts::with_wake();
    let task = started(&parts);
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
async fn a_final_no_longer_asleep_shows_on_the_answer_and_withdraws_nothing() {
    let (parts, sender) = FakeParts::with_wake();
    let task = started(&parts);
    tokio::time::sleep(STEP).await;
    parts
        .events
        .send(wake_frame("no_longer_asleep"))
        .expect("event");
    tokio::time::sleep(STEP).await;
    sender
        .send(WakeResult::Refused(
            "the agent is no longer asleep".to_owned(),
        ))
        .expect("result");
    task.await.expect("flow");

    assert!(parts.calls.all().contains(&staged("no_longer_asleep")));
    parts.calls.assert_no_withdrawal();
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
