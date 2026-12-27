// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn a_portal_that_answers_in_time_counts() {
    assert!(answers_within(Duration::from_secs(5), || true));
    assert!(!answers_within(Duration::from_secs(5), || false));
}

#[test]
fn a_portal_that_hangs_is_no_portal() {
    let is_there = answers_within(Duration::from_millis(20), || {
        thread::sleep(Duration::from_secs(2));
        true
    });

    assert!(!is_there);
}
