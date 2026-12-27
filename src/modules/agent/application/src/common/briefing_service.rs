// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use agent_domain::services::{
    Briefing, BriefingWay, WhoAmI, briefing_kind, build_briefing, choose_way, command_program_stem,
    who_am_i,
};
use agent_domain::value_objects::AgentCommand;
use kernel::{AgentId, TextRedactor, redactor_of_now};

use crate::common::briefing_option::BriefingOption;
use crate::common::errors::ApplicationError;
use crate::common::interfaces::{
    BriefingFactsSource, Briefings, GivenBriefingStore, SessionBriefings,
};
use crate::common::models::{BriefingState, BriefingView, ChangeDelivery, GivenBriefing};

/// Builds the current briefing of an agent, keeps the one that reached it,
/// and answers the Briefing section of the desktop (0068 D7, D10).
///
/// A failed build is kept in memory only, until the next try gives a
/// briefing (D7): the section then says the briefing could not be given.
#[derive(Clone)]
pub struct BriefingService {
    facts: Arc<dyn BriefingFactsSource>,
    given: Arc<dyn GivenBriefingStore>,
    redactor: Arc<dyn TextRedactor>,
    failures: Arc<Mutex<HashMap<AgentId, String>>>,
    option: BriefingOption,
    sessions: Arc<OnceLock<Arc<dyn SessionBriefings>>>,
}

impl BriefingService {
    #[must_use]
    pub fn new(
        facts: Arc<dyn BriefingFactsSource>,
        given: Arc<dyn GivenBriefingStore>,
        redactor: Arc<dyn TextRedactor>,
    ) -> Self {
        Self {
            facts,
            given,
            redactor,
            failures: Arc::default(),
            option: BriefingOption::default(),
            sessions: Arc::default(),
        }
    }

    /// Reads the briefings that wait in `option` until their CLI can no
    /// longer refuse them (0106/FR-003).
    #[must_use]
    pub fn with_option(mut self, option: BriefingOption) -> Self {
        self.option = option;
        self
    }

    /// Asks `sessions` what each session got, for every clone of this service.
    /// Before it, and in an office without sessions, a stored briefing counts
    /// as the one of the session. A second call changes nothing.
    pub fn connect_sessions(&self, sessions: Arc<dyn SessionBriefings>) {
        let _ = self.sessions.set(sessions);
    }

    /// The redactor as it is now. Every build takes it before it reads the
    /// facts, so a secret that changes in between cannot show its old value
    /// (0096 D10).
    fn redactor_of_now(&self) -> Arc<dyn TextRedactor> {
        redactor_of_now(&self.redactor)
    }

    /// The briefing the office would give the agent now.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when the facts cannot be
    /// read.
    pub fn current(&self, agent_id: AgentId) -> Result<Briefing, ApplicationError> {
        let redactor = self.redactor_of_now();
        let facts = self
            .facts
            .facts(agent_id)?
            .ok_or_else(|| unknown_agent(agent_id))?;
        Ok(build_briefing(&facts, &*redactor))
    }

    /// The default system prompt of the agent's role now (0079 D4).
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when the facts cannot be
    /// read.
    pub fn default_system_prompt(
        &self,
        agent_id: AgentId,
    ) -> Result<Option<String>, ApplicationError> {
        let facts = self
            .facts
            .facts(agent_id)?
            .ok_or_else(|| unknown_agent(agent_id))?;
        Ok(facts.system_prompt.default_text)
    }

    /// The briefing the office would give each listed agent now, built from
    /// one read of the office. An unknown agent is left out; a failed read of
    /// one agent's own facts stays with that agent.
    ///
    /// # Errors
    /// `Storage` when the reads that every agent shares fail.
    pub fn current_many(
        &self,
        agent_ids: &[AgentId],
    ) -> Result<HashMap<AgentId, Result<Briefing, ApplicationError>>, ApplicationError> {
        let redactor = self.redactor_of_now();
        let facts = self.facts.facts_many(agent_ids)?;
        Ok(facts
            .into_iter()
            .map(|(agent_id, facts)| {
                let briefing = facts
                    .map(|facts| build_briefing(&facts, &*redactor))
                    .map_err(ApplicationError::from);
                (agent_id, briefing)
            })
            .collect())
    }

    /// The answer of "who am I" for the agent (0068 D11): its facts as data
    /// and the briefing the office would give it now, read in one pass.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when the facts cannot be
    /// read.
    pub fn who_am_i(&self, agent_id: AgentId) -> Result<WhoAmI, ApplicationError> {
        let redactor = self.redactor_of_now();
        let facts = self
            .facts
            .facts(agent_id)?
            .ok_or_else(|| unknown_agent(agent_id))?;
        let briefing = build_briefing(&facts, &*redactor);
        Ok(who_am_i(agent_id, &facts, &briefing.text, &*redactor))
    }

    /// The briefing that the agent has, also one that its CLI may still
    /// refuse, so that no update is typed for it.
    ///
    /// # Errors
    /// `Storage`.
    pub fn given(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, ApplicationError> {
        match self.option.pending_briefing(agent_id) {
            Some(pending) => Ok(Some(pending)),
            None => Ok(self.given.find(agent_id)?),
        }
    }

    /// Whether the briefing of the agent waits until its CLI can no longer
    /// refuse it.
    #[must_use]
    pub fn is_pending(&self, agent_id: AgentId) -> bool {
        self.option.pending_briefing(agent_id).is_some()
    }

    /// Keeps the briefing that reached the agent and forgets a failed build.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, else `Storage`.
    pub fn record_given(&self, given: &GivenBriefing) -> Result<(), ApplicationError> {
        self.given.record(given)?;
        self.failed_builds().remove(&given.agent_id);
        Ok(())
    }

    /// Keeps why the last build for the agent failed, until a briefing is
    /// given.
    pub fn record_failure(&self, agent_id: AgentId, reason: String) {
        self.failed_builds().insert(agent_id, reason);
    }

    /// Whether the last build for the agent failed and no briefing was given
    /// since.
    #[must_use]
    pub fn has_failure(&self, agent_id: AgentId) -> bool {
        self.failed_builds().contains_key(&agent_id)
    }

    /// Forgets a failed build once the agent has the briefing it would get
    /// now, so the section no longer says it could not be given.
    pub fn forget_failure(&self, agent_id: AgentId) {
        self.failed_builds().remove(&agent_id);
    }

    /// The state of the Briefing section. A changed briefing comes as an update
    /// when the agent `is_running` and more than its pinned titles changed, else
    /// at the next start; `command` tells
    /// an agent that a start would give no briefing from one that is not yet
    /// briefed.
    ///
    /// # Errors
    /// `NotFound` for an unknown agent, `Storage` when a store cannot be
    /// read.
    pub fn view(
        &self,
        agent_id: AgentId,
        is_running: bool,
        command: &AgentCommand,
    ) -> Result<BriefingView, ApplicationError> {
        // Not a briefing that its CLI may still refuse, nor one that only an
        // earlier session got: the section claims no more than the office
        // knows.
        let given = self
            .given
            .find(agent_id)?
            .filter(|given| given.way == BriefingWay::None || self.session_holds_given(agent_id));
        let failure = self.failed_builds().get(&agent_id).cloned();
        if let Some(reason) = failure {
            return Ok(could_not_be_given(given, reason));
        }
        let Some(given) = given else {
            if let Some(view) = no_briefing_for_command(command) {
                return Ok(view);
            }
            let current = self.current(agent_id)?;
            return Ok(never_briefed(current));
        };
        if given.way == BriefingWay::None {
            return Ok(no_briefing(given));
        }
        let current = self.current(agent_id)?;
        if current.text == given.text {
            return Ok(view_of(BriefingState::Briefed, given));
        }
        let gets_update =
            is_running && !given.needs_no_update_to(&current.text, &current.compared_text);
        let delivery = if gets_update {
            ChangeDelivery::NextUpdate
        } else {
            ChangeDelivery::NextStart
        };
        Ok(BriefingView {
            current_text: Some(current.text),
            delivery: Some(delivery),
            ..view_of(BriefingState::Changed, given)
        })
    }

    fn session_holds_given(&self, agent_id: AgentId) -> bool {
        self.sessions
            .get()
            .is_none_or(|sessions| sessions.holds_given(agent_id))
    }

    fn failed_builds(&self) -> std::sync::MutexGuard<'_, HashMap<AgentId, String>> {
        self.failures.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Briefings for BriefingService {
    fn view(
        &self,
        agent_id: AgentId,
        is_running: bool,
        command: &AgentCommand,
    ) -> Result<BriefingView, ApplicationError> {
        Self::view(self, agent_id, is_running, command)
    }

    fn current(&self, agent_id: AgentId) -> Result<Briefing, ApplicationError> {
        Self::current(self, agent_id)
    }

    fn given(&self, agent_id: AgentId) -> Result<Option<GivenBriefing>, ApplicationError> {
        Self::given(self, agent_id)
    }

    fn record_given(&self, given: &GivenBriefing) -> Result<(), ApplicationError> {
        Self::record_given(self, given)
    }

    fn record_failure(&self, agent_id: AgentId, reason: String) {
        Self::record_failure(self, agent_id, reason);
    }

    fn default_system_prompt(&self, agent_id: AgentId) -> Result<Option<String>, ApplicationError> {
        Self::default_system_prompt(self, agent_id)
    }
}

fn unknown_agent(agent_id: AgentId) -> ApplicationError {
    ApplicationError::NotFound(format!("agent {agent_id} was not found"))
}

fn view_of(state: BriefingState, given: GivenBriefing) -> BriefingView {
    BriefingView {
        state,
        text: given.text,
        way: Some(given.way),
        given_at: Some(given.given_at),
        reason: given.reason,
        cut_parts: given.cut_parts,
        current_text: None,
        delivery: None,
        note: given.note,
    }
}

fn never_briefed(current: Briefing) -> BriefingView {
    BriefingView {
        state: BriefingState::NeverBriefed,
        text: current.text,
        way: None,
        given_at: None,
        reason: None,
        cut_parts: current.cut_parts,
        current_text: None,
        delivery: None,
        note: None,
    }
}

/// The view of an agent that was never started, when its command is not a
/// known kind: a start gives it no briefing and records this reason.
fn no_briefing_for_command(command: &AgentCommand) -> Option<BriefingView> {
    let kind = command_program_stem(command)
        .as_deref()
        .and_then(briefing_kind);
    if kind.is_some() {
        return None;
    }
    let choice = choose_way(kind, &[], false, None);
    Some(BriefingView {
        state: BriefingState::NoBriefing,
        text: String::new(),
        way: Some(choice.way),
        given_at: None,
        reason: choice.reason.map(str::to_owned),
        cut_parts: Vec::new(),
        current_text: None,
        delivery: None,
        note: None,
    })
}

fn no_briefing(given: GivenBriefing) -> BriefingView {
    view_of(BriefingState::NoBriefing, given)
}

/// The last given briefing stays visible under the failure, so the person
/// still sees what the agent has.
fn could_not_be_given(given: Option<GivenBriefing>, reason: String) -> BriefingView {
    let state = BriefingState::CouldNotBeGiven;
    match given {
        Some(given) => BriefingView {
            reason: Some(reason),
            ..view_of(state, given)
        },
        None => BriefingView {
            state,
            text: String::new(),
            way: None,
            given_at: None,
            reason: Some(reason),
            cut_parts: Vec::new(),
            current_text: None,
            delivery: None,
            note: None,
        },
    }
}

#[cfg(test)]
#[path = "briefing_service.tests.rs"]
mod tests;
