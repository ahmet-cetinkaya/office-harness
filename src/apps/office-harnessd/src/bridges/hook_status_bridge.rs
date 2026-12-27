// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::{Arc, PoisonError};
use std::time::Instant;

use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
use agent_domain::enums::StatusEvent;
use agent_presentation::agent_status_event;
use kernel::AgentId;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;
use terminal_domain::events::ProgramState;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

use super::agent_status_bridge::StatusOrder;
use super::hook_sessions::{DETAIL_TURN_STOPPED, HookSessions, ReportOutcome, SUBMIT_GRACE};
use super::notification_bridge::NotificationBridge;
use super::screen_asks::ScreenAsks;
use super::task_session_names::TaskNameChecks;
use super::wait_tracker::WaitTracker;
use crate::bootstrap::StorageAlerts;
use crate::server::{EventHub, HookEventKind, HookReport, HookReportSink};

/// One thing that moves the status of an exact session (0024 D7).
enum HookWork {
    Report(HookReport),
    /// A person's input ended the agent's permission ask.
    InputEndsAsk(AgentId),
    /// The grace after a person's submit ended with no report (0057 D10).
    SubmitDeadline {
        agent: AgentId,
        run: RunId,
        submitted_at: Instant,
    },
}

/// Takes the reports that passed the endpoint and queues them. One consumer
/// applies them one at a time in the order they arrived, because the CLI
/// reports its next event as soon as the server has answered the last one.
struct HookWorkQueue(UnboundedSender<HookWork>);

impl HookReportSink for HookWorkQueue {
    fn accept(&self, report: HookReport) {
        // A closed queue means that the server is stopping.
        let _ = self.0.send(HookWork::Report(report));
    }
}

/// Turns the reports of `claude` and `pi` sessions into status changes with the same
/// status machine and the same `agent.status` frames as the terminal
/// events (0024 D7), and tells every client.
#[derive(Clone)]
pub struct HookStatusBridge {
    pub change_status: ChangeAgentStatusHandler,
    pub runtime: Arc<dyn TerminalRuntime>,
    pub hub: EventHub,
    pub order: StatusOrder,
    pub alerts: StorageAlerts,
    pub hooks: HookSessions,
    /// Records an ask that no status frame carries (0024 D7).
    pub notifications: NotificationBridge,
    /// Follows the question on the screen once a session is exact no more.
    pub screen_asks: ScreenAsks,
    /// Compares the session title of a task submit with its name (0052
    /// D11).
    pub name_checks: TaskNameChecks,
}

/// Applies what a CLI wrote into its terminal output as reports of its
/// session. The caller holds the status order.
pub trait ProgramStatusFollower: Send + Sync {
    /// The agent's current run `run` reported `state`, read at `at`.
    fn report(&self, agent_id: AgentId, run: RunId, state: ProgramState, at: Instant);
    /// The rate limit of the terminal dropped a `blocked` report of `run`.
    fn report_dropped(&self, agent_id: AgentId, run: RunId, at: Instant);
}

impl ProgramStatusFollower for HookStatusBridge {
    fn report(&self, agent_id: AgentId, run: RunId, state: ProgramState, at: Instant) {
        if self.runtime.current_run(agent_id) == Some(run) {
            let had_screen_ask = self.hooks.screen_ask_open(agent_id);
            let outcome = self.hooks.apply_program_status(agent_id, run, state, at);
            self.apply_outcome(agent_id, outcome, had_screen_ask);
        }
    }

    fn report_dropped(&self, agent_id: AgentId, run: RunId, at: Instant) {
        if self.runtime.current_run(agent_id) == Some(run) {
            self.hooks.open_question_hold(agent_id, run, at);
        }
    }
}

impl HookStatusBridge {
    /// Starts the consumer and returns the sink that the endpoint delivers
    /// to. `waits` tells the bridge when a person's input ends a permission
    /// ask.
    #[must_use]
    pub fn spawn(self, waits: &WaitTracker) -> Arc<dyn HookReportSink> {
        let (sender, mut queue) = unbounded_channel();
        let input_sender = sender.clone();
        waits.on_ask_wait_end(move |agent_id| {
            let _ = input_sender.send(HookWork::InputEndsAsk(agent_id));
        });
        let deadline_sender = sender.clone();
        let runtime = tokio::runtime::Handle::current();
        self.hooks.on_submit(move |agent, run, submitted_at| {
            let sender = deadline_sender.clone();
            runtime.spawn(async move {
                tokio::time::sleep(SUBMIT_GRACE).await;
                let _ = sender.send(HookWork::SubmitDeadline {
                    agent,
                    run,
                    submitted_at,
                });
            });
        });
        tokio::spawn(async move {
            while let Some(work) = queue.recv().await {
                let bridge = self.clone();
                // The store write blocks, so it leaves the async threads.
                let _ = tokio::task::spawn_blocking(move || bridge.apply(work)).await;
            }
        });
        Arc::new(HookWorkQueue(sender))
    }

    fn apply(&self, work: HookWork) {
        // Starts hold the order, so the run cannot change while the work is
        // judged and applied.
        let _turn = self.order.lock().unwrap_or_else(PoisonError::into_inner);
        match work {
            HookWork::Report(report) => self.apply_report(&report),
            HookWork::InputEndsAsk(agent_id) => {
                if let Some(event) = self.hooks.input_ends_ask(agent_id) {
                    self.apply_input_after_ask(agent_id, event);
                }
            }
            HookWork::SubmitDeadline {
                agent,
                run,
                submitted_at,
            } => self.apply_submit_deadline(agent, run, submitted_at),
        }
    }

    /// The status after a person's input ended the ask. An agent with no open
    /// turn waits on, so only its item changes.
    fn apply_input_after_ask(&self, agent_id: AgentId, event: StatusEvent) {
        let changed = self.change(agent_id, event, None);
        if !changed && event == StatusEvent::QuietPeriodElapsed {
            self.screen_asks
                .notices
                .waits_without_ask(agent_id, Some(DETAIL_TURN_STOPPED));
        }
    }

    fn apply_report(&self, report: &HookReport) {
        if report.kind == HookEventKind::TurnStarted && !report.from_helper {
            self.name_checks.prompt_submitted(
                report.agent_id,
                &report.session,
                report.session_title.as_deref(),
            );
        }
        let Some(run) = self.runtime.current_run(report.agent_id) else {
            return;
        };
        let had_screen_ask = self.hooks.screen_ask_open(report.agent_id);
        let outcome = self.hooks.apply_report(report, run);
        self.apply_outcome(report.agent_id, outcome, had_screen_ask);
    }

    /// The submit at `submitted_at` got no report in time. The session is
    /// estimated now, so output that started in the grace and was dropped
    /// while it was exact is applied again when it is still recent.
    fn apply_submit_deadline(&self, agent_id: AgentId, run: RunId, submitted_at: Instant) {
        if self.runtime.current_run(agent_id) != Some(run)
            || self
                .hooks
                .apply_submit_deadline(agent_id, run, submitted_at)
                .is_none()
        {
            return;
        }
        if self.screen_asks.follow_screen(agent_id) {
            return;
        }
        let output_is_recent = self
            .runtime
            .quiet_for(agent_id)
            .is_some_and(|quiet| quiet < self.hooks.quiet_period());
        if output_is_recent {
            let _ = self.change(agent_id, StatusEvent::Output, None);
        }
    }

    /// Moves the status by what a report asked of the status machine.
    /// `had_screen_ask` says whether the report found an ask that a question
    /// on the screen had opened: the report made the session exact, which
    /// ends such an ask (0093/FR-002).
    fn apply_outcome(
        &self,
        agent_id: AgentId,
        outcome: Option<ReportOutcome>,
        had_screen_ask: bool,
    ) {
        let Some(outcome) = outcome else {
            return;
        };
        let changed = self.change(agent_id, outcome.status_event, outcome.detail);
        // The status already showed `waiting for input`, so no frame will
        // tell the notification bridge of the ask.
        if changed {
            return;
        }
        // The screen told of an ask of its own first, so the person knows it.
        if outcome.ask_opened && !had_screen_ask {
            self.notifications.record_permission_ask(agent_id);
        }
        if outcome.ask_ended {
            let turn_end = outcome.detail.filter(|_| !had_screen_ask);
            self.screen_asks
                .notices
                .waits_without_ask(agent_id, turn_end);
        }
    }

    /// Applies the event and tells the clients. True when the status changed.
    fn change(&self, agent_id: AgentId, event: StatusEvent, detail: Option<&str>) -> bool {
        match self.change_status.handle(agent_id, event) {
            Ok(Some(agent)) => {
                self.hub
                    .publish(&agent_status_event(agent.id, agent.status, detail));
                true
            }
            Ok(None) => false,
            Err(error) => {
                self.alerts.report_disk_failure(&error.to_string());
                false
            }
        }
    }
}
