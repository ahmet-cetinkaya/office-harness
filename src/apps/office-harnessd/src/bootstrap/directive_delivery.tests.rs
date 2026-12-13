// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_checkpoint_is_due_every_thirty_seconds_and_not_before() {
    let began = Instant::now();
    let mut timer = CheckpointTimer::started_at(began);

    assert!(!timer.is_due(began));
    assert!(!timer.is_due(began + Duration::from_secs(29)));
    assert!(timer.is_due(began + COUNT_CHECKPOINT));
    assert!(!timer.is_due(began + COUNT_CHECKPOINT + Duration::from_secs(29)));
    assert!(timer.is_due(began + COUNT_CHECKPOINT * 2));
}
