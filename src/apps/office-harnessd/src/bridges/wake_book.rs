// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wake book (0059/D2): one entry per agent while a wake of that agent
//! runs or waits. It is the only place that decides whether a wake starts or
//! joins the one that exists, so two senders, a schedule run, an answer, and
//! the person can never start two wakes of one agent.
//!
//! The map mutex is the innermost lock of the host: callers may hold the queue
//! lock while they call it, and nothing takes another lock while it is held.
//! A waiter subscribes to the entry's end signal while it still holds the
//! mutex, so an end that comes after the check is never missed.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use kernel::{AgentId, ScheduleId};
use tokio::sync::watch;
use tokio::time::timeout;

use super::StoppingFlag;
use crate::bootstrap::ServerLog;
use crate::server::ResumeResult;

/// How long a claim waits for a settling wake before it logs that the wait
/// goes on.
const SETTLE_WAIT: Duration = Duration::from_secs(5);

/// Why a wake runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WakeCause {
    Directive {
        sender: AgentId,
        sender_name: String,
    },
    Report {
        sender: AgentId,
        sender_name: String,
    },
    /// The person pressed Wake.
    Person,
    /// The person answered an asleep agent.
    Answer,
    Schedule(ScheduleId),
    /// A CEO or a team lead asked to wake its descendant (0088/FR-008).
    Agent(AgentId),
    /// The office keeps a CEO awake (0088/FR-002).
    Office,
}

impl WakeCause {
    #[must_use]
    pub const fn is_directive_or_report(&self) -> bool {
        matches!(self, Self::Directive { .. } | Self::Report { .. })
    }

    /// The person's own wakes are person wakes from their first claim.
    const fn is_person(&self) -> bool {
        matches!(self, Self::Person | Self::Answer)
    }
}

/// How far a wake has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WakeStage {
    GoingToSleep,
    Waking,
    Checking,
}

/// The final result of a wake once it ended: `None` while it runs, `Some(None)`
/// when it ended with no final result.
type EndState = Option<Option<ResumeResult>>;

/// Gives the final result of a joined wake once `finish` ran.
pub struct WakeEnded(watch::Receiver<EndState>);

impl WakeEnded {
    /// The final result of the wake, or `None` when it ended with no final
    /// result.
    pub async fn result(mut self) -> Option<ResumeResult> {
        let ended = self.0.wait_for(Option::is_some).await.ok()?;
        ended.clone().flatten()
    }
}

/// What a claim found.
pub enum Claim {
    /// The caller runs the wake and must call `finish` once.
    Started(WakeTicket),
    /// A wake of the agent runs or waits; the caller's entry joins it.
    Joined {
        /// The wake that was joined, for a stage that must not outlive it.
        ticket: TicketKey,
        cause: WakeCause,
        stage: WakeStage,
        person_joined: bool,
        /// True only for the `claim_for_person` call that made a wake on
        /// directive the person's.
        joined_now: bool,
        ended: WakeEnded,
    },
}

/// Names the entry of one wake: an agent has at most one entry, and a later
/// wake of the same agent has a later generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TicketKey {
    agent_id: AgentId,
    generation: u64,
}

impl TicketKey {
    #[must_use]
    pub const fn agent_id(self) -> AgentId {
        self.agent_id
    }
}

impl From<&WakeTicket> for TicketKey {
    fn from(ticket: &WakeTicket) -> Self {
        ticket.key
    }
}

/// The right to run one wake. It moves into the watch of its wake, and a ticket
/// that drops without `finish` frees the agent and logs, so a panic in a wake
/// task can never leave an agent with a wake that never ends.
pub struct WakeTicket {
    book: WakeBook,
    key: TicketKey,
    cause: WakeCause,
    armed: bool,
}

impl WakeTicket {
    #[must_use]
    pub const fn agent_id(&self) -> AgentId {
        self.key.agent_id
    }

    #[must_use]
    pub const fn cause(&self) -> &WakeCause {
        &self.cause
    }

    #[must_use]
    pub const fn key(&self) -> TicketKey {
        self.key
    }

    /// Ends the wake: removes the entry of this ticket's generation only, sends
    /// `final_result` to the joined callers, and frees the waiting claims. The
    /// ticket is disarmed first, so its drop handler never runs here.
    pub fn finish(mut self, final_result: Option<ResumeResult>) {
        self.armed = false;
        if let Some(entry) = self.book.remove(self.key) {
            entry.ended.send_replace(Some(final_result));
        }
    }
}

impl Drop for WakeTicket {
    fn drop(&mut self) {
        if self.armed {
            self.book.drop_unfinished(self.key);
        }
    }
}

struct Entry {
    key: TicketKey,
    cause: WakeCause,
    stage: WakeStage,
    person_joined: bool,
    settling: bool,
    ended: watch::Sender<EndState>,
}

impl Entry {
    const fn is_wake_on_directive(&self) -> bool {
        !self.person_joined && self.cause.is_directive_or_report()
    }
}

/// Who asks: `claim_for_person` makes a wake on directive the person's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asker {
    Anyone,
    Person,
}

/// What one look at the map found.
enum Look {
    Done(Claim),
    /// The wake is settling: wait for its end and look again.
    Settling(watch::Receiver<EndState>),
}

struct Shared {
    entries: Mutex<HashMap<AgentId, Entry>>,
    generations: AtomicU64,
    log: ServerLog,
    stopping: StoppingFlag,
    settle_wait: Duration,
}

/// The wake book. Clones share one book.
#[derive(Clone)]
pub struct WakeBook {
    shared: Arc<Shared>,
}

impl WakeBook {
    #[must_use]
    pub fn new(log: ServerLog, stopping: StoppingFlag) -> Self {
        Self::with_settle_wait(log, stopping, SETTLE_WAIT)
    }

    fn with_settle_wait(log: ServerLog, stopping: StoppingFlag, settle_wait: Duration) -> Self {
        Self {
            shared: Arc::new(Shared {
                entries: Mutex::new(HashMap::new()),
                generations: AtomicU64::new(0),
                log,
                stopping,
                settle_wait,
            }),
        }
    }

    /// Waits while the agent's wake is settling, then starts or joins, in one
    /// step under the mutex. Callers claim after their push (0059/D2).
    pub async fn claim(&self, agent_id: AgentId, cause: WakeCause) -> Claim {
        self.claim_as(agent_id, cause, Asker::Anyone).await
    }

    /// As `claim`, and a wake on directive that is not yet the person's
    /// becomes the person's in the same step.
    pub async fn claim_for_person(&self, agent_id: AgentId, cause: WakeCause) -> Claim {
        self.claim_as(agent_id, cause, Asker::Person).await
    }

    /// At a fallback or hold point of a wake on directive, inside the settle
    /// step: false when the person joined; otherwise marks the wake settling.
    pub fn begin_settle(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| {
            if entry.person_joined {
                return false;
            }
            entry.settling = true;
            true
        })
        .unwrap_or(false)
    }

    /// Marks the wake settling whatever its cause, for a `Held` end or a
    /// session that did not start. Always true.
    pub fn mark_settling(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| entry.settling = true);
        true
    }

    /// A person entry was found: the wake becomes the person's. True when this
    /// call made it so, which is when the join is recorded.
    pub fn mark_person_joined(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| {
            !std::mem::replace(&mut entry.person_joined, true)
        })
        .unwrap_or(false)
    }

    #[must_use]
    pub fn stage(&self, agent_id: AgentId) -> Option<WakeStage> {
        self.locked().get(&agent_id).map(|entry| entry.stage)
    }

    /// The stage of the wake of this ticket, `None` once it ended, also when a
    /// later wake of the same agent runs.
    #[must_use]
    pub fn stage_of(&self, ticket: impl Into<TicketKey>) -> Option<WakeStage> {
        self.change(ticket.into(), |entry| entry.stage)
    }

    pub fn set_stage(&self, ticket: impl Into<TicketKey>, stage: WakeStage) {
        self.change(ticket.into(), |entry| entry.stage = stage);
    }

    #[must_use]
    pub fn person_joined(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| entry.person_joined)
            .unwrap_or(false)
    }

    /// Whether the wake of this ticket is a wake on directive that the person
    /// did not join.
    #[must_use]
    pub fn is_wake_on_directive(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| entry.is_wake_on_directive())
            .unwrap_or(false)
    }

    /// Whether the person joined a wake that a directive or a report began.
    /// A wake that began as the person's has no entry to wait for, so it is
    /// not this.
    #[must_use]
    pub fn person_joined_directive_wake(&self, ticket: impl Into<TicketKey>) -> bool {
        self.change(ticket.into(), |entry| {
            entry.person_joined && entry.cause.is_directive_or_report()
        })
        .unwrap_or(false)
    }

    /// Writes an error line for a failure of a wake step that has no other
    /// place to report it.
    pub fn report_error(&self, message: &str) {
        self.shared.log.error(message);
    }

    async fn claim_as(&self, agent_id: AgentId, cause: WakeCause, asker: Asker) -> Claim {
        loop {
            match self.look(agent_id, &cause, asker) {
                Look::Done(claim) => return claim,
                Look::Settling(mut ended) => self.wait_until_ended(agent_id, &mut ended).await,
            }
        }
    }

    /// One step under the mutex: starts, joins, or finds the wake settling.
    fn look(&self, agent_id: AgentId, cause: &WakeCause, asker: Asker) -> Look {
        let mut entries = self.locked();
        let Some(entry) = entries.get_mut(&agent_id) else {
            let ticket = self.start_entry(&mut entries, agent_id, cause);
            return Look::Done(Claim::Started(ticket));
        };
        if entry.settling {
            return Look::Settling(entry.ended.subscribe());
        }
        let joined_now = asker == Asker::Person && entry.is_wake_on_directive();
        if joined_now {
            entry.person_joined = true;
        }
        Look::Done(Claim::Joined {
            ticket: entry.key,
            cause: entry.cause.clone(),
            stage: entry.stage,
            person_joined: entry.person_joined,
            joined_now,
            ended: WakeEnded(entry.ended.subscribe()),
        })
    }

    fn start_entry(
        &self,
        entries: &mut HashMap<AgentId, Entry>,
        agent_id: AgentId,
        cause: &WakeCause,
    ) -> WakeTicket {
        let key = TicketKey {
            agent_id,
            generation: self.shared.generations.fetch_add(1, Ordering::Relaxed),
        };
        entries.insert(
            agent_id,
            Entry {
                key,
                cause: cause.clone(),
                stage: WakeStage::Waking,
                person_joined: cause.is_person(),
                settling: false,
                ended: watch::channel(None).0,
            },
        );
        WakeTicket {
            book: self.clone(),
            key,
            cause: cause.clone(),
            armed: true,
        }
    }

    async fn wait_until_ended(&self, agent_id: AgentId, ended: &mut watch::Receiver<EndState>) {
        // A closed channel means the entry is gone, which is also an end.
        while timeout(self.shared.settle_wait, ended.changed())
            .await
            .is_err()
        {
            self.shared.log.error(&format!(
                "the wake of agent {agent_id} is still settling, a claim keeps waiting"
            ));
        }
    }

    fn drop_unfinished(&self, key: TicketKey) {
        let removed = self.remove(key);
        if removed.is_some() && !self.shared.stopping.load(Ordering::SeqCst) {
            self.shared.log.error(&format!(
                "the wake of agent {} ended without a finish, so its entry was freed",
                key.agent_id
            ));
        }
    }

    /// Removes the entry of this generation, and no newer entry of the agent.
    fn remove(&self, key: TicketKey) -> Option<Entry> {
        let mut entries = self.locked();
        if entries.get(&key.agent_id)?.key != key {
            return None;
        }
        entries.remove(&key.agent_id)
    }

    /// Runs `change` on the entry of this generation, if it is still there.
    fn change<T>(&self, key: TicketKey, change: impl FnOnce(&mut Entry) -> T) -> Option<T> {
        let mut entries = self.locked();
        let entry = entries.get_mut(&key.agent_id)?;
        (entry.key == key).then(|| change(entry))
    }

    fn locked(&self) -> MutexGuard<'_, HashMap<AgentId, Entry>> {
        self.shared
            .entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Which wakes a settle step takes entries from (0059/D8). The scope follows
/// the kind of wake, not how it ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleScope {
    /// A wake on directive that the person did not join. A waiting person
    /// entry makes the step remove nothing.
    DirectiveWake,
    /// The person's, an answer's, or a schedule's wake, or a joined wake on
    /// directive: every entry of the wake.
    HeldWake,
}

/// Which mark opens a settle step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettleKind {
    /// At a fallback or hold point of a wake on directive.
    BeginSettle,
    /// For a `Held` end or a session that did not start.
    MarkSettling,
}

/// The marks of one wake that a settle step calls inside its queue-lock step.
#[derive(Clone)]
pub struct SettleMark {
    book: WakeBook,
    key: TicketKey,
    cause: WakeCause,
    kind: SettleKind,
}

impl SettleMark {
    #[must_use]
    pub fn new(ticket: &WakeTicket, kind: SettleKind) -> Self {
        Self {
            book: ticket.book.clone(),
            key: ticket.key,
            cause: ticket.cause.clone(),
            kind,
        }
    }

    /// Why the wake runs, for the record of a person's join.
    #[must_use]
    pub const fn cause(&self) -> &WakeCause {
        &self.cause
    }

    /// Marks the wake settling; false means the step removes nothing.
    #[must_use]
    pub fn settle(&self) -> bool {
        match self.kind {
            SettleKind::BeginSettle => self.book.begin_settle(self.key),
            SettleKind::MarkSettling => self.book.mark_settling(self.key),
        }
    }

    /// Whether the person joined this wake, which then has work to do with
    /// no entry waiting.
    #[must_use]
    pub fn person_joined_directive_wake(&self) -> bool {
        self.book.person_joined_directive_wake(self.key)
    }

    /// A person entry waits: the wake becomes the person's. True when this
    /// call made it so.
    #[must_use]
    pub fn person_entry(&self) -> bool {
        self.book.mark_person_joined(self.key)
    }
}

/// The settle step of a wake (0059/D8): under the queue lock, the mark, then
/// the snapshot of the entries of the wake and their removal. True when it
/// took the entries.
pub trait WakeSettler: Send + Sync {
    fn settle(
        &self,
        agent_id: AgentId,
        reason: &str,
        scope: SettleScope,
        mark: &SettleMark,
    ) -> bool;
}

#[cfg(test)]
#[path = "wake_book.tests.rs"]
mod tests;
