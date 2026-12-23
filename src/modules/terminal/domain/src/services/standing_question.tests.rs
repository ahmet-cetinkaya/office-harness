// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;
use QuestionChange::{Gone, Shown};

const QUIET: Duration = Duration::from_secs(5);
/// How often the terminal looks at the screen.
const TICK: Duration = Duration::from_millis(100);

/// Plays screens to the watch, one look per tick, each with a sign that
/// moves in the same moment, and keeps what it answered and when.
struct Screens {
    question: StandingQuestion,
    start: Instant,
    now: Instant,
    changes: Vec<(u128, QuestionChange)>,
}

impl Screens {
    fn new() -> Self {
        let start = Instant::now();
        Self {
            question: StandingQuestion::new(QUIET),
            start,
            now: start,
            changes: Vec::new(),
        }
    }

    fn show(&mut self, lines: &[&str], for_millis: u64) -> &mut Self {
        let end = self.now + Duration::from_millis(for_millis);
        while self.now < end {
            let lines = lines.iter().map(|line| (*line).to_owned()).collect();
            if let Some(change) = self.question.observe(lines, self.now, self.now) {
                let at = self.now.duration_since(self.start).as_millis();
                self.changes.push((at, change));
            }
            self.now += TICK;
        }
        self
    }
}

#[test]
fn a_line_that_stands_for_the_quiet_period_beside_a_moving_sign_is_shown_once() {
    let mut screens = Screens::new();
    screens.show(&["[y/N]"], 20_000).show(&[], 3_000);
    // Seen last at 19.9 s.
    assert_eq!(screens.changes, [(5_000, Shown), (20_900, Gone)]);
}

#[test]
fn a_line_that_shows_for_less_than_the_quiet_period_is_nothing() {
    let mut screens = Screens::new();
    screens.show(&["[y/N]"], 4_900).show(&[], 3_000);
    assert_eq!(screens.changes, []);
    assert!(!screens.question.waits_for_time());
}

#[test]
fn a_line_that_left_for_a_moment_before_it_stood_starts_again() {
    let mut screens = Screens::new();
    screens
        .show(&["[y/N]"], 4_000)
        .show(&[], 100)
        .show(&["[y/N]"], 6_000);
    assert_eq!(screens.changes, [(9_100, Shown)]);
}

#[test]
fn a_moved_mark_starts_again_but_the_still_key_hint_counts() {
    let mut screens = Screens::new();
    screens.show(&["● 1. A"], 4_000).show(&["● 2. B"], 5_500);
    assert_eq!(screens.changes, [(9_000, Shown)]);

    let mut hinted = Screens::new();
    hinted
        .show(&["● 1. A", "enter select  esc cancel"], 4_000)
        .show(&["● 2. B", "enter select  esc cancel"], 2_000);
    assert_eq!(hinted.changes, [(5_000, Shown)]);
}

#[test]
fn a_moved_mark_does_not_end_a_standing_question() {
    let mut screens = Screens::new();
    screens
        .show(&["● 1. A"], 6_000)
        .show(&["● 2. B"], 300)
        .show(&["● 3. C"], 20_000);
    assert_eq!(screens.changes, [(5_000, Shown)]);
    assert!(screens.question.stands());
}

#[test]
fn a_redraw_or_a_second_question_within_a_second_is_the_same_question() {
    let mut screens = Screens::new();
    screens
        .show(&["● 1. A"], 6_000)
        .show(&[], 900)
        .show(&["● 1. X"], 8_000);
    assert_eq!(screens.changes, [(5_000, Shown)]);
}

#[test]
fn a_question_after_more_than_a_second_is_a_new_one() {
    let mut screens = Screens::new();
    screens
        .show(&["● 1. A"], 6_000)
        .show(&[], 2_000)
        .show(&["● 1. A"], 6_000);
    assert_eq!(
        screens.changes,
        [(5_000, Shown), (6_900, Gone), (13_000, Shown)]
    );
}

#[test]
fn a_new_line_counts_from_the_last_change_of_the_screen() {
    let drawn = Instant::now();
    let mut question = StandingQuestion::new(QUIET);
    let looked = drawn + Duration::from_millis(80);
    assert_eq!(question.observe(vec!["[y/N]".into()], drawn, looked), None);
    let quiet_ends = drawn + QUIET;
    assert_eq!(
        question.observe(vec!["[y/N]".into()], drawn, quiet_ends),
        Some(Shown)
    );
}

#[test]
fn a_gap_under_a_second_keeps_the_number_of_the_question() {
    let mut screens = Screens::new();
    assert_eq!(screens.question.number(), 0);
    screens.show(&["● 1. A"], 300);
    assert_eq!(screens.question.number(), 1);
    screens.show(&[], 800).show(&["● 1. X"], 300);
    assert_eq!(screens.question.number(), 1);
    assert!(!screens.question.is_over(screens.now));
}

#[test]
fn a_question_that_never_stood_is_over_after_a_second_and_the_next_one_counts() {
    let mut screens = Screens::new();
    screens.show(&["● 1. A"], 300).show(&[], 800);
    assert!(!screens.question.is_over(screens.now));
    screens.show(&[], 300);
    assert!(screens.question.is_over(screens.now));
    assert_eq!(screens.question.number(), 1);
    screens.show(&["● 1. A"], 100);
    assert_eq!(screens.question.number(), 2);
    assert_eq!(screens.changes, []);
}

#[test]
fn a_late_look_at_a_line_that_stayed_is_the_same_question() {
    let start = Instant::now();
    let mut question = StandingQuestion::new(QUIET);
    question.count_at(true, start);
    question.count_at(true, start + GONE_AFTER * 3);
    assert_eq!(question.number(), 1);
}

#[test]
fn a_look_for_the_count_alone_moves_no_event() {
    let start = Instant::now();
    let mut question = StandingQuestion::new(QUIET);
    let line = || vec!["[y/N]".to_owned()];
    assert_eq!(question.observe(line(), start, start), None);
    assert_eq!(question.observe(line(), start, start + QUIET), Some(Shown));
    question.count_at(true, start + QUIET + GONE_AFTER / 2);
    question.count_at(false, start + QUIET + GONE_AFTER);
    assert!(!question.is_over(start + QUIET + GONE_AFTER));
    assert_eq!(
        question.observe(Vec::new(), start, start + QUIET + GONE_AFTER),
        Some(Gone)
    );
}
