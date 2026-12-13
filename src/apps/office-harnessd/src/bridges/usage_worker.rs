// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage worker thread (0054 D10): the one writer of the usage tables.
//! It takes the inputs of `UsageService` in queue order, reads records at the
//! pace of the read gate, and keeps the snapshot the readers see.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use usage_application::common::interfaces::{
    ContextReading, CountedCall, Field, ReadingState, StatusLineData, UsageChange, UsageStore,
};
use usage_application::common::models::{AppliedCalls, HourDelta, ReasonRecord, SessionStart};
use usage_domain::{NoReading, PlanKey};
use usage_infrastructure::record_reader::{CallChange, RecordReadState, RecordRequest};

use super::usage_service::{
    AgentCallback, FailureCallback, Input, ReadAsk, RecordReads, UsageKind, UsageServiceParts,
    UsageSessionStart, UsageTiming, ZoneSource,
};
use super::usage_session::{IdRegistry, MAX_CLI_SESSION_IDS, Reading, Session, worse};
use super::usage_snapshot::SharedSnapshot;
use agent_application::common::interfaces::Clock;
use std::sync::{Arc, Mutex, PoisonError};

const MIN_SHARE: f64 = 0.0;
const MAX_SHARE: f64 = 100.0;
/// The reads of one record in one turn; a record that keeps growing is read
/// on, on the next turn.
const MAX_CHAIN_READS: usize = 64;

/// One `usage.changed` per agent per interval, the trailing one kept.
#[derive(Debug)]
struct Throttle {
    interval: Duration,
    last: HashMap<AgentId, Instant>,
    pending: HashMap<AgentId, Instant>,
}

impl Throttle {
    fn touch(&mut self, agent_id: AgentId, now: Instant, publish: &AgentCallback) {
        if self.pending.contains_key(&agent_id) {
            return;
        }
        match self.last.get(&agent_id) {
            Some(last) if now < *last + self.interval => {
                self.pending.insert(agent_id, *last + self.interval);
            }
            _ => {
                publish(agent_id);
                self.last.insert(agent_id, now);
            }
        }
    }

    fn publish_due(&mut self, now: Instant, publish: &AgentCallback) {
        let due: Vec<AgentId> = self
            .pending
            .iter()
            .filter(|(_, at)| **at <= now)
            .map(|(agent_id, _)| *agent_id)
            .collect();
        for agent_id in due {
            self.pending.remove(&agent_id);
            self.last.insert(agent_id, now);
            publish(agent_id);
        }
    }

    fn next_deadline(&self) -> Option<Instant> {
        self.pending.values().min().copied()
    }
}

/// What the worker uses besides its sessions, so a method of it can run
/// while a session is borrowed.
struct Env {
    store: Arc<dyn UsageStore>,
    clock: Arc<dyn Clock>,
    zone: ZoneSource,
    timing: UsageTiming,
    reader: Arc<dyn RecordReads>,
    publish_changed: AgentCallback,
    report_failure: FailureCallback,
    snapshot: SharedSnapshot,
    listeners: Arc<Mutex<Vec<Arc<dyn usage_application::common::interfaces::UsageListener>>>>,
    throttle: RefCell<Throttle>,
}

/// The calls and the good-read mark of the read of one session.
struct ReadBatch {
    changes: Vec<CallChange>,
    good: bool,
}

impl Env {
    fn fail(&self, what: &str, error: &dyn std::fmt::Display) {
        (self.report_failure)(&format!("{what}: {error}"));
    }

    /// Tells the listeners, in order, then the clients.
    fn emit(&self, change: &UsageChange) {
        let listeners = self
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        for listener in &listeners {
            listener.usage_changed(change);
        }
        let (UsageChange::Calls { agent_id, .. }
        | UsageChange::State { agent_id, .. }
        | UsageChange::StatusLine { agent_id, .. }
        | UsageChange::SessionEnded { agent_id, .. }) = change;
        self.touch(*agent_id);
    }

    fn touch(&self, agent_id: AgentId) {
        self.throttle
            .borrow_mut()
            .touch(agent_id, Instant::now(), &self.publish_changed);
    }

    fn publish(&self, session: &Session, calls: &[CountedCall]) {
        let mut snapshot = self.snapshot.write();
        snapshot.set_session(session.usage());
        if !calls.is_empty() {
            snapshot.record_calls(session.agent_id, calls, self.clock.now());
        }
    }

    fn emit_state(&self, session: &Session) {
        self.emit(&UsageChange::State {
            agent_id: session.agent_id,
            session_id: session.id.clone(),
            state: session.state,
        });
    }

    /// One read of every id the registry lets the session read, then its
    /// effects: the store, the snapshot, and the listeners, in that order.
    fn read_session(
        &self,
        session: &mut Session,
        registry: &IdRegistry,
        ended_at: Option<Timestamp>,
    ) {
        let started_at = session.started_at;
        let Some(reading) = session.reading.as_mut() else {
            return;
        };
        let batch = self.read_ids(reading, registry, started_at, ended_at);
        let calls = self.store_changes(session, &batch);
        let state_changed = Self::update_state(session, registry);
        self.publish(session, &calls);
        if !calls.is_empty() {
            self.emit(&UsageChange::Calls {
                agent_id: session.agent_id,
                session_id: session.id.clone(),
                calls,
            });
        }
        if state_changed {
            self.emit_state(session);
        }
    }

    fn read_ids(
        &self,
        reading: &mut Reading,
        registry: &IdRegistry,
        started_at: Timestamp,
        ended_at: Option<Timestamp>,
    ) -> ReadBatch {
        let zone = (self.zone)();
        let mut batch = ReadBatch {
            changes: Vec::new(),
            good: false,
        };
        let mut silent_ids = Vec::new();
        let mut unknown_form_seen = false;
        for id in reading.ids.clone() {
            if registry.is_shared(&id) {
                continue;
            }
            let state = self.read_chain(reading, &id, (started_at, ended_at), &zone, &mut batch);
            let Some(state) = state else {
                silent_ids.push(id);
                continue;
            };
            batch.good |= state == RecordReadState::Counting;
            unknown_form_seen |= state == RecordReadState::Stale(NoReading::UnknownForm);
            reading.id_states.insert(id, state);
        }
        if batch.good && !unknown_form_seen {
            Self::clear_unknown_forms(reading, &silent_ids);
        }
        batch.good |= !batch.changes.is_empty();
        batch
    }

    /// An id that said nothing new keeps its last state, except an unknown
    /// form that no id shows any more: the line was in a record that is no
    /// longer read, so it must not outlive the good read of the other id.
    fn clear_unknown_forms(reading: &mut Reading, silent_ids: &[String]) {
        for id in silent_ids {
            if let Some(state) = reading.id_states.get_mut(id)
                && *state == RecordReadState::Stale(NoReading::UnknownForm)
            {
                *state = RecordReadState::Counting;
            }
        }
    }

    /// Reads one id until the record has no more data left; the whole chain
    /// is one read, and the worst state of it wins.
    fn read_chain(
        &self,
        reading: &mut Reading,
        cli_session_id: &str,
        (started_at, ended_at): (Timestamp, Option<Timestamp>),
        zone: &TimeZone,
        batch: &mut ReadBatch,
    ) -> Option<RecordReadState> {
        let mut worst = None;
        for _ in 0..MAX_CHAIN_READS {
            let request = RecordRequest {
                config_folder: &reading.folders.plan_folder,
                cli_session_id,
                working_folder: &reading.folders.working_folder,
                started_at,
                ended_at,
                zone,
                read_at: self.clock.now(),
            };
            let read = self.reader.read(&mut reading.records, &request);
            batch.changes.extend(read.changes);
            worst = worse(worst, read.state);
            if !read.more_data {
                return worst;
            }
        }
        reading.gate.request(Instant::now());
        worst
    }

    /// Writes the calls of one read and the first good read mark, and
    /// returns the calls that are stored. A read whose calls wait for the
    /// store is not a good read yet, so its time is not shown as fresh.
    fn store_changes(&self, session: &mut Session, batch: &ReadBatch) -> Vec<CountedCall> {
        // Calls left pending wait for a read with new calls, so a store that
        // stays down is not asked, and reported, at every read.
        if batch.changes.is_empty() {
            if batch.good && session.pending.is_empty() {
                self.mark_good_read(session);
            }
            return Vec::new();
        }
        let marks_reading = batch.good && !session.had_reading;
        let calls = self.store_calls(session, &batch.changes, marks_reading);
        if batch.good && session.pending.is_empty() {
            session.read_at = Some(self.clock.now());
            session.had_reading |= marks_reading;
        }
        calls
    }

    /// Takes back the calls that a read counted for the session although
    /// they are timed at or after its end: a late read of the old session
    /// that ran while the next process already wrote to the same record.
    /// The next session counts them from its own start.
    fn take_back_calls_from(&self, session: &mut Session, ended_at: Timestamp) {
        let Some(reading) = session.reading.as_ref() else {
            return;
        };
        let taken: Vec<CallChange> = reading
            .records
            .calls_from(ended_at)
            .into_iter()
            .map(|change| CallChange {
                counted_delta: -change.counted_delta,
                cache_read_delta: -change.cache_read_delta,
                ..change
            })
            .collect();
        let calls = self.store_calls(session, &taken, false);
        if calls.is_empty() {
            return;
        }
        self.publish(session, &calls);
        self.emit(&UsageChange::Calls {
            agent_id: session.agent_id,
            session_id: session.id.clone(),
            calls,
        });
    }

    /// Applies the changes with those a failed write left pending, and the
    /// first good read mark when `marks_reading` is set. A store failure
    /// keeps them all pending for the next write.
    fn store_calls(
        &self,
        session: &mut Session,
        new_changes: &[CallChange],
        marks_reading: bool,
    ) -> Vec<CountedCall> {
        let mut changes = std::mem::take(&mut session.pending);
        changes.extend_from_slice(new_changes);
        let (Some(plan_id), Some(last_at)) = (
            session.plan_id,
            changes.iter().map(|change| change.at).max(),
        ) else {
            return Vec::new();
        };
        let mut hours: BTreeMap<i64, (i64, i64)> = BTreeMap::new();
        for change in &changes {
            let hour = hours.entry(change.hour.as_unix_millis()).or_default();
            hour.0 = hour.0.saturating_add(change.counted_delta);
            hour.1 = hour.1.saturating_add(change.cache_read_delta);
        }
        let applied = AppliedCalls {
            session_id: session.id.clone(),
            agent_id: session.agent_id,
            plan_id,
            deltas: hours
                .into_iter()
                .map(|(hour, (counted, cache_read))| HourDelta {
                    hour_start: Timestamp::from_unix_millis(hour),
                    counted_delta: counted,
                    cache_read_delta: cache_read,
                })
                .collect(),
            last_at,
            marks_reading,
        };
        if let Err(error) = self.store.apply_calls(&applied) {
            self.fail("usage calls cannot be stored", &error);
            session.pending = changes;
            return Vec::new();
        }
        for change in &changes {
            session.counted = session.counted.saturating_add(change.counted_delta);
            session.cache_read = session.cache_read.saturating_add(change.cache_read_delta);
        }
        changes
            .into_iter()
            .map(|change| CountedCall {
                at: change.at,
                counted_delta: change.counted_delta,
                cache_read_delta: change.cache_read_delta,
            })
            .collect()
    }

    fn mark_good_read(&self, session: &mut Session) {
        session.read_at = Some(self.clock.now());
        if session.had_reading {
            return;
        }
        match self.store.set_had_reading(&session.id) {
            Ok(()) => session.had_reading = true,
            Err(error) => self.fail("a usage reading mark cannot be stored", &error),
        }
    }

    /// Sets the state from the session's ids. True when it changed.
    fn update_state(session: &mut Session, registry: &IdRegistry) -> bool {
        let Some(reading) = session.reading.as_ref() else {
            return false;
        };
        let state = reading.derive_state(registry);
        let changed = state != session.state;
        session.state = state;
        changed
    }
}

/// The worker: its sessions, the registry of ids over them, and the helpers.
pub(super) struct Worker {
    env: Env,
    sessions: HashMap<String, Session>,
    current: HashMap<AgentId, String>,
    registry: IdRegistry,
}

impl Worker {
    pub(super) fn new(
        parts: UsageServiceParts,
        snapshot: SharedSnapshot,
        listeners: Arc<Mutex<Vec<Arc<dyn usage_application::common::interfaces::UsageListener>>>>,
    ) -> Self {
        let throttle = Throttle {
            interval: parts.timing.event_interval,
            last: HashMap::new(),
            pending: HashMap::new(),
        };
        Self {
            env: Env {
                store: parts.store,
                clock: parts.clock,
                zone: parts.zone,
                timing: parts.timing,
                reader: parts.reader,
                publish_changed: parts.publish_changed,
                report_failure: parts.report_failure,
                snapshot,
                listeners,
                throttle: RefCell::new(throttle),
            },
            sessions: HashMap::new(),
            current: HashMap::new(),
            registry: IdRegistry::default(),
        }
    }

    /// Runs until a stop or until every handle of the service is dropped.
    pub(super) fn run(mut self, queue: &Receiver<Input>) {
        loop {
            let waited = match self.next_deadline() {
                Some(deadline) => {
                    queue.recv_timeout(deadline.saturating_duration_since(Instant::now()))
                }
                None => queue.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match waited {
                Ok(Input::Stop) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(input) => self.handle(input),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.run_due(Instant::now());
        }
    }

    fn handle(&mut self, input: Input) {
        match input {
            Input::Start(start) => self.start(start),
            Input::End { agent_id, at } => self.end_agent(agent_id, at),
            Input::Report {
                session_id,
                agent_id,
                ask,
                cli_session_id,
            } => self.report(&session_id, agent_id, ask, cli_session_id.as_deref()),
            Input::StatusLine {
                session_id,
                agent_id,
                data,
            } => self.status_line(&session_id, agent_id, data),
            Input::AgentDeleted { agent_id, name } => self.agent_deleted(agent_id, &name),
            Input::Retention => self.retention(),
            // `run` ends at a stop before it reaches here.
            Input::Stop => {}
            #[cfg(test)]
            Input::Flush(done) => {
                let _ = done.send(());
            }
        }
    }

    fn next_deadline(&self) -> Option<Instant> {
        let sessions = self.sessions.values().filter_map(|session| {
            let reading = session.reading.as_ref()?;
            [reading.gate.next_deadline(), reading.context_deadline]
                .into_iter()
                .flatten()
                .min()
        });
        sessions
            .chain(self.env.throttle.borrow().next_deadline())
            .min()
    }

    /// Runs the reads, the context timers, and the events that are due.
    fn run_due(&mut self, now: Instant) {
        let mut due_reads = Vec::new();
        for (session_id, session) in &mut self.sessions {
            if let Some(reading) = session.reading.as_mut()
                && reading.gate.take_due(now)
            {
                due_reads.push(session_id.clone());
            }
        }
        for session_id in due_reads {
            if let Some(session) = self.sessions.get_mut(&session_id) {
                self.env.read_session(session, &self.registry, None);
            }
        }
        self.expire_context_waits(now);
        self.env
            .throttle
            .borrow_mut()
            .publish_due(now, &self.env.publish_changed);
    }

    /// A session that sent no context share within the wait after its first
    /// `Stop` says why (D10a).
    fn expire_context_waits(&mut self, now: Instant) {
        for session in self.sessions.values_mut() {
            let Some(reading) = session.reading.as_mut() else {
                continue;
            };
            if reading
                .context_deadline
                .is_none_or(|deadline| deadline > now)
            {
                continue;
            }
            reading.context_deadline = None;
            let waiting = matches!(
                session.context,
                ContextReading::None {
                    reason: NoReading::NotYet
                }
            );
            if waiting {
                session.context = ContextReading::None {
                    reason: NoReading::NoStatusLineData,
                };
                self.env.publish(session, &[]);
                self.env.touch(session.agent_id);
            }
        }
    }

    fn start(&mut self, start: UsageSessionStart) {
        if let Some(earlier) = self.current.get(&start.agent_id).cloned() {
            self.end_session(&earlier, start.started_at);
        }
        let (plan, no_reading) = match &start.kind {
            UsageKind::Counted { folders, .. } => {
                (Some(PlanKey::claude(folders.plan_folder.clone())), None)
            }
            UsageKind::NoSource { folders, reason } => (
                folders
                    .as_ref()
                    .map(|folders| PlanKey::claude(folders.plan_folder.clone())),
                Some(reason.clone()),
            ),
        };
        let record = SessionStart {
            session_id: start.session_id.clone(),
            agent_id: start.agent_id,
            plan: plan.clone(),
            started_at: start.started_at,
            no_reading,
        };
        let session = match self.env.store.start_session(&record) {
            Ok(plan_id) => self.new_session(start, plan, plan_id),
            Err(error) => {
                self.env.fail("a usage session cannot be stored", &error);
                // A second start of a session the worker has is no session.
                if self.sessions.contains_key(&start.session_id) {
                    return;
                }
                Self::unstored_session(self.new_session(start, plan, None))
            }
        };
        self.register(session);
    }

    /// A session whose start the store refused reads nothing, so readers show
    /// "no reading" and `counted_since` refuses it, never a usage of 0.
    fn unstored_session(session: Session) -> Session {
        let reason = NoReading::UsageNotStored;
        Session {
            state: ReadingState::NoSource { reason },
            context: ContextReading::None { reason },
            reading: None,
            has_row: false,
            ..session
        }
    }

    fn register(&mut self, session: Session) {
        {
            let mut snapshot = self.env.snapshot.write();
            if let Some(plan) = &session.plan {
                snapshot.set_agent_plan(session.agent_id, plan.clone());
            }
            snapshot.set_session(session.usage());
        }
        self.current.insert(session.agent_id, session.id.clone());
        self.env.emit_state(&session);
        self.sessions.insert(session.id.clone(), session);
    }

    fn new_session(
        &self,
        start: UsageSessionStart,
        plan: Option<PlanKey>,
        plan_id: Option<usage_application::common::models::PlanId>,
    ) -> Session {
        let (state, context, reading) = match start.kind {
            UsageKind::Counted {
                folders,
                context_reason,
            } => (
                ReadingState::Stale {
                    reason: NoReading::NotYet,
                },
                ContextReading::None {
                    reason: context_reason.unwrap_or(NoReading::NotYet),
                },
                Some(Reading::new(
                    folders,
                    context_reason,
                    self.env.timing.read_interval,
                )),
            ),
            UsageKind::NoSource { reason, .. } => (
                ReadingState::NoSource {
                    reason: reason.code,
                },
                ContextReading::None {
                    reason: reason.code,
                },
                None,
            ),
        };
        Session {
            id: start.session_id,
            agent_id: start.agent_id,
            plan,
            plan_id,
            started_at: start.started_at,
            counted: 0,
            cache_read: 0,
            state,
            read_at: None,
            had_reading: false,
            context,
            context_reason: None,
            reading,
            pending: Vec::new(),
            has_row: true,
        }
    }

    fn end_agent(&mut self, agent_id: AgentId, at: Timestamp) {
        if let Some(session_id) = self.current.get(&agent_id).cloned() {
            self.end_session(&session_id, at);
        }
    }

    /// The final read, which the gate does not hold back and which counts
    /// only calls before `at`, then the end row and the drop of the ids.
    fn end_session(&mut self, session_id: &str, at: Timestamp) {
        let Some(mut session) = self.sessions.remove(session_id) else {
            return;
        };
        if self
            .current
            .get(&session.agent_id)
            .is_some_and(|id| id == session_id)
        {
            self.current.remove(&session.agent_id);
        }
        self.env
            .read_session(&mut session, &self.registry, Some(at));
        self.env.take_back_calls_from(&mut session, at);
        if session.has_row {
            self.store_end(&session, at);
        }
        let ids = session.reading.map_or_default(|reading| reading.ids);
        let alone = self.registry.release(session_id, &ids);
        self.env
            .snapshot
            .write()
            .remove_session(session.agent_id, session_id);
        self.env.emit(&UsageChange::SessionEnded {
            agent_id: session.agent_id,
            session_id: session_id.to_owned(),
        });
        for survivor in alone {
            self.ask_read_after_clash(&survivor);
        }
    }

    fn store_end(&self, session: &Session, at: Timestamp) {
        let reason = session
            .unread_reason()
            .map(|code| ReasonRecord { code, detail: None });
        if let Err(error) = self.env.store.end_session(&session.id, at, reason.as_ref()) {
            self.env
                .fail("a usage session end cannot be stored", &error);
        }
    }

    /// A session that was alone again with an id counts it again, with the
    /// calls of the time it was shared.
    fn ask_read_after_clash(&mut self, session_id: &str) {
        self.refresh_state(session_id);
        if let Some(reading) = self
            .sessions
            .get_mut(session_id)
            .and_then(|session| session.reading.as_mut())
        {
            reading.gate.request(Instant::now());
        }
    }

    fn report(
        &mut self,
        session_id: &str,
        agent_id: AgentId,
        ask: ReadAsk,
        cli_session_id: Option<&str>,
    ) {
        if !self.has_reading(session_id, agent_id) {
            return;
        }
        if let Some(id) = cli_session_id {
            self.take_id(session_id, id);
        }
        let timing = self.env.timing;
        let Some(session) = self.sessions.get_mut(session_id) else {
            return;
        };
        let Some(reading) = session.reading.as_mut() else {
            return;
        };
        let now = Instant::now();
        match ask {
            ReadAsk::Stop => {
                reading.gate.request(now);
                reading.gate.ask_follow_up(now + timing.stop_follow_up);
                let no_share_yet = matches!(session.context, ContextReading::None { .. });
                if !reading.stop_seen && no_share_yet && reading.fixed_context_reason.is_none() {
                    reading.context_deadline = Some(now + timing.context_wait);
                }
                reading.stop_seen = true;
            }
            ReadAsk::Now => reading.gate.request(now),
            ReadAsk::IdOnly => {}
        }
    }

    fn status_line(&mut self, session_id: &str, agent_id: AgentId, data: StatusLineData) {
        if !self.has_reading(session_id, agent_id) {
            return;
        }
        if let Some(id) = &data.cli_session_id {
            self.take_id(session_id, id);
        }
        let now = self.env.clock.now();
        let Some(session) = self.sessions.get_mut(session_id) else {
            return;
        };
        apply_context_share(session, data.context_share, now);
        if let Some(reading) = session.reading.as_mut() {
            reading.gate.request(Instant::now());
        }
        self.env.publish(session, &[]);
        self.env.emit(&UsageChange::StatusLine {
            agent_id,
            session_id: session_id.to_owned(),
            plan: session.plan.clone(),
            data,
            received_at: now,
        });
    }

    /// True for a running session of that agent that has a source.
    fn has_reading(&self, session_id: &str, agent_id: AgentId) -> bool {
        self.sessions
            .get(session_id)
            .is_some_and(|session| session.agent_id == agent_id && session.reading.is_some())
    }

    /// Takes a CLI session id the session's report carried, within the cap.
    fn take_id(&mut self, session_id: &str, cli_session_id: &str) {
        let Some(reading) = self
            .sessions
            .get_mut(session_id)
            .and_then(|session| session.reading.as_mut())
        else {
            return;
        };
        if reading.ids.iter().any(|known| known == cli_session_id) {
            return;
        }
        if reading.ids.len() >= MAX_CLI_SESSION_IDS {
            reading.over_limit = true;
            self.refresh_state(session_id);
            return;
        }
        reading.ids.push(cli_session_id.to_owned());
        self.registry.carry(cli_session_id, session_id);
        for carrier in self.registry.carriers_of(cli_session_id) {
            self.refresh_state(&carrier);
        }
    }

    /// Derives the state again after the registry changed.
    fn refresh_state(&mut self, session_id: &str) {
        let Some(session) = self.sessions.get_mut(session_id) else {
            return;
        };
        if Env::update_state(session, &self.registry) {
            self.env.publish(session, &[]);
            self.env.emit_state(session);
        }
    }

    fn agent_deleted(&mut self, agent_id: AgentId, name: &str) {
        let now = self.env.clock.now();
        match self.env.store.record_deleted_agent(agent_id, name, now) {
            Ok(()) => self.env.snapshot.write().forget_agent_plan(agent_id),
            Err(error) => self.env.fail("a deleted agent cannot be stored", &error),
        }
    }

    fn retention(&self) {
        if let Err(error) = self.env.store.run_retention(self.env.clock.now()) {
            self.env.fail("usage retention failed", &error);
        }
    }
}

/// Sets the context of the session from a status line answer. A share outside
/// 0 to 100, or in a form the office does not know, keeps the last good share
/// and says why. A reason that the status line plan named is never replaced.
fn apply_context_share(session: &mut Session, share: Field<f64>, now: Timestamp) {
    let reason_is_fixed = session
        .reading
        .as_ref()
        .is_some_and(|reading| reading.fixed_context_reason.is_some());
    if reason_is_fixed {
        return;
    }
    match share {
        Field::Absent => {}
        Field::Value(percent) if (MIN_SHARE..=MAX_SHARE).contains(&percent) => {
            session.context = ContextReading::Share { percent, at: now };
            session.context_reason = None;
            if let Some(reading) = session.reading.as_mut() {
                reading.context_deadline = None;
            }
        }
        Field::Value(_) | Field::UnknownForm => {
            session.context_reason = Some(NoReading::UnknownForm);
            if matches!(session.context, ContextReading::None { .. }) {
                session.context = ContextReading::None {
                    reason: NoReading::UnknownForm,
                };
            }
        }
    }
}
