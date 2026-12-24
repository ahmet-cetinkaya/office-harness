// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use agent_domain::services::{Briefing, BriefingFacts};
use agent_domain::value_objects::AgentCommand;
use kernel::AgentId;

use crate::common::briefing_start::BriefingStart;
use crate::common::errors::{ApplicationError, PortError};
use crate::common::models::{BriefingView, GivenBriefing};

/// The office facts that a briefing says, read in one go (0068 D10).
pub trait BriefingFactsSource: Send + Sync {
    /// `None` for an agent that does not exist.
    ///
    /// # Errors
    /// `Storage`.
    fn facts(&self, agent_id: AgentId) -> Result<Option<BriefingFacts>, PortError>;

    /// The facts of each listed agent that exists, read once for all of
    /// them. A failure of one agent's own read stays with that agent. A
    /// source that reads the office anew for each agent keeps this default;
    /// the real one reads the agents and the tree once.
    ///
    /// # Errors
    /// `Storage` when the reads that every agent shares fail.
    fn facts_many(&self, agent_ids: &[AgentId]) -> Result<FactsByAgent, PortError> {
        let mut found = HashMap::with_capacity(agent_ids.len());
        for &agent_id in agent_ids {
            match self.facts(agent_id) {
                Ok(Some(facts)) => {
                    found.insert(agent_id, Ok(facts));
                }
                Ok(None) => {}
                Err(error) => {
                    found.insert(agent_id, Err(error));
                }
            }
        }
        Ok(found)
    }
}

/// What the running session of an agent got of the briefing. The host answers
/// it, because the queue that types a briefing knows how the typing ended.
pub trait SessionBriefings: Send + Sync {
    /// Whether the given briefing of the agent reached the session that runs
    /// now; the stored one may tell of an earlier session.
    fn holds_given(&self, agent_id: AgentId) -> bool;
}

/// The default text of the CEO role: the CEO guide that applies (0079 D6). A
/// port, so the facts build and test without the change that stores the guide.
pub trait CeoGuideSource: Send + Sync {
    /// The guide that a CEO with no custom system prompt gets, or `None` when
    /// there is none.
    ///
    /// # Errors
    /// `Storage`.
    fn guide(&self) -> Result<Option<String>, PortError>;
}

/// The facts of several agents, each with the outcome of its own read.
pub type FactsByAgent = HashMap<AgentId, Result<BriefingFacts, PortError>>;

pub trait GivenBriefingStore: Send + Sync {
    /// # Errors
    /// `Storage`, also for a stored row that this build cannot read.
    fn find(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, PortError>;

    /// Replaces the given briefing of the agent.
    ///
    /// # Errors
    /// `NotFound` when the agent does not exist, else `Storage`.
    fn record(&self, given: &GivenBriefing) -> Result<(), PortError>;
}

/// The briefing service as the session launcher and the desktop request
/// see it (0068 D7, D14).
pub trait Briefings: Send + Sync {
    /// The state of the Briefing section. `is_running` says whether a changed
    /// briefing comes as an update now or at the next start; `command` tells
    /// an agent that a start would give no briefing from one that is not yet
    /// briefed.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when a store cannot be
    /// read.
    fn view(
        &self,
        agent_id: AgentId,
        is_running: bool,
        command: &AgentCommand,
    ) -> Result<BriefingView, ApplicationError>;

    /// The briefing the office would give the agent now.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when the facts cannot be
    /// read.
    fn current(&self, agent_id: AgentId) -> Result<Briefing, ApplicationError>;

    /// The briefing that reached the agent last.
    ///
    /// # Errors
    /// `Storage`.
    fn given(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, ApplicationError>;

    /// Keeps the briefing that reached the agent and forgets a failed build.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, else `Storage`.
    fn record_given(&self, given: &GivenBriefing) -> Result<(), ApplicationError>;

    /// Keeps why the last build for the agent failed, until a briefing is
    /// given.
    fn record_failure(&self, agent_id: AgentId, reason: String);

    /// The default system prompt of the agent's role now, which the agent
    /// uses while it has no custom text; `None` for a CEO while there is no
    /// guide (0079 D4).
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when the facts cannot be
    /// read.
    fn default_system_prompt(&self, agent_id: AgentId) -> Result<Option<String>, ApplicationError> {
        // Optional capability, as the write of a persona is for a store.
        let _ = agent_id;
        Err(ApplicationError::Internal(
            "this briefing service cannot read a default system prompt".to_owned(),
        ))
    }
}

/// The briefings that the host connects after the hierarchy is built,
/// because the briefing facts read the hierarchy and the hierarchy is built
/// after the agent module. A call before the connection is an internal
/// error: the host serves none before it has wired everything.
#[derive(Default)]
pub struct LateBriefings {
    inner: OnceLock<Arc<dyn Briefings>>,
}

impl LateBriefings {
    /// The host connects once; a second call has nothing to change.
    pub fn connect(&self, briefings: Arc<dyn Briefings>) {
        let _ = self.inner.set(briefings);
    }

    fn connected(&self) -> Result<&Arc<dyn Briefings>, ApplicationError> {
        self.inner
            .get()
            .ok_or_else(|| ApplicationError::Internal("the briefing is not ready yet".to_owned()))
    }
}

impl Briefings for LateBriefings {
    fn view(
        &self,
        agent_id: AgentId,
        is_running: bool,
        command: &AgentCommand,
    ) -> Result<BriefingView, ApplicationError> {
        self.connected()?.view(agent_id, is_running, command)
    }

    fn current(&self, agent_id: AgentId) -> Result<Briefing, ApplicationError> {
        self.connected()?.current(agent_id)
    }

    fn given(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, ApplicationError> {
        self.connected()?.given(agent_id)
    }

    fn record_given(&self, given: &GivenBriefing) -> Result<(), ApplicationError> {
        self.connected()?.record_given(given)
    }

    fn record_failure(&self, agent_id: AgentId, reason: String) {
        if let Ok(briefings) = self.connected() {
            briefings.record_failure(agent_id, reason);
        }
    }

    fn default_system_prompt(&self, agent_id: AgentId) -> Result<Option<String>, ApplicationError> {
        self.connected()?.default_system_prompt(agent_id)
    }
}

/// The queue of an agent as the session launcher sees it (0068 D8).
pub trait BriefingQueue: Send + Sync {
    /// A session of the agent started with `start`. A briefing that it could
    /// not pass as an argument goes before everything that waits for the
    /// agent.
    fn session_started(&self, agent_id: AgentId, start: &BriefingStart);
}

/// The queue that the host connects after the hierarchy is built, as
/// `LateBriefings`. Before the connection nothing is queued: the watch of the
/// host gives the briefing on its next pass.
#[derive(Default)]
pub struct LateBriefingQueue {
    inner: OnceLock<Arc<dyn BriefingQueue>>,
}

impl LateBriefingQueue {
    /// The host connects once; a second call has nothing to change.
    pub fn connect(&self, queue: Arc<dyn BriefingQueue>) {
        let _ = self.inner.set(queue);
    }
}

impl BriefingQueue for LateBriefingQueue {
    fn session_started(&self, agent_id: AgentId, start: &BriefingStart) {
        if let Some(queue) = self.inner.get() {
            queue.session_started(agent_id, start);
        }
    }
}
