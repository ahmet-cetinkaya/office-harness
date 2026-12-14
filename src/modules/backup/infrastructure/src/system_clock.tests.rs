// SPDX-License-Identifier: AGPL-3.0-or-later

use std::time::Duration;

use super::*;

#[test]
fn the_clock_never_runs_backwards() {
    let clock = SystemClock::new();
    let first = clock.elapsed();
    std::thread::sleep(Duration::from_millis(2));
    assert!(clock.elapsed() > first, "the clock did not advance");
}
