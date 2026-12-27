// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Weak};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use agent_application::common::briefing_gifts::BriefingGifts;
use agent_application::common::briefing_service::BriefingService;
use agent_application::common::briefing_start::BriefingStart;
use agent_application::common::interfaces::{AgentStore, BriefingQueue, SessionBriefings};
use agent_application::common::models::{GivenBriefing, SessionHolds};
use agent_domain::entities::Agent;
use agent_domain::enums::AgentStatus;
use agent_domain::services::{Briefing, briefing_kind, command_program_stem};
use agent_presentation::mappings::briefing_changed_event;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_application::common::ports::{StartBriefing, StartHolds};
use kernel::{AgentId, Timestamp};

use crate::bootstrap::ServerLog;
use crate::server::EventHub;

/// Why the Briefing section says that a start typed its briefing late.
const UNBUILT_AT_START: &str = "The briefing could not be built when the session started";

/// One pass of the watch; with the build it keeps the 2-second bound of
/// 0068/FR-004.
const WATCH_PASS: Duration = Duration::from_millis(500);

/// How the briefing that an agent would get now differs from the given one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Difference {
    None,
    /// The agent gets it at its next start (0100/FR-009).
    PinnedTitlesOnly,
    /// A briefing update brings it.
    NeedsUpdate,
}

impl Difference {
    fn between(given: Option<&GivenBriefing>, current: &Briefing) -> Self {
        match given {
            Some(given) if given.text == current.text => Self::None,
            Some(given) if given.needs_no_update_to(&current.text, &current.compared_text) => {
                Self::PinnedTitlesOnly
            }
            _ => Self::NeedsUpdate,
        }
    }
}

/// What the Briefing section of an agent shows, as far as the watch knows
/// it: a change of any part is worth an `agent.briefing.changed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SectionState {
    /// Only of a briefing that the running session got, as the section shows
    /// it: a new session can change this while every other part stays the same.
    given_at: Option<Timestamp>,
    /// The section does not show the given briefing yet.
    is_pending: bool,
    difference: Difference,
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

impl SessionBriefings for BriefingQueueBridge {
    /// A server that stops has no queue any more; the stored briefing then
    /// counts.
    fn holds_given(&self, agent_id: AgentId) -> bool {
        self.handler
            .upgrade()
            .is_none_or(|handler| handler.holds_given_briefing(agent_id))
    }
}

impl BriefingQueue for BriefingQueueBridge {
    fn session_started(&self, agent_id: AgentId, started: &BriefingStart) {
        let Some(handler) = self.handler.upgrade() else {
            return;
        };
        let holds = start_holds(started.holds);
        handler.briefing_session_started(agent_id, holds);
        let reason = match &started.to_queue {
            Some(planned) => planned.reason.clone(),
            // The watch types it when a build works.
            None if started.is_unbuilt => Some(UNBUILT_AT_START.to_owned()),
            None => return,
        };
        handler.push_briefing_update_first(agent_id, StartBriefing { reason, holds });
    }
}

fn start_holds(holds: SessionHolds) -> StartHolds {
    match holds {
        SessionHolds::Nothing => StartHolds::Nothing,
        SessionHolds::Given => StartHolds::Given,
        SessionHolds::Other => StartHolds::Other,
    }
}

/// Starts the watch of 0068/D9: on each pass it queues one briefing update
/// for a running agent whose briefing changed, and tells the desktop when
/// the Briefing section of an agent changes. It ends with the handler.
pub fn spawn_briefing_watch(
    handler: &Arc<SendDirectiveHandler>,
    briefing: BriefingService,
    gifts: BriefingGifts,
    agents: Arc<dyn AgentStore>,
    events: EventHub,
    log: ServerLog,
) -> JoinHandle<()> {
    let handler = Arc::downgrade(handler);
    thread::spawn(move || {
        let mut sections: HashMap<AgentId, SectionState> = HashMap::new();
        let mut failures = BuildFailureLog::new(log.clone());
        let mut is_list_failing = false;
        while let Some(handler) = handler.upgrade() {
            gifts.settle_due();
            match agents.list() {
                Ok(listed) => {
                    is_list_failing = false;
                    for agent_id in
                        watch_pass(&handler, &briefing, &listed, &mut sections, &mut failures)
                    {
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
    failures: &mut BuildFailureLog,
) -> Vec<AgentId> {
    let listed_ids: HashSet<AgentId> = listed.iter().map(|agent| agent.id).collect();
    sections.retain(|agent_id, _| listed_ids.contains(agent_id));
    let given_by_agent = given_briefings(briefing, listed);
    // Only the briefing of an agent that takes updates and was given one, or
    // whose build or typing failed, is built (D9, D10): a stopped one gets its
    // briefing at its next start, and a script or a shell never gets one. All of
    // them are built from one read of the office, so the cost of a pass does
    // not grow with their number. A failed build is no difference: the next
    // pass builds again.
    let to_build: Vec<AgentId> = listed
        .iter()
        .filter(|agent| takes_briefing_updates(agent))
        .filter(|agent| {
            given_by_agent
                .get(&agent.id)
                .is_some_and(|given| given.is_some() || briefing.has_failure(agent.id))
                || !handler.holds_given_briefing(agent.id)
        })
        .map(|agent| agent.id)
        .collect();
    let mut current_by_agent = build_current(briefing, &to_build, failures);
    let mut changed = Vec::new();
    for agent in listed {
        let Some(given) = given_by_agent.get(&agent.id) else {
            continue;
        };
        let is_running = agent.status.is_running();
        if takes_briefing_updates(agent) {
            // A start whose briefing a full queue or a failed build kept out,
            // or that left untyped, queues it now (D8).
            handler.push_unqueued_start(agent.id);
        }
        let session_holds_given = handler.holds_given_briefing(agent.id);
        let current = current_by_agent.remove(&agent.id);
        let difference = current.as_ref().map_or(Difference::None, |current| {
            let held = given.as_ref().filter(|_| session_holds_given);
            Difference::between(held, current)
        });
        if let Some(current) = &current {
            if difference == Difference::NeedsUpdate {
                handler.push_briefing_update(agent.id, &current.text, &current.compared_text);
            } else {
                // The agent has the briefing it would get now, or gets the
                // new titles at its next start.
                briefing.forget_failure(agent.id);
            }
        }
        let state = SectionState {
            given_at: given
                .as_ref()
                .filter(|_| session_holds_given)
                .map(GivenBriefing::last_told_at),
            is_pending: briefing.is_pending(agent.id),
            difference,
            is_running,
        };
        let previous = sections.insert(agent.id, state);
        if previous.is_some_and(|previous| previous != state) {
            changed.push(agent.id);
        }
    }
    changed
}

/// The current briefing of each listed agent, from one read of the office.
/// An agent whose build failed is left out, and the failure goes to the log.
fn build_current(
    briefing: &BriefingService,
    agent_ids: &[AgentId],
    failures: &mut BuildFailureLog,
) -> HashMap<AgentId, Briefing> {
    let built = match briefing.current_many(agent_ids) {
        Ok(built) => built,
        Err(error) => {
            failures.read_failed(&error);
            return HashMap::new();
        }
    };
    failures.read_worked();
    built
        .into_iter()
        .filter_map(|(agent_id, outcome)| match outcome {
            Ok(current) => {
                failures.built(agent_id);
                Some((agent_id, current))
            }
            Err(error) => {
                failures.build_failed(agent_id, &error);
                None
            }
        })
        .collect()
}

/// Writes a failed read or build to the log once, and again only after it
/// worked in between, so a lasting failure does not fill the log each pass.
struct BuildFailureLog {
    log: ServerLog,
    is_read_failing: bool,
    failing_agents: HashSet<AgentId>,
}

impl BuildFailureLog {
    fn new(log: ServerLog) -> Self {
        Self {
            log,
            is_read_failing: false,
            failing_agents: HashSet::new(),
        }
    }

    fn read_failed(&mut self, error: &dyn std::fmt::Display) {
        if !self.is_read_failing {
            self.is_read_failing = true;
            self.log.error(&format!(
                "the briefing watch cannot read the office: {error}"
            ));
        }
    }

    fn read_worked(&mut self) {
        self.is_read_failing = false;
    }

    fn build_failed(&mut self, agent_id: AgentId, error: &dyn std::fmt::Display) {
        if self.failing_agents.insert(agent_id) {
            self.log.error(&format!(
                "the briefing watch cannot build the briefing of agent {agent_id}: {error}"
            ));
        }
    }

    fn built(&mut self, agent_id: AgentId) {
        self.failing_agents.remove(&agent_id);
    }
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
