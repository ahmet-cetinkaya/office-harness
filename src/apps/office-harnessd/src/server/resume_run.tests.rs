// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use kernel::{AgentId, ScheduleId};
use serde_json::{Value, json};
use wire::ErrorCode;

use super::*;
use crate::bridges::{Claim, WakeCause};
use crate::server::ResumeGuard;

fn event_body(result: &ResumeResult, agent_id: AgentId) -> Value {
    serde_json::from_str(&result.event(Flow::Resume, agent_id).encode()).expect("event json")
}

fn started(continued: bool, did_not_start: Option<&str>) -> Started {
    Started {
        session_id: "s1".to_owned(),
        continued,
        reason: None,
        did_not_start: did_not_start.map(str::to_owned),
    }
}

#[test]
fn a_checking_result_is_not_final_and_says_whether_it_continued() {
    let agent_id = AgentId::generate();
    let checking = ResumeResult::Checking {
        continued: true,
        reason: None,
    };

    let body = event_body(&checking, agent_id);

    assert_eq!(body["type"], "resume.result");
    assert_eq!(body["agent_id"], agent_id.to_string());
    assert_eq!(body["result"], "checking");
    assert_eq!(body["continued"], true);
    assert_eq!(body["is_final"], false);
    assert!(body.get("reason").is_none());
}

#[test]
fn final_results_carry_their_reason() {
    let agent_id = AgentId::generate();
    let held = ResumeResult::Held {
        reason: "the resume failed".to_owned(),
    };

    let body = event_body(&held, agent_id);

    assert_eq!(body["result"], "held");
    assert_eq!(body["is_final"], true);
    assert_eq!(body["reason"], "the resume failed");
    assert!(body.get("continued").is_none());
}

#[test]
fn an_answer_with_a_spawn_error_is_a_start_that_did_not_run() {
    let answer = json!({
        "id": "s9",
        "exit_result": "spawn-error: the folder is missing",
        "continued": false,
        "reason": "new session: the CLI cannot continue",
    });

    let started = Started::from_answer(&answer).expect("a session");

    assert_eq!(started.session_id, "s9");
    assert!(!started.continued);
    assert_eq!(
        started.reason.as_deref(),
        Some("new session: the CLI cannot continue")
    );
    assert_eq!(
        started.did_not_start.as_deref(),
        Some("the folder is missing")
    );
}

#[test]
fn an_answer_without_a_session_id_is_not_a_start() {
    assert!(Started::from_answer(&json!({"continued": true})).is_none());
}

#[test]
fn only_exited_and_failed_count_as_an_end_by_itself() {
    let after = Duration::from_secs(2);

    assert_eq!(
        end_of("exited", after),
        Some(SessionEnd::ByItself { after })
    );
    assert_eq!(
        end_of("failed", after),
        Some(SessionEnd::ByItself { after })
    );
    assert_eq!(end_of("stopped", after), Some(SessionEnd::ByOthers));
    assert_eq!(end_of("interrupted", after), Some(SessionEnd::ByOthers));
    assert_eq!(end_of("working", after), None);
    assert_eq!(end_of("starting", after), None);
}

#[test]
fn a_refused_new_session_gives_a_hold_reason_with_the_refusal() {
    assert_eq!(
        fallback_refused_reason(Flow::Resume, "the folder /w does not exist"),
        "the resume failed: the new session did not start: the folder /w does not exist"
    );
}

#[test]
fn only_the_stopping_refusal_counts_as_the_server_stopping() {
    assert!(is_server_stopping(ErrorCode::Stopping));
    assert!(!is_server_stopping(ErrorCode::Refused));
    assert!(!is_server_stopping(ErrorCode::Internal));
}

#[test]
fn the_hold_reason_names_how_the_new_session_failed() {
    let ended = SessionEnd::ByItself {
        after: Duration::from_millis(1_900),
    };

    assert_eq!(
        hold_reason(Flow::Resume, &started(false, None), ended),
        "the resume failed: the new session ended 1 s after its start"
    );
    assert_eq!(
        hold_reason(
            Flow::Resume,
            &started(false, Some("no such program")),
            ended
        ),
        "the resume failed: the new session did not start: no such program"
    );
}

#[test]
fn a_status_is_read_only_from_this_agents_status_events() {
    let agent_id = AgentId::generate();
    let other = AgentId::generate();
    let own = json!({"type": "agent.status", "agent_id": agent_id.to_string(), "status": "exited"});
    let foreign =
        json!({"type": "agent.status", "agent_id": other.to_string(), "status": "exited"});
    let line = json!({"type": "agent.line", "agent_id": agent_id.to_string()});

    assert_eq!(
        status_of(&own.to_string(), agent_id).as_deref(),
        Some("exited")
    );
    assert_eq!(status_of(&foreign.to_string(), agent_id), None);
    assert_eq!(status_of(&line.to_string(), agent_id), None);
}

#[test]
fn a_wake_result_has_its_own_event_and_the_hold_names_the_wake() {
    let agent_id = AgentId::from_u128(3);
    let event: Value =
        serde_json::from_str(&ResumeResult::Continued.event(Flow::Wake, agent_id).encode())
            .expect("event json");
    assert_eq!(event["type"], json!("wake.result"));
    assert_eq!(event["result"], json!("continued"));

    let ended = SessionEnd::ByItself {
        after: Duration::from_secs(1),
    };
    assert_eq!(
        hold_reason(Flow::Wake, &started(false, None), ended),
        "the wake failed: the new session ended 1 s after its start"
    );
}

fn wake_frame(agent_id: AgentId, result: &ResumeResult) -> String {
    result.event(Flow::Wake, agent_id).encode()
}

#[test]
fn a_schedule_run_waits_for_the_final_wake_result_of_its_own_agent_only() {
    let agent_id = AgentId::generate();
    let checking = ResumeResult::Checking {
        continued: true,
        reason: None,
    };

    assert_eq!(
        final_wake_result(&wake_frame(agent_id, &checking), agent_id),
        None
    );
    assert_eq!(
        final_wake_result(
            &wake_frame(agent_id, &ResumeResult::Continued),
            AgentId::generate()
        ),
        None
    );
    assert_eq!(
        final_wake_result(
            &ResumeResult::Continued
                .event(Flow::Resume, agent_id)
                .encode(),
            agent_id
        ),
        None,
        "a resume result is no wake result"
    );
}

#[test]
fn the_stage_of_a_wake_frame_is_one_of_the_four_texts_of_this_agent() {
    let agent_id = AgentId::generate();
    let checking = ResumeResult::Checking {
        continued: true,
        reason: None,
    };
    let stage_of = |result: &ResumeResult| wake_stage_of(&wake_frame(agent_id, result), agent_id);

    assert_eq!(stage_of(&checking), Some("checking"));
    assert_eq!(stage_of(&ResumeResult::Continued), Some("continued"));
    assert_eq!(
        stage_of(&ResumeResult::Held {
            reason: "x".to_owned()
        }),
        Some("held")
    );
    assert_eq!(
        stage_of(&ResumeResult::Skipped {
            reason: "x".to_owned()
        }),
        None
    );
    assert_eq!(
        wake_stage_of(
            &wake_frame(agent_id, &ResumeResult::Continued),
            AgentId::generate()
        ),
        None
    );
    assert_eq!(wake_stage_of("not json", agent_id), None);
}

#[test]
fn the_final_wake_results_map_to_what_a_run_does_next() {
    let agent_id = AgentId::generate();
    let result_of =
        |result: &ResumeResult| final_wake_result(&wake_frame(agent_id, result), agent_id);

    assert_eq!(
        result_of(&ResumeResult::Continued),
        Some(WakeResult::Continued)
    );
    assert_eq!(
        result_of(&ResumeResult::NewSession { reason: None }),
        Some(WakeResult::NewSession)
    );
    assert_eq!(
        result_of(&ResumeResult::Held {
            reason: "the wake failed".to_owned()
        }),
        Some(WakeResult::Held("the wake failed".to_owned()))
    );
    assert_eq!(
        result_of(&ResumeResult::Skipped {
            reason: "no longer asleep".to_owned()
        }),
        Some(WakeResult::Refused("no longer asleep".to_owned()))
    );
}

#[test]
fn the_final_result_of_a_watch_maps_to_the_same_wake_result_as_its_event() {
    let agent_id = AgentId::generate();
    let finals = [
        ResumeResult::Continued,
        ResumeResult::NewSession { reason: None },
        ResumeResult::Held {
            reason: "the wake failed".to_owned(),
        },
        ResumeResult::Skipped {
            reason: "no longer asleep".to_owned(),
        },
    ];

    for result in finals {
        assert_eq!(
            Some(WakeResult::of_final(result.clone())),
            final_wake_result(&wake_frame(agent_id, &result), agent_id),
            "{result:?}"
        );
    }
}

#[test]
fn a_watch_that_published_no_final_result_is_unfinished() {
    let checking = ResumeResult::Checking {
        continued: true,
        reason: None,
    };

    assert_eq!(WakeResult::of_final(checking), WakeResult::Unfinished);
}

#[test]
fn a_start_that_continued_keeps_its_guard_for_the_watch() {
    let guard = ResumeGuard::default();
    let agent_id = AgentId::generate();

    let kept = guard_after_start(guard.add(agent_id), &started(true, None));

    assert!(kept.is_some());
    assert!(guard.contains(agent_id));
    drop(kept);
    assert!(!guard.contains(agent_id));
}

#[test]
fn a_start_of_a_new_session_leaves_no_guard() {
    let guard = ResumeGuard::default();
    let agent_id = AgentId::generate();

    let kept = guard_after_start(guard.add(agent_id), &started(false, None));

    assert!(kept.is_none());
    assert!(!guard.contains(agent_id));
}

#[test]
fn a_second_resume_that_ends_at_once_leaves_the_guard_of_the_first_in_place() {
    let guard = ResumeGuard::default();
    let agent_id = AgentId::generate();
    let first = guard_after_start(guard.add(agent_id), &started(true, None));

    // The second resume fails at once: its token drops without a watch.
    drop(guard.add(agent_id));
    assert!(guard.contains(agent_id));

    drop(first);
    assert!(!guard.contains(agent_id));
}

const REFUSAL_TEXT: &str = "the CLI ended 1 s after the continue, with exit code 1";
const START_ERROR: &str = "the start broke";

fn agent() -> AgentId {
    AgentId::from_u128(7)
}

fn directive_cause() -> WakeCause {
    WakeCause::Directive {
        sender: AgentId::from_u128(1),
        sender_name: "Lead".to_owned(),
    }
}

/// One settle step that the flow asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SettleCall {
    reason: String,
    scope: SettleScope,
    kind: SettleKind,
    marked: bool,
}

/// The host that a watch runs over, recording what the flow asked for.
struct FakeSteps {
    book: WakeBook,
    calls: Mutex<Vec<String>>,
    settles: Mutex<Vec<SettleCall>>,
    published: Mutex<Vec<ResumeResult>>,
    ends: Mutex<VecDeque<SessionEnd>>,
    answer: Mutex<Option<Response>>,
    status: Option<&'static str>,
    lagged_bus: bool,
    finds_person_entry: bool,
    stages_seen: Mutex<Vec<Option<WakeStage>>>,
    request_actors: Mutex<Vec<Actor>>,
    request_fields: Mutex<Vec<Map<String, Value>>>,
    _folder: tempfile::TempDir,
}

impl FakeSteps {
    fn new(ends: Vec<SessionEnd>) -> Self {
        let folder = tempfile::tempdir().expect("folder");
        let config = crate::config::Config {
            data_folder: folder.path().join("office"),
        };
        let log = crate::bootstrap::open_log(&config).expect("log");
        Self {
            book: WakeBook::new(log, Arc::new(AtomicBool::new(false))),
            calls: Mutex::default(),
            settles: Mutex::default(),
            published: Mutex::default(),
            ends: Mutex::new(ends.into()),
            answer: Mutex::default(),
            status: Some(STATUS_ASLEEP),
            lagged_bus: false,
            finds_person_entry: false,
            stages_seen: Mutex::default(),
            request_actors: Mutex::default(),
            request_fields: Mutex::default(),
            _folder: folder,
        }
    }

    fn answering(self, response: Response) -> Self {
        *self.answer.lock().expect("answer") = Some(response);
        self
    }

    fn with_status(mut self, status: Option<&'static str>) -> Self {
        self.status = status;
        self
    }

    /// The bus drops the events of the wake before any receiver reads them.
    fn on_a_lagged_bus(mut self) -> Self {
        self.lagged_bus = true;
        self
    }

    /// A directive-scope settle step finds a person entry waiting.
    fn with_person_entry_waiting(mut self) -> Self {
        self.finds_person_entry = true;
        self
    }

    async fn ticket(&self, cause: WakeCause) -> WakeTicket {
        match self.book.claim(agent(), cause).await {
            Claim::Started(ticket) => ticket,
            Claim::Joined { .. } => panic!("the claim joined a wake"),
        }
    }

    fn record(&self, call: &str) {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(call.to_owned());
    }

    fn count(&self, call: &str) -> usize {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|recorded| *recorded == call)
            .count()
    }

    fn settles(&self) -> Vec<SettleCall> {
        self.settles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn published(&self) -> Vec<ResumeResult> {
        self.published
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

#[allow(
    clippy::unused_async_trait_impl,
    reason = "the fake answers at once, and the trait asks for futures"
)]
impl WatchSteps for FakeSteps {
    fn book(&self) -> &WakeBook {
        &self.book
    }

    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        let (events, receiver) = broadcast::channel(1);
        if self.lagged_bus {
            for _ in 0..3 {
                events.send(Arc::from("event")).expect("a receiver");
            }
        }
        receiver
    }

    fn publish(&self, _flow: Flow, _agent_id: AgentId, result: &ResumeResult) {
        self.published
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(result.clone());
    }

    async fn send_request(
        &self,
        _kind: &str,
        fields: Map<String, Value>,
        actor: Actor,
    ) -> Response {
        self.record("send_request");
        self.request_fields
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(fields);
        self.request_actors
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(actor);
        self.answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
            .expect("an answer for the request")
    }

    async fn wait_for_end(
        &self,
        statuses: &mut broadcast::Receiver<Arc<str>>,
        agent_id: AgentId,
        _started: &Started,
    ) -> SessionEnd {
        self.record("wait_for_end");
        self.stages_seen
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(self.book.stage(agent_id));
        // The events of this wake were dropped: the end comes from the stored
        // status, as the real wait reads it after a lag.
        if matches!(statuses.recv().await, Err(RecvError::Lagged(_))) {
            self.record("lagged");
        }
        self.ends
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
            .expect("a prepared end")
    }

    async fn fall_back(
        &self,
        _agent_id: AgentId,
        _refused: &Started,
    ) -> Result<Started, (ErrorCode, String)> {
        self.record("fall_back");
        Ok(started(false, None))
    }

    async fn hold(&self, _agent_id: AgentId, reason: String) -> ResumeResult {
        self.record("hold");
        ResumeResult::Held { reason }
    }

    async fn settle(
        &self,
        _agent_id: AgentId,
        reason: String,
        scope: SettleScope,
        kind: SettleKind,
        ticket: &WakeTicket,
    ) -> bool {
        self.record("settle");
        let mark = SettleMark::new(ticket, kind);
        let marked = if self.finds_person_entry && scope == SettleScope::DirectiveWake {
            let _joined = mark.person_entry();
            false
        } else {
            mark.settle()
        };
        self.settles
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(SettleCall {
                reason,
                scope,
                kind,
                marked,
            });
        marked
    }

    async fn session_refusal(&self, _session_id: &str) -> Option<String> {
        Some(REFUSAL_TEXT.to_owned())
    }

    async fn stored_status(&self, _agent_id: AgentId) -> Option<String> {
        self.status.map(str::to_owned)
    }
}

fn by_itself() -> SessionEnd {
    SessionEnd::ByItself {
        after: Duration::from_secs(1),
    }
}

fn not_continued(reason: &str) -> ResumeResult {
    ResumeResult::NotContinued {
        reason: reason.to_owned(),
    }
}

async fn run_watch(
    steps: &FakeSteps,
    flow: Flow,
    first: Started,
    ticket: Option<WakeTicket>,
) -> ResumeResult {
    watch_to_end(steps, flow, agent(), steps.subscribe(), first, ticket).await
}

#[tokio::test]
async fn a_directive_wake_whose_continue_ends_by_itself_is_not_continued_and_settles_once() {
    let steps = FakeSteps::new(vec![by_itself()]);
    let ticket = steps.ticket(directive_cause()).await;

    let last = run_watch(
        &steps,
        Flow::DirectiveWake,
        started(true, None),
        Some(ticket),
    )
    .await;

    let reason = format!("{NOT_CONTINUED_LEAD}: {REFUSAL_TEXT}");
    assert_eq!(last, not_continued(&reason));
    assert_eq!(steps.published().last(), Some(&not_continued(&reason)));
    assert_eq!(steps.count("fall_back"), 0);
    assert_eq!(steps.count("hold"), 0);
    assert_eq!(
        steps.settles(),
        vec![SettleCall {
            reason,
            scope: SettleScope::DirectiveWake,
            kind: SettleKind::BeginSettle,
            marked: true,
        }]
    );
    assert_eq!(steps.book.stage(agent()), None, "the wake ended");
}

#[tokio::test]
async fn a_directive_wake_whose_continue_never_started_says_so() {
    let steps = FakeSteps::new(vec![by_itself()]);
    let ticket = steps.ticket(directive_cause()).await;

    let last = run_watch(
        &steps,
        Flow::DirectiveWake,
        started(true, Some("no sign-in")),
        Some(ticket),
    )
    .await;

    assert_eq!(
        last,
        not_continued("the continue did not start: no sign-in")
    );
}

#[tokio::test]
async fn a_directive_wake_that_the_person_joined_falls_back_once_and_holds() {
    let steps = FakeSteps::new(vec![by_itself(), by_itself()]);
    let ticket = steps.ticket(directive_cause()).await;
    let claim = steps
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;
    assert!(matches!(
        claim,
        Claim::Joined {
            joined_now: true,
            ..
        }
    ));

    let last = run_watch(
        &steps,
        Flow::DirectiveWake,
        started(true, None),
        Some(ticket),
    )
    .await;

    assert!(matches!(last, ResumeResult::Held { .. }));
    assert_eq!(steps.count("fall_back"), 1);
    assert_eq!(steps.count("hold"), 1);
    let settles = steps.settles();
    assert_eq!(settles.len(), 2, "the refused mark, then the hold");
    assert!(!settles[0].marked);
    assert_eq!(settles[1].scope, SettleScope::HeldWake);
    assert_eq!(settles[1].kind, SettleKind::MarkSettling);
    assert!(settles[1].reason.starts_with(WAKE_ENDED_ON_HOLD));
}

#[tokio::test]
async fn a_persons_wake_keeps_its_entry_through_the_check_period_and_settles_on_hold() {
    let steps = FakeSteps::new(vec![by_itself(), by_itself()]);
    let ticket = steps.ticket(WakeCause::Person).await;

    let last = run_watch(&steps, Flow::Wake, started(true, None), Some(ticket)).await;

    assert!(matches!(last, ResumeResult::Held { .. }));
    let seen = steps.stages_seen.lock().expect("stages").clone();
    assert_eq!(seen, vec![Some(WakeStage::Checking); 2]);
    let settles = steps.settles();
    assert_eq!(settles.len(), 1);
    assert_eq!(settles[0].scope, SettleScope::HeldWake);
    assert_eq!(settles[0].kind, SettleKind::MarkSettling);
    assert_eq!(steps.book.stage(agent()), None, "the wake ended");
}

#[tokio::test]
async fn a_wake_that_runs_through_its_check_period_settles_nothing_and_gives_its_result() {
    let steps = FakeSteps::new(vec![SessionEnd::StillRunning]);
    let ticket = steps.ticket(WakeCause::Person).await;
    let Claim::Joined { ended, .. } = steps.book.claim(agent(), directive_cause()).await else {
        panic!("the claim joins");
    };

    let last = run_watch(&steps, Flow::Wake, started(true, None), Some(ticket)).await;

    assert_eq!(last, ResumeResult::Continued);
    assert_eq!(steps.settles(), Vec::new());
    assert_eq!(ended.result().await, Some(ResumeResult::Continued));
}

#[tokio::test]
async fn a_bulk_resume_watch_has_no_ticket_and_no_settle() {
    let steps = FakeSteps::new(vec![SessionEnd::StillRunning]);

    let last = run_watch(&steps, Flow::Resume, started(true, None), None).await;

    assert_eq!(last, ResumeResult::Continued);
    assert_eq!(steps.settles(), Vec::new());
}

#[tokio::test]
async fn a_lagged_event_bus_does_not_end_the_directive_wake_early() {
    let started_answer = Response::success(OWN_REQUEST_ID, json!({"id": "s1", "continued": true}));
    let steps = FakeSteps::new(vec![by_itself()])
        .answering(started_answer)
        .on_a_lagged_bus();
    let ticket = steps.ticket(directive_cause()).await;

    let Ok(last) = wake_directive_on(&steps, agent(), ticket, Actor::Office, "detail", false).await
    else {
        panic!("the first start is accepted");
    };

    assert_eq!(steps.count("lagged"), 1);
    assert!(
        matches!(last, ResumeResult::NotContinued { .. }),
        "{last:?}"
    );
}

#[tokio::test]
async fn a_refused_continue_that_the_person_joined_goes_on_as_a_normal_wake_by_the_office() {
    let started_answer = Response::success(OWN_REQUEST_ID, json!({"id": "s1", "continued": false}));
    let steps = FakeSteps::new(vec![by_itself()]).answering(started_answer);
    let ticket = steps.ticket(directive_cause()).await;
    let _joined = SettleMark::new(&ticket, SettleKind::BeginSettle).person_entry();

    let result = wake_after_refused_continue_on(
        &steps,
        agent(),
        ticket,
        "no session".to_owned(),
        false,
        "directive from Ada",
    )
    .await;

    assert!(result.is_ok(), "the normal start is accepted");
    assert_eq!(steps.count("send_request"), 1);
    assert_eq!(
        *steps.request_actors.lock().expect("actors"),
        vec![Actor::Office]
    );
    let fields = steps.request_fields.lock().expect("fields");
    assert_eq!(
        fields[0].get("detail"),
        Some(&json!("directive from Ada")),
        "the sender's detail goes with the normal wake, so its record keeps it"
    );
}

#[tokio::test]
async fn a_refused_continue_that_nobody_joined_ends_not_continued_when_the_settle_step_failed() {
    let steps = FakeSteps::new(vec![]);
    let ticket = steps.ticket(directive_cause()).await;

    let result = wake_after_refused_continue_on(
        &steps,
        agent(),
        ticket,
        "no session".to_owned(),
        false,
        "directive from Ada",
    )
    .await;

    assert!(matches!(result, Ok(ResumeResult::NotContinued { .. })));
    assert_eq!(steps.count("send_request"), 0);
    assert_eq!(steps.published(), vec![not_continued("no session")]);
}

#[test]
fn the_new_wake_results_have_their_names_and_the_final_ones_a_reason() {
    let waking = body_of(&ResumeResult::Waking);
    assert_eq!(waking["result"], json!("waking"));
    assert_eq!(waking["is_final"], json!(false));

    let ended = body_of(&not_continued("the wake did not continue the session: x"));
    assert_eq!(ended["result"], json!("not_continued"));
    assert_eq!(ended["is_final"], json!(true));
    assert_eq!(
        ended["reason"],
        json!("the wake did not continue the session: x")
    );

    let awake = body_of(&ResumeResult::NoLongerAsleep);
    assert_eq!(awake["result"], json!("no_longer_asleep"));
    assert_eq!(awake["is_final"], json!(true));
}

fn body_of(result: &ResumeResult) -> Value {
    serde_json::from_str(&result.event(Flow::DirectiveWake, agent()).encode()).expect("event json")
}

#[test]
fn final_wake_result_reads_not_continued() {
    let frame = body_of(&not_continued("why")).to_string();

    assert_eq!(
        final_wake_result(&frame, agent()),
        Some(WakeResult::NotContinued("why".to_owned()))
    );
    assert_eq!(
        WakeResult::of_final(not_continued("why")),
        WakeResult::NotContinued("why".to_owned())
    );
}

fn failing(code: ErrorCode) -> Response {
    Response::failure(OWN_REQUEST_ID, code, START_ERROR)
}

#[tokio::test]
async fn a_refused_first_start_gives_the_ticket_back() {
    let steps = FakeSteps::new(vec![]).answering(failing(ErrorCode::Conflict));
    let ticket = steps.ticket(WakeCause::Person).await;

    let Err(refused) =
        begin_wake(&steps, Flow::Wake, agent(), Actor::User, Map::new(), ticket).await
    else {
        panic!("the start is refused");
    };

    assert_eq!(refused.code, ErrorCode::Conflict);
    assert_eq!(refused.reason, START_ERROR);
    assert_eq!(refused.ticket.agent_id(), agent());
    assert!(
        steps.book.stage(agent()).is_some(),
        "the wake is not over yet"
    );
}

#[tokio::test]
async fn an_answer_without_a_session_is_a_refused_start_with_its_ticket() {
    let steps = FakeSteps::new(vec![]).answering(Response::success(OWN_REQUEST_ID, json!({})));
    let ticket = steps.ticket(WakeCause::Person).await;

    let result = begin_wake(&steps, Flow::Wake, agent(), Actor::User, Map::new(), ticket).await;

    assert!(matches!(
        result,
        Err(RefusedWake {
            code: ErrorCode::Internal,
            ..
        })
    ));
}

async fn refused_with(steps: &FakeSteps, code: ErrorCode, cause: WakeCause) -> RefusedWake {
    RefusedWake {
        code,
        reason: START_ERROR.to_owned(),
        ticket: steps.ticket(cause).await,
    }
}

#[tokio::test]
async fn a_stopping_refusal_only_finishes_the_wake() {
    let steps = FakeSteps::new(vec![]);
    let refused = refused_with(&steps, ErrorCode::Stopping, directive_cause()).await;

    let refusal = end_refused(&steps, refused).await;

    assert!(refusal.is_server_stopping);
    assert_eq!(steps.settles(), Vec::new());
    assert_eq!(steps.published(), Vec::new());
    assert_eq!(steps.book.stage(agent()), None);
}

#[tokio::test]
async fn a_refusal_of_an_agent_that_is_no_longer_asleep_only_finishes_the_wake() {
    for status in [Some("working"), None] {
        let steps = FakeSteps::new(vec![]).with_status(status);
        let refused = refused_with(&steps, ErrorCode::Conflict, directive_cause()).await;

        let refusal = end_refused(&steps, refused).await;

        assert_eq!(refusal.reason, START_ERROR);
        assert_eq!(steps.settles(), Vec::new());
        assert_eq!(steps.published(), Vec::new());
        assert_eq!(steps.book.stage(agent()), None);
    }
}

#[tokio::test]
async fn a_refusal_of_an_agent_that_is_no_longer_asleep_ends_a_joined_wake_with_a_final_result() {
    let steps = FakeSteps::new(vec![]).with_status(Some("working"));
    let refused = refused_with(&steps, ErrorCode::Conflict, directive_cause()).await;
    steps
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;

    end_refused(&steps, refused).await;

    assert_eq!(steps.published(), vec![ResumeResult::NoLongerAsleep]);
    assert_eq!(steps.book.stage(agent()), None);
}

#[tokio::test]
async fn a_refusal_while_asleep_settles_a_directive_wake_and_ends_it_not_continued() {
    let steps = FakeSteps::new(vec![]);
    let refused = refused_with(&steps, ErrorCode::Internal, directive_cause()).await;
    let Claim::Joined { ended, .. } = steps.book.claim(agent(), directive_cause()).await else {
        panic!("the claim joins");
    };

    end_refused(&steps, refused).await;

    let reason = format!("{CONTINUE_DID_NOT_START}: {START_ERROR}");
    assert_eq!(
        steps.settles(),
        vec![SettleCall {
            reason: reason.clone(),
            scope: SettleScope::DirectiveWake,
            kind: SettleKind::MarkSettling,
            marked: true,
        }]
    );
    assert_eq!(steps.published(), vec![not_continued(&reason)]);
    assert_eq!(ended.result().await, Some(not_continued(&reason)));
    assert_eq!(steps.book.stage(agent()), None);
}

#[tokio::test]
async fn a_refusal_of_a_directive_wake_that_the_person_joined_uses_the_wake_text() {
    let steps = FakeSteps::new(vec![]);
    let refused = refused_with(&steps, ErrorCode::Internal, directive_cause()).await;
    steps
        .book
        .claim_for_person(agent(), WakeCause::Person)
        .await;

    end_refused(&steps, refused).await;

    let reason = format!("{WAKE_DID_NOT_START}: {START_ERROR}");
    let settles = steps.settles();
    assert_eq!(settles.len(), 1);
    assert_eq!(settles[0].scope, SettleScope::HeldWake);
    assert_eq!(settles[0].reason, reason);
    assert_eq!(steps.published(), vec![not_continued(&reason)]);
}

#[tokio::test]
async fn a_person_entry_found_by_the_refusal_settle_makes_it_settle_again_as_the_persons() {
    let steps = FakeSteps::new(vec![]).with_person_entry_waiting();
    let refused = refused_with(&steps, ErrorCode::Internal, directive_cause()).await;

    end_refused(&steps, refused).await;

    let reason = format!("{WAKE_DID_NOT_START}: {START_ERROR}");
    let settles = steps.settles();
    assert_eq!(settles.len(), 2, "the directive scope, then the held scope");
    assert_eq!(settles[0].scope, SettleScope::DirectiveWake);
    assert!(!settles[0].marked);
    assert_eq!(settles[1].scope, SettleScope::HeldWake);
    assert_eq!(settles[1].reason, reason);
    assert_eq!(steps.published(), vec![not_continued(&reason)]);
    assert_eq!(steps.book.stage(agent()), None);
}

#[tokio::test]
async fn a_refusal_of_another_wake_settles_with_the_wake_text_and_publishes_nothing() {
    for cause in [
        WakeCause::Person,
        WakeCause::Answer,
        WakeCause::Schedule(ScheduleId::from_u128(3)),
    ] {
        let steps = FakeSteps::new(vec![]);
        let refused = refused_with(&steps, ErrorCode::Internal, cause).await;

        end_refused(&steps, refused).await;

        let settles = steps.settles();
        assert_eq!(settles.len(), 1);
        assert_eq!(settles[0].scope, SettleScope::HeldWake);
        assert_eq!(
            settles[0].reason,
            format!("{WAKE_DID_NOT_START}: {START_ERROR}")
        );
        assert_eq!(steps.published(), Vec::new());
        assert_eq!(steps.book.stage(agent()), None);
    }
}

#[tokio::test]
async fn a_join_shows_its_stage_while_the_wake_runs() {
    let steps = FakeSteps::new(vec![]);
    let ticket = steps.ticket(directive_cause()).await;

    publish_join_stage(&steps, TicketKey::from(&ticket), WakeStage::Waking);

    assert_eq!(steps.published(), vec![ResumeResult::Waking]);
}

#[tokio::test]
async fn a_join_shows_no_stage_after_the_wake_ended() {
    let steps = FakeSteps::new(vec![]);
    let ticket = steps.ticket(directive_cause()).await;
    let key = TicketKey::from(&ticket);
    ticket.finish(None);

    publish_join_stage(&steps, key, WakeStage::Waking);

    assert_eq!(steps.published(), Vec::new());
}

#[tokio::test]
async fn a_join_shows_no_stage_when_a_later_wake_of_the_agent_runs() {
    let steps = FakeSteps::new(vec![]);
    let ticket = steps.ticket(directive_cause()).await;
    let key = TicketKey::from(&ticket);
    ticket.finish(None);
    let _later = steps.ticket(directive_cause()).await;

    publish_join_stage(&steps, key, WakeStage::Waking);

    assert_eq!(steps.published(), Vec::new());
}
