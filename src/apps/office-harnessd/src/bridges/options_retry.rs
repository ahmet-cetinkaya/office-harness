// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use agent_application::common::briefing_option::BriefingOption;
use agent_application::common::hook_options_gate::{
    HookCheckKey, HookOptionsGate, HookOptionsSkip,
};
use agent_application::common::interfaces::{AgentStore, SessionStore};
use agent_domain::entities::Session;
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
/// its CLI refused. Only the status bridge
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
    /// The person or the office stopped the run.
    pub was_stopped: bool,
    /// When the exit was sent, not when the bridge applies it.
    pub at: Instant,
    pub exit_detail: &'a str,
    pub hooks: &'a HookSessions,
}

impl OptionsRetry {
    /// Call before the session's hook state ends, while it still says whether
    /// a report arrived. A briefing that the CLI refused is kept as refused
    /// also when the run may not be started again (0106/FR-003).
    #[must_use]
    pub fn judge(&self, exit: &OptionsExit<'_>) -> ExitWithOptions {
        let agent_id = exit.agent_id;
        let is_briefing_refused = self.is_briefing_refused(exit);
        if is_briefing_refused {
            self.briefing_option.mark_refused(agent_id);
        }
        if !self.may_start_again(exit) {
            return ExitWithOptions::Ended;
        }
        let refused = if is_briefing_refused {
            RefusedOption::Briefing
        } else if let Some(check_key) = self.refused_status_options(exit) {
            RefusedOption::Status(check_key)
        } else {
            return ExitWithOptions::Ended;
        };
        let Some(session) = self.sessions.find(exit.spawned.session_id).ok().flatten() else {
            return ExitWithOptions::Ended;
        };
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
            // The next run gives the briefing again and records it.
            self.briefing_option.forget_pending(agent_id);
            return ExitWithOptions::Retried;
        }
        ExitWithOptions::Ended
    }

    /// The CLI ended early with an error, and its last screen names a setting
    /// that carried the briefing.
    fn is_briefing_refused(&self, exit: &OptionsExit<'_>) -> bool {
        let names = self
            .briefing_option
            .setting_names_of(exit.agent_id, exit.spawned.session_id);
        is_early_error(exit)
            && names.is_some_and(|names| {
                self.screen_names_one_of(&names, exit.agent_id, exit.spawned.run)
            })
    }

    /// The key of the status options, when an early error of a run that had
    /// them blames them.
    fn refused_status_options(&self, exit: &OptionsExit<'_>) -> Option<HookCheckKey> {
        if !exit.spawned.has_status_options || !is_early_error(exit) {
            return None;
        }
        self.gate.accepted_key_of(exit.agent_id)
    }

    fn screen_names_one_of(&self, names: &[String], agent_id: AgentId, run: RunId) -> bool {
        let Some(screen) = self.runtime.screen_of_run(agent_id, run) else {
            return false;
        };
        // One text, because a narrow screen wraps inside a name.
        let text = screen.rows.concat();
        names.iter().any(|name| text.contains(name))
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

    /// Whether the office may start the run once more: it still counts as
    /// running, and neither a stop nor the person's typing is in it.
    fn may_start_again(&self, exit: &OptionsExit<'_>) -> bool {
        let agent_id = exit.agent_id;
        let is_running = self
            .agents
            .find(agent_id)
            .ok()
            .flatten()
            .is_some_and(|agent| agent.status.is_running());
        is_running
            && !exit.was_stopped
            && !self.stopping.load(Ordering::SeqCst)
            && !self
                .person_input
                .typed_since(agent_id, exit.spawned.spawned_at)
    }
}

/// The CLI ended the run with an error inside the retry window, before it
/// reported a status.
fn is_early_error(exit: &OptionsExit<'_>) -> bool {
    let lived = exit.at.saturating_duration_since(exit.spawned.spawned_at);
    let had_report = exit
        .hooks
        .state(exit.agent_id)
        .is_some_and(|state| state.source == StatusSource::Exact);
    exit.exit_code != 0 && lived < RETRY_WINDOW && !had_report
}
