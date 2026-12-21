// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use kernel::AgentId;

use crate::common::action_journal::ActionJournal;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{AgentStore, SleepGate};
use crate::common::lookup::require_agent;
use crate::common::models::AgentAction;
use crate::common::session_ender::SessionEnder;

/// Puts an idle agent to sleep (`agent.sleep`, spec 0018): the gate checks
/// again, the CLI ends as it does for a stop, and the status becomes `asleep`.
/// The host runs it under the status order, so no status change comes between
/// the check and the stop.
#[derive(Clone)]
pub struct SleepAgentHandler {
    agents: Arc<dyn AgentStore>,
    ender: SessionEnder,
    journal: ActionJournal,
    gate: Arc<dyn SleepGate>,
}

/// Why an agent is put to sleep: the idle time ran out (0018/FR-003), or an
/// agent asked for it (0088/FR-007). Only the reason in the record and the
/// idle-time check differ.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SleepReason {
    Idle { minutes: u32 },
    AskedBy { name: String },
}

impl SleepReason {
    fn detail(&self) -> String {
        match self {
            Self::Idle { minutes } => format!("idle for {minutes} minutes"),
            Self::AskedBy { name } => format!("put to sleep by {name}"),
        }
    }
}

/// Tells the gate that the sleep step is over on every path out of it,
/// including an early return and a panic.
struct GateScope<'a> {
    gate: &'a dyn SleepGate,
    agent_id: AgentId,
}

impl<'a> GateScope<'a> {
    fn begin(gate: &'a dyn SleepGate, agent_id: AgentId) -> Self {
        gate.begin(agent_id);
        Self { gate, agent_id }
    }
}

impl Drop for GateScope<'_> {
    fn drop(&mut self) {
        self.gate.end(self.agent_id);
    }
}

impl SleepAgentHandler {
    #[must_use]
    pub fn new(
        agents: Arc<dyn AgentStore>,
        ender: SessionEnder,
        journal: ActionJournal,
        gate: Arc<dyn SleepGate>,
    ) -> Self {
        Self {
            agents,
            ender,
            journal,
            gate,
        }
    }

    /// `reason` is the reason in the record. A sleep that an agent asked for
    /// skips the idle-time check and keeps every other one.
    ///
    /// # Errors
    /// `NotFound`; `Conflict` when the agent does not wait for input or the
    /// gate names a reason to stay awake, also right after it marks the agent as
    /// going to sleep, both without a record; `Internal`
    /// when the child cannot be ended, and `Conflict` when it had ended on
    /// its own, both of which record the failure and leave the status to the
    /// CLI (FR-009).
    pub fn handle(
        &self,
        agent_id: AgentId,
        reason: &SleepReason,
    ) -> Result<Agent, ApplicationError> {
        let mut agent = require_agent(&*self.agents, agent_id)?;
        if agent.status != AgentStatus::WaitingForInput {
            return Err(ApplicationError::Conflict(format!(
                "agent {} is not waiting for input, it is {}",
                agent.name, agent.status
            )));
        }
        self.refuse_when_blocked(agent_id, reason)?;
        let _scope = GateScope::begin(&*self.gate, agent_id);
        // A directive or a report accepted after the first check waits in the
        // queue now, so the agent stays awake and the entry is typed
        // (0059/OD-12).
        self.refuse_when_blocked(agent_id, reason)?;
        let outcome = self.ender.sleep(&mut agent);
        let failure = outcome.as_ref().err().map(ToString::to_string);
        let detail = reason.detail();
        self.journal.record_detailed(
            agent_id,
            AgentAction::Sleep,
            failure.as_deref(),
            Some(&detail),
        )?;
        outcome?;
        require_agent(&*self.agents, agent_id)
    }

    fn refuse_when_blocked(
        &self,
        agent_id: AgentId,
        reason: &SleepReason,
    ) -> Result<(), ApplicationError> {
        let blocking = match reason {
            SleepReason::Idle { .. } => self.gate.blocking_reason(agent_id),
            SleepReason::AskedBy { .. } => self.gate.blocking_reason_except_idle(agent_id),
        };
        blocking.map_or(Ok(()), |text| Err(ApplicationError::Conflict(text)))
    }
}

#[cfg(test)]
#[path = "sleep_agent_handler.tests.rs"]
mod tests;
