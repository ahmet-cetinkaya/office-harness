// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

/// How many separate visible outputs make a run (0050/FR-002).
const RUN_LENGTH: usize = 3;
/// A visible output closer than this to the one before it belongs to the same
/// burst, such as one redraw split across several reads.
const MIN_GAP: Duration = Duration::from_millis(100);
/// The whole run must fit in this window, so a change about once per second,
/// such as a status line, never completes one.
const WINDOW: Duration = Duration::from_secs(1);

/// Decides when visible output after a quiet period is work again: only a run
/// of several separate changes counts, so one stray redraw does not
/// (0050/FR-002).
#[derive(Debug, Default)]
pub struct VisibleOutputRun {
    first: Option<Instant>,
    last: Option<Instant>,
    length: usize,
}

impl VisibleOutputRun {
    /// Adds a visible output seen at `at`. True when it completes a run; the
    /// run then starts over.
    pub fn completes_with(&mut self, at: Instant) -> bool {
        if self
            .first
            .is_some_and(|first| at.saturating_duration_since(first) > WINDOW)
        {
            *self = Self::default();
        }
        if self
            .last
            .is_some_and(|last| at.saturating_duration_since(last) < MIN_GAP)
        {
            return false;
        }
        self.first.get_or_insert(at);
        self.last = Some(at);
        self.length += 1;
        let is_complete = self.length >= RUN_LENGTH;
        if is_complete {
            *self = Self::default();
        }
        is_complete
    }
}

#[cfg(test)]
#[path = "visible_output_run.tests.rs"]
mod tests;
