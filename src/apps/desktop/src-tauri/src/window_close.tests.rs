// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::{Duration, Instant};

use super::{CloseAnswer, CloseHold};

fn at(start: Instant, seconds: u64) -> Instant {
    start + Duration::from_secs(seconds)
}

fn with_unsaved_text() -> CloseHold {
    let mut hold = CloseHold::default();
    hold.set_unsaved_text(true);
    hold
}

#[test]
fn nothing_unsaved_closes_also_with_a_silent_page() {
    let mut hold = CloseHold::default();

    assert_eq!(hold.answer_close(Instant::now()), CloseAnswer::Close);
}

#[test]
fn unsaved_text_stops_the_first_close_and_a_silent_page_loses_the_second() {
    let mut hold = with_unsaved_text();
    let start = Instant::now();

    assert_eq!(hold.answer_close(start), CloseAnswer::Hold);
    assert_eq!(hold.answer_close(at(start, 3)), CloseAnswer::Close);
}

#[test]
fn a_confirmed_question_keeps_the_window_open() {
    let mut hold = with_unsaved_text();
    let start = Instant::now();

    assert_eq!(hold.answer_close(start), CloseAnswer::Hold);
    hold.confirm_question();
    assert_eq!(hold.answer_close(at(start, 60)), CloseAnswer::Hold);
}

#[test]
fn a_page_that_confirms_once_and_then_stays_silent_does_not_hold_the_window() {
    let mut hold = with_unsaved_text();
    let start = Instant::now();
    hold.answer_close(start);
    hold.confirm_question();

    assert_eq!(hold.answer_close(at(start, 10)), CloseAnswer::Hold);
    assert_eq!(hold.answer_close(at(start, 13)), CloseAnswer::Close);
}

#[test]
fn further_requests_do_not_start_the_wait_again() {
    let mut hold = with_unsaved_text();
    let start = Instant::now();

    assert_eq!(hold.answer_close(start), CloseAnswer::Hold);
    assert_eq!(hold.answer_close(at(start, 1)), CloseAnswer::Hold);
    assert_eq!(hold.answer_close(at(start, 2)), CloseAnswer::Hold);
    assert_eq!(hold.answer_close(at(start, 4)), CloseAnswer::Close);
}

#[test]
fn text_that_is_saved_releases_the_window() {
    let mut hold = with_unsaved_text();
    let start = Instant::now();
    hold.answer_close(start);

    hold.set_unsaved_text(false);

    assert_eq!(hold.answer_close(at(start, 1)), CloseAnswer::Close);
}
