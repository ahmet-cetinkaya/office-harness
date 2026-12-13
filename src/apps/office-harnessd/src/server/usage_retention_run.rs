// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage retention job (0054 D11): at start and every ten minutes it
//! asks the usage worker for one retention run. It never touches the store:
//! the worker runs the deletes in its own queue order.

use std::time::Duration;

use tokio::sync::watch;
use tokio::time::{MissedTickBehavior, interval};

use crate::bridges::UsageService;

/// How often the retention run is asked for.
pub const RETENTION_PERIOD: Duration = Duration::from_mins(10);

/// Sends a retention tick at once and then every `period`, until the server
/// stops.
pub fn spawn_usage_retention(
    usage: UsageService,
    period: Duration,
    mut stopping: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let mut ticks = interval(period);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            tokio::select! {
                _ = ticks.tick() => usage.retention_tick(),
                _ = stopping.changed() => return,
            }
        }
    });
}
