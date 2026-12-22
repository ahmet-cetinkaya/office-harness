// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use agent_application::common::briefing_option::BriefingOption;
use agent_application::common::hook_options_gate::{HookOptionsGate, HookOptionsSkip};
use agent_application::common::interfaces::{AgentStore, SessionStore};
use agent_domain::entities::Session;
use agent_domain::services::CODEX_INSTRUCTIONS_KEY;
use kernel::AgentId;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;

use super::agent_status_bridge::StoppingFlag;
use super::hook_sessions::{HookSessions, StatusSource};
use super::pending_retries::{
    PendingRetries, PendingRetry, RETRY_WINDOW, RefusedOption, SpawnedRun,
};
use super::person_input::PersonInput;

/// What the status bridge did with an early exit of a run with an option of
/// the office (0057 D11; 0068, Deviation 6).
#[derive(Debug, PartialEq, Eq)]
pub enum ExitWithOptions {
    /// The exit waits for its start without the refused option: the bridge leaves
    /// the agent's status as it is and publishes nothing.
    Retried,
    /// The exit ends the run as any exit does.
    Ended,
}

/// Decides, under the status order, whether an early exit of a run with the
/// status options or the briefing is started once more without the one that
/// `codex` refused. Only the status bridge
/// calls it, at the run's exit, before it changes the status.
#[derive(Clone)]
pub struct OptionsRetry {
    pub pending: PendingRetries,
    pub agents: Arc<dyn AgentStore>,
    pub sessions: Arc<dyn SessionStore>,
    pub gate: HookOptionsGate,
    pub briefing_option: BriefingOption,
    pub runtime: Arc<dyn TerminalRuntime>,
    pub stopping: StoppingFlag,
    pub person_input: PersonInput,
}

/// The exit that the bridge judges.
pub struct OptionsExit<'a> {
    pub agent_id: AgentId,
    pub spawned: SpawnedRun,
    pub exit_code: u32,
    /// When the exit was sent, not when the bridge applies it.
    pub at: Instant,
    pub exit_detail: &'a str,
    pub hooks: &'a HookSessions,
}

impl OptionsRetry {
    /// Call before the session's hook state ends, while it still says whether
    /// a report arrived.
    #[must_use]
    pub fn judge(&self, exit: &OptionsExit<'_>) -> ExitWithOptions {
        let agent_id = exit.agent_id;
        let Some(refused) = self.refused_option(exit) else {
            return ExitWithOptions::Ended;
        };
        let Some(session) = self.sessions.find(exit.spawned.session_id).ok().flatten() else {
            return ExitWithOptions::Ended;
        };
        if !self.is_early_failure(exit) {
            return ExitWithOptions::Ended;
        }
        if refused == RefusedOption::Briefing {
            self.briefing_option.mark_refused(agent_id);
        }
        if self.is_task_run(agent_id, &session) {
            // A run that a task delivery waits for is never started again:
            // its run id is what the delivery holds. Its next start runs
            // without the refused option (part 4).
            if let RefusedOption::Status(check_key) = refused {
                self.gate.mark_skip(
                    agent_id,
                    HookOptionsSkip {
                        check_key,
                        run: session.id,
                    },
                );
            }
            return ExitWithOptions::Ended;
        }
        let retry = PendingRetry {
            expected_run: session.id,
            continued_from: session.continued_from,
            refused,
            exit_detail: exit.exit_detail.to_owned(),
        };
        if self.pending.hold(agent_id, retry) {
            return ExitWithOptions::Retried;
        }
        ExitWithOptions::Ended
    }

    /// The option that this exit blames: the briefing when the last screen
    /// names its key, else the status options when the run had them.
    fn refused_option(&self, exit: &OptionsExit<'_>) -> Option<RefusedOption> {
        let agent_id = exit.agent_id;
        let had_briefing = self
            .briefing_option
            .was_given(agent_id, exit.spawned.session_id);
        if had_briefing && self.names_briefing_key(agent_id, exit.spawned.run) {
            return Some(RefusedOption::Briefing);
        }
        if !exit.spawned.has_status_options {
            return None;
        }
        self.gate
            .accepted_key_of(agent_id)
            .map(RefusedOption::Status)
    }

    fn names_briefing_key(&self, agent_id: AgentId, run: RunId) -> bool {
        self.runtime
            .screen_of_run(agent_id, run)
            // One text, because a narrow screen wraps inside the key.
            .is_some_and(|screen| screen.rows.concat().contains(CODEX_INSTRUCTIONS_KEY))
    }

    /// A new task run, or a run that a task delivery waits for. A wake that
    /// continues a task session has no such delivery and is retried like any
    /// continue.
    fn is_task_run(&self, agent_id: AgentId, session: &Session) -> bool {
        let is_new_task_run = session.task_session_id.is_some() && session.continued_from.is_none();
        is_new_task_run || self.pending.is_awaited_by_task(agent_id, session.id)
    }

    /// The exit of a run that got no status options. When it is the start
    /// that spent a mark, and it lived on past the retry window, the options
    /// were the cause, so "not accepted" is kept for that release (a task run
    /// is never retried, so this is where its verdict is kept).
    pub fn settle_run_without_options(&self, agent_id: AgentId, at: Instant) {
        let Some(latest) = self.sessions.latest_for_agent(agent_id).ok().flatten() else {
            return;
        };
        self.gate
            .settle_claimed_skip(agent_id, latest.id, at, RETRY_WINDOW);
    }

    /// The exit of a run that `codex` ended with an error inside the retry
    /// window, with nothing of the person, the office, or a report in it.
    fn is_early_failure(&self, exit: &OptionsExit<'_>) -> bool {
        let agent_id = exit.agent_id;
        let is_running = self
            .agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.status.is_running());
        let lived = exit.at.saturating_duration_since(exit.spawned.spawned_at);
        let had_report = exit
            .hooks
            .state(agent_id)
            .is_some_and(|state| state.source == StatusSource::Exact);
        is_running
            && exit.exit_code != 0
            && lived < RETRY_WINDOW
            && !self.stopping.load(Ordering::SeqCst)
            && !had_report
            && !self
                .person_input
                .typed_since(agent_id, exit.spawned.spawned_at)
    }
}
