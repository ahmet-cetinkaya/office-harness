// SPDX-License-Identifier: AGPL-3.0-or-later

//! The gate of idle sleep (0018/FR-002): whether an idle agent may be put to
//! sleep now, and which agents are going to sleep.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use agent_application::common::interfaces::{AgentStore, SleepGate};
use hierarchy_application::{HoldService, SendDirectiveHandler, TreeQuery};
use hierarchy_domain::{Hold, Role, TreeRow, hold_refusal};
use kernel::AgentId;
use notification_domain::NeedsYouItem;
use notification_presentation::NeedsYouUseCases;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::services::{QuestionMarkers, shows_open_question_with};

use super::directive_bridges::question_markers;
use super::{HookSessions, NeedsYouBridge, PersonInput};

const NOT_CONNECTED: &str = "the office is still starting";
const SLEEP_OFF: &str = "idle sleep is off";
const WAITS_IN_NEEDS_YOU: &str = "it waits in Needs you";
const SCREEN_UNREADABLE: &str = "its screen cannot be read";
const QUESTION_SHOWS: &str = "its screen shows an open question";
const HOLD_COVERS_IT: &str = "a hold covers it";
const QUEUE_NOT_EMPTY: &str = "a directive, a report, or an answer waits in its queue";
const TEXT_WAITS: &str = "text waits at its input line";
const CHILD_RUNS: &str = "one of its children runs";
const PERMISSION_ASK_OPEN: &str = "it asks for permission";
const KEPT_AWAKE_CEO: &str = "it is a CEO with the keep-awake switch on";

/// How often a wake that waits for an agent to fall asleep looks at it, as the
/// delivery loop looks at its queue.
pub const GOING_TO_SLEEP_POLL: Duration = Duration::from_millis(250);

/// The longest a wake or a schedule run waits for an agent that is going to
/// sleep, as long as a directive may wait in a queue (0012/FR-005).
pub const GOING_TO_SLEEP_LIMIT: Duration = Duration::from_secs(600);

/// The agents that are going to sleep: from the office's last check until
/// their CLI has ended (0018 Terms). Directives and reports to them are
/// refused as asleep (FR-005). Clones share one set.
#[derive(Clone, Default)]
pub struct SleepingAgents {
    agents: Arc<Mutex<HashSet<AgentId>>>,
}

impl SleepingAgents {
    fn locked(&self) -> MutexGuard<'_, HashSet<AgentId>> {
        self.agents.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[must_use]
    pub fn contains(&self, agent_id: AgentId) -> bool {
        self.locked().contains(&agent_id)
    }

    fn insert(&self, agent_id: AgentId) {
        self.locked().insert(agent_id);
    }

    fn remove(&self, agent_id: AgentId) {
        self.locked().remove(&agent_id);
    }
}

/// The idle time in force: how long an agent must be idle, and the moment
/// from which the setting lets the time count (the last time the person
/// turned idle sleep on or changed the idle time).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleRule {
    pub idle_time: Duration,
    pub counted_from: Instant,
}

/// What the checks read. These services are built after the agent module
/// that holds the gate, so they are connected later.
pub struct GateInputs {
    pub agents: Arc<dyn AgentStore>,
    pub tree: Arc<TreeQuery>,
    pub holds: Arc<HoldService>,
    pub needs_you: NeedsYouBridge,
    pub directives: Arc<SendDirectiveHandler>,
    pub person_input: PersonInput,
    pub runtime: Arc<dyn TerminalRuntime>,
    /// What the reports of `claude` sessions say (0024).
    pub hooks: HookSessions,
}

/// Decides whether an idle agent may be put to sleep. The idle sleep task
/// asks it first, and the sleep step asks it again under the status order
/// right before the stop. It takes no status-order lock itself, so the
/// second ask cannot deadlock.
#[derive(Default)]
pub struct IdleSleepGate {
    sleeping: SleepingAgents,
    rule: Mutex<Option<IdleRule>>,
    inputs: OnceLock<GateInputs>,
}

impl IdleSleepGate {
    /// The going-to-sleep set, for the directive bridge.
    #[must_use]
    pub fn sleeping(&self) -> SleepingAgents {
        self.sleeping.clone()
    }

    /// Connects the services the checks read. Until then, no agent sleeps.
    pub fn connect(&self, inputs: GateInputs) {
        // Startup connects the gate once; a later call has nothing to change.
        let _ = self.inputs.set(inputs);
    }

    /// The idle time in force, or `None` while idle sleep is off.
    pub fn set_rule(&self, rule: Option<IdleRule>) {
        *self.rule.lock().unwrap_or_else(PoisonError::into_inner) = rule;
    }

    fn rule(&self) -> Option<IdleRule> {
        *self.rule.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// When the agent last changed to `waiting for input` with a prompt
    /// (0022 D8). `None` until the gate is connected or when it has none.
    #[must_use]
    pub fn last_prompted_wait(&self, agent_id: AgentId) -> Option<Instant> {
        self.inputs
            .get()?
            .person_input
            .wait_tracker()
            .last_prompted_wait(agent_id)
    }

    /// How long ago the agent last wrote output or got person input, which is
    /// the quiet time of a temp (0020/FR-004). `None` when no CLI runs or
    /// the gate is not connected.
    #[must_use]
    pub fn output_quiet_for(&self, agent_id: AgentId) -> Option<Duration> {
        self.inputs.get()?.since_output_or_input(agent_id)
    }

    /// True while an item in Needs you, a hold, or a running child keeps the
    /// agent from the idle end (0020/FR-004); a failed read counts as
    /// keeping it, so nothing ends on a guess.
    #[must_use]
    pub fn keeps_from_idle_end(&self, agent_id: AgentId) -> bool {
        self.inputs.get().is_none_or(|inputs| {
            inputs.check_attention(agent_id).is_err()
                || inputs.check_permission_ask(agent_id).is_err()
                || inputs.check_tree(agent_id).is_err()
        })
    }

    /// `Err` with the first blocking condition of FR-002 that holds.
    fn check(&self, agent_id: AgentId) -> Result<(), String> {
        let inputs = self.inputs.get().ok_or(NOT_CONNECTED)?;
        let rule = self.rule().ok_or(SLEEP_OFF)?;
        let idle_for = inputs
            .without_activity(agent_id)
            .min(rule.counted_from.elapsed());
        if idle_for < rule.idle_time {
            return Err(format!(
                "idle for {} s of {} s",
                idle_for.as_secs(),
                rule.idle_time.as_secs()
            ));
        }
        inputs.check_conditions(agent_id)
    }

    /// As `check` without the idle time, which also leaves the idle sleep
    /// setting out: an agent's request does not wait for it (0088/FR-007).
    fn check_except_idle(&self, agent_id: AgentId) -> Result<(), String> {
        self.inputs
            .get()
            .ok_or(NOT_CONNECTED)?
            .check_conditions(agent_id)
    }
}

impl SleepGate for IdleSleepGate {
    fn blocking_reason(&self, agent_id: AgentId) -> Option<String> {
        self.check(agent_id).err()
    }

    fn blocking_reason_except_idle(&self, agent_id: AgentId) -> Option<String> {
        self.check_except_idle(agent_id).err()
    }

    fn begin(&self, agent_id: AgentId) {
        self.sleeping.insert(agent_id);
    }

    fn end(&self, agent_id: AgentId) {
        self.sleeping.remove(agent_id);
    }
}

impl GateInputs {
    /// The conditions of FR-002 that do not depend on the idle time.
    fn check_conditions(&self, agent_id: AgentId) -> Result<(), String> {
        self.check_person_asked(agent_id)?;
        self.check_input_line(agent_id)?;
        self.check_tree(agent_id)?;
        self.check_keep_awake(agent_id)
    }

    /// The shorter of the time since the agent's last prompted wait and the
    /// time since the last person input (Terms: Idle since). A redrawing CLI
    /// writes output without being active, so output does not count.
    fn without_activity(&self, agent_id: AgentId) -> Duration {
        let since_waiting = self
            .person_input
            .wait_tracker()
            .last_prompted_wait(agent_id)
            .map_or(Duration::ZERO, |waited_at| waited_at.elapsed());
        let since_input = self
            .person_input
            .since_last_input(agent_id)
            .unwrap_or(Duration::MAX);
        since_waiting.min(since_input)
    }

    /// The shorter of the time since the last output of the running CLI and
    /// the time since the last person input.
    fn since_output_or_input(&self, agent_id: AgentId) -> Option<Duration> {
        let since_input = self
            .person_input
            .since_last_input(agent_id)
            .unwrap_or(Duration::MAX);
        self.runtime
            .quiet_for(agent_id)
            .map(|since_output| since_output.min(since_input))
    }

    /// FR-002 b for the idle end of a temp: any item in Needs you.
    fn check_attention(&self, agent_id: AgentId) -> Result<(), String> {
        let items = self.needs_you.list().map_err(|error| error.to_string())?;
        item_blocks_idle_end(&items, agent_id)
    }

    /// FR-002 b and g for a sleep, with one reason for a question on the
    /// screen from its first moment to its end.
    fn check_person_asked(&self, agent_id: AgentId) -> Result<(), String> {
        let markers = self
            .agents
            .find(agent_id)
            .map_err(|error| error.to_string())?
            .map_or(QuestionMarkers::Standard, |agent| {
                question_markers(&agent.command)
            });
        let verdict = self
            .check_attention_for_sleep(agent_id, markers)
            .and_then(|()| self.check_permission_ask(agent_id));
        question_comes_first(verdict, || {
            self.runtime
                .screen(agent_id)
                .is_some_and(|screen| shows_open_question_with(&screen, markers))
        })
    }

    /// FR-002 b for a sleep: an item in Needs you, unless it only records
    /// waits and the screen is readable and shows no open question (0022 D7).
    fn check_attention_for_sleep(
        &self,
        agent_id: AgentId,
        markers: QuestionMarkers,
    ) -> Result<(), String> {
        let items = self.needs_you.list().map_err(|error| error.to_string())?;
        item_allows_sleep(&items, self.runtime.as_ref(), agent_id, markers)
    }

    /// FR-002 g: an open permission ask of an exact session, also when the
    /// agent has no item (0024/FR-017, FR-025), and the open question hold of
    /// a Pi run, which a key does not end (0053 D9).
    fn check_permission_ask(&self, agent_id: AgentId) -> Result<(), String> {
        self.hooks.release_hold_of_lost_report(agent_id, || {
            self.runtime
                .screen(agent_id)
                .is_some_and(|screen| !shows_open_question_with(&screen, QuestionMarkers::Pi))
        });
        if self.hooks.ask_open(agent_id) || self.hooks.question_hold_open(agent_id) {
            return Err(PERMISSION_ASK_OPEN.to_owned());
        }
        Ok(())
    }

    /// FR-002 d and e: a waiting directive or report, or text that a stop
    /// would lose.
    fn check_input_line(&self, agent_id: AgentId) -> Result<(), String> {
        if self.directives.waiting_count(agent_id) > 0 {
            return Err(QUEUE_NOT_EMPTY.to_owned());
        }
        let current_run = self.runtime.current_run(agent_id);
        if self.person_input.holds_text(agent_id, current_run) {
            return Err(TEXT_WAITS.to_owned());
        }
        Ok(())
    }

    /// FR-002 c and f: a hold that covers the agent, or a running child.
    fn check_tree(&self, agent_id: AgentId) -> Result<(), String> {
        let rows = self
            .tree
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        let view = self.holds.list();
        let holds: Vec<Hold> = view.office.into_iter().chain(view.agents).collect();
        if hold_refusal(&holds, &rows, agent_id, None).is_some() {
            return Err(HOLD_COVERS_IT.to_owned());
        }
        if self.has_running_child(&rows, agent_id)? {
            return Err(CHILD_RUNS.to_owned());
        }
        Ok(())
    }

    /// FR-002 h (0088/FR-004): a CEO of the tree whose keep-awake switch is
    /// on. The switch of any other agent does not count.
    fn check_keep_awake(&self, agent_id: AgentId) -> Result<(), String> {
        let rows = self
            .tree
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        let is_ceo = rows
            .iter()
            .any(|row| row.agent_id == agent_id && row.role == Some(Role::Ceo));
        if !is_ceo {
            return Ok(());
        }
        let agent = self
            .agents
            .find(agent_id)
            .map_err(|error| error.to_string())?;
        if agent.is_some_and(|agent| agent.keep_awake) {
            return Err(KEPT_AWAKE_CEO.to_owned());
        }
        Ok(())
    }

    fn has_running_child(&self, rows: &[TreeRow], agent_id: AgentId) -> Result<bool, String> {
        let children: HashSet<AgentId> = rows
            .iter()
            .filter(|row| row.parent_agent_id == Some(agent_id))
            .map(|row| row.agent_id)
            .collect();
        if children.is_empty() {
            return Ok(false);
        }
        let agents = self.agents.list().map_err(|error| error.to_string())?;
        Ok(agents
            .iter()
            .any(|agent| children.contains(&agent.id) && agent.status.is_running()))
    }
}

/// Names the question on the screen as the reason of a refusal, whatever
/// refused: the same question is first a wait, then an item that asks, then
/// an ask without an item when the person dismissed it (0093/FR-001).
fn question_comes_first(
    verdict: Result<(), String>,
    shows_question: impl FnOnce() -> bool,
) -> Result<(), String> {
    match verdict {
        Err(_) if shows_question() => Err(QUESTION_SHOWS.to_owned()),
        other => other,
    }
}

/// Any item keeps a temp from the idle end, a plain waiting item too (0022
/// A9): the person has not seen what the temp waits for.
fn item_blocks_idle_end(items: &[NeedsYouItem], agent_id: AgentId) -> Result<(), String> {
    if items.iter().any(|item| item.agent_id == agent_id) {
        return Err(WAITS_IN_NEEDS_YOU.to_owned());
    }
    Ok(())
}

/// A plain waiting item does not keep the agent awake; any other item does.
/// An unreadable screen cannot show that no question waits, so it blocks
/// (0022/FR-002).
fn item_allows_sleep(
    items: &[NeedsYouItem],
    runtime: &dyn TerminalRuntime,
    agent_id: AgentId,
    markers: QuestionMarkers,
) -> Result<(), String> {
    let Some(item) = items.iter().find(|item| item.agent_id == agent_id) else {
        return Ok(());
    };
    if !item.is_waiting_item() {
        return Err(WAITS_IN_NEEDS_YOU.to_owned());
    }
    let screen = runtime
        .screen(agent_id)
        .ok_or_else(|| SCREEN_UNREADABLE.to_owned())?;
    if shows_open_question_with(&screen, markers) {
        return Err(QUESTION_SHOWS.to_owned());
    }
    Ok(())
}

#[cfg(test)]
#[path = "idle_sleep_gate.tests.rs"]
mod tests;
