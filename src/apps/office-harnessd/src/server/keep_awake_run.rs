// SPDX-License-Identifier: AGPL-3.0-or-later

//! The keep-awake loop (0088 D3): after the sweep it makes the start pass of
//! FR-002 once, then looks at every kept-awake CEO on each tick and does what
//! `keep_awake_rules::decide` says.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::KeepAwakeRow;
use hierarchy_application::HoldsView;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::{HoldScope, HoldSetter, Role};
use kernel::{Actor, AgentId, Timestamp};
use tokio::sync::watch;
use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use super::keep_awake_rules::{
    Action, GAVE_UP_REASON, HoldCover, Input, KeepAwakeState, Memory, StartKind, StartReason,
    Timing, decide,
};
use super::keep_awake_state::{KeepAwakeStates, keep_awake_changed_event};
use super::resume_requests::{LastSessionEnd, ResumeGateway};
use super::resume_run::ResumeContext;
use super::startup_report::StartupReporter;
use crate::bootstrap::ServerLog;
use crate::bridges::{Claim, NotificationBridge, WakeCause};
use crate::sweep::SweepGate;

/// What follows the CEO's name in the notice when a process of the last
/// session may still run.
const LEFTOVER_NOTICE: &str =
    "is kept awake but waits for you: a process of its last session may still run";

/// What the loop keeps for every kept-awake CEO between ticks.
#[derive(Default)]
struct Seen {
    memory: HashMap<AgentId, Memory>,
    /// When the last round began to read.
    last_round_at: Option<Timestamp>,
}

/// The parts the loop starts, holds, and notifies through.
#[derive(Clone)]
pub struct KeepAwakeLoop {
    pub context: ResumeContext,
    pub resume: ResumeGateway,
    pub tree: Arc<TreeQuery>,
    pub notifications: NotificationBridge,
    pub sweep_gate: SweepGate,
    pub tick: Duration,
    pub timing: Timing,
    pub log: ServerLog,
    /// The state of each CEO, which the agent gateway reads and which
    /// `keep_awake.changed` follows.
    pub states: KeepAwakeStates,
    /// Queues the startup report of each CEO (0088/FR-006).
    pub reporter: StartupReporter,
    seen: Arc<Mutex<Seen>>,
}

/// One kept-awake CEO and what the tick decided for it.
struct Decided {
    agent_id: AgentId,
    agent_name: String,
    action: Action,
}

impl KeepAwakeLoop {
    #[must_use]
    #[allow(clippy::too_many_arguments, reason = "the parts of one loop")]
    pub fn new(
        context: ResumeContext,
        resume: ResumeGateway,
        tree: Arc<TreeQuery>,
        notifications: NotificationBridge,
        sweep_gate: SweepGate,
        tick: Duration,
        timing: Timing,
        log: ServerLog,
        states: KeepAwakeStates,
        reporter: StartupReporter,
    ) -> Self {
        Self {
            context,
            resume,
            tree,
            notifications,
            sweep_gate,
            tick,
            timing,
            log,
            states,
            reporter,
            seen: Arc::default(),
        }
    }

    /// Runs until the server stops. The start pass waits for the sweep, so
    /// no start meets a process that the sweep still ends (PB-4).
    pub fn spawn(self, mut stopping: watch::Receiver<bool>) {
        tokio::spawn(async move {
            if self.sweep_gate.wait_until_done().await.is_err() {
                return;
            }
            let mut ticks = interval(self.tick);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            let mut is_start_pass = true;
            loop {
                tokio::select! {
                    _ = ticks.tick() => {}
                    _ = stopping.wait_for(|stopped| *stopped) => return,
                }
                let ticker = self.clone();
                let decided = spawn_blocking(move || ticker.round(is_start_pass)).await;
                match decided {
                    Ok(Some(decided)) => {
                        self.act(decided).await;
                        is_start_pass = false;
                    }
                    // A read failed: nothing was decided, so the start pass
                    // is still to come, and no CEO counts as already seen.
                    Ok(None) => {}
                    Err(error) => self
                        .log
                        .error(&format!("a keep-awake round failed: {error}")),
                }
            }
        });
    }

    /// Reads every CEO and decides each one; `None` when a read failed, so
    /// no CEO is decided on a partial view.
    fn round(&self, is_start_pass: bool) -> Option<Vec<Decided>> {
        let round_at = Timestamp::from_unix_millis(now_millis());
        let ceos = match self.ceos() {
            Ok(ceos) => ceos,
            Err(error) => {
                self.log
                    .error(&format!("keep awake cannot read the agents: {error}"));
                return None;
            }
        };
        let holds = self.context.holds.list();
        let now = Timestamp::from_unix_millis(now_millis());
        let inputs = ceos
            .iter()
            .map(|ceo| self.input_of(ceo, &holds, is_start_pass, now))
            .collect::<Option<Vec<_>>>()?;
        let mut seen = self.locked_seen();
        seen.memory
            .retain(|agent_id, _| ceos.iter().any(|ceo| ceo.id == *agent_id));
        let mut decided = Vec::new();
        let mut states = HashMap::new();
        for (ceo, input) in ceos.iter().zip(inputs) {
            let memory = seen
                .memory
                .get(&ceo.id)
                .cloned()
                .unwrap_or_else(|| Memory::of_first_meeting(&input, seen.last_round_at));
            let outcome = decide(&input, &memory, &self.timing);
            if outcome.row != input.row {
                self.save_row(ceo.id, &outcome.row);
            }
            if outcome.memory.pending_since.is_none() {
                self.context.office_labels.clear(ceo.id);
            }
            seen.memory.insert(ceo.id, outcome.memory);
            if let Some(state) = outcome.state {
                states.insert(ceo.id, state);
            }
            decided.push(Decided {
                agent_id: ceo.id,
                agent_name: ceo.name.as_str().to_owned(),
                action: outcome.action,
            });
        }
        seen.last_round_at = Some(round_at);
        drop(seen);
        self.publish_changes(states);
        self.report_startup(&ceos, now);
        Some(decided)
    }

    /// Queues the startup report of each CEO that is due; a failure is only
    /// logged, because the report is a courtesy and the next start makes it
    /// again.
    fn report_startup(&self, ceos: &[Agent], now: Timestamp) {
        for ceo in ceos {
            if let Err(error) = self
                .reporter
                .report_if_due(&self.context, &self.resume, ceo, now)
            {
                self.log
                    .error(&format!("the startup report could not be made: {error}"));
            }
        }
    }

    /// Takes the states of this round and tells the clients of each change.
    /// It runs after the round let go of `seen`, so the gateway that reads
    /// the states never waits for it.
    fn publish_changes(&self, states: HashMap<AgentId, KeepAwakeState>) {
        for (agent_id, state) in self.states.replace(states) {
            self.context
                .events
                .publish(&keep_awake_changed_event(agent_id, state.as_ref()));
        }
    }

    /// The agents that the tree gives the CEO role, archived ones too, so the
    /// loop sees a switch change or a restore of a CEO that it does not start.
    fn ceos(&self) -> Result<Vec<Agent>, String> {
        let mut rows = self
            .tree
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        rows.extend(
            self.tree
                .archived_rows()
                .map_err(|error| error.to_string())?,
        );
        let ceo_ids: HashSet<AgentId> = rows
            .iter()
            .filter(|row| row.role == Some(Role::Ceo))
            .map(|row| row.agent_id)
            .collect();
        let agents = self
            .context
            .store
            .list()
            .map_err(|error| error.to_string())?;
        Ok(agents
            .into_iter()
            .filter(|agent| ceo_ids.contains(&agent.id))
            .collect())
    }

    fn input_of(
        &self,
        ceo: &Agent,
        holds: &HoldsView,
        is_start_pass: bool,
        now: Timestamp,
    ) -> Option<Input> {
        let row = match self.context.store.keep_awake_row(ceo.id) {
            Ok(row) => row.unwrap_or_default(),
            Err(error) => {
                self.log
                    .error(&format!("keep awake cannot read its state: {error}"));
                return None;
            }
        };
        let latest_session = match self.context.sessions.latest_for_agent(ceo.id) {
            Ok(session) => session,
            Err(error) => {
                self.log
                    .error(&format!("keep awake cannot read the sessions: {error}"));
                return None;
            }
        };
        let is_ended = matches!(
            ceo.status,
            AgentStatus::Interrupted | AgentStatus::Exited | AgentStatus::Failed
        );
        let last = if is_start_pass && is_ended {
            match self.resume.last_session_end(ceo.id) {
                Ok(last) => last,
                Err((_, message)) => {
                    // Without it the leftover mark is unknown: start nothing.
                    self.log.error(&format!(
                        "keep awake cannot read the last session: {message}"
                    ));
                    return None;
                }
            }
        } else {
            LastSessionEnd::default()
        };
        Some(Input {
            status: ceo.status,
            keep_awake: ceo.keep_awake,
            is_archived: ceo.archive.is_some(),
            hold: hold_cover(holds, ceo.id),
            row,
            is_start_pass,
            latest_session: latest_session.as_ref().map(|session| session.id),
            latest_session_started_at: latest_session.map(|session| session.started_at),
            last_end_at: last.ended_at,
            may_still_run: last.may_still_run,
            now,
        })
    }

    fn save_row(&self, agent_id: AgentId, row: &KeepAwakeRow) {
        if let Err(error) = self.context.store.save_keep_awake_row(agent_id, row) {
            self.log
                .error(&format!("keep awake cannot save its state: {error}"));
        }
    }

    async fn act(&self, decided: Vec<Decided>) {
        for Decided {
            agent_id,
            agent_name,
            action,
        } in decided
        {
            match action {
                Action::Nothing => {}
                Action::Start { kind, reason } => self.start(agent_id, kind, reason).await,
                Action::GiveUp => self.give_up(agent_id).await,
                Action::WarnLeftover => {
                    self.warn_leftover(agent_id, &agent_name).await;
                }
            }
        }
    }

    async fn warn_leftover(&self, agent_id: AgentId, agent_name: &str) {
        let notifications = self.notifications.clone();
        let text = format!("{agent_name} {LEFTOVER_NOTICE}");
        let recorded =
            spawn_blocking(move || notifications.record_keep_awake_waiting(agent_id, &text)).await;
        if let Err(error) = recorded {
            self.log
                .error(&format!("keep awake cannot tell the person: {error}"));
        }
    }

    /// A refused start is only logged: the rule sees the CEO still not
    /// running after the check period and counts a short run (FR-003).
    async fn start(&self, agent_id: AgentId, kind: StartKind, reason: StartReason) {
        self.context.office_labels.set(agent_id, reason.detail());
        let refusal = match kind {
            StartKind::Continue => self.resume.keep_awake_continue(agent_id).await.err(),
            StartKind::Wake => self.wake(agent_id).await,
        };
        if let Some((_, message)) = refusal {
            self.log
                .error(&format!("a keep-awake start was refused: {message}"));
        }
    }

    async fn wake(&self, agent_id: AgentId) -> Option<(wire::ErrorCode, String)> {
        let Claim::Started(ticket) = self.context.book.claim(agent_id, WakeCause::Office).await
        else {
            // A wake that runs already serves the keep-awake start.
            return None;
        };
        match self.context.wake(agent_id, Actor::Office, ticket).await {
            Ok(_) => None,
            Err(refused) => {
                let code = refused.code;
                let refusal = self.context.end_refused_wake(refused).await;
                Some((code, refusal.reason))
            }
        }
    }

    /// Holds the CEO with the reason of the 3 short runs. The hold service
    /// notifies the person once; a CEO that a hold covers already gets no
    /// second hold and no second notice.
    async fn give_up(&self, agent_id: AgentId) {
        let holds = Arc::clone(&self.context.holds);
        let held = spawn_blocking(move || holds.hold_by_office(agent_id, GAVE_UP_REASON)).await;
        match held {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => self.report_hold_failure(&error.to_string()),
            Err(error) => self.report_hold_failure(&error.to_string()),
        }
    }

    /// The CEO stays marked as given up, so the failed hold must reach the
    /// person: the loop starts nothing until the hold is there and released.
    fn report_hold_failure(&self, error: &str) {
        self.context.alerts.report_disk_failure(&format!(
            "the hold of a kept-awake CEO that the office gave up on could not be stored: {error}"
        ));
    }

    fn locked_seen(&self) -> std::sync::MutexGuard<'_, Seen> {
        self.seen.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The hold that covers the CEO: its own hold first, so a release of the
/// hold after the third short run is seen under an office hold too.
fn hold_cover(holds: &HoldsView, agent_id: AgentId) -> Option<HoldCover> {
    let own = holds
        .agents
        .iter()
        .find(|hold| hold.scope == HoldScope::Agent(agent_id));
    if let Some(hold) = own {
        return Some(HoldCover::Agent {
            reason: hold.reason.clone(),
            is_by_office: hold.set_by == HoldSetter::Office,
        });
    }
    holds.office.as_ref().map(|hold| HoldCover::Office {
        reason: hold.reason.clone(),
    })
}

pub(super) fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}
