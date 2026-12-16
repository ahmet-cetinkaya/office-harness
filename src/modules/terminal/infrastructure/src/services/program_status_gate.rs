// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use terminal_domain::events::{ProgramState, TerminalEvent};
use terminal_domain::services::ProgramStatusScanner;

/// Reports of one run that pass in each window; more are dropped.
const MAX_REPORTS_PER_WINDOW: usize = 50;
const WINDOW: Duration = Duration::from_secs(1);

/// Reads the program status reports of one run from its output and turns them
/// into events, at most `MAX_REPORTS_PER_WINDOW` for each window, so a flood
/// of reports cannot push the events of other agents out of the shared
/// broadcast. A `blocked` report that the limit drops is not lost: it gives
/// one `ProgramStatusDropped` for the window instead.
#[derive(Debug)]
pub struct ProgramStatusGate {
    scanner: ProgramStatusScanner,
    window_start: Option<Instant>,
    passed_in_window: usize,
    dropped_reported_in_window: bool,
}

impl ProgramStatusGate {
    #[must_use]
    pub fn new() -> Self {
        Self {
            scanner: ProgramStatusScanner::default(),
            window_start: None,
            passed_in_window: 0,
            dropped_reported_in_window: false,
        }
    }

    /// The events for the reports that end in `bytes`, read at `at`.
    pub fn read(&mut self, bytes: &[u8], at: Instant) -> Vec<TerminalEvent> {
        self.scanner
            .scan(bytes)
            .into_iter()
            .filter_map(|state| self.admit(state, at))
            .collect()
    }

    fn admit(&mut self, state: ProgramState, at: Instant) -> Option<TerminalEvent> {
        self.start_window_if_over(at);
        if self.passed_in_window < MAX_REPORTS_PER_WINDOW {
            self.passed_in_window += 1;
            return Some(TerminalEvent::ProgramStatus { state, at });
        }
        let must_not_be_lost = state == ProgramState::Blocked && !self.dropped_reported_in_window;
        if must_not_be_lost {
            self.dropped_reported_in_window = true;
            return Some(TerminalEvent::ProgramStatusDropped { at });
        }
        None
    }

    fn start_window_if_over(&mut self, at: Instant) {
        let is_over = self
            .window_start
            .is_none_or(|start| at.saturating_duration_since(start) >= WINDOW);
        if is_over {
            self.window_start = Some(at);
            self.passed_in_window = 0;
            self.dropped_reported_in_window = false;
        }
    }
}

#[cfg(test)]
#[path = "program_status_gate.tests.rs"]
mod tests;
