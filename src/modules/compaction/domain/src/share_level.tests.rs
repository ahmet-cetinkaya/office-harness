// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_bounds_are_accepted() {
    assert_eq!(ShareLevel::new(50).map(ShareLevel::percent), Ok(50));
    assert_eq!(ShareLevel::new(95).map(ShareLevel::percent), Ok(95));
}

#[test]
fn a_value_outside_the_bounds_is_refused() {
    assert_eq!(ShareLevel::new(49), Err(ShareLevelError));
    assert_eq!(ShareLevel::new(96), Err(ShareLevelError));
    assert_eq!(ShareLevel::from_number(49.0), Err(ShareLevelError));
    assert_eq!(ShareLevel::from_number(96.0), Err(ShareLevelError));
}

#[test]
fn a_number_that_is_not_whole_is_refused() {
    assert_eq!(ShareLevel::from_number(60.5), Err(ShareLevelError));
    assert_eq!(ShareLevel::from_number(f64::NAN), Err(ShareLevelError));
    assert_eq!(ShareLevel::from_number(f64::INFINITY), Err(ShareLevelError));
}

#[test]
fn a_whole_number_is_accepted() {
    assert_eq!(
        ShareLevel::from_number(60.0).map(ShareLevel::percent),
        Ok(60)
    );
}

#[test]
fn a_reading_at_the_level_reaches_it_and_a_reading_just_below_does_not() {
    let level = ShareLevel::new(60).expect("level");
    assert!(level.is_reached_by(60.0));
    assert!(!level.is_reached_by(59.6));
}
