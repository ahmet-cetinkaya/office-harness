// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wake that an answer to an asleep agent needs (0055 D7, 0059/D9): the
//! answer claims the agent's wake in the wake book as the person, and starts it
//! or joins the one that runs. The entry is in the queue already, and the
//! delivery conditions keep it there while a wake runs. The wake settles the
//! answer when it ends on hold or never starts; this flow only withdraws it for
//! a new session. The event broadcast shows the stage on the item and changes
//! nothing else, so a lagging subscriber cannot type the answer too soon.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use agent_domain::enums::AgentStatus;
use hierarchy_application::commands::send_directive::SendDirectiveHandler;
use hierarchy_domain::EntryId;
use kernel::{Actor, AgentId};
use tokio::runtime::Handle;
use tokio::sync::broadcast;
use tokio::task::spawn_blocking;

use super::directive_wake::StepMarks;
use super::needs_you_bridge::NeedsYouBridge;
use super::{Claim, SettleKind, WakeCause, WakeEnded, WakeTicket};
use crate::server::{EventHub, ResumeContext, WakeResult, wake_stage_of};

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

/// The final result of the wake that the answer waits for.
type WakeWait = Pin<Box<dyn Future<Output = WakeResult> + Send>>;

/// What the wake of an answer needs from the host. Each method that takes a
/// lock or the database is async, so the flow never blocks its task.
trait WakeParts {
    /// Every event from now on, for the stage that the item shows.
    fn subscribe(&self) -> broadcast::Receiver<Arc<str>>;
    /// Starts the person's wake of the agent, or joins the wake that runs.
    /// `None` when there is no wake to wait for: the answer is gone, the agent
    /// is no longer asleep, or the first start ended in the settle step.
    fn wake(&self, agent_id: AgentId) -> impl Future<Output = Option<WakeWait>> + Send;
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
        handler: Arc<SendDirectiveHandler>,
        needs_you: NeedsYouBridge,
    ) -> Self {
        Self {
            parts: Arc::new(HostWakeParts {
                resume,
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

/// Follows the wake of the answer to its end. Only a new session settles the
/// answer here; a wake that ends on hold or never starts settled it already
/// (0059/D8).
async fn wake_for_answer<P: WakeParts>(parts: &P, agent_id: AgentId, entry_id: EntryId) {
    parts.show_stage(agent_id, entry_id, None).await;
    // Before the claim, so no stage of the wake is missed.
    let events = parts.subscribe();
    let Some(wait) = parts.wake(agent_id).await else {
        return;
    };
    let result = result_with_stages(parts, agent_id, entry_id, events, wait).await;
    if result == WakeResult::NewSession {
        parts
            .withdraw(agent_id, entry_id, NEW_SESSION.to_owned())
            .await;
    }
}

/// The final result of the wake. The stages that the events carry go to the
/// item as they come; a lost event changes nothing, because only the result
/// of the wake decides what happens to the answer.
async fn result_with_stages<P: WakeParts>(
    parts: &P,
    agent_id: AgentId,
    entry_id: EntryId,
    mut events: broadcast::Receiver<Arc<str>>,
    mut wait: WakeWait,
) -> WakeResult {
    let result = loop {
        tokio::select! {
            result = &mut wait => break result,
            event = events.recv() => match event {
                Ok(frame) => {
                    if let Some(stage) = wake_stage_of(&frame, agent_id) {
                        parts.show_stage(agent_id, entry_id, Some(stage)).await;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(broadcast::error::RecvError::Closed) => break wait.await,
            },
        }
    };
    if let Some(stage) = result.final_stage() {
        parts.show_stage(agent_id, entry_id, Some(stage)).await;
    }
    result
}

/// The wake over the real services.
struct HostWakeParts {
    resume: ResumeContext,
    handler: Arc<SendDirectiveHandler>,
    needs_you: NeedsYouBridge,
    stages: WakeStages,
}

impl HostWakeParts {
    /// The wake of the agent that runs, which this answer waits for.
    fn join(ended: WakeEnded) -> WakeWait {
        Box::pin(async move {
            ended
                .result()
                .await
                .map_or(WakeResult::Unfinished, WakeResult::of_final)
        })
    }

    /// The agent had no wake: starts it, unless no entry of the wake waits any
    /// more or the agent is no longer asleep, and the delivery conditions
    /// decide the entries then (0059/D9).
    async fn start(&self, agent_id: AgentId, ticket: WakeTicket) -> Option<WakeWait> {
        let ticket = self.keep_if_entries_wait(agent_id, ticket).await?;
        if !self.is_asleep(agent_id).await {
            ticket.finish(None);
            return None;
        }
        match self
            .resume
            .wake_with_result(agent_id, Actor::User, ticket)
            .await
        {
            Ok(receiver) => Some(Box::pin(async move {
                receiver.await.unwrap_or(WakeResult::Unfinished)
            })),
            Err(refused) => {
                self.resume.end_refused_wake(refused).await;
                None
            }
        }
    }

    /// The ticket, or `None` when no entry of the wake waits and the step
    /// finished the wake in the same queue-lock step.
    async fn keep_if_entries_wait(
        &self,
        agent_id: AgentId,
        ticket: WakeTicket,
    ) -> Option<WakeTicket> {
        let handler = Arc::clone(&self.handler);
        let mut marks = StepMarks::owning(ticket, SettleKind::BeginSettle);
        let marks = spawn_blocking(move || {
            handler.finish_if_no_entries(agent_id, &mut marks);
            marks
        })
        .await
        .ok()?;
        marks.into_ticket()
    }

    async fn is_asleep(&self, agent_id: AgentId) -> bool {
        let store = Arc::clone(&self.resume.store);
        spawn_blocking(move || store.find(agent_id))
            .await
            .is_ok_and(|found| {
                found
                    .ok()
                    .flatten()
                    .is_some_and(|agent| agent.status == AgentStatus::Asleep)
            })
    }
}

impl WakeParts for HostWakeParts {
    fn subscribe(&self) -> broadcast::Receiver<Arc<str>> {
        EventHub::subscribe(&self.resume.events)
    }

    async fn wake(&self, agent_id: AgentId) -> Option<WakeWait> {
        let claim = self
            .resume
            .book
            .claim_for_person(agent_id, WakeCause::Answer)
            .await;
        match claim {
            Claim::Started(ticket) => self.start(agent_id, ticket).await,
            Claim::Joined {
                ticket,
                joined_now,
                cause,
                stage,
                ended,
                ..
            } => {
                if joined_now {
                    self.resume.record_join(ticket, cause, stage).await;
                }
                Some(Self::join(ended))
            }
        }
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
