// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

/// Answers every settle with the same value, like a schedule bridge that
/// did or did not store the run's result.
struct Answering(bool);

impl ScheduledOutcomes for Answering {
    fn settled(&self, _run_id: i64, _outcome: ScheduledOutcome) -> bool {
        self.0
    }
}

#[test]
fn a_relay_that_is_not_connected_stores_nothing() {
    let relay = ScheduledOutcomeRelay::default();

    assert!(!relay.settled(1, ScheduledOutcome::Submitted));
}

#[test]
fn a_connected_relay_passes_the_answer_of_its_target_through() {
    for stored in [true, false] {
        let relay = ScheduledOutcomeRelay::default();
        relay.connect(Arc::new(Answering(stored)));

        assert_eq!(relay.settled(1, ScheduledOutcome::Submitted), stored);
    }
}
