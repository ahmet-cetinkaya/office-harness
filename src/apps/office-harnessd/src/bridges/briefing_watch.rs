// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use agent_application::common::briefing_service::BriefingService;
use agent_application::common::briefing_start::PlannedBriefing;
use agent_application::common::interfaces::{AgentStore, BriefingQueue};
use agent_application::common::models::GivenBriefing;
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::services::{briefing_kind, command_program_stem};
use agent_presentation::mappings::briefing_changed_event;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_application::common::ports::StartBriefing;
use kernel::{AgentId, Timestamp};

use crate::bootstrap::ServerLog;
use crate::server::EventHub;

/// One pass of the watch; with the build it keeps the 2-second bound of
/// 0068/FR-004.
const WATCH_PASS: Duration = Duration::from_millis(500);

/// What the Briefing section of an agent shows, as far as the watch knows
/// it: a change of any part is worth an `agent.briefing.changed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SectionState {
    given_at: Option<Timestamp>,
    differs: bool,
    is_running: bool,
}

/// The directive queue as the session launcher's briefing queue: a start
/// that types its briefing puts it before everything that waits (0068 D8).
/// It holds the handler weakly, so the launcher never keeps the delivery
/// alive after the server stops.
pub struct BriefingQueueBridge {
    handler: Weak<SendDirectiveHandler>,
}

impl BriefingQueueBridge {
    #[must_use]
    pub fn new(handler: &Arc<SendDirectiveHandler>) -> Self {
        Self {
            handler: Arc::downgrade(handler),
        }
    }
}

impl BriefingQueue for BriefingQueueBridge {
    fn session_started(&self, agent_id: AgentId, typed: Option<&PlannedBriefing>) {
        let Some(handler) = self.handler.upgrade() else {
            return;
        };
        handler.briefing_session_started(agent_id);
        if let Some(planned) = typed {
            let start = StartBriefing {
                reason: planned.reason.clone(),
            };
            handler.push_briefing_update_first(agent_id, start);
        }
    }
}

/// Starts the watch of 0068/D9: on each pass it queues one briefing update
/// for a running agent whose briefing changed, and tells the desktop when
/// the Briefing section of an agent changes. It ends with the handler.
pub fn spawn_briefing_watch(
    handler: &Arc<SendDirectiveHandler>,
    briefing: BriefingService,
    agents: Arc<dyn AgentStore>,
    events: EventHub,
    log: ServerLog,
) -> JoinHandle<()> {
    let handler = Arc::downgrade(handler);
    thread::spawn(move || {
        let mut sections: HashMap<AgentId, SectionState> = HashMap::new();
        let mut is_list_failing = false;
        while let Some(handler) = handler.upgrade() {
            match agents.list() {
                Ok(listed) => {
                    is_list_failing = false;
                    for agent_id in watch_pass(&handler, &briefing, &listed, &mut sections) {
                        events.publish(&briefing_changed_event(agent_id));
                    }
                }
                // Once per failure, not once per pass.
                Err(error) if !is_list_failing => {
                    is_list_failing = true;
                    log.error(&format!("the briefing watch cannot list agents: {error}"));
                }
                Err(_) => {}
            }
            drop(handler);
            thread::sleep(WATCH_PASS);
        }
    })
}

/// Runs one pass and returns the agents whose section changed since the last
/// pass; an agent the watch had not seen yet is new, not changed. A store that cannot be read skips the agent until the next pass;
/// the delivery path reports such failures.
fn watch_pass(
    handler: &SendDirectiveHandler,
    briefing: &BriefingService,
    listed: &[Agent],
    sections: &mut HashMap<AgentId, SectionState>,
) -> Vec<AgentId> {
    let listed_ids: HashSet<AgentId> = listed.iter().map(|agent| agent.id).collect();
    sections.retain(|agent_id, _| listed_ids.contains(agent_id));
    let given_by_agent = given_briefings(briefing, listed);
    // Only the briefing of an agent that takes updates and was given one is
    // built (D10): a stopped one gets its briefing at its next start, one
    // with no given briefing has none that could change, and a script or a
    // shell never gets one. All of them are built from one read of the
    // office, so the cost of a pass does not grow with their number. A failed
    // build is no difference: the next pass builds again.
    let to_build: Vec<AgentId> = listed
        .iter()
        .filter(|agent| takes_briefing_updates(agent))
        .filter(|agent| given_by_agent.get(&agent.id).is_some_and(Option::is_some))
        .map(|agent| agent.id)
        .collect();
    let mut current_by_agent = briefing.current_many(&to_build).unwrap_or_default();
    let mut changed = Vec::new();
    for agent in listed {
        let Some(given) = given_by_agent.get(&agent.id) else {
            continue;
        };
        let is_running = agent.status.is_running();
        let current = current_by_agent.remove(&agent.id);
        let differs = current
            .as_ref()
            .zip(given.as_ref())
            .is_some_and(|(current, given)| given.text != current.text);
        if let Some(current) = &current {
            if differs {
                handler.push_briefing_update(agent.id, &current.text);
            } else {
                // The briefing the agent has is the one it would get now.
                briefing.forget_failure(agent.id);
            }
        }
        let state = SectionState {
            given_at: given.as_ref().map(|given| given.given_at),
            differs,
            is_running,
        };
        let previous = sections.insert(agent.id, state);
        if previous.is_some_and(|previous| previous != state) {
            changed.push(agent.id);
        }
    }
    changed
}

/// The given briefing of each listed agent; an agent whose store cannot be
/// read is left out and skipped until the next pass.
fn given_briefings(
    briefing: &BriefingService,
    listed: &[Agent],
) -> HashMap<AgentId, Option<GivenBriefing>> {
    listed
        .iter()
        .filter_map(|agent| Some((agent.id, briefing.given(agent.id).ok()?)))
        .collect()
}

/// Whether a briefing update may be typed into the agent now: it works or
/// waits for input and its program is a known kind. A script or a shell never
/// takes one, since typed text there runs as commands; a starting agent gets
/// its briefing from its start. A row of the way `none` is no reason: it is
/// left from a command before the current one.
pub fn takes_briefing_updates(agent: &Agent) -> bool {
    let is_ready = matches!(
        agent.status,
        AgentStatus::Working | AgentStatus::WaitingForInput
    );
    let is_known_kind = command_program_stem(&agent.command)
        .as_deref()
        .and_then(briefing_kind)
        .is_some();
    is_ready && is_known_kind
}

#[cfg(test)]
#[path = "briefing_watch.tests.rs"]
mod tests;
