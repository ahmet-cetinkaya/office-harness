// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::SessionId;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::HoldScope;
use kernel::{Actor, AgentId, Timestamp};
use serde_json::{Map, Value, json};
use tokio::task::spawn_blocking;
use wire::{ErrorCode, Request, Response};

use super::agent_requests::STOPPING_MESSAGE;
use super::resume_order::start_order;
use super::resume_run::{
    ALREADY_BEING_WOKEN_REASON, NO_LONGER_ASLEEP_REASON, ResumeContext, WakeResult, run_resume,
};
use super::unclean_stop::UncleanStop;
use crate::bridges::{Claim, WakeCause, WakeStage, WakeTicket};
use crate::sweep::{SweepGate, SweepState};

const RESUME_PLAN: &str = "resume.plan";
const RESUME_START: &str = "resume.start";
const SWEEP_STATE: &str = "sweep.state";
/// The wake of an asleep agent (0018) shares the 0013 start, watch, and
/// fallback, so this gateway answers it too.
const WAKE_START: &str = "wake.start";
const RESUME_REQUESTS: [&str; 4] = [RESUME_PLAN, RESUME_START, SWEEP_STATE, WAKE_START];
const AGENT_IDS_FIELD: &str = "agent_ids";
const AGENT_ID_FIELD: &str = "agent_id";
const MAX_AGENT_IDS: usize = 1000;
const SESSION_LIST: &str = "session.list";
const NOT_ASLEEP_REASON: &str = "the agent is not asleep";
const LOST_EXIT_RESULT: &str = "lost";
const ALREADY_RUNNING_REASON: &str = "the agent is already running";
const NOT_INTERRUPTED_REASON: &str = "the agent is no longer interrupted";
const NO_EARLIER_SESSION: &str = "the agent has no earlier session";

type Refusal = (ErrorCode, String);

/// What the start pass of 0088 needs of the last session.
#[derive(Debug, Clone, Copy, Default)]
pub struct LastSessionEnd {
    pub ended_at: Option<Timestamp>,
    pub may_still_run: bool,
}

/// Runs `resume.plan` and `resume.start` (0013 D2) for the user's
/// connections only: the agent connection answers neither (A10). The
/// starts run on a task of their own after the answer (D3), and each agent's
/// progress reaches every client as `resume.result`.
#[derive(Clone)]
pub struct ResumeGateway {
    context: ResumeContext,
    tree: Arc<TreeQuery>,
    /// The sweep of 0017: `resume.start` waits for it, and `resume.plan`
    /// answers that it runs.
    sweep_gate: SweepGate,
}

impl ResumeGateway {
    #[must_use]
    pub fn new(context: ResumeContext, tree: Arc<TreeQuery>) -> Self {
        Self {
            context,
            tree,
            sweep_gate: SweepGate::default(),
        }
    }

    #[must_use]
    pub fn with_sweep_gate(mut self, sweep_gate: SweepGate) -> Self {
        self.sweep_gate = sweep_gate;
        self
    }

    #[must_use]
    pub fn accepts(kind: &str) -> bool {
        RESUME_REQUESTS.contains(&kind)
    }

    pub async fn handle(&self, request: Request) -> Response {
        let id = request.id;
        let starts_cli = request.kind == RESUME_START || request.kind == WAKE_START;
        if starts_cli && self.sweep_gate.wait_until_done().await.is_err() {
            return Response::failure(id, ErrorCode::Stopping, STOPPING_MESSAGE);
        }
        if request.kind == WAKE_START {
            return match self.wake(&request).await {
                Ok(result) => Response::success(id, result),
                Err((code, message)) => Response::failure(id, code, message),
            };
        }
        let gateway = self.clone();
        let answered = spawn_blocking(move || gateway.answer(&request)).await;
        match answered {
            Ok(Ok((result, order))) => {
                if !order.is_empty() {
                    tokio::spawn(run_resume(self.context.clone(), order, Actor::User));
                }
                Response::success(id, result)
            }
            Ok(Err((code, message))) => Response::failure(id, code, message),
            Err(error) => Response::failure(
                id,
                ErrorCode::Internal,
                format!("the request task failed: {error}"),
            ),
        }
    }

    /// Continues one agent for `actor` through the person's resume path: the
    /// sweep gate, the first start, the fallback to a new session, and the
    /// resume hold all apply. The answer names the agent as `resume.start`
    /// does; the outcome follows as `resume.result`.
    ///
    /// # Errors
    /// `Stopping` while the server stops, `NotFound` for an unknown agent,
    /// `Refused` for a running agent or one that no resume can continue.
    pub async fn resume_for(&self, agent_id: AgentId, actor: Actor) -> Result<Value, Refusal> {
        if self.sweep_gate.wait_until_done().await.is_err() {
            return Err((ErrorCode::Stopping, STOPPING_MESSAGE.to_owned()));
        }
        let store = Arc::clone(&self.context.store);
        let found = spawn_blocking(move || store.find(agent_id))
            .await
            .map_err(|error| internal(&error))?
            .map_err(|error| internal(&error))?;
        let agent =
            found.ok_or_else(|| (ErrorCode::NotFound, "the agent does not exist".to_owned()))?;
        if agent.status.is_running() {
            return Err((ErrorCode::Refused, ALREADY_RUNNING_REASON.to_owned()));
        }
        if agent.status != AgentStatus::Interrupted {
            return Err((ErrorCode::Refused, NOT_INTERRUPTED_REASON.to_owned()));
        }
        tokio::spawn(run_resume(self.context.clone(), vec![agent_id], actor));
        Ok(json!({ "order": [agent_id.to_string()] }))
    }

    /// Whether a wake of the agent runs or waits, from its claim to its end.
    #[must_use]
    pub fn is_being_woken(&self, agent_id: AgentId) -> bool {
        self.context.book.stage(agent_id).is_some()
    }

    /// Wakes one asleep agent for `caller` as the person's wake does (0088/FR-008):
    /// the fallback, the resume hold, and the sign-in check apply. It answers
    /// when the wake ended.
    ///
    /// # Errors
    /// `Stopping` while the server stops, `NotFound` for an unknown agent,
    /// `Refused` for an agent that is not asleep, one that a wake already
    /// runs for, or one whose first start is refused.
    pub async fn wake_for(
        &self,
        agent_id: AgentId,
        caller: AgentId,
    ) -> Result<WakeResult, Refusal> {
        if self.sweep_gate.wait_until_done().await.is_err() {
            return Err((ErrorCode::Stopping, STOPPING_MESSAGE.to_owned()));
        }
        let store = Arc::clone(&self.context.store);
        let found = spawn_blocking(move || store.find(agent_id))
            .await
            .map_err(|error| internal(&error))?
            .map_err(|error| internal(&error))?;
        let agent =
            found.ok_or_else(|| (ErrorCode::NotFound, "the agent does not exist".to_owned()))?;
        if agent.status != AgentStatus::Asleep {
            return Err((ErrorCode::Refused, NOT_ASLEEP_REASON.to_owned()));
        }
        let claim = self
            .context
            .book
            .claim(agent_id, WakeCause::Agent(caller))
            .await;
        let Claim::Started(ticket) = claim else {
            return Err((ErrorCode::Refused, ALREADY_BEING_WOKEN_REASON.to_owned()));
        };
        match self
            .context
            .wake_with_result(agent_id, Actor::Agent(caller), ticket)
            .await
        {
            Ok(receiver) => Ok(receiver.await.unwrap_or(WakeResult::Unfinished)),
            Err(refused) => {
                let code = refused.code;
                let refusal = self.context.end_refused_wake(refused).await;
                Err((code, refusal.reason))
            }
        }
    }

    /// Continues a kept-awake CEO as the office (0088/FR-002, FR-003) through
    /// the person's resume path, which also takes an `exited` or `failed` CEO
    /// whose CLI ended by itself, when the office asks.
    ///
    /// # Errors
    /// As `resume_for`, and `Refused` for a status that no keep-awake start
    /// continues.
    pub async fn keep_awake_continue(&self, agent_id: AgentId) -> Result<(), Refusal> {
        if self.sweep_gate.wait_until_done().await.is_err() {
            return Err((ErrorCode::Stopping, STOPPING_MESSAGE.to_owned()));
        }
        let store = Arc::clone(&self.context.store);
        let found = spawn_blocking(move || store.find(agent_id))
            .await
            .map_err(|error| internal(&error))?
            .map_err(|error| internal(&error))?;
        let agent =
            found.ok_or_else(|| (ErrorCode::NotFound, "the agent does not exist".to_owned()))?;
        if agent.status.is_running() {
            return Err((ErrorCode::Refused, ALREADY_RUNNING_REASON.to_owned()));
        }
        if !matches!(
            agent.status,
            AgentStatus::Interrupted | AgentStatus::Exited | AgentStatus::Failed
        ) {
            return Err((ErrorCode::Refused, NOT_INTERRUPTED_REASON.to_owned()));
        }
        tokio::spawn(run_resume(
            self.context.clone(),
            vec![agent_id],
            Actor::Office,
        ));
        Ok(())
    }

    /// The end time of the agent's last session and whether a process of it
    /// may still run (0013/FR-008), for the start pass of 0088.
    ///
    /// # Errors
    /// A failed read of the sessions or of the sweep summary.
    pub fn last_session_end(&self, agent_id: AgentId) -> Result<LastSessionEnd, Refusal> {
        let last_session = self.last_session(agent_id)?;
        let ended_at = last_session
            .as_ref()
            .and_then(|session| session.get("ended_at"))
            .and_then(Value::as_i64)
            .map(Timestamp::from_unix_millis);
        let may_still_run = self
            .unclean_stop(last_session.as_ref())?
            .as_ref()
            .is_some_and(UncleanStop::warns);
        Ok(LastSessionEnd {
            ended_at,
            may_still_run,
        })
    }

    /// The answer and, for `resume.start`, the agents to start in order.
    async fn wake(&self, request: &Request) -> Result<Value, Refusal> {
        refuse_unknown_fields(request)?;
        let agent_id = request
            .fields
            .get(AGENT_ID_FIELD)
            .and_then(Value::as_str)
            .and_then(|text| AgentId::from_str(text).ok())
            .ok_or_else(|| {
                (
                    ErrorCode::Invalid,
                    "agent_id must be an agent id".to_owned(),
                )
            })?;
        let claim = self
            .context
            .book
            .claim_for_person(agent_id, WakeCause::Person)
            .await;
        match claim {
            Claim::Started(ticket) => self.start_wake(agent_id, ticket).await,
            Claim::Joined {
                ticket,
                joined_now: true,
                cause,
                stage,
                ..
            } => {
                self.context.record_join(ticket, cause, stage).await;
                Ok(json!({ "joined": true }))
            }
            Claim::Joined { stage, .. } => Err((ErrorCode::Conflict, second_press_reason(stage))),
        }
    }

    async fn start_wake(&self, agent_id: AgentId, ticket: WakeTicket) -> Result<Value, Refusal> {
        match self.context.wake(agent_id, Actor::User, ticket).await {
            Ok(result) => Ok(result),
            Err(refused) => {
                let code = refused.code;
                let refusal = self.context.end_refused_wake(refused).await;
                Err((code, refusal.reason))
            }
        }
    }

    fn answer(&self, request: &Request) -> Result<(Value, Vec<AgentId>), Refusal> {
        refuse_unknown_fields(request)?;
        if request.kind == SWEEP_STATE {
            return Ok((
                json!({ "state": self.sweep_gate.state().as_str() }),
                Vec::new(),
            ));
        }
        if request.kind == RESUME_PLAN {
            return Ok((self.plan()?, Vec::new()));
        }
        let order = self.ordered(&agent_ids_of(request)?)?;
        let listed: Vec<String> = order.iter().map(AgentId::to_string).collect();
        Ok((json!({ "order": listed }), order))
    }

    /// The interrupted agents in start order, with what will happen to each
    /// (FR-002, FR-008). Each entry is `{agent_id, last_session, can_continue,
    /// held, reason?, unclean_stop, after_unclean_stop}`: `unclean_stop` is
    /// `null`, `{"ended": n}`, or `{"may_run": reason}` for a last session
    /// that was `lost` (0017/D8), and `after_unclean_stop` is `true` exactly
    /// when `may_run` is set, so an older desktop app keeps its warning.
    fn plan(&self) -> Result<Value, Refusal> {
        if self.sweep_gate.state() == SweepState::Running {
            return Ok(json!({ "sweeping": true, "agents": [] }));
        }
        let interrupted: Vec<AgentId> = self
            .context
            .store
            .list()
            .map_err(|error| internal(&error))?
            .into_iter()
            .filter(|agent| agent.status == AgentStatus::Interrupted && !agent.is_archived())
            .map(|agent| agent.id)
            .collect();
        let held = self.held_agents();
        let entries = self
            .ordered(&interrupted)?
            .into_iter()
            .map(|agent_id| self.plan_entry(agent_id, held.contains(&agent_id)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(json!({ "sweeping": false, "agents": entries }))
    }

    fn plan_entry(&self, agent_id: AgentId, held: bool) -> Result<Value, Refusal> {
        let last_session = self.last_session(agent_id)?;
        let can_continue = can_continue_of(last_session.as_ref());
        let reason = match &last_session {
            None => Some(NO_EARLIER_SESSION.to_owned()),
            Some(session) => session
                .get("reason")
                .and_then(Value::as_str)
                .map(str::to_owned),
        };
        let unclean_stop = self.unclean_stop(last_session.as_ref())?;
        let mut entry = json!({
            "agent_id": agent_id.to_string(),
            "last_session": last_session,
            "can_continue": can_continue,
            "held": held,
            "unclean_stop": unclean_stop.as_ref().map(UncleanStop::to_json),
            "after_unclean_stop": unclean_stop.as_ref().is_some_and(UncleanStop::warns),
        });
        if let Some(reason) = reason {
            entry["reason"] = json!(reason);
        }
        Ok(entry)
    }

    /// What the sweep found for the session, when it ended as `lost` (D8).
    fn unclean_stop(&self, session: Option<&Value>) -> Result<Option<UncleanStop>, Refusal> {
        let Some(session) = session else {
            return Ok(None);
        };
        if session.get("exit_result").and_then(Value::as_str) != Some(LOST_EXIT_RESULT) {
            return Ok(None);
        }
        let session_id = session
            .get("id")
            .and_then(Value::as_str)
            .and_then(|text| SessionId::from_str(text).ok())
            .ok_or_else(|| (ErrorCode::Internal, "a session has no valid id".to_owned()))?;
        let summary = self
            .context
            .processes
            .sweep_summary(session_id)
            .map_err(|error| internal(&error))?;
        Ok(UncleanStop::of(&summary))
    }

    /// Whether the CLI of the agent can continue its last session; a failed
    /// read says no.
    #[must_use]
    pub fn can_continue_last(&self, agent_id: AgentId) -> bool {
        can_continue_of(self.last_session(agent_id).ok().flatten().as_ref())
    }

    /// The newest `session.list` entry, which carries `can_continue` and the
    /// reason the agent module computes for it.
    fn last_session(&self, agent_id: AgentId) -> Result<Option<Value>, Refusal> {
        let mut fields = Map::new();
        fields.insert("agent_id".to_owned(), json!(agent_id.to_string()));
        let request = Request {
            id: 0,
            kind: SESSION_LIST.to_owned(),
            fields,
        };
        match self.context.agents.run(&request) {
            Response::Success { result, .. } => Ok(result
                .as_array()
                .and_then(|sessions| sessions.first())
                .cloned()),
            Response::Failure { code, message, .. } => Err((code, message)),
        }
    }

    fn held_agents(&self) -> HashSet<AgentId> {
        self.context
            .holds
            .list()
            .agents
            .iter()
            .filter_map(|hold| match hold.scope {
                HoldScope::Agent(agent_id) => Some(agent_id),
                HoldScope::Office => None,
            })
            .collect()
    }

    /// The agents in start order (D5). Ids that the store does not know keep
    /// their place at the end; their start answers `not_found` and they are
    /// skipped.
    fn ordered(&self, agent_ids: &[AgentId]) -> Result<Vec<AgentId>, Refusal> {
        let wanted: HashSet<AgentId> = agent_ids.iter().copied().collect();
        let listed: Vec<AgentId> = self
            .context
            .store
            .list()
            .map_err(|error| internal(&error))?
            .into_iter()
            .map(|agent| agent.id)
            .filter(|agent_id| wanted.contains(agent_id))
            .collect();
        let places = self.tree.row_places().map_err(|error| internal(&error))?;
        let mut order = start_order(&listed, &places);
        let known: HashSet<AgentId> = listed.into_iter().collect();
        order.extend(
            agent_ids
                .iter()
                .filter(|agent_id| !known.contains(agent_id)),
        );
        Ok(order)
    }
}

fn can_continue_of(last_session: Option<&Value>) -> bool {
    last_session
        .and_then(|session| session.get("can_continue"))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// A second press joins nothing: while the wake still starts, the status reads
/// `asleep` yet, so "no longer asleep" would be false (0059/OD-17).
fn second_press_reason(stage: WakeStage) -> String {
    match stage {
        WakeStage::GoingToSleep | WakeStage::Waking => ALREADY_BEING_WOKEN_REASON,
        WakeStage::Checking => NO_LONGER_ASLEEP_REASON,
    }
    .to_owned()
}

/// 1 to `MAX_AGENT_IDS` distinct agent ids.
fn agent_ids_of(request: &Request) -> Result<Vec<AgentId>, Refusal> {
    let invalid = |message: &str| (ErrorCode::Invalid, message.to_owned());
    let values = request
        .fields
        .get(AGENT_IDS_FIELD)
        .and_then(Value::as_array)
        .ok_or_else(|| invalid("agent_ids must be a list of agent ids"))?;
    if values.is_empty() || values.len() > MAX_AGENT_IDS {
        return Err(invalid("agent_ids must hold 1 to 1000 agent ids"));
    }
    let mut seen = HashSet::new();
    values
        .iter()
        .map(|value| {
            let agent_id = value
                .as_str()
                .and_then(|text| AgentId::from_str(text).ok())
                .ok_or_else(|| invalid("agent_ids holds a value that is not an agent id"))?;
            if seen.insert(agent_id) {
                Ok(agent_id)
            } else {
                Err(invalid("agent_ids holds the same agent twice"))
            }
        })
        .collect()
}

/// `invalid` for a field the request does not take.
fn refuse_unknown_fields(request: &Request) -> Result<(), Refusal> {
    let known: &[&str] = match request.kind.as_str() {
        RESUME_START => &[AGENT_IDS_FIELD],
        WAKE_START => &[AGENT_ID_FIELD],
        _ => &[],
    };
    match request
        .fields
        .keys()
        .find(|field| !known.contains(&field.as_str()))
    {
        Some(field) => Err((
            ErrorCode::Invalid,
            format!("{field} is not a field of {}", request.kind),
        )),
        None => Ok(()),
    }
}

fn internal(error: &impl ToString) -> Refusal {
    (ErrorCode::Internal, error.to_string())
}

#[cfg(test)]
#[path = "resume_requests.tests.rs"]
mod tests;
