// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

/// How long the screen may show no question line before the question counts
/// as gone: a CLI that draws its screen anew hides it for a moment
/// (0093/FR-002).
const GONE_AFTER: Duration = Duration::from_secs(1);

/// What became of the question on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionChange {
    Shown,
    Gone,
}

struct SeenLine {
    text: String,
    since: Instant,
}

/// Decides when a question stands on the screen (0093 Terms): one question
/// line kept its text for the quiet period, whatever else moved. From then on
/// only a screen without a question line ends it, so a person who moves
/// through the choices does not.
pub struct StandingQuestion {
    quiet_period: Duration,
    lines: Vec<SeenLine>,
    last_seen: Option<Instant>,
    stands: bool,
}

impl StandingQuestion {
    #[must_use]
    pub fn new(quiet_period: Duration) -> Self {
        Self {
            quiet_period,
            lines: Vec::new(),
            last_seen: None,
            stands: false,
        }
    }

    #[must_use]
    pub fn stands(&self) -> bool {
        self.stands
    }

    /// Whether time alone can change the answer, with no change of the screen.
    #[must_use]
    pub fn waits_for_time(&self) -> bool {
        self.stands || !self.lines.is_empty()
    }

    /// Takes the question lines of the screen at `now`. `changed_at` is when
    /// the screen last changed, so a new line has shown at least since then.
    pub fn observe(
        &mut self,
        lines: Vec<String>,
        changed_at: Instant,
        now: Instant,
    ) -> Option<QuestionChange> {
        self.lines = lines
            .into_iter()
            .map(|text| {
                let since = self
                    .lines
                    .iter()
                    .find(|seen| seen.text == text)
                    .map_or(changed_at, |seen| seen.since);
                SeenLine { text, since }
            })
            .collect();
        if self.lines.is_empty() {
            return self.end_when_gone(now);
        }
        self.last_seen = Some(now);
        self.begin_when_still(now)
    }

    fn begin_when_still(&mut self, now: Instant) -> Option<QuestionChange> {
        let is_still = self
            .lines
            .iter()
            .any(|line| now.saturating_duration_since(line.since) >= self.quiet_period);
        if self.stands || !is_still {
            return None;
        }
        self.stands = true;
        Some(QuestionChange::Shown)
    }

    fn end_when_gone(&mut self, now: Instant) -> Option<QuestionChange> {
        let is_gone = self
            .last_seen
            .is_none_or(|seen| now.saturating_duration_since(seen) >= GONE_AFTER);
        if !self.stands || !is_gone {
            return None;
        }
        self.stands = false;
        Some(QuestionChange::Gone)
    }
}

#[cfg(test)]
#[path = "standing_question.tests.rs"]
mod tests;
