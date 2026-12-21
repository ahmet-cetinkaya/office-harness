// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

#[test]
fn the_lifecycle_limit_names_sleeps_and_wakes_and_keeps_its_default() {
    let refusal = LimitRefusal {
        kind: LimitKind::Lifecycle,
        allowed: RateLimits::default().allowed(LimitKind::Lifecycle),
    };

    assert_eq!(
        refusal.to_string(),
        "the limit \"starts, stops, new tasks, sleeps, and wakes by one agent\" allows 10 per 60 seconds"
    );
}
