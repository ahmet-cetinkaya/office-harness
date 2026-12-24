// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use access_application::common::interfaces::AgentCallStore;
use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
use agent_application::commands::end_session::EndSessionHandler;
use agent_application::common::action_journal::ActionJournal;
use agent_application::common::actor_scope::ActorScope;
use agent_application::common::briefing_gifts::BriefingGifts;
use agent_application::common::models::AgentAction;
use agent_domain::enums::StatusEvent;
use agent_domain::value_objects::ExitResult;
use agent_presentation::agent_status_event;
use kernel::Actor;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_domain::events::TerminalEvent;
use tokio::sync::broadcast::{self, error::RecvError};

use super::hook_sessions::{HookSessions, TerminalVerdict};
use super::hook_status_bridge::ProgramStatusFollower;
use super::instructions_files::InstructionsFiles;
use super::options_retry::{ExitWithOptions, OptionsExit, OptionsRetry};
use super::screen_asks::ScreenAsks;
use super::sign_in_watch::SignInEnds;
use super::status_hook_launch::StatusHookLaunch;
use super::terminal_events::AgentTerminalEvent;
use super::wait_tracker::WaitTracker;
use crate::bootstrap::{ServerLog, StorageAlerts};
use crate::server::EventHub;

/// Held while `agent.start` runs and publishes its `agent.status` event, and
/// while a terminal event changes a status and publishes it, so that
/// `starting` is never announced after the `working` that follows it.
pub type StatusOrder = Arc<Mutex<()>>;

/// Set, while `StatusOrder` is held, when the server begins to stop: a
/// request that would start a child must then be refused, or the child
/// would outlive the interrupt of the running agents.
pub type StoppingFlag = Arc<AtomicBool>;

/// Turns the terminal module's events into agent status changes (FR-014) and
/// tells every client. An event of an earlier start of the terminal is
/// dropped, so a late exit never ends the run that replaced it.
#[derive(Clone)]
pub struct AgentStatusBridge {
    pub change_status: ChangeAgentStatusHandler,
    pub end_session: EndSessionHandler,
    pub runtime: Arc<dyn TerminalRuntime>,
    pub hub: EventHub,
    pub order: StatusOrder,
    pub alerts: StorageAlerts,
    pub log: ServerLog,
    /// The call credentials of the running agents (0002). The exit of the
    /// child revokes its agent's credential before the session closes, so a
    /// restart can never meet a late revoke.
    pub calls: Arc<dyn AgentCallStore>,
    /// The runs that the sign-in watch stopped (0019/FR-005).
    pub sign_in_ends: SignInEnds,
    /// Records the office's stop of a CLI at its sign-in screen.
    pub journal: ActionJournal,
    /// Told when a session ends, which is a wait end (0022 D2).
    pub waits: WaitTracker,
    /// The state that the reports of `claude` and `pi` sessions keep (0024). In an
    /// exact session output and the quiet period do not decide the status.
    pub hooks: HookSessions,
    /// Deletes the office settings file and revokes the secret of a session
    /// that ended (0024/FR-010).
    pub hook_launch: StatusHookLaunch,
    /// Deletes the instructions file of a session that ended (0106/FR-002).
    pub instructions: InstructionsFiles,
    /// Applies the program status reports of the terminal events as reports
    /// of the session, under the status order of this bridge (0053).
    pub program_status: Arc<dyn ProgramStatusFollower>,
    /// Follows the question on the screen of a session without an exact status
    /// (0093).
    pub screen_asks: ScreenAsks,
    /// Starts a run whose status options `codex` did not accept once more
    /// without them (0057 D11); `None` ends such a run as any other.
    pub options_retry: Option<OptionsRetry>,
    /// The briefings that wait until their CLI can no longer refuse them.
    pub briefing_gifts: Option<BriefingGifts>,
}

impl AgentStatusBridge {
    /// Runs until the event source is dropped.
    pub fn spawn(self, mut events: broadcast::Receiver<AgentTerminalEvent>) {
        tokio::spawn(async move {
            loop {
                match events.recv().await {
                    Ok(item) => {
                        let bridge = self.clone();
                        // The store write blocks, so it leaves the async threads.
                        let _ = tokio::task::spawn_blocking(move || bridge.apply(item)).await;
                    }
                    Err(RecvError::Lagged(missed)) => {
                        self.log.error(&format!(
                            "the status bridge missed {missed} terminal events; \
                             agent statuses may be stale until the next event"
                        ));
                        // A missed event may be a `blocked` report.
                        self.hooks
                            .open_question_holds_of_program_status_runs(Instant::now());
                        let bridge = self.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            bridge.revoke_access_of_ended_sessions();
                            bridge.read_screens_again();
                        })
                        .await;
                    }
                    Err(RecvError::Closed) => break,
                }
            }
        });
    }

    /// A missed event may be an exit, which takes back the access of its agent.
    fn revoke_access_of_ended_sessions(&self) {
        // A start holds the order, so no agent is between its secrets and its
        // child.
        let _turn = self.order.lock().unwrap_or_else(PoisonError::into_inner);
        let is_running = |agent_id| self.runtime.is_running(agent_id);
        self.calls.revoke_ended(&is_running);
        self.hook_launch.end_sessions_that_ended(is_running);
    }

    fn read_screens_again(&self) {
        let _turn = self.order.lock().unwrap_or_else(PoisonError::into_inner);
        self.screen_asks.read_screens_again();
    }

    fn apply(&self, item: AgentTerminalEvent) {
        // Starts hold the order, so the current run cannot change while this
        // event is judged and applied.
        let _turn = self.order.lock().unwrap_or_else(PoisonError::into_inner);
        if self.runtime.current_run(item.agent_id) != Some(item.run) {
            self.sign_in_ends.forget(item.agent_id, item.run);
            return;
        }
        if item.event == TerminalEvent::OutputStorageFailed {
            self.alerts.report_disk_failure(&format!(
                "the output file of agent {} cannot be written",
                item.agent_id
            ));
            return;
        }
        if self.pass_program_status(&item) || self.pass_question(&item) {
            return;
        }
        if self.hooks.judge_terminal_event(item.agent_id, item.event) == TerminalVerdict::Drop {
            return;
        }
        // The quiet period can have ended an exact status while a question
        // stands on the screen.
        if item.event == TerminalEvent::QuietPeriod && self.screen_asks.follow_screen(item.agent_id)
        {
            return;
        }
        let Some((mut event, mut detail)) = status_event(item.event) else {
            return;
        };
        let mut not_signed_in = None;
        if let TerminalEvent::Exited { exit_code } = item.event {
            let signed_out = self.sign_in_ends.take(item.agent_id, item.run);
            // Judged while the session's hook state still says whether a
            // report arrived.
            let options_exit = match signed_out {
                Some(_) => ExitWithOptions::Ended,
                None => self.judge_options_exit(&item, exit_code, detail.as_deref()),
            };
            // A refused briefing no longer waits after the judgement.
            if let Some(gifts) = &self.briefing_gifts {
                gifts.settle(item.agent_id);
            }
            self.calls.revoke_agent(item.agent_id);
            self.waits.session_ended(item.agent_id);
            self.hooks.session_ended(item.agent_id);
            self.hook_launch.end(item.agent_id);
            self.instructions.end(item.agent_id);
            match signed_out {
                Some(reason) => {
                    self.end_session(item.agent_id, &ExitResult::NotSignedIn(reason.clone()));
                    event = StatusEvent::ExitedWithFailure;
                    detail = Some(reason.clone());
                    not_signed_in = Some(reason);
                }
                None => self.end_session(item.agent_id, &ExitResult::Code(exit_code)),
            }
            if options_exit == ExitWithOptions::Retried {
                // The agent keeps its status, with no frame, until the start
                // without the options replaces the run (0057 D11).
                return;
            }
        }
        match self.change_status.handle(item.agent_id, event) {
            Ok(Some(agent)) => {
                // Only after the status followed: a person's stop that came
                // between the mark and the exit leaves the agent `stopped`,
                // and the office adds no stop entry of its own.
                if let Some(reason) = not_signed_in {
                    self.record_not_signed_in_stop(agent.id, &reason);
                }
                self.hub.publish(&agent_status_event(
                    agent.id,
                    agent.status,
                    detail.as_deref(),
                ));
            }
            Ok(None) => {}
            Err(error) => self.alerts.report_disk_failure(&error.to_string()),
        }
    }
}

impl AgentStatusBridge {
    /// Applies a program status event as a report of the session. True when
    /// the event was one. The caller holds the status order, so a report is
    /// judged against the same quiet period and run as the other events.
    fn pass_program_status(&self, item: &AgentTerminalEvent) -> bool {
        match item.event {
            TerminalEvent::ProgramStatus { state, at } => {
                self.program_status
                    .report(item.agent_id, item.run, state, at);
            }
            TerminalEvent::ProgramStatusDropped { at } => {
                self.program_status
                    .report_dropped(item.agent_id, item.run, at);
            }
            _ => return false,
        }
        true
    }

    /// Follows a question that came to the screen or left it. True when the
    /// event was one.
    fn pass_question(&self, item: &AgentTerminalEvent) -> bool {
        let stands = match item.event {
            TerminalEvent::QuestionShown => true,
            TerminalEvent::QuestionGone => false,
            _ => return false,
        };
        self.screen_asks
            .question_stands(item.agent_id, item.run, stands);
        true
    }

    /// Whether the exit of a run waits for its start without the option that
    /// `codex` refused. Every exit forgets the stop mark of its run.
    fn judge_options_exit(
        &self,
        item: &AgentTerminalEvent,
        exit_code: u32,
        detail: Option<&str>,
    ) -> ExitWithOptions {
        let Some(retry) = &self.options_retry else {
            return ExitWithOptions::Ended;
        };
        let was_stopped = retry.pending.take_stop_mark(item.agent_id, item.run);
        let spawned = retry.pending.take_spawned_run(item.agent_id, item.run);
        if spawned.is_none_or(|spawned| !spawned.has_status_options) {
            retry.settle_run_without_options(item.agent_id, item.at);
        }
        let Some(spawned) = spawned else {
            return ExitWithOptions::Ended;
        };
        retry.judge(&OptionsExit {
            agent_id: item.agent_id,
            spawned,
            exit_code,
            was_stopped,
            at: item.at,
            exit_detail: detail.unwrap_or_default(),
            hooks: &self.hooks,
        })
    }

    /// Closes the session that the child's exit ends. A stop that already
    /// closed it leaves nothing to do.
    fn end_session(&self, agent_id: kernel::AgentId, result: &ExitResult) {
        if let Err(error) = self.end_session.handle(agent_id, result) {
            self.alerts.report_disk_failure(&error.to_string());
        }
    }

    /// Records the stop of a CLI that the sign-in watch stopped, with the
    /// office as actor and the reason (0019/FR-005).
    fn record_not_signed_in_stop(&self, agent_id: kernel::AgentId, reason: &str) {
        let _office = ActorScope::enter(Actor::Office);
        if let Err(error) = self
            .journal
            .record(agent_id, AgentAction::Stop, Some(reason))
        {
            self.alerts.report_disk_failure(&error.to_string());
        }
    }
}

/// The status event for a terminal event, and the detail that a failure shows.
pub(super) fn status_event(event: TerminalEvent) -> Option<(StatusEvent, Option<String>)> {
    match event {
        TerminalEvent::FirstOutput => Some((StatusEvent::FirstOutput, None)),
        TerminalEvent::OutputResumed => Some((StatusEvent::Output, None)),
        TerminalEvent::QuietPeriod => Some((StatusEvent::QuietPeriodElapsed, None)),
        TerminalEvent::Exited { exit_code: 0 } => Some((StatusEvent::ExitedWithCodeZero, None)),
        TerminalEvent::Exited { exit_code } => Some((
            StatusEvent::ExitedWithFailure,
            Some(format!("the command ended with exit code {exit_code}")),
        )),
        // The child keeps running; the bridge raises the alert instead. The
        // bell is not a status change either: the notification bridge (0003
        // T3) subscribes to the same source and turns it into the
        // notification. The program status channel reaches the hook status
        // bridge, not this machine (0053/D7), and the questions reach the
        // screen asks (0093).
        TerminalEvent::OutputStorageFailed
        | TerminalEvent::Bell
        | TerminalEvent::QuestionShown
        | TerminalEvent::QuestionGone
        | TerminalEvent::ProgramStatus { .. }
        | TerminalEvent::ProgramStatusDropped { .. } => None,
    }
}

#[cfg(test)]
#[path = "agent_status_bridge.tests.rs"]
mod tests;
