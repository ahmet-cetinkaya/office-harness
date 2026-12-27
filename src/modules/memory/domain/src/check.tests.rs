// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

fn nearly_match(first: &str, second: &str) -> bool {
    let (first, second) = (ComparedTitle::of(first), ComparedTitle::of(second));
    assert_eq!(first.nearly_matches(&second), second.nearly_matches(&first));
    first.nearly_matches(&second)
}

#[test]
fn titles_nearly_match_within_one_tenth_of_the_longer_one() {
    assert!(nearly_match("The  Test-Port", "the testport!"));
    assert!(nearly_match(
        "the tests use port 41",
        "the tests use port 4100"
    ));
    assert!(!nearly_match("tests use port 41", "tests use port 4100"));
    // Nine characters allow no difference, ten allow one.
    assert!(!nearly_match("ninechars", "ninecharz"));
    assert!(nearly_match("tencharsss", "tencharssz"));
    assert!(nearly_match("tencharsss", "encharsss"));
    assert!(!nearly_match("tencharsss", "encharss"));
    assert!(!nearly_match("!!!", "???"));
    assert!(!nearly_match("", "a"));
}

/// The band around the diagonal gives the answer of the whole table.
#[test]
fn a_difference_is_found_wherever_it_stands() {
    let text: Vec<char> = "abcdefghijklmnopqrst".chars().collect();
    for place in 0..text.len() {
        let mut without = text.clone();
        without.remove(place);
        let mut other = without.clone();
        other.insert(place / 2, '#');
        assert!(differs_at_most(&text, &without, 1), "{place}");
        assert!(!differs_at_most(&text, &without, 0), "{place}");
        assert!(differs_at_most(&text, &other, 2), "{place}");
        assert!(!differs_at_most(&text, &other, 0), "{place}");
    }
}

#[test]
fn a_check_is_due_once_a_day() {
    let at = Timestamp::from_unix_millis;
    let checked = |last: Option<i64>| CheckState {
        last_check_at: last.map(at),
        ..CheckState::default()
    };
    assert!(checked(None).is_due(at(0)));
    assert!(!checked(Some(0)).is_due(at(DAY_MS - 1)));
    assert!(checked(Some(0)).is_due(at(DAY_MS)));
    assert!(checked(Some(DAY_MS)).is_due(at(0)), "the clock went back");
    let off = CheckState {
        is_on: false,
        ..checked(None)
    };
    assert!(!off.is_due(at(0)));
}

#[test]
fn an_entry_is_unread_too_long_after_90_days() {
    let at = Timestamp::from_unix_millis;
    assert!(!is_unread_too_long(at(0), at(90 * DAY_MS - 1)));
    assert!(is_unread_too_long(at(0), at(90 * DAY_MS)));
}
