// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_first_and_last_minute_of_the_day_are_accepted() {
    assert_eq!(DailyTime::parse("00:00").map(DailyTime::minutes), Ok(0));
    assert_eq!(DailyTime::parse("23:59").map(DailyTime::minutes), Ok(1439));
}

#[test]
fn text_that_is_not_two_digits_each_is_refused() {
    for text in [
        "24:00", "7:5", "12:60", "7:05", "07:5", "0705", "07-05", "", "+7:05", "07:05 ", "aa:bb",
    ] {
        assert_eq!(DailyTime::parse(text), Err(DailyTimeError), "{text:?}");
    }
}

#[test]
fn minutes_of_a_day_or_more_are_refused() {
    assert_eq!(DailyTime::from_minutes(1440), Err(DailyTimeError));
}

#[test]
fn the_text_round_trips_with_two_digits_each() {
    let time = DailyTime::parse("07:05").expect("time");
    assert_eq!(time.to_string(), "07:05");
    assert_eq!(time.minutes(), 425);
}
