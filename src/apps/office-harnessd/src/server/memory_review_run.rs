// SPDX-License-Identifier: AGPL-3.0-or-later

//! Watches the agents of the open reviews (0101/FR-009): an end of a session
//! ends the review at once, and a look every second finds the rest.

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{broadcast, watch};
use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use crate::bridges::MemoryReviews;

const LOOK_EVERY: Duration = Duration::from_secs(1);
const STATUS_EVENT: &str = "agent.status";
const ENDED_STATUSES: [&str; 4] = ["stopped", "exited", "failed", "interrupted"];

pub fn spawn_review_watch(
    reviews: Arc<MemoryReviews>,
    mut events: broadcast::Receiver<Arc<str>>,
    mut stopping: watch::Receiver<bool>,
) {
    tokio::spawn(async move {
        let mut ticks = interval(LOOK_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let ended = tokio::select! {
                _ = ticks.tick() => None,
                event = events.recv() => match event {
                    Ok(event) => match ended_agent(&event) {
                        Some(agent_id) => Some(agent_id),
                        None => continue,
                    },
                    // The next look finds what a lost event said.
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => return,
                },
                _ = stopping.wait_for(|stopped| *stopped) => return,
            };
            let reviews = Arc::clone(&reviews);
            // The looks read the database.
            let _ = spawn_blocking(move || match ended {
                Some(agent_id) => reviews.agent_stopped(&agent_id),
                None => reviews.look_at_open_ones(),
            })
            .await;
        }
    });
}

/// The agent whose session the event says has ended.
fn ended_agent(event: &str) -> Option<String> {
    if !event.contains(STATUS_EVENT) {
        return None;
    }
    let body: Value = serde_json::from_str(event).ok()?;
    let is_ended = body.get("type")?.as_str()? == STATUS_EVENT
        && ENDED_STATUSES.contains(&body.get("status")?.as_str()?);
    is_ended.then(|| body.get("agent_id")?.as_str().map(str::to_owned))?
}
