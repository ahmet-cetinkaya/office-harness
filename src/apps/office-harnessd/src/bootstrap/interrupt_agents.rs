// SPDX-License-Identifier: AGPL-3.0-or-later

use std::sync::PoisonError;
use std::sync::atomic::Ordering;

use agent_presentation::agent_status_event;
use tokio::task::spawn_blocking;

use super::directive_delivery::stop_delivery;
use super::{ServerLog, Services};

/// Ends the running agents before the server stops (FR-004): each child is
/// stopped, and the agent and its session become `interrupted`. Every client
/// that is still connected hears about it. A child that cannot be ended is
/// logged, and the others still end. The delivery of waiting directives stops
/// first: the typing in flight ends, and every waiting entry stays kept for
/// the next start (0063/D8). A request that waits for the sweep of 0017 is
/// refused at once.
pub async fn interrupt_running_agents(services: &Services, log: &ServerLog) {
    // A start that waits for the sweep is refused now, not after the sweep.
    services.orphan_sweep.gate().stop();
    stop_delivery(&services.hierarchy.send_directive, &services.events, log).await;
    let handler = services.agent.interrupt_agents.clone();
    let order = std::sync::Arc::clone(&services.agent.status_order);
    let stopping = std::sync::Arc::clone(&services.agent.stopping);
    let pending_retries = services.terminal.pending_retries.clone();
    let outcome = spawn_blocking(move || {
        // The status bridge takes the same lock, so no terminal event changes
        // a status while the agents end.
        let _turn = order.lock().unwrap_or_else(PoisonError::into_inner);
        // Set under the lock: a start queued behind it sees the flag, and
        // none can begin after the agents ended.
        stopping.store(true, Ordering::SeqCst);
        let outcome = handler.handle();
        // An agent whose start waited for its retry ended `interrupted` with
        // the others, so no retry is left to run (0057 D11).
        pending_retries.clear();
        outcome
    })
    .await;
    match outcome {
        Ok(Ok(outcome)) => {
            for agent in &outcome.interrupted {
                services
                    .events
                    .publish(&agent_status_event(agent.id, agent.status, None));
            }
            for failure in &outcome.failures {
                log.error(&format!("an agent could not be interrupted: {failure}"));
            }
            log.info(&format!(
                "agents interrupted at stop: {}",
                outcome.interrupted.len()
            ));
        }
        Ok(Err(error)) => log.error(&format!("the agents could not be interrupted: {error}")),
        Err(error) => log.error(&format!("the interrupt task failed: {error}")),
    }
    // Every session ended with its child: no secret, settings file, or
    // instructions file stays.
    services.hook_launch.end_all();
    services.instructions.end_all();
}
