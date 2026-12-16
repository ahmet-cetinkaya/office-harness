// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wake that an answer to an asleep agent starts (0055 D7), after the
//! model of the wake of a schedule run, except that the entry is in the queue
//! already, marked as waiting for the wake. The state of the answer follows
//! the final result of the watch only; the event broadcast shows the stage on
//! the item and changes nothing else, so a lagging subscriber cannot clear
//! the wait or type the answer too soon.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_application::common::interfaces::AgentStore;
use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::{SendDirectiveHandler, WAIT_LIMIT};
use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId};
use tokio::runtime::Handle;
use tokio::sync::{broadcast, oneshot};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use super::needs_you_bridge::NeedsYouBridge;
use super::{Claim, SleepingAgents, WakeCause};
use crate::server::{EventHub, ResumeContext, WakeRefusal, WakeResult, wake_stage_of};

/// How often an agent that is going to sleep is looked at, as the delivery
/// loop looks at its queue.
const GOING_TO_SLEEP_POLL: Duration = Duration::from_millis(250);

/// The reason of the withdrawal when the wake gave the agent a new session.
const NEW_SESSION: &str = "the agent started a new session";

/// The latest wake stage that each answer shows on its item. It is keyed by
/// the entry, so a wake that ends late never writes its stage onto the item
/// of a newer answer. A leaf lock: held for one map read or write only.
#[derive(Clone, Default)]
pub struct WakeStages {
    stages: Arc<Mutex<HashMap<EntryId, &'static str>>>,
}

impl WakeStages {
    #[must_use]
    pub fn of(&self, entry_id: EntryId) -> Option<&'static str> {
        self.locked().get(&entry_id).copied()
    }

    /// Forgets the stage of an answer that needs no wake.
    pub fn clear(&self, entry_id: EntryId) {
        self.put(entry_id, None);
    }

    fn put(&self, entry_id: EntryId, stage: Option<&'static str>) {
        let mut stages = self.locked();
        match stage {
            Some(stage) => stages.insert(entry_id, stage),
            None => stages.remove(&entry_id),
        };
    }

    fn locked(&self) -> std::sync::MutexGuard<'_, HashMap<EntryId, &'static str>> {
        self.stages.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the wake of an answer needs from the host. Each method that takes a
/// lock or the database is async, so the flow never blocks its task.
trait WakeParts {
    fn is_going_to_sleep(&self, agent_id: AgentId) -> bool;
    fn is_asleep(&self, agent_id: AgentId) -> impl Future<Output = bool> + Send;
    /// Every event from now on, for the stage that the item shows.
    fn subscribe(&self) -> broadcast::Receiver<Arc<str>>;
    /// Wakes the agent as the person, after any wake that already runs has
    /// ended; `Err` when the first start fails.
    fn wake(
        &self,
        agent_id: AgentId,
    ) -> impl Future<Output = Result<oneshot::Receiver<WakeResult>, WakeRefusal>> + Send;
    fn end_wake_wait(
        &self,
        agent_id: AgentId,
        entry_id: EntryId,
    ) -> impl Future<Output = ()> + Send;
    fn withdraw(
        &self,
        agent_id: AgentId,
        entry_id: EntryId,
        reason: String,
    ) -> impl Future<Output = ()> + Send;
    fn show_stage(
        &self,
        agent_id: AgentId,
        entry_id: EntryId,
        stage: Option<&'static str>,
    ) -> impl Future<Output = ()> + Send;
}

/// Starts the wake of each answer that waits for one.
#[derive(Clone)]
pub struct AnswerWake {
    parts: Arc<HostWakeParts>,
    runtime: Handle,
}

impl AnswerWake {
    #[must_use]
    pub fn new(
        resume: ResumeContext,
        sleeping: SleepingAgents,
        agents: Arc<dyn AgentStore>,
        handler: Arc<SendDirectiveHandler>,
        needs_you: NeedsYouBridge,
    ) -> Self {
        Self {
            parts: Arc::new(HostWakeParts {
                resume,
                sleeping,
                agents,
                handler,
                stages: needs_you.wake_stages(),
                needs_you,
            }),
            runtime: Handle::current(),
        }
    }

    /// Wakes `agent_id` for the answer `entry_id` on a task of its own. The
    /// caller holds no lock: the wake takes `StatusOrder` (0055/D10).
    pub fn start(&self, agent_id: AgentId, entry_id: EntryId) {
        let parts = Arc::clone(&self.parts);
        self.runtime
            .spawn(async move { wake_for_answer(parts.as_ref(), agent_id, entry_id).await });
    }
}

/// Follows the wake of the answer to its end, and settles the answer by the
/// final result (0055/D7).
async fn wake_for_answer<P: WakeParts>(parts: &P, agent_id: AgentId, entry_id: EntryId) {
    parts.show_stage(agent_id, entry_id, None).await;
    if !wait_out_going_to_sleep(parts, agent_id).await || !parts.is_asleep(agent_id).await {
        return parts.end_wake_wait(agent_id, entry_id).await;
    }
    let events = parts.subscribe();
    match parts.wake(agent_id).await {
        Err(refusal) => settle_refusal(parts, agent_id, entry_id, refusal).await,
        Ok(receiver) => {
            let result = result_with_stages(parts, agent_id, entry_id, events, receiver).await;
            settle(parts, agent_id, entry_id, result).await;
        }
    }
}

/// Waits until the agent has left `SleepingAgents`; false when the limit of
/// the queue passed first.
async fn wait_out_going_to_sleep<P: WakeParts>(parts: &P, agent_id: AgentId) -> bool {
    let mut waited = Duration::ZERO;
    while parts.is_going_to_sleep(agent_id) {
        if waited >= WAIT_LIMIT {
            return false;
        }
        sleep(GOING_TO_SLEEP_POLL).await;
        waited += GOING_TO_SLEEP_POLL;
    }
    true
}

/// The final result of the watch. The stages that the events carry go to the
/// item as they come; a lost event changes nothing, because only the result
/// of the watch decides what happens to the answer.
async fn result_with_stages<P: WakeParts>(
    parts: &P,
    agent_id: AgentId,
    entry_id: EntryId,
    mut events: broadcast::Receiver<Arc<str>>,
    mut receiver: oneshot::Receiver<WakeResult>,
) -> WakeResult {
    let result = loop {
        tokio::select! {
            result = &mut receiver => break result.unwrap_or(WakeResult::Unfinished),
            event = events.recv() => match event {
                Ok(frame) => {
                    if let Some(stage) = wake_stage_of(&frame, agent_id) {
                        parts.show_stage(agent_id, entry_id, Some(stage)).await;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => {
                    break receiver.await.unwrap_or(WakeResult::Unfinished);
                }
            },
        }
    };
    if let Some(stage) = result.final_stage() {
        parts.show_stage(agent_id, entry_id, Some(stage)).await;
    }
    result
}

async fn settle<P: WakeParts>(parts: &P, agent_id: AgentId, entry_id: EntryId, result: WakeResult) {
    match result {
        WakeResult::Continued | WakeResult::Unfinished => {
            parts.end_wake_wait(agent_id, entry_id).await;
        }
        WakeResult::NewSession => {
            parts
                .withdraw(agent_id, entry_id, NEW_SESSION.to_owned())
                .await;
        }
        WakeResult::Held(reason) | WakeResult::NotContinued(reason) => {
            parts.withdraw(agent_id, entry_id, reason).await;
        }
        WakeResult::Refused(reason) => {
            settle_refused(parts, agent_id, entry_id, reason).await;
        }
    }
}

/// A first start that was refused. A stopping server is no verdict on the
/// answer: it stays, and step 6a of the next start settles it.
async fn settle_refusal<P: WakeParts>(
    parts: &P,
    agent_id: AgentId,
    entry_id: EntryId,
    refusal: WakeRefusal,
) {
    if !refusal.is_server_stopping {
        settle_refused(parts, agent_id, entry_id, refusal.reason).await;
    }
}

/// A refused start: another route may have woken the agent first, and then
/// the answer waits as usual; an agent that is still asleep never starts, so
/// the answer goes back with the reason.
async fn settle_refused<P: WakeParts>(
    parts: &P,
    agent_id: AgentId,
    entry_id: EntryId,
    reason: String,
) {
    if parts.is_asleep(agent_id).await {
        parts.withdraw(agent_id, entry_id, reason).await;
    } else {
        parts.end_wake_wait(agent_id, entry_id).await;
    }
}

/// The wake over the real services.
struct HostWakeParts {
    resume: ResumeContext,
    sleeping: SleepingAgents,
    agents: Arc<dyn AgentStore>,
    handler: Arc<SendDirectiveHandler>,
    needs_you: NeedsYouBridge,
    stages: WakeStages,
}

impl WakeParts for HostWakeParts {
    fn is_going_to_sleep(&self, agent_id: AgentId) -> bool {
        self.sleeping.contains(agent_id)
    }

    async fn is_asleep(&self, agent_id: AgentId) -> bool {
        let agents = Arc::clone(&self.agents);
        spawn_blocking(move || agents.find(agent_id))
            .await
            .is_ok_and(|found| {
                found
                    .ok()
                    .flatten()
                    .is_some_and(|agent| agent.status == AgentStatus::Asleep)
            })
    }

    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        EventHub::subscribe(&self.resume.events)
    }

    async fn wake(&self, agent_id: AgentId) -> Result<oneshot::Receiver<WakeResult>, WakeRefusal> {
        let ticket = loop {
            let claim = self
                .resume
                .book
                .claim_for_person(agent_id, WakeCause::Answer)
                .await;
            match claim {
                Claim::Started(ticket) => break ticket,
                // Another wake of the agent runs. Once it ended, the claim is
                // made again: a running agent gets the refusal of the agent
                // module, and an agent still asleep, because that wake did not
                // start, gets this start.
                Claim::Joined { ended, .. } => {
                    ended.result().await;
                }
            }
        };
        match self
            .resume
            .wake_with_result(agent_id, Actor::User, ticket)
            .await
        {
            Ok(receiver) => Ok(receiver),
            Err(refused) => Err(self.resume.end_refused_wake(refused).await),
        }
    }

    async fn end_wake_wait(&self, agent_id: AgentId, entry_id: EntryId) {
        let handler = Arc::clone(&self.handler);
        let _ = spawn_blocking(move || handler.end_wake_wait(agent_id, entry_id)).await;
    }

    async fn withdraw(&self, agent_id: AgentId, entry_id: EntryId, reason: String) {
        let handler = Arc::clone(&self.handler);
        let _ =
            spawn_blocking(move || handler.withdraw_waiting_answer(agent_id, entry_id, &reason))
                .await;
    }

    async fn show_stage(&self, agent_id: AgentId, entry_id: EntryId, stage: Option<&'static str>) {
        self.stages.put(entry_id, stage);
        let needs_you = self.needs_you.clone();
        let _ = spawn_blocking(move || needs_you.republish_for(agent_id)).await;
    }
}

#[cfg(test)]
#[path = "answer_wake.tests.rs"]
mod tests;
