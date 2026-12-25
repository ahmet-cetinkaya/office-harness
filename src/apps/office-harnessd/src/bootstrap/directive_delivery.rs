// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use kernel::AgentId;
use tokio::task::spawn_blocking;

use super::ServerLog;
use crate::server::{EventHub, recorded_and_published};

/// How often waiting directives are looked at (0012 plan D6).
const DELIVERY_POLL: Duration = Duration::from_millis(250);

/// How long the thread sleeps while nothing waits before it checks again
/// that the server still runs.
const IDLE_CHECK: Duration = Duration::from_secs(1);

/// How often the counted time of the waiting entries is written, so a crash
/// loses at most this much of a count, inside the tolerance of 0063/SC-007.
const COUNT_CHECKPOINT: Duration = Duration::from_secs(30);

/// How long a normal stop waits for the typing in flight and its record. A
/// typing round ends within 2 seconds of its last character, and a task open
/// step within 10 seconds plus one start; the cap only guards a stuck call.
const STOP_DELIVERY_WAIT: Duration = Duration::from_secs(30);

/// Starts the thread that types waiting directives once their target is
/// ready and withdraws the ones that may no longer be typed. Each target gets
/// its round on a thread of its own. The record entries it writes reach the
/// clients as `action.recorded`. The thread ends soon after the handler is
/// dropped.
pub fn spawn_directive_delivery(
    handler: &Arc<SendDirectiveHandler>,
    events: EventHub,
    log: ServerLog,
) {
    let handler = Arc::downgrade(handler);
    thread::spawn(move || {
        let mut checkpoint = CheckpointTimer::started_at(Instant::now());
        let rounds = Rounds::default();
        while let Some(handler) = handler.upgrade() {
            // Outside the gate below: with every queue empty nothing waits,
            // and the write log still has to be truncated after the last
            // entry left (0063/D6).
            handler.retry_unremoved();
            if checkpoint.is_due(Instant::now()) {
                write_checkpoint(&handler, &log);
            }
            if handler.wait_for_waiting(IDLE_CHECK) {
                for target in handler.targets_to_deliver() {
                    let (handler, events) = (Arc::clone(&handler), events.clone());
                    rounds.start(target, move || {
                        recorded_and_published(&events, || handler.deliver_next(target));
                    });
                }
            }
            drop(handler);
            thread::sleep(DELIVERY_POLL);
        }
    });
}

/// The targets whose delivery round runs now, at most one round each. A round
/// can take 2 seconds when a CLI does not show its text, and longer when a
/// task session opens, so no other target waits for it.
#[derive(Clone, Default)]
struct Rounds {
    running: Arc<Mutex<HashSet<AgentId>>>,
}

impl Rounds {
    /// Runs `round` on a thread of its own, unless one of the target runs.
    fn start(&self, target: AgentId, round: impl FnOnce() + Send + 'static) {
        if !self.locked().insert(target) {
            return;
        }
        let running = RunningRound {
            rounds: self.clone(),
            target,
        };
        thread::spawn(move || {
            let _running = running;
            round();
        });
    }

    fn locked(&self) -> MutexGuard<'_, HashSet<AgentId>> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Ends the round when it drops, also after a panic.
struct RunningRound {
    rounds: Rounds,
    target: AgentId,
}

impl Drop for RunningRound {
    fn drop(&mut self) {
        self.rounds.locked().remove(&self.target);
    }
}

/// Says when the next count checkpoint is due.
struct CheckpointTimer {
    last: Instant,
}

impl CheckpointTimer {
    fn started_at(now: Instant) -> Self {
        Self { last: now }
    }

    /// Whether `COUNT_CHECKPOINT` passed since the last checkpoint; says yes
    /// and starts the next period when it did.
    fn is_due(&mut self, now: Instant) -> bool {
        let is_due = now.saturating_duration_since(self.last) >= COUNT_CHECKPOINT;
        if is_due {
            self.last = now;
        }
        is_due
    }
}

/// Writes the running counts, then truncates the write log when an entry row
/// was removed since the last checkpoint. A failure is logged and tried again
/// in the next checkpoint (0063/D6).
fn write_checkpoint(handler: &SendDirectiveHandler, log: &ServerLog) {
    if let Err(message) = handler.save_counts() {
        log.error(&format!(
            "the counts of waiting entries were not saved: {message}"
        ));
    }
    if let Err(message) = handler.checkpoint_log() {
        log.error(&format!("the write log was not truncated: {message}"));
    }
}

/// Ends the delivery of waiting directives for a normal stop and keeps every
/// entry for the next start (0063/D8). It waits for the typing in flight, so
/// the agents are interrupted only after its outcome is recorded.
pub async fn stop_delivery(
    handler: &Arc<SendDirectiveHandler>,
    events: &EventHub,
    log: &ServerLog,
) {
    let handler = Arc::clone(handler);
    let events = events.clone();
    let problems = blocking_stop(move || {
        recorded_and_published(&events, || handler.stop_for_server_end(STOP_DELIVERY_WAIT))
    })
    .await;
    for problem in problems {
        log.error(&problem);
    }
}

/// Runs the stop, which waits on a condition variable for up to
/// `STOP_DELIVERY_WAIT`, on a blocking thread so the runtime thread keeps
/// serving other tasks meanwhile. Gives the problems the stop found.
async fn blocking_stop(stop: impl FnOnce() -> Vec<String> + Send + 'static) -> Vec<String> {
    spawn_blocking(stop)
        .await
        .unwrap_or_else(|error| vec![format!("the delivery stop task failed: {error}")])
}

#[cfg(test)]
#[path = "directive_delivery.tests.rs"]
mod tests;
