// SPDX-License-Identifier: AGPL-3.0-or-later

use jiff::civil::date;

use super::*;

const HOUR: i64 = MILLIS_PER_HOUR;

fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).expect("zone")
}

fn local(name: &str, year: i16, month: i8, day: i8, hour: i8, minute: i8) -> Timestamp {
    let zoned = date(year, month, day)
        .at(hour, minute, 0, 0)
        .to_zoned(zone(name))
        .expect("in range");
    Timestamp::from_unix_millis(zoned.timestamp().as_millisecond())
}

fn millis(at: Timestamp) -> i64 {
    at.as_unix_millis()
}

#[test]
fn the_hour_and_the_day_change_together_across_local_midnight() {
    let zone = zone("America/New_York");
    let before = local("America/New_York", 2025, 6, 14, 23, 59);
    let after = local("America/New_York", 2025, 6, 15, 0, 0);

    assert_eq!(
        hour_start(before, &zone),
        Some(local("America/New_York", 2025, 6, 14, 23, 0))
    );
    assert_eq!(local_day(before, &zone), Some(date(2025, 6, 14)));
    assert_eq!(hour_start(after, &zone), Some(after));
    assert_eq!(local_day(after, &zone), Some(date(2025, 6, 15)));
}

#[test]
fn a_half_hour_zone_starts_its_hour_on_the_local_clock() {
    let kolkata = zone("Asia/Kolkata");
    let call = local("Asia/Kolkata", 2025, 6, 15, 10, 45);

    let start = hour_start(call, &kolkata).expect("hour");

    assert_eq!(start, local("Asia/Kolkata", 2025, 6, 15, 10, 0));
    assert_eq!(millis(start) % HOUR, HOUR / 2);
}

#[test]
fn local_midnight_of_a_half_hour_zone_is_a_day_start() {
    let adelaide = zone("Australia/Adelaide");
    let late = local("Australia/Adelaide", 2025, 1, 10, 23, 45);

    assert_eq!(local_day(late, &adelaide), Some(date(2025, 1, 10)));
    assert_eq!(
        day_start(date(2025, 1, 10), &adelaide),
        Some(local("Australia/Adelaide", 2025, 1, 10, 0, 0))
    );
}

#[test]
fn the_two_passes_through_a_repeated_hour_have_two_starts() {
    let new_york = zone("America/New_York");
    let first = Timestamp::from_unix_millis(
        date(2025, 11, 2)
            .at(1, 30, 0, 0)
            .to_zoned(new_york.clone())
            .expect("first")
            .timestamp()
            .as_millisecond(),
    );
    let second = Timestamp::from_unix_millis(millis(first) + HOUR);

    let first_start = hour_start(first, &new_york).expect("first hour");
    let second_start = hour_start(second, &new_york).expect("second hour");

    assert_eq!(millis(second_start) - millis(first_start), HOUR);
    assert_eq!(
        local_day(first_start, &new_york),
        local_day(second_start, &new_york)
    );
}

#[test]
fn the_last_six_hours_count_elapsed_hours_across_a_spring_forward() {
    let new_york = zone("America/New_York");
    let now = local("America/New_York", 2025, 3, 9, 3, 30);

    let start = Period::Hours6.start(now, &new_york).expect("start");

    // 03:00 EDT is 07:00 UTC; five elapsed hours earlier is 21:00 EST.
    assert_eq!(start, local("America/New_York", 2025, 3, 8, 21, 0));
}

#[test]
fn today_starts_at_local_midnight_even_on_a_short_day() {
    let new_york = zone("America/New_York");
    let now = local("America/New_York", 2025, 3, 9, 15, 10);

    let start = Period::Today.start(now, &new_york).expect("start");

    assert_eq!(start, local("America/New_York", 2025, 3, 9, 0, 0));
    assert_eq!(millis(now) - millis(start), 14 * HOUR + 10 * 60_000);
}

#[test]
fn seven_and_thirty_day_periods_start_on_local_midnight_across_a_zone_change() {
    let new_york = zone("America/New_York");
    let now = local("America/New_York", 2025, 3, 12, 8, 0);

    assert_eq!(
        Period::Days7.start(now, &new_york),
        Some(local("America/New_York", 2025, 3, 6, 0, 0))
    );
    assert_eq!(
        Period::Days30.start(now, &new_york),
        Some(local("America/New_York", 2025, 2, 11, 0, 0))
    );
}

#[test]
fn a_period_code_reads_back_to_its_period() {
    for period in [Period::Hours6, Period::Today, Period::Days7, Period::Days30] {
        assert_eq!(Period::from_code(period.code()), Some(period));
    }
    assert_eq!(Period::from_code("year"), None);
}
