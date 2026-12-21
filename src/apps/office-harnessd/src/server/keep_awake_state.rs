// SPDX-License-Identifier: AGPL-3.0-or-later

//! The keep-awake state of each CEO as the window shows it (0088 D11,
//! FR-005): the last state that the loop decided, read by the agent gateway
//! for `agent.list` and sent as `keep_awake.changed` on each change.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use std::str::FromStr;

use kernel::{AgentId, Timestamp};
use serde_json::{Map, Value, json};
use wire::Event;

use super::agent_requests::agent_objects;
use super::keep_awake_rules::{KeepAwakeState, StateKind};

/// The event that tells the clients that the state of a CEO changed.
pub const KEEP_AWAKE_CHANGED_EVENT: &str = "keep_awake.changed";

/// The last state of every CEO that has one. It has a lock of its own, so a
/// reader never waits for the round of the loop.
#[derive(Clone, Default)]
pub struct KeepAwakeStates {
    states: Arc<Mutex<HashMap<AgentId, KeepAwakeState>>>,
}

impl KeepAwakeStates {
    /// A copy of the state of `agent_id`.
    pub(super) fn get(&self, agent_id: AgentId) -> Option<KeepAwakeState> {
        self.locked().get(&agent_id).cloned()
    }

    /// Takes `next` as the states of all CEOs and returns each agent whose
    /// state changed with its new state, `None` for one that has none now.
    pub(super) fn replace(
        &self,
        next: HashMap<AgentId, KeepAwakeState>,
    ) -> Vec<(AgentId, Option<KeepAwakeState>)> {
        let mut states = self.locked();
        let mut changes: Vec<(AgentId, Option<KeepAwakeState>)> = states
            .keys()
            .filter(|agent_id| !next.contains_key(agent_id))
            .map(|agent_id| (*agent_id, None))
            .collect();
        changes.extend(
            next.iter()
                .filter(|(agent_id, state)| states.get(agent_id) != Some(*state))
                .map(|(agent_id, state)| (*agent_id, Some(state.clone()))),
        );
        *states = next;
        changes
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, KeepAwakeState>> {
        self.states.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

const fn state_name(kind: StateKind) -> &'static str {
    match kind {
        StateKind::Awake => "awake",
        StateKind::Starting => "starting",
        StateKind::RetryWait => "retry_wait",
        StateKind::StoppedByPerson => "stopped_by_person",
        StateKind::Held => "held",
        StateKind::OfficeHeld => "office_held",
        StateKind::GaveUp => "gave_up",
        StateKind::MayStillRun => "may_still_run",
    }
}

/// The `keep_awake_state` of an agent: `null` when it has none.
pub(super) fn keep_awake_state_json(state: Option<&KeepAwakeState>) -> Value {
    let Some(state) = state else {
        return Value::Null;
    };
    json!({
        "state": state_name(state.kind),
        "short_runs": state.short_runs,
        "next_start_at": state.next_start_at.map(Timestamp::as_unix_millis),
        "hold_reason": state.hold_reason,
    })
}

/// Writes `keep_awake_state` into every agent object of a response result
/// that carries the switch: the state is null while the switch is off. An
/// agent without a state, a member for one, gets null too.
pub(super) fn fill_keep_awake_states(
    result: &mut Value,
    state_of: &dyn Fn(AgentId) -> Option<KeepAwakeState>,
) {
    for agent in agent_objects(result) {
        let Some(is_on) = agent.get("keep_awake").and_then(Value::as_bool) else {
            continue;
        };
        let Some(agent_id) = agent
            .get("id")
            .and_then(Value::as_str)
            .and_then(|id| AgentId::from_str(id).ok())
        else {
            continue;
        };
        let state = if is_on { state_of(agent_id) } else { None };
        if let Some(agent) = agent.as_object_mut() {
            agent.insert(
                "keep_awake_state".to_owned(),
                keep_awake_state_json(state.as_ref()),
            );
        }
    }
}

/// `keep_awake.changed`: the agent and its new `keep_awake_state`.
pub(super) fn keep_awake_changed_event(agent_id: AgentId, state: Option<&KeepAwakeState>) -> Event {
    let mut fields = Map::new();
    fields.insert("agent_id".to_owned(), Value::String(agent_id.to_string()));
    fields.insert("keep_awake_state".to_owned(), keep_awake_state_json(state));
    Event::new(KEEP_AWAKE_CHANGED_EVENT, fields)
}

#[cfg(test)]
#[path = "keep_awake_state.tests.rs"]
mod tests;
