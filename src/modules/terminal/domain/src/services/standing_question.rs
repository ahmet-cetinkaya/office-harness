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

/// Counts the questions of a screen (0094 Terms). It has its own record of
/// what showed, so a look on request never moves the events of the watch.
#[derive(Default)]
struct QuestionCount {
    number: u64,
    shows: bool,
    last_seen: Option<Instant>,
}

impl QuestionCount {
    fn look(&mut self, shows: bool, now: Instant) {
        if shows {
            // Only a look that found no line can have begun a gap: a late
            // look at a line that stayed is no new question.
            if !self.shows && self.is_over(now) {
                self.number += 1;
            }
            self.last_seen = Some(now);
        }
        self.shows = shows;
    }

    fn is_over(&self, now: Instant) -> bool {
        !self.shows && is_gone(self.last_seen, now)
    }
}

fn is_gone(last_seen: Option<Instant>, now: Instant) -> bool {
    last_seen.is_none_or(|seen| now.saturating_duration_since(seen) >= GONE_AFTER)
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
    count: QuestionCount,
}

impl StandingQuestion {
    #[must_use]
    pub fn new(quiet_period: Duration) -> Self {
        Self {
            quiet_period,
            lines: Vec::new(),
            last_seen: None,
            stands: false,
            count: QuestionCount::default(),
        }
    }

    #[must_use]
    pub fn stands(&self) -> bool {
        self.stands
    }

    /// Takes whether the screen shows a question line at `now`, for the count
    /// alone: it changes neither what stands nor when it ends.
    pub fn count_at(&mut self, shows_line: bool, now: Instant) {
        self.count.look(shows_line, now);
    }

    /// The number of the last question that showed; 0 before the first.
    #[must_use]
    pub fn number(&self) -> u64 {
        self.count.number
    }

    /// Whether the last question that showed is over at `now`.
    #[must_use]
    pub fn is_over(&self, now: Instant) -> bool {
        self.count.is_over(now)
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
        self.count_at(!lines.is_empty(), now);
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
        if !self.stands || !is_gone(self.last_seen, now) {
            return None;
        }
        self.stands = false;
        Some(QuestionChange::Gone)
    }
}

#[cfg(test)]
#[path = "standing_question.tests.rs"]
mod tests;
