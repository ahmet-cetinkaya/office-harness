// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::Arc;

use agent_application::commands::change_agent_status::ChangeAgentStatusHandler;
use agent_domain::enums::StatusEvent;
use agent_presentation::agent_status_event;
use kernel::AgentId;
use terminal_application::common::interfaces::TerminalRuntime;
use terminal_application::common::models::RunId;

use super::hook_sessions::{DETAIL_PERMISSION_ASKED, HookSessions, ScreenAskChange};
use super::wait_tracker::WaitTracker;
use crate::bootstrap::StorageAlerts;
use crate::server::EventHub;

/// Tells the person of a screen ask when no status frame can.
pub trait ScreenAskNotices: Send + Sync {
    /// An agent that already shows `waiting for input` asks now.
    fn asks(&self, agent_id: AgentId);
    /// The ask is over and the agent still waits: its item, when it still has
    /// one, names a plain wait again, and nobody is notified. `turn_end` is
    /// the frame detail of an exact session, which says how its turn ended.
    fn waits_without_ask(&self, agent_id: AgentId, turn_end: Option<&'static str>);
}

/// Turns a question that stands on the screen of an agent without an exact
/// status into an open permission ask, and ends it when the question is gone
/// (0093/FR-001, FR-002). The callers hold the status order.
#[derive(Clone)]
pub struct ScreenAsks {
    pub change_status: ChangeAgentStatusHandler,
    pub runtime: Arc<dyn TerminalRuntime>,
    pub hub: EventHub,
    pub alerts: StorageAlerts,
    pub hooks: HookSessions,
    pub waits: WaitTracker,
    pub notices: Arc<dyn ScreenAskNotices>,
}

impl ScreenAsks {
    /// The terminal said whether a question stands on the screen of `run`.
    pub fn question_stands(&self, agent_id: AgentId, run: RunId, stands: bool) {
        self.hooks.set_question_stands(agent_id, run, stands);
        let _ = self.follow_screen(agent_id);
    }

    /// Opens or ends the ask by what is known of the screen. It also runs
    /// when a session stops being exact, because its screen counts from then
    /// on. True while the ask decides the status.
    #[must_use]
    pub fn follow_screen(&self, agent_id: AgentId) -> bool {
        match self.hooks.follow_question(agent_id) {
            Some(ScreenAskChange::Opened) => self.show_ask(agent_id),
            Some(ScreenAskChange::Ended) => self.show_what_the_output_says(agent_id),
            None => {}
        }
        self.hooks.screen_ask_open(agent_id)
    }

    /// Reads from the terminals whether a question stands, after events that
    /// were lost: a lost end would keep the ask open for the whole session.
    pub fn read_screens_again(&self) {
        for (agent_id, run) in self.hooks.runs() {
            if self.runtime.current_run(agent_id) != Some(run) {
                continue;
            }
            if let Some(stands) = self.runtime.question_stands(agent_id) {
                self.question_stands(agent_id, run, stands);
            }
        }
    }

    fn show_ask(&self, agent_id: AgentId) {
        let changed = self.change(
            agent_id,
            StatusEvent::QuietPeriodElapsed,
            Some(DETAIL_PERMISSION_ASKED),
        );
        // A CLI that a stop just ended waits for nobody, although its last
        // events still come.
        if !changed && self.runtime.is_running(agent_id) {
            self.notices.asks(agent_id);
        }
    }

    /// The status that the output gives without the ask (0001/FR-014). The
    /// terminal reported no work while the question stood, so its quiet time
    /// says whether the CLI works now.
    fn show_what_the_output_says(&self, agent_id: AgentId) {
        let works = self
            .runtime
            .quiet_for(agent_id)
            .is_some_and(|quiet| quiet < self.hooks.quiet_period());
        if works {
            self.change(agent_id, StatusEvent::Output, None);
        } else {
            self.notices.waits_without_ask(agent_id, None);
        }
    }

    /// Applies the event and tells the clients. True when the status changed.
    fn change(&self, agent_id: AgentId, event: StatusEvent, detail: Option<&str>) -> bool {
        match self.change_status.handle(agent_id, event) {
            Ok(Some(agent)) => {
                // Only for a change that a frame announces: the mark would
                // else make a later redraw look like a new wait.
                self.waits.mark_prompted(agent_id);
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
