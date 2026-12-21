// SPDX-License-Identifier: AGPL-3.0-or-later

//! The startup report of a CEO (0088/FR-006, D7): one queue entry, after a
//! server start, that lists the interrupted and asleep agents of its subtree.
//! It carries no terminal text, and the office continues none of the agents.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use agent_application::common::interfaces::TaskStore;
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use hierarchy_application::SendDirectiveHandler;
use hierarchy_application::queries::tree::TreeQuery;
use hierarchy_domain::{Hold, Role, hold_refusal, is_descendant_of};
use kernel::{AgentId, TextRedactor, Timestamp};

use super::resume_requests::ResumeGateway;
use super::resume_run::ResumeContext;

/// The most agents that a report lists; the rest are counted.
const MAX_LISTED_AGENTS: usize = 50;
const REPORT_HEAD: &str = "[office] startup report: the server started; the office continues none of these agents by itself. Continue one with agent.resume, wake one with agent.wake.";
const NO_TASK: &str = "no task";
const NO_SESSION: &str = "never";
const ISO_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";

/// What the report says about one agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportedAgent {
    pub name: String,
    pub role: Role,
    pub status: AgentStatus,
    pub task_name: Option<String>,
    pub last_session_started: Option<Timestamp>,
    pub can_continue: bool,
    pub is_held: bool,
    pub waiting_entries: usize,
}

/// The text of the report: the head, one line for each of the first 50
/// agents, and "and <k> more" for the rest. Each name and task name passes the
/// redactor.
#[must_use]
pub fn report_text(agents: &[ReportedAgent], redactor: &dyn TextRedactor) -> String {
    let mut lines = vec![REPORT_HEAD.to_owned()];
    lines.extend(
        agents
            .iter()
            .take(MAX_LISTED_AGENTS)
            .map(|agent| agent_line(agent, redactor)),
    );
    if agents.len() > MAX_LISTED_AGENTS {
        lines.push(format!("- and {} more", agents.len() - MAX_LISTED_AGENTS));
    }
    lines.join("\n")
}

fn agent_line(agent: &ReportedAgent, redactor: &dyn TextRedactor) -> String {
    let task = agent
        .task_name
        .as_deref()
        .map_or_else(|| NO_TASK.to_owned(), |name| redactor.redact_text(name));
    let started = agent
        .last_session_started
        .map_or_else(|| NO_SESSION.to_owned(), iso_text);
    format!(
        "- {} ({}), {}, task: {task}, last session started {started}, can continue: {}, on hold: {}, waiting directives and reports: {}",
        redactor.redact_text(&agent.name),
        agent.role,
        agent.status,
        yes_no(agent.can_continue),
        yes_no(agent.is_held),
        agent.waiting_entries
    )
}

fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

fn iso_text(moment: Timestamp) -> String {
    jiff::Timestamp::from_millisecond(moment.as_unix_millis()).map_or_else(
        |_| NO_SESSION.to_owned(),
        |at| at.strftime(ISO_FORMAT).to_string(),
    )
}

/// Makes and queues the report of each CEO once for a server start.
#[derive(Clone)]
pub struct StartupReporter {
    directives: Arc<SendDirectiveHandler>,
    redactor: Arc<dyn TextRedactor>,
    tasks: Arc<dyn TaskStore>,
    tree: Arc<TreeQuery>,
    started_at: Timestamp,
    done: Arc<Mutex<HashSet<AgentId>>>,
}

impl StartupReporter {
    #[must_use]
    pub fn new(
        directives: Arc<SendDirectiveHandler>,
        redactor: Arc<dyn TextRedactor>,
        tasks: Arc<dyn TaskStore>,
        tree: Arc<TreeQuery>,
        started_at: Timestamp,
    ) -> Self {
        Self {
            directives,
            redactor,
            tasks,
            tree,
            started_at,
            done: Arc::default(),
        }
    }

    /// Queues the report of `ceo` when its first session of this server start
    /// runs and one check period has passed since it started, whoever started
    /// it. Says why it could not, so the loop logs it.
    ///
    /// # Errors
    /// The text of a failed read.
    pub fn report_if_due(
        &self,
        context: &ResumeContext,
        resume: &ResumeGateway,
        ceo: &Agent,
        now: Timestamp,
    ) -> Result<(), String> {
        if !self.is_due(context, ceo, now)? {
            return Ok(());
        }
        // One attempt for each server start, whatever it finds.
        self.locked_done().insert(ceo.id);
        let agents = self.listed_agents(context, resume, ceo.id)?;
        if agents.is_empty() {
            return Ok(());
        }
        let text = report_text(&agents, &*self.redactor);
        if self.directives.push_startup_report(ceo.id, &text) {
            Ok(())
        } else {
            Err("the queue of the CEO did not take the startup report".to_owned())
        }
    }

    fn is_due(&self, context: &ResumeContext, ceo: &Agent, now: Timestamp) -> Result<bool, String> {
        if !ceo.status.is_running() || self.locked_done().contains(&ceo.id) {
            return Ok(false);
        }
        let latest = context
            .sessions
            .latest_for_agent(ceo.id)
            .map_err(|error| error.to_string())?;
        let check_period = i64::try_from(context.check_period.as_millis()).unwrap_or(i64::MAX);
        Ok(latest.is_some_and(|session| {
            session.started_at >= self.started_at
                && now.as_unix_millis() - session.started_at.as_unix_millis() >= check_period
        }))
    }

    /// The interrupted and asleep agents below the CEO, in tree order.
    fn listed_agents(
        &self,
        context: &ResumeContext,
        resume: &ResumeGateway,
        ceo: AgentId,
    ) -> Result<Vec<ReportedAgent>, String> {
        let rows = self
            .tree
            .store_snapshot()
            .map_err(|error| error.to_string())?;
        let stored = context.store.list().map_err(|error| error.to_string())?;
        let view = context.holds.list();
        let holds: Vec<Hold> = view.office.into_iter().chain(view.agents).collect();
        let mut listed = Vec::new();
        for row in &rows {
            let Some(agent) = stored.iter().find(|agent| agent.id == row.agent_id) else {
                continue;
            };
            let is_listed = matches!(agent.status, AgentStatus::Interrupted | AgentStatus::Asleep)
                && !agent.is_archived()
                && is_descendant_of(&rows, agent.id, ceo);
            let Some(role) = row.role.filter(|_| is_listed) else {
                continue;
            };
            listed.push(ReportedAgent {
                name: agent.name.as_str().to_owned(),
                role,
                status: agent.status,
                task_name: self.last_task_name(agent.id)?,
                last_session_started: context
                    .sessions
                    .latest_for_agent(agent.id)
                    .map_err(|error| error.to_string())?
                    .map(|session| session.started_at),
                can_continue: resume.can_continue_last(agent.id),
                is_held: hold_refusal(&holds, &rows, agent.id, None).is_some(),
                waiting_entries: self.directives.waiting_count(agent.id),
            });
        }
        Ok(listed)
    }

    /// The name of the newest task session's task, if the agent has one.
    fn last_task_name(&self, agent_id: AgentId) -> Result<Option<String>, String> {
        let sessions = self
            .tasks
            .task_sessions_of_agent(agent_id)
            .map_err(|error| error.to_string())?;
        let Some(newest) = sessions.first() else {
            return Ok(None);
        };
        let task = self
            .tasks
            .find_task(&newest.task_id)
            .map_err(|error| error.to_string())?;
        Ok(task.map(|task| task.name))
    }

    fn locked_done(&self) -> std::sync::MutexGuard<'_, HashSet<AgentId>> {
        self.done.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
#[path = "startup_report.tests.rs"]
mod tests;
