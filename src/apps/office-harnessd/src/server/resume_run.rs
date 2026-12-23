// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::future::Future;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use agent_application::commands::resume_agent::refusal_reason;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::interfaces::{AgentStore, SessionStore};
use agent_domain::value_objects::SessionId;
use agent_infrastructure::persistence::SessionProcessRepository;
use hierarchy_application::HoldService;
use kernel::{Actor, AgentId, Timestamp};
use serde_json::{Map, Value, json};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::oneshot;
use tokio::task::spawn_blocking;
use tokio::time::{Instant, timeout_at};
use wire::{ErrorCode, Event, Request, Response};

use super::agent_requests::AgentGateway;
use super::event_hub::EventHub;
use super::keep_awake_run::now_millis;
use super::resume_guard::{GuardedResume, ResumeGuard};
use crate::bootstrap::StorageAlerts;
use crate::bridges::{
    ScheduleLabels, SettleKind, SettleMark, SettleScope, TicketKey, WakeBook, WakeCause,
    WakeRecorder, WakeSettler, WakeStage, WakeTicket,
};

const RESUME_REQUEST: &str = "agent.resume";
const WAKE_REQUEST: &str = "agent.wake";
const RESUME_RESULT_EVENT: &str = "resume.result";
const WAKE_RESULT_EVENT: &str = "wake.result";
const STAGE_WAKING: &str = "waking";
const STAGE_CHECKING: &str = "checking";
const STAGE_CONTINUED: &str = "continued";
const STAGE_NEW_SESSION: &str = "new_session";
const STAGE_HELD: &str = "held";
const STAGE_NOT_CONTINUED: &str = "not_continued";
const STAGE_NO_LONGER_ASLEEP: &str = "no_longer_asleep";
const STATUS_ASLEEP: &str = "asleep";
const STATUS_EVENT: &str = "agent.status";
/// Requests that the server sends itself never reach a client, so their id
/// is never matched with an answer.
const OWN_REQUEST_ID: u32 = 0;
const SPAWN_ERROR_PREFIX: &str = "spawn-error: ";
/// What a waiting schedule run adds to two check periods before it gives up
/// on the final wake result: the time of a hold write and the event delivery.
const WAKE_WAIT_MARGIN: Duration = Duration::from_secs(10);
/// The reason of a wake on directive whose continued session ended by itself.
const NOT_CONTINUED_LEAD: &str = "the wake did not continue the session";
const SESSION_ENDED_TEXT: &str = "the session ended";
/// The text of a wake on directive whose continue never started.
const CONTINUE_DID_NOT_START: &str = "the continue did not start";
/// The text of every other wake whose start never ran.
const WAKE_DID_NOT_START: &str = "the wake did not start";
const WAKE_ENDED_ON_HOLD: &str = "the wake ended on hold";
pub const NO_LONGER_ASLEEP_REASON: &str = "the agent is no longer asleep";
/// The refusal of a second press while a wake still starts: the stored status
/// reads `asleep` or going to sleep, so "no longer asleep" would be false.
pub const ALREADY_BEING_WOKEN_REASON: &str = "the agent is already being woken";

/// What a bulk resume needs while it runs, after its request was answered.
#[derive(Clone)]
pub struct ResumeContext {
    pub agents: AgentGateway,
    pub store: Arc<dyn AgentStore>,
    /// The sweep results of `lost` sessions, for `resume.plan` (0017/D8).
    pub processes: Arc<SessionProcessRepository>,
    pub holds: Arc<HoldService>,
    pub events: EventHub,
    pub alerts: StorageAlerts,
    /// How long a start is watched for an end by itself (0013 A2).
    pub check_period: Duration,
    /// The names of schedules, so the entry of a wake that a schedule makes
    /// names it (0025 D7).
    pub labels: ScheduleLabels,
    /// The agents whose waiting entries stay kept while a resume checks them
    /// (0063/D4); the directive target bridge reads the same guard.
    pub guard: ResumeGuard,
    /// The one wake per agent that every wake path claims or joins (0059/D2).
    pub book: WakeBook,
    /// The settle step of a wake that ends on hold or never starts (0059/D8).
    pub settler: Arc<dyn WakeSettler>,
    /// The session whose end by itself a wake on directive reports.
    pub sessions: Arc<dyn SessionStore>,
    /// Writes the entry of a person who joins a wake on directive.
    pub recorder: WakeRecorder,
    /// The reason of each keep-awake start in flight, for its record entry
    /// (0088/FR-002, FR-003).
    pub office_labels: OfficeLabels,
    /// When the office last made a keep-awake start of each agent (0088).
    pub office_starts: OfficeStarts,
}

/// The times in which the office made its last keep-awake starts of an agent.
/// The end of a continue may be judged only after its fallback began, so more
/// than the last one is kept. The status order lets no other start of that
/// agent run inside such a time, so a session that started in it is the
/// office's own.
#[derive(Clone, Default)]
pub struct OfficeStarts {
    spans: Arc<Mutex<HashMap<AgentId, Vec<StartSpan>>>>,
}

/// A continue and its one fallback (0013/FR-004).
const KEPT_START_SPANS: usize = 2;

#[derive(Debug, Clone, Copy)]
struct StartSpan {
    began_at: Timestamp,
    /// `None` while the start is still being made.
    answered_at: Option<Timestamp>,
}

impl OfficeStarts {
    pub(super) fn begin(&self, agent_id: AgentId, now: Timestamp) {
        let span = StartSpan {
            began_at: now,
            answered_at: None,
        };
        let mut spans = self.locked();
        let spans = spans.entry(agent_id).or_default();
        if spans.len() == KEPT_START_SPANS {
            spans.remove(0);
        }
        spans.push(span);
    }

    pub(super) fn answered(&self, agent_id: AgentId, now: Timestamp) {
        if let Some(span) = self
            .locked()
            .get_mut(&agent_id)
            .and_then(|spans| spans.last_mut())
        {
            span.answered_at = Some(now);
        }
    }

    pub(super) fn holds(&self, agent_id: AgentId, session_started_at: Timestamp) -> bool {
        self.locked().get(&agent_id).is_some_and(|spans| {
            spans.iter().any(|span| {
                session_started_at >= span.began_at
                    && span
                        .answered_at
                        .is_none_or(|answered_at| session_started_at <= answered_at)
            })
        })
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<AgentId, Vec<StartSpan>>> {
        self.spans.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The record label of the office's own start of an agent, kept while that
/// start runs: the start reads it on its blocking thread, where the actor
/// scope of the caller does not reach.
#[derive(Clone, Default)]
pub struct OfficeLabels {
    labels: Arc<Mutex<HashMap<AgentId, &'static str>>>,
}

impl OfficeLabels {
    pub fn set(&self, agent_id: AgentId, label: &'static str) {
        self.locked().insert(agent_id, label);
    }

    pub fn clear(&self, agent_id: AgentId) {
        self.locked().remove(&agent_id);
    }

    fn get(&self, agent_id: AgentId) -> Option<&'static str> {
        self.locked().get(&agent_id).copied()
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<AgentId, &'static str>> {
        self.labels.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn now() -> Timestamp {
    Timestamp::from_unix_millis(now_millis())
}

/// The person action that a watch follows: the bulk resume of 0013 or the
/// wake of an asleep agent (0018/FR-007). Both start the same way and fall
/// back the same way; only the event and the hold reason name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Resume,
    Wake,
    /// The wake that a directive or a report makes (0059): it never falls back
    /// to a new session and never holds, until the person joins it, and then
    /// it goes on as `Wake`.
    DirectiveWake,
}

impl Flow {
    const fn first_request(self) -> &'static str {
        match self {
            Self::Resume => RESUME_REQUEST,
            Self::Wake | Self::DirectiveWake => WAKE_REQUEST,
        }
    }

    const fn result_event(self) -> &'static str {
        match self {
            Self::Resume => RESUME_RESULT_EVENT,
            Self::Wake | Self::DirectiveWake => WAKE_RESULT_EVENT,
        }
    }

    const fn failure_lead(self) -> &'static str {
        match self {
            Self::Resume => "the resume failed",
            Self::Wake | Self::DirectiveWake => "the wake failed",
        }
    }
}

/// One `resume.result` or `wake.result` (resume and sleep protocol
/// contracts).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumeResult {
    Checking {
        continued: bool,
        reason: Option<String>,
    },
    Continued,
    NewSession {
        reason: Option<String>,
    },
    Held {
        reason: String,
    },
    Skipped {
        reason: String,
    },
    /// A wake on directive was claimed (not final).
    Waking,
    /// A wake on directive did not continue the session (0059/FR-004).
    NotContinued {
        reason: String,
    },
    /// A wake on directive found the agent awake before its start.
    NoLongerAsleep,
}

impl ResumeResult {
    #[must_use]
    pub fn event(&self, flow: Flow, agent_id: AgentId) -> Event {
        let mut fields = Map::new();
        fields.insert("agent_id".to_owned(), json!(agent_id.to_string()));
        fields.insert("result".to_owned(), json!(self.name()));
        fields.insert(
            "is_final".to_owned(),
            json!(!matches!(self, Self::Checking { .. } | Self::Waking)),
        );
        if let Self::Checking { continued, .. } = self {
            fields.insert("continued".to_owned(), json!(continued));
        }
        if let Some(reason) = self.reason() {
            fields.insert("reason".to_owned(), json!(reason));
        }
        Event::new(flow.result_event(), fields)
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Checking { .. } => "checking",
            Self::Continued => "continued",
            Self::NewSession { .. } => "new_session",
            Self::Held { .. } => "held",
            Self::Skipped { .. } => "skipped",
            Self::Waking => "waking",
            Self::NotContinued { .. } => STAGE_NOT_CONTINUED,
            Self::NoLongerAsleep => "no_longer_asleep",
        }
    }

    fn reason(&self) -> Option<&str> {
        match self {
            Self::Checking { reason, .. } | Self::NewSession { reason } => reason.as_deref(),
            Self::Held { reason } | Self::Skipped { reason } | Self::NotContinued { reason } => {
                Some(reason)
            }
            Self::Continued | Self::Waking | Self::NoLongerAsleep => None,
        }
    }
}

/// One start of a bulk resume, read from the `agent.resume` answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    pub session_id: String,
    pub continued: bool,
    pub reason: Option<String>,
    /// The text of a start that never ran, from the session's exit result.
    pub did_not_start: Option<String>,
}

impl Started {
    /// `None` when the answer is not a session.
    #[must_use]
    pub fn from_answer(result: &Value) -> Option<Self> {
        let session_id = result.get("id")?.as_str()?.to_owned();
        let did_not_start = result
            .get("exit_result")
            .and_then(Value::as_str)
            .and_then(|text| text.strip_prefix(SPAWN_ERROR_PREFIX))
            .map(str::to_owned);
        Some(Self {
            session_id,
            continued: result.get("continued").and_then(Value::as_bool) == Some(true),
            reason: result
                .get("reason")
                .and_then(Value::as_str)
                .map(str::to_owned),
            did_not_start,
        })
    }

    fn checking(&self) -> ResumeResult {
        ResumeResult::Checking {
            continued: self.continued,
            reason: self.reason.clone(),
        }
    }

    /// The final result when the session ran through its check period, or
    /// the user acted on the agent meanwhile.
    fn settled(&self) -> ResumeResult {
        if self.continued {
            ResumeResult::Continued
        } else {
            ResumeResult::NewSession {
                reason: self.reason.clone(),
            }
        }
    }
}

/// How a watched session's check period ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEnd {
    /// The CLI ended by itself, or never started.
    ByItself { after: Duration },
    /// The user stopped the agent or the server stopped: not a refusal.
    ByOthers,
    /// The period passed with the session running, or the user started
    /// something else on the agent.
    StillRunning,
}

/// The end that an agent status means, or `None` for a running status.
#[must_use]
pub fn end_of(status: &str, after: Duration) -> Option<SessionEnd> {
    match status {
        "exited" | "failed" => Some(SessionEnd::ByItself { after }),
        "stopped" | "interrupted" => Some(SessionEnd::ByOthers),
        _ => None,
    }
}

/// Why the office held an agent whose new session failed too (0013/FR-005,
/// 0018/FR-007).
#[must_use]
pub fn hold_reason(flow: Flow, fresh: &Started, end: SessionEnd) -> String {
    let lead = flow.failure_lead();
    match (&fresh.did_not_start, end) {
        (Some(text), _) => format!("{lead}: the new session did not start: {text}"),
        (None, SessionEnd::ByItself { after }) => format!(
            "{lead}: the new session ended {} s after its start",
            after.as_secs()
        ),
        (None, _) => format!("{lead}: the new session ended"),
    }
}

/// The hold reason when the new session after a refused continue could not
/// be started at all, so the agent is not left as "continued" (FR-005).
#[must_use]
pub fn fallback_refused_reason(flow: Flow, refusal: &str) -> String {
    format!(
        "{}: the new session did not start: {refusal}",
        flow.failure_lead()
    )
}

/// True when a refused fallback start means the person acted on the agent
/// after the refused session, or deleted it: the person's action wins.
fn is_changed_by_person(code: ErrorCode) -> bool {
    matches!(code, ErrorCode::Conflict | ErrorCode::NotFound)
}

/// True when the fallback start was refused because the server is stopping.
/// That is no result of the agent: no hold is kept that the person would have
/// to clear after the restart.
fn is_server_stopping(code: ErrorCode) -> bool {
    matches!(code, ErrorCode::Stopping)
}

/// Starts the agents one after another and watches each start on a task of
/// its own (0013 D3), so a slow check never delays the next start. The first
/// starts run for `actor`: the person, or the agent whose continue it is
/// (0074/FR-009).
pub async fn run_resume(context: ResumeContext, order: Vec<AgentId>, actor: Actor) {
    for agent_id in order {
        // Subscribed before the start, so no status of this start is missed.
        let statuses = context.events.subscribe();
        // Before the start: a continue that the CLI refuses at once can show
        // `exited` before the start answers, and the entries must stay kept.
        let guarded = context.guard.add(agent_id);
        match context.first_start(Flow::Resume, agent_id, actor).await {
            Ok(started) => {
                let guarded = guard_after_start(guarded, &started);
                tokio::spawn(context.clone().watch(
                    Flow::Resume,
                    agent_id,
                    statuses,
                    started,
                    WatchEnd {
                        _guarded: guarded,
                        final_result: None,
                        ticket: None,
                    },
                ));
            }
            Err(reason) => {
                drop(guarded);
                context.publish(Flow::Resume, agent_id, &ResumeResult::Skipped { reason });
            }
        }
    }
}

/// Keeps the guard of a start that continued the session, whose check period
/// the watch covers; a new session has no continue to check, so its guard ends
/// here (0063/D4).
fn guard_after_start(guarded: GuardedResume, started: &Started) -> Option<GuardedResume> {
    started.continued.then_some(guarded)
}

/// What a caller of a wake sees of a refused first start once the wake has
/// ended (`end_refused_wake`).
#[derive(Debug)]
pub struct WakeRefusal {
    pub reason: String,
    /// The server is stopping: the refusal says nothing of the agent.
    pub is_server_stopping: bool,
}

/// The first start of a wake was refused. The wake is not over for its
/// holder: the ticket comes back with the error, and the holder gives it to
/// `ResumeContext::end_refused_wake` or handles the end itself (0059/D4).
pub struct RefusedWake {
    pub code: ErrorCode,
    pub reason: String,
    pub ticket: WakeTicket,
}

/// The answer of a first start that ran, with the ticket of its wake.
struct WakeStart {
    answer: Value,
    started: Started,
    statuses: broadcast::Receiver<Arc<str>>,
    ticket: WakeTicket,
}

/// What a watch needs from the host. `ResumeContext` is the one real
/// implementation; the tests run the same flow over a fake.
trait WatchSteps: Sync {
    fn book(&self) -> &WakeBook;
    /// Every event from now on.
    fn subscribe(&self) -> broadcast::Receiver<Arc<str>>;
    fn publish(&self, flow: Flow, agent_id: AgentId, result: &ResumeResult);
    fn send_request(
        &self,
        kind: &str,
        fields: Map<String, Value>,
        actor: Actor,
    ) -> impl Future<Output = Response> + Send;
    /// Waits for the agent's next ending status within the check period.
    fn wait_for_end(
        &self,
        statuses: &mut broadcast::Receiver<Arc<str>>,
        agent_id: AgentId,
        started: &Started,
    ) -> impl Future<Output = SessionEnd> + Send;
    /// The one new session after a refused continue, as the office.
    fn fall_back(
        &self,
        agent_id: AgentId,
        refused: &Started,
    ) -> impl Future<Output = Result<Started, (ErrorCode, String)>> + Send;
    /// Puts the agent on hold; the result says whether it was kept.
    fn hold(&self, agent_id: AgentId, reason: String) -> impl Future<Output = ResumeResult> + Send;
    /// The settle step of the wake; true when it took the entries.
    fn settle(
        &self,
        agent_id: AgentId,
        reason: String,
        scope: SettleScope,
        kind: SettleKind,
        ticket: &WakeTicket,
    ) -> impl Future<Output = bool> + Send;
    /// Why the session ended, from its record.
    fn session_refusal(&self, session_id: &str) -> impl Future<Output = Option<String>> + Send;
    /// The agent's status from the store, for when events were missed.
    fn stored_status(&self, agent_id: AgentId) -> impl Future<Output = Option<String>> + Send;
}

impl ResumeContext {
    /// Wakes one asleep agent for `actor` (0018/FR-007): the person, or a
    /// schedule run (0025/FR-010). The first start answers the request, and
    /// its watch runs on a task of its own with the 0013 fallback and hold. The
    /// watch owns `ticket`; a refused first start gives it back.
    ///
    /// # Errors
    /// The refusal of the first start, for example "the agent is no longer
    /// asleep", with the ticket.
    pub async fn wake(
        &self,
        agent_id: AgentId,
        actor: Actor,
        ticket: WakeTicket,
    ) -> Result<Value, RefusedWake> {
        let start = begin_wake(self, Flow::Wake, agent_id, actor, Map::new(), ticket).await?;
        Ok(self.spawn_watch(Flow::Wake, agent_id, start, None))
    }

    /// Wakes the agent for `actor` as `wake` does, and hands the final result
    /// of the watch to the receiver, whichever way the watch ends: a watch
    /// that ends without a result drops the sender, which the receiver shows
    /// as an error (read it as `WakeResult::Unfinished`). The result does not
    /// travel by the event broadcast, so a lagging subscriber cannot lose it
    /// (0055/D7).
    ///
    /// # Errors
    /// The refusal of the first start, with the ticket; no watch runs then.
    pub async fn wake_with_result(
        &self,
        agent_id: AgentId,
        actor: Actor,
        ticket: WakeTicket,
    ) -> Result<oneshot::Receiver<WakeResult>, RefusedWake> {
        let (sender, receiver) = oneshot::channel();
        let start = begin_wake(self, Flow::Wake, agent_id, actor, Map::new(), ticket).await?;
        self.spawn_watch(Flow::Wake, agent_id, start, Some(sender));
        Ok(receiver)
    }

    /// Wakes the agent for `actor` and waits for the final `wake.result` of
    /// its watch, so a schedule run goes on only when the agent runs again
    /// (0025/FR-010). The wait ends with `Unfinished` when the watch gives no
    /// final result within two check periods and a margin, or when events are
    /// dropped.
    ///
    /// # Errors
    /// The refusal of the first start, with the ticket.
    pub async fn wake_and_wait(
        &self,
        agent_id: AgentId,
        actor: Actor,
        ticket: WakeTicket,
    ) -> Result<WakeResult, RefusedWake> {
        // Subscribed before the wake, so no result of this wake is missed.
        let mut results = self.events.subscribe();
        self.wake(agent_id, actor, ticket).await?;
        let deadline = Instant::now() + self.check_period * 2 + WAKE_WAIT_MARGIN;
        loop {
            match timeout_at(deadline, results.recv()).await {
                Err(_elapsed) => return Ok(WakeResult::Unfinished),
                Ok(Ok(event)) => {
                    if let Some(result) = final_wake_result(&event, agent_id) {
                        return Ok(result);
                    }
                }
                // Events were dropped, and the final result may be one of
                // them: the caller looks at the agent instead of waiting.
                Ok(Err(RecvError::Lagged(_) | RecvError::Closed)) => {
                    return Ok(WakeResult::Unfinished);
                }
            }
        }
    }

    /// Wakes the agent for a directive or a report and follows the wake to its
    /// end on this task, so the final result does not depend on the event
    /// broadcast. `continue_only` never starts a new session (0059/FR-001).
    ///
    /// # Errors
    /// The refusal of the first start, with the ticket.
    pub async fn wake_directive(
        &self,
        agent_id: AgentId,
        ticket: WakeTicket,
        actor: Actor,
        detail: &str,
        continue_only: bool,
    ) -> Result<ResumeResult, RefusedWake> {
        wake_directive_on(self, agent_id, ticket, actor, detail, continue_only).await
    }

    /// The end of a wake on directive whose continue was refused. When the
    /// settle step took the entries, or nobody joined the wake, it ends with
    /// `not_continued`. Otherwise the person joined, and the wake goes on as a
    /// normal wake by the office on this task (0059/OD-16, F13).
    ///
    /// # Errors
    /// The refusal of the normal start, with the ticket.
    pub async fn wake_after_refused_continue(
        &self,
        agent_id: AgentId,
        ticket: WakeTicket,
        reason: String,
        settled: bool,
        detail: &str,
    ) -> Result<ResumeResult, RefusedWake> {
        wake_after_refused_continue_on(self, agent_id, ticket, reason, settled, detail).await
    }

    /// The person's press or answer made the wake on directive of `agent_id`
    /// the person's: records the join and shows the stage the wake is in, so
    /// the view needs no press of its own to follow it (0059/OD-8, contracts
    /// 4.4).
    pub async fn record_join(&self, ticket: TicketKey, cause: WakeCause, stage: WakeStage) {
        let agent_id = ticket.agent_id();
        // Before the slow write, so the final result cannot come first.
        publish_join_stage(self, ticket, stage);
        let recorder = self.recorder.clone();
        if let Err(error) = spawn_blocking(move || recorder.record_join(agent_id, &cause)).await {
            self.book
                .report_error(&format!("the entry of a joined wake failed: {error}"));
        }
    }

    /// The end of a wake whose first start was refused, for a holder that has
    /// no end of its own (0059/D4). Gives what the caller shows.
    pub async fn end_refused_wake(&self, refused: RefusedWake) -> WakeRefusal {
        end_refused(self, refused).await
    }

    /// The first start, as `actor` (0013/FR-003, 0018/FR-007).
    async fn first_start(
        &self,
        flow: Flow,
        agent_id: AgentId,
        actor: Actor,
    ) -> Result<Started, String> {
        self.start(flow.first_request(), agent_id, None, actor)
            .await
            .map_err(|(_, message)| message)
    }

    async fn start(
        &self,
        kind: &str,
        agent_id: AgentId,
        after_session: Option<&str>,
        actor: Actor,
    ) -> Result<Started, (ErrorCode, String)> {
        let mut fields = Map::new();
        fields.insert("agent_id".to_owned(), json!(agent_id.to_string()));
        if let Some(session_id) = after_session {
            fields.insert("after_session".to_owned(), json!(session_id));
        }
        match self.ask(kind, fields, actor).await {
            Response::Success { result, .. } => Started::from_answer(&result).ok_or_else(|| {
                (
                    ErrorCode::Internal,
                    "the start answered without a session".to_owned(),
                )
            }),
            Response::Failure { code, message, .. } => Err((code, message)),
        }
    }

    /// Runs `agent.resume` or `agent.wake` through the agent gateway, which
    /// keeps the status order, the stopping refusal, the events, and the
    /// action record.
    async fn ask(&self, kind: &str, fields: Map<String, Value>, actor: Actor) -> Response {
        let agents = self.agents.clone();
        let request = Request {
            id: OWN_REQUEST_ID,
            kind: kind.to_owned(),
            fields,
        };
        let kept_awake = request
            .fields
            .get("agent_id")
            .and_then(Value::as_str)
            .and_then(|text| AgentId::from_str(text).ok())
            .filter(|_| actor == Actor::Office);
        let label = match actor {
            Actor::Schedule(schedule) => self.labels.get(schedule),
            Actor::Office => kept_awake
                .and_then(|agent_id| self.office_labels.get(agent_id))
                .map(Arc::from),
            Actor::User | Actor::Agent(_) => None,
        };
        if let Some(agent_id) = kept_awake {
            self.office_starts.begin(agent_id, now());
        }
        let response = spawn_blocking(move || {
            let _scope = match label {
                Some(label) => ActorScope::enter_labeled(actor, label),
                None => ActorScope::enter(actor),
            };
            agents.run(&request)
        })
        .await
        .unwrap_or_else(|error| {
            Response::failure(
                OWN_REQUEST_ID,
                ErrorCode::Internal,
                format!("the start task failed: {error}"),
            )
        });
        if let Some(agent_id) = kept_awake {
            self.office_starts.answered(agent_id, now());
        }
        response
    }

    /// Moves the wake to a task of its own and gives the answer of its first
    /// start.
    fn spawn_watch(
        &self,
        flow: Flow,
        agent_id: AgentId,
        start: WakeStart,
        final_result: Option<oneshot::Sender<WakeResult>>,
    ) -> Value {
        let WakeStart {
            answer,
            started,
            statuses,
            ticket,
        } = start;
        tokio::spawn(self.clone().watch(
            flow,
            agent_id,
            statuses,
            started,
            WatchEnd {
                _guarded: None,
                final_result,
                ticket: Some(ticket),
            },
        ));
        answer
    }

    /// Runs `follow` and hands its final result on `end`. The resume guard of
    /// a continue, when there is one, is held until the watch ends, whichever
    /// way it ends (0063/D4).
    async fn watch(
        self,
        flow: Flow,
        agent_id: AgentId,
        statuses: broadcast::Receiver<Arc<str>>,
        first: Started,
        end: WatchEnd,
    ) {
        let last = watch_to_end(&self, flow, agent_id, statuses, first, end.ticket).await;
        if let Some(sender) = end.final_result {
            // The receiver is gone when its waiter gave up: nobody to tell.
            let _ = sender.send(WakeResult::of_final(last));
        }
    }

    fn hold_failed(&self, reason: &str, error: &str) -> String {
        self.alerts.report_disk_failure(&format!(
            "the hold of a failed resume or wake could not be stored: {error}"
        ));
        format!("{reason}; the hold could not be stored: {error}")
    }
}

impl WatchSteps for ResumeContext {
    fn book(&self) -> &WakeBook {
        &self.book
    }

    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        self.events.subscribe()
    }

    fn publish(&self, flow: Flow, agent_id: AgentId, result: &ResumeResult) {
        self.events.publish(&result.event(flow, agent_id));
    }

    async fn send_request(&self, kind: &str, fields: Map<String, Value>, actor: Actor) -> Response {
        self.ask(kind, fields, actor).await
    }

    /// The status bridge publishes the ending status only after it stored the
    /// exit (D4).
    async fn wait_for_end(
        &self,
        statuses: &mut broadcast::Receiver<Arc<str>>,
        agent_id: AgentId,
        started: &Started,
    ) -> SessionEnd {
        let began = Instant::now();
        if started.did_not_start.is_some() {
            return SessionEnd::ByItself {
                after: Duration::ZERO,
            };
        }
        let deadline = began + self.check_period;
        loop {
            let status = match timeout_at(deadline, statuses.recv()).await {
                Err(_elapsed) => return SessionEnd::StillRunning,
                Ok(Ok(event)) => status_of(&event, agent_id),
                Ok(Err(RecvError::Lagged(_))) => self.stored_status(agent_id).await,
                Ok(Err(RecvError::Closed)) => return SessionEnd::ByOthers,
            };
            if let Some(end) = status.and_then(|status| end_of(&status, began.elapsed())) {
                return end;
            }
        }
    }

    async fn fall_back(
        &self,
        agent_id: AgentId,
        refused: &Started,
    ) -> Result<Started, (ErrorCode, String)> {
        self.start(
            RESUME_REQUEST,
            agent_id,
            Some(&refused.session_id),
            Actor::Office,
        )
        .await
    }

    /// Puts the agent on hold with the reason (FR-005). An agent already on
    /// hold gets no second hold and no second notification (A9).
    async fn hold(&self, agent_id: AgentId, reason: String) -> ResumeResult {
        let holds = Arc::clone(&self.holds);
        let stored_reason = reason.clone();
        let outcome = spawn_blocking(move || holds.hold_by_office(agent_id, &stored_reason)).await;
        let reason = match outcome {
            Ok(Ok(Some(_))) => reason,
            Ok(Ok(None)) => format!("{reason}; the agent was already on hold"),
            Ok(Err(error)) => self.hold_failed(&reason, &error.to_string()),
            Err(error) => self.hold_failed(&reason, &error.to_string()),
        };
        ResumeResult::Held { reason }
    }

    async fn settle(
        &self,
        agent_id: AgentId,
        reason: String,
        scope: SettleScope,
        kind: SettleKind,
        ticket: &WakeTicket,
    ) -> bool {
        let settler = Arc::clone(&self.settler);
        let mark = SettleMark::new(ticket, kind);
        spawn_blocking(move || settler.settle(agent_id, &reason, scope, &mark))
            .await
            .unwrap_or_else(|error| {
                self.book
                    .report_error(&format!("the settle step of a wake failed: {error}"));
                // False means the person joined; a failed step says nothing
                // about that, so the wake ends unless the person did join.
                !self.book.person_joined(ticket)
            })
    }

    async fn session_refusal(&self, session_id: &str) -> Option<String> {
        let id = SessionId::from_str(session_id).ok()?;
        let sessions = Arc::clone(&self.sessions);
        let session = spawn_blocking(move || sessions.find(id))
            .await
            .ok()?
            .ok()??;
        refusal_reason(&session)
    }

    async fn stored_status(&self, agent_id: AgentId) -> Option<String> {
        let store = Arc::clone(&self.store);
        spawn_blocking(move || store.find(agent_id))
            .await
            .ok()?
            .ok()?
            .map(|agent| agent.status.as_str().to_owned())
    }
}

/// The wake on directive over any host: the first start, then the watch on
/// this task. The final result comes from the watch itself and never from the
/// event bus, which can drop events.
async fn wake_directive_on<S: WatchSteps>(
    steps: &S,
    agent_id: AgentId,
    ticket: WakeTicket,
    actor: Actor,
    detail: &str,
    continue_only: bool,
) -> Result<ResumeResult, RefusedWake> {
    let mut extra = Map::new();
    if continue_only {
        extra.insert("continue_only".to_owned(), json!(true));
    }
    extra.insert("detail".to_owned(), json!(detail));
    let flow = Flow::DirectiveWake;
    let start = begin_wake(steps, flow, agent_id, actor, extra, ticket).await?;
    let WakeStart {
        started,
        statuses,
        ticket,
        ..
    } = start;
    Ok(watch_to_end(steps, flow, agent_id, statuses, started, Some(ticket)).await)
}

async fn wake_after_refused_continue_on<S: WatchSteps>(
    steps: &S,
    agent_id: AgentId,
    ticket: WakeTicket,
    reason: String,
    settled: bool,
    detail: &str,
) -> Result<ResumeResult, RefusedWake> {
    // A settle step that failed says false as well: only the book knows that
    // the person joined, and a wake nobody joined starts no new session.
    if settled || !steps.book().person_joined(&ticket) {
        let result = ResumeResult::NotContinued { reason };
        steps.publish(Flow::DirectiveWake, agent_id, &result);
        ticket.finish(Some(result.clone()));
        return Ok(result);
    }
    let start = begin_wake(
        steps,
        Flow::Wake,
        agent_id,
        Actor::Office,
        Map::from_iter([("detail".to_owned(), json!(detail))]),
        ticket,
    )
    .await?;
    let WakeStart {
        started,
        statuses,
        ticket,
        ..
    } = start;
    Ok(watch_to_end(steps, Flow::Wake, agent_id, statuses, started, Some(ticket)).await)
}

/// Sends the first request of a wake, with the ticket of the wake kept for its
/// watch or given back with the refusal.
async fn begin_wake<S: WatchSteps>(
    steps: &S,
    flow: Flow,
    agent_id: AgentId,
    actor: Actor,
    mut fields: Map<String, Value>,
    ticket: WakeTicket,
) -> Result<WakeStart, RefusedWake> {
    // Subscribed before the start, so no status of this start is missed.
    let statuses = steps.subscribe();
    fields.insert("agent_id".to_owned(), json!(agent_id.to_string()));
    match steps
        .send_request(flow.first_request(), fields, actor)
        .await
    {
        Response::Success { result, .. } => match Started::from_answer(&result) {
            Some(started) => Ok(WakeStart {
                answer: result,
                started,
                statuses,
                ticket,
            }),
            None => Err(RefusedWake {
                code: ErrorCode::Internal,
                reason: "the wake answered without a session".to_owned(),
                ticket,
            }),
        },
        Response::Failure { code, message, .. } => Err(RefusedWake {
            code,
            reason: message,
            ticket,
        }),
    }
}

/// The one rule for a ticket whose first start was refused (0059/D4). The
/// server stopping, or an agent that is no longer asleep, only ends the wake.
/// Any other refusal while the agent is still asleep is a session that did
/// not start: the settle step takes the entries of the wake, and a wake on
/// directive ends with `not_continued` so a view that showed "waking" gets an
/// end.
async fn end_refused<S: WatchSteps>(steps: &S, refused: RefusedWake) -> WakeRefusal {
    let RefusedWake {
        code,
        reason,
        ticket,
    } = refused;
    let refusal = WakeRefusal {
        reason,
        is_server_stopping: is_server_stopping(code),
    };
    let agent_id = ticket.agent_id();
    let is_asleep = steps.stored_status(agent_id).await.as_deref() == Some(STATUS_ASLEEP);
    if refusal.is_server_stopping {
        ticket.finish(None);
        return refusal;
    }
    if !is_asleep {
        // A person who joined sees "waking": that view needs an end.
        let final_result = steps
            .book()
            .person_joined_directive_wake(&ticket)
            .then_some(ResumeResult::NoLongerAsleep);
        if let Some(result) = &final_result {
            steps.publish(Flow::DirectiveWake, agent_id, result);
        }
        ticket.finish(final_result);
        return refusal;
    }
    let on_directive = ticket.cause().is_directive_or_report();
    let reason = settle_refused(steps, agent_id, &refusal.reason, &ticket).await;
    let final_result = on_directive.then_some(ResumeResult::NotContinued { reason });
    if let Some(result) = &final_result {
        steps.publish(Flow::DirectiveWake, agent_id, result);
    }
    ticket.finish(final_result);
    refusal
}

/// The settle step of a wake whose first start was refused. Gives the text of
/// the end. A wake on directive settles first with its own scope; when that
/// step finds a person entry, the wake is the person's and settles again with
/// the held scope, so no entry waits with no wake.
async fn settle_refused<S: WatchSteps>(
    steps: &S,
    agent_id: AgentId,
    refusal: &str,
    ticket: &WakeTicket,
) -> String {
    if steps.book().is_wake_on_directive(ticket) {
        let reason = format!("{CONTINUE_DID_NOT_START}: {refusal}");
        let took = steps
            .settle(
                agent_id,
                reason.clone(),
                SettleScope::DirectiveWake,
                SettleKind::MarkSettling,
                ticket,
            )
            .await;
        if took {
            return reason;
        }
    }
    let reason = format!("{WAKE_DID_NOT_START}: {refusal}");
    steps
        .settle(
            agent_id,
            reason.clone(),
            SettleScope::HeldWake,
            SettleKind::MarkSettling,
            ticket,
        )
        .await;
    reason
}

/// Follows the wake to its end and then settles or finishes it: a `Held` end
/// is settled (0059/D8), every other end only finishes the wake in the book.
/// Gives the final result that it published.
async fn watch_to_end<S: WatchSteps>(
    steps: &S,
    flow: Flow,
    agent_id: AgentId,
    statuses: broadcast::Receiver<Arc<str>>,
    first: Started,
    ticket: Option<WakeTicket>,
) -> ResumeResult {
    let last = follow(steps, flow, agent_id, statuses, first, ticket.as_ref()).await;
    if let Some(ticket) = ticket {
        end_wake(steps, ticket, &last).await;
    }
    last
}

async fn end_wake<S: WatchSteps>(steps: &S, ticket: WakeTicket, last: &ResumeResult) {
    if let ResumeResult::Held { reason } = last {
        let reason = format!("{WAKE_ENDED_ON_HOLD}: {reason}");
        let agent_id = ticket.agent_id();
        steps
            .settle(
                agent_id,
                reason,
                SettleScope::HeldWake,
                SettleKind::MarkSettling,
                &ticket,
            )
            .await;
    }
    ticket.finish(Some(last.clone()));
}

/// Watches the first start and, when the CLI refuses, the one new
/// session after it (FR-004, FR-005). Never a third start (A8). A wake on
/// directive that the person has not joined ends in `not_continued` instead
/// of the fallback and the hold (0059/FR-004). Gives the final result that it
/// published.
async fn follow<S: WatchSteps>(
    steps: &S,
    flow: Flow,
    agent_id: AgentId,
    mut statuses: broadcast::Receiver<Arc<str>>,
    first: Started,
    ticket: Option<&WakeTicket>,
) -> ResumeResult {
    if let Some(ticket) = ticket {
        steps.book().set_stage(ticket, WakeStage::Checking);
    }
    steps.publish(flow, agent_id, &first.checking());
    let first_end = steps.wait_for_end(&mut statuses, agent_id, &first).await;
    if !matches!(first_end, SessionEnd::ByItself { .. }) {
        return publish_final(steps, flow, agent_id, first.settled());
    }
    let flow = match flow {
        Flow::DirectiveWake => {
            let reason = settled_not_continued(steps, agent_id, &first, ticket).await;
            if let Some(reason) = reason {
                let result = ResumeResult::NotContinued { reason };
                return publish_final(steps, flow, agent_id, result);
            }
            Flow::Wake
        }
        Flow::Resume | Flow::Wake => flow,
    };
    if !first.continued {
        let held = steps
            .hold(agent_id, hold_reason(flow, &first, first_end))
            .await;
        return publish_final(steps, flow, agent_id, held);
    }
    // A new subscription: a status of the first start that is still
    // queued (a start that never ran ends without a wait) must not be
    // read as the end of the new session.
    let mut statuses = steps.subscribe();
    let fresh = match steps.fall_back(agent_id, &first).await {
        Ok(fresh) => fresh,
        Err((code, _)) if is_changed_by_person(code) || is_server_stopping(code) => {
            return publish_final(steps, flow, agent_id, first.settled());
        }
        Err((_, refusal)) => {
            let held = steps
                .hold(agent_id, fallback_refused_reason(flow, &refusal))
                .await;
            return publish_final(steps, flow, agent_id, held);
        }
    };
    steps.publish(flow, agent_id, &fresh.checking());
    let fresh_end = steps.wait_for_end(&mut statuses, agent_id, &fresh).await;
    if matches!(fresh_end, SessionEnd::ByItself { .. }) {
        let held = steps
            .hold(agent_id, hold_reason(flow, &fresh, fresh_end))
            .await;
        publish_final(steps, flow, agent_id, held)
    } else {
        publish_final(steps, flow, agent_id, fresh.settled())
    }
}

/// The settle step at the point where the wake would fall back or hold:
/// `Some(reason)` when it took the entries and the wake ends, `None` when the
/// person joined and the wake goes on as the person's.
async fn settled_not_continued<S: WatchSteps>(
    steps: &S,
    agent_id: AgentId,
    first: &Started,
    ticket: Option<&WakeTicket>,
) -> Option<String> {
    let ticket = ticket?;
    let reason = not_continued_reason(steps, first).await;
    steps
        .settle(
            agent_id,
            reason.clone(),
            SettleScope::DirectiveWake,
            SettleKind::BeginSettle,
            ticket,
        )
        .await
        .then_some(reason)
}

/// Why the continue did not hold (contracts section 6).
async fn not_continued_reason<S: WatchSteps>(steps: &S, first: &Started) -> String {
    if let Some(text) = &first.did_not_start {
        return format!("{CONTINUE_DID_NOT_START}: {text}");
    }
    let ended = steps.session_refusal(&first.session_id).await;
    format!(
        "{NOT_CONTINUED_LEAD}: {}",
        ended.as_deref().unwrap_or(SESSION_ENDED_TEXT)
    )
}

fn publish_final<S: WatchSteps>(
    steps: &S,
    flow: Flow,
    agent_id: AgentId,
    result: ResumeResult,
) -> ResumeResult {
    steps.publish(flow, agent_id, &result);
    result
}

/// What a watch holds until it ends: the guard of a continue, the sender of its
/// final result when someone waits for it, and the ticket of its wake.
struct WatchEnd {
    /// Kept until the watch ends, whichever way it ends (0063/D4).
    _guarded: Option<GuardedResume>,
    final_result: Option<oneshot::Sender<WakeResult>>,
    /// `None` for the bulk resume only: every wake has one.
    ticket: Option<WakeTicket>,
}

/// What a view shows for a wake that is in `stage` now. A wake that checks
/// has continued the last session, which is all a wake on directive starts
/// before the person joins it.
/// Shows the stage a person joined, unless the wake has ended since: the
/// final result is already out, and a stage after it would stay on screen.
fn publish_join_stage<S: WatchSteps>(steps: &S, ticket: TicketKey, stage: WakeStage) {
    // By ticket: a later wake of the same agent must not show this stage.
    if steps.book().stage_of(ticket).is_some() {
        steps.publish(Flow::DirectiveWake, ticket.agent_id(), &stage_result(stage));
    }
}

fn stage_result(stage: WakeStage) -> ResumeResult {
    match stage {
        WakeStage::GoingToSleep | WakeStage::Waking => ResumeResult::Waking,
        WakeStage::Checking => ResumeResult::Checking {
            continued: true,
            reason: None,
        },
    }
}

/// The last word of a wake that a schedule run waits for (0025/FR-010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeResult {
    /// The agent runs again with its session continued.
    Continued,
    /// The agent runs again in a new session.
    NewSession,
    /// The wake ended on hold (0013/FR-005) or the session did not start.
    Held(String),
    /// The wake's first start was refused, for example because the agent is no
    /// longer asleep.
    Refused(String),
    /// A wake on directive did not continue the session (0059/FR-004).
    NotContinued(String),
    /// The watch gave no final result in time, or the events that carry it
    /// were dropped; the agent may be running.
    Unfinished,
}

impl WakeResult {
    /// The result as the answer to an agent's wake names it.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Continued => "continued",
            Self::NewSession => "new_session",
            Self::Held(_) => "held",
            Self::Refused(_) => "refused",
            Self::NotContinued(_) => STAGE_NOT_CONTINUED,
            Self::Unfinished => "unfinished",
        }
    }

    /// The result as text, with the reason where there is one (0018/FR-008).
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Continued => "the agent continued its last session".to_owned(),
            Self::NewSession => "the agent runs in a new session".to_owned(),
            Self::Held(reason) => format!("the agent is on hold: {reason}"),
            Self::Refused(reason) => format!("the wake was refused: {reason}"),
            Self::NotContinued(reason) => format!("the session was not continued: {reason}"),
            Self::Unfinished => {
                "the wake has not ended in time; the agent may be running".to_owned()
            }
        }
    }

    /// The stage that an item shows once the watch ended with this result.
    #[must_use]
    pub fn final_stage(&self) -> Option<&'static str> {
        match self {
            Self::Continued => Some(STAGE_CONTINUED),
            Self::NewSession => Some(STAGE_NEW_SESSION),
            Self::Held(_) => Some(STAGE_HELD),
            Self::Refused(_) | Self::NotContinued(_) | Self::Unfinished => None,
        }
    }

    /// The result of a watch that published `last`.
    pub(crate) fn of_final(last: ResumeResult) -> Self {
        match last {
            ResumeResult::Continued => Self::Continued,
            ResumeResult::NewSession { .. } => Self::NewSession,
            ResumeResult::Held { reason } => Self::Held(reason),
            ResumeResult::Skipped { reason } => Self::Refused(reason),
            ResumeResult::NotContinued { reason } => Self::NotContinued(reason),
            ResumeResult::NoLongerAsleep => Self::Refused(NO_LONGER_ASLEEP_REASON.to_owned()),
            // The watch ends on a final result only.
            ResumeResult::Checking { .. } | ResumeResult::Waking => Self::Unfinished,
        }
    }
}

/// The final `wake.result` of this agent that the event frame carries.
fn final_wake_result(event: &str, agent_id: AgentId) -> Option<WakeResult> {
    let body: Value = serde_json::from_str(event).ok()?;
    if body.get("type")?.as_str()? != WAKE_RESULT_EVENT
        || body.get("agent_id")?.as_str()? != agent_id.to_string()
        || !body.get("is_final")?.as_bool()?
    {
        return None;
    }
    let reason = body
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    match body.get("result")?.as_str()? {
        STAGE_CONTINUED => Some(WakeResult::Continued),
        STAGE_NEW_SESSION => Some(WakeResult::NewSession),
        STAGE_HELD => Some(WakeResult::Held(reason)),
        STAGE_NOT_CONTINUED => Some(WakeResult::NotContinued(reason)),
        _ => Some(WakeResult::Refused(reason)),
    }
}

/// The stage of a `wake.result` event of this agent, final or not, if it has
/// one of the six that an item shows.
#[must_use]
pub fn wake_stage_of(event: &str, agent_id: AgentId) -> Option<&'static str> {
    let body: Value = serde_json::from_str(event).ok()?;
    if body.get("type")?.as_str()? != WAKE_RESULT_EVENT
        || body.get("agent_id")?.as_str()? != agent_id.to_string()
    {
        return None;
    }
    match body.get("result")?.as_str()? {
        STAGE_WAKING => Some(STAGE_WAKING),
        STAGE_NO_LONGER_ASLEEP => Some(STAGE_NO_LONGER_ASLEEP),
        STAGE_CHECKING => Some(STAGE_CHECKING),
        STAGE_CONTINUED => Some(STAGE_CONTINUED),
        STAGE_NEW_SESSION => Some(STAGE_NEW_SESSION),
        STAGE_HELD => Some(STAGE_HELD),
        _ => None,
    }
}

/// The status of an `agent.status` event of this agent, or `None` for any
/// other event.
fn status_of(event: &str, agent_id: AgentId) -> Option<String> {
    let body: Value = serde_json::from_str(event).ok()?;
    if body.get("type")?.as_str()? != STATUS_EVENT
        || body.get("agent_id")?.as_str()? != agent_id.to_string()
    {
        return None;
    }
    Some(body.get("status")?.as_str()?.to_owned())
}

#[cfg(test)]
#[path = "resume_run.tests.rs"]
mod tests;
