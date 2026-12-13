// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage service (0054 D10): the per-session reading state, the registry
//! of CLI session ids, and one worker thread that reads conversation records
//! and writes the usage tables in queue order.
//!
//! Lock rule: every input is a channel send and takes no lock of the service.
//! The worker alone writes the usage tables. Readers see a snapshot behind a
//! short read lock that is never held across a database call, a read, or a
//! listener. The worker never takes the status order.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

use agent_application::common::interfaces::{AgentDeleteObserver, AgentStore, Clock};
use jiff::tz::TimeZone;
use kernel::{AgentId, Timestamp};
use usage_application::common::errors::UsageApplicationError;
use usage_application::common::interfaces::{
    AgentNames, SessionUsage, StatusLineData, UsageListener, UsageReadings, UsageStore,
};
use usage_application::common::models::ReasonRecord;
use usage_domain::{NoReading, PlanKey};
use usage_infrastructure::record_reader::{RecordRead, RecordRequest, SessionRecords};

use super::usage_snapshot::{SharedSnapshot, Snapshot};
use super::usage_worker::Worker;
use crate::server::{HookEventKind, HookReport, StatusLineSink};

pub use super::usage_session::ClaudeFolders;

/// How often one session is read at most.
const READ_INTERVAL: Duration = Duration::from_secs(1);
/// The second read after a `Stop`, so a final entry written after the hook
/// still counts.
const STOP_FOLLOW_UP: Duration = Duration::from_secs(2);
/// How long after the first `Stop` the office waits for a context share.
const CONTEXT_WAIT: Duration = Duration::from_secs(5);
/// At most one `usage.changed` per agent in this time.
const EVENT_INTERVAL: Duration = Duration::from_secs(1);

/// The waits of the worker. Tests shorten them.
#[derive(Debug, Clone, Copy)]
pub struct UsageTiming {
    pub read_interval: Duration,
    pub stop_follow_up: Duration,
    pub context_wait: Duration,
    pub event_interval: Duration,
}

impl Default for UsageTiming {
    fn default() -> Self {
        Self {
            read_interval: READ_INTERVAL,
            stop_follow_up: STOP_FOLLOW_UP,
            context_wait: CONTEXT_WAIT,
            event_interval: EVENT_INTERVAL,
        }
    }
}

/// What a started session is for the usage service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsageKind {
    /// A `claude` session with the office settings file: its record is read.
    /// `context_reason` is what the status line plan named, if anything.
    Counted {
        folders: ClaudeFolders,
        context_reason: Option<NoReading>,
    },
    /// A session with no source of readings. A `claude` session still has a
    /// plan (`folders`); another CLI has none.
    NoSource {
        folders: Option<ClaudeFolders>,
        reason: ReasonRecord,
    },
}

/// A session that started, with the time of its `activate`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageSessionStart {
    pub session_id: String,
    pub agent_id: AgentId,
    pub started_at: Timestamp,
    pub kind: UsageKind,
}

/// How the worker asks a report to be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReadAsk {
    /// `Stop`: a read at once and one more a little later.
    Stop,
    /// `StopFailure`, `PostCompact`: one read.
    Now,
    /// Only the id is taken.
    IdOnly,
}

/// The work of the worker, in the order it was sent.
pub(super) enum Input {
    Start(UsageSessionStart),
    End {
        agent_id: AgentId,
        at: Timestamp,
    },
    Report {
        session_id: String,
        agent_id: AgentId,
        ask: ReadAsk,
        cli_session_id: Option<String>,
    },
    StatusLine {
        session_id: String,
        agent_id: AgentId,
        data: StatusLineData,
    },
    AgentDeleted {
        agent_id: AgentId,
        name: String,
    },
    Retention,
    /// Ends the worker after the work queued before it.
    Stop,
    #[cfg(test)]
    Flush(Sender<()>),
}

/// Reads one record of a session. The file reader is the only one outside
/// tests.
pub trait RecordReads: Send + Sync {
    fn read(&self, records: &mut SessionRecords, request: &RecordRequest<'_>) -> RecordRead;
}

struct FileRecordReads;

impl RecordReads for FileRecordReads {
    fn read(&self, records: &mut SessionRecords, request: &RecordRequest<'_>) -> RecordRead {
        records.read(request)
    }
}

pub type ZoneSource = Arc<dyn Fn() -> TimeZone + Send + Sync>;
pub type AgentCallback = Arc<dyn Fn(AgentId) + Send + Sync>;
pub type FailureCallback = Arc<dyn Fn(&str) + Send + Sync>;

/// What the service is built from.
pub struct UsageServiceParts {
    pub store: Arc<dyn UsageStore>,
    pub clock: Arc<dyn Clock>,
    /// The system time zone as it is when a call is read (D9).
    pub zone: ZoneSource,
    pub timing: UsageTiming,
    pub reader: Arc<dyn RecordReads>,
    /// Publishes `usage.changed` for the agent; the worker throttles it.
    pub publish_changed: AgentCallback,
    /// Told of a store failure, with a message that holds no record content.
    pub report_failure: FailureCallback,
}

impl UsageServiceParts {
    /// The parts of the running server: the file reader, the system time
    /// zone, and the real waits.
    #[must_use]
    pub fn new(
        store: Arc<dyn UsageStore>,
        clock: Arc<dyn Clock>,
        publish_changed: AgentCallback,
        report_failure: FailureCallback,
    ) -> Self {
        Self {
            store,
            clock,
            zone: Arc::new(TimeZone::system),
            timing: UsageTiming::default(),
            reader: Arc::new(FileRecordReads),
            publish_changed,
            report_failure,
        }
    }
}

type Listeners = Arc<Mutex<Vec<Arc<dyn UsageListener>>>>;

struct Shared {
    inputs: Sender<Input>,
    snapshot: SharedSnapshot,
    listeners: Listeners,
    clock: Arc<dyn Clock>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

/// The handle of the usage service. Clones share one worker; the worker ends
/// at `stop` or when the last clone is dropped.
#[derive(Clone)]
pub struct UsageService {
    shared: Arc<Shared>,
}

impl UsageService {
    /// Loads the plans of the existing agents and starts the worker thread.
    #[must_use]
    pub fn start(parts: UsageServiceParts) -> Self {
        let (inputs, queue) = channel();
        let plans = parts.store.agent_plans().unwrap_or_else(|error| {
            (parts.report_failure)(&format!("the usage plans cannot be read: {error}"));
            Vec::new()
        });
        let snapshot = SharedSnapshot::default();
        *snapshot.write() = Snapshot::with_agent_plans(plans);
        let listeners = Listeners::default();
        let clock = Arc::clone(&parts.clock);
        let report_failure = Arc::clone(&parts.report_failure);
        let worker = Worker::new(parts, snapshot.clone(), Arc::clone(&listeners));
        let spawned = std::thread::Builder::new()
            .name("usage-worker".to_owned())
            .spawn(move || worker.run(&queue));
        let worker = spawned
            .inspect_err(|error| {
                report_failure(&format!("the usage worker cannot start: {error}"));
            })
            .ok();
        Self {
            shared: Arc::new(Shared {
                inputs,
                snapshot,
                listeners,
                clock,
                worker: Mutex::new(worker),
            }),
        }
    }

    /// A service over an empty in-memory store, for the tests of the
    /// bridges that only need something to tell.
    #[cfg(test)]
    pub(crate) fn for_tests() -> Self {
        let connection = rusqlite::Connection::open_in_memory().expect("open");
        for script in usage_infrastructure::persistence::SCRIPTS {
            connection.execute_batch(script).expect("migrate");
        }
        Self::start(UsageServiceParts::new(
            Arc::new(usage_infrastructure::persistence::UsageRepository::new(
                Arc::new(Mutex::new(connection)),
            )),
            Arc::new(super::SystemClock),
            Arc::new(|_| {}),
            Arc::new(|_| {}),
        ))
    }

    /// A session started and its spawn succeeded. It first ends the agent's
    /// earlier usage session at `started_at`.
    pub fn session_started(&self, start: UsageSessionStart) {
        self.send(Input::Start(start));
    }

    /// The agent's session ended at `at`: one last read, then the session is
    /// dropped.
    pub fn session_ended(&self, agent_id: AgentId, at: Timestamp) {
        self.send(Input::End { agent_id, at });
    }

    /// A report of a main session. Helper reports and reports that neither
    /// carry an id nor ask for a read are dropped here.
    pub fn report(&self, report: &HookReport) {
        if report.from_helper {
            return;
        }
        let ask = match report.kind {
            HookEventKind::TurnStopped => ReadAsk::Stop,
            HookEventKind::TurnFailed | HookEventKind::CompactionEnded => ReadAsk::Now,
            _ => ReadAsk::IdOnly,
        };
        if ask == ReadAsk::IdOnly && report.cli_session_id.is_none() {
            return;
        }
        self.send(Input::Report {
            session_id: report.session.clone(),
            agent_id: report.agent_id,
            ask,
            cli_session_id: report.cli_session_id.clone(),
        });
    }

    /// The agent was deleted; the worker keeps its last name and drops its
    /// plan row after every start queued before this call.
    pub fn agent_deleted(&self, agent_id: AgentId, name: String) {
        self.send(Input::AgentDeleted { agent_id, name });
    }

    /// Queues one retention run behind the work already queued.
    pub fn retention_tick(&self) {
        self.send(Input::Retention);
    }

    /// The configuration folders of the plans the office knows, so the
    /// status line plan refuses their sign-in files too (D6).
    #[must_use]
    pub fn known_plan_folders(&self) -> Vec<std::path::PathBuf> {
        self.shared.snapshot.read().known_folders()
    }

    /// Lets the worker finish the work queued before the call, then waits
    /// until it has ended. The server stops it, so no usage write reaches the
    /// database after the server stopped; later inputs are dropped.
    pub fn stop(&self) {
        self.send(Input::Stop);
        let worker = self
            .shared
            .worker
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(worker) = worker {
            // A worker that panicked was reported by the panic hook and has
            // nothing left to write.
            let _ = worker.join();
        }
    }

    fn send(&self, input: Input) {
        // A closed queue means that the server is stopping.
        let _ = self.shared.inputs.send(input);
    }

    /// Returns when the worker has handled everything queued before the call.
    #[cfg(test)]
    pub(crate) fn flush(&self) {
        let (done, wait) = channel();
        self.send(Input::Flush(done));
        wait.recv_timeout(Duration::from_secs(10)).expect("flushed");
    }
}

impl StatusLineSink for UsageService {
    fn accept(&self, session: &str, agent_id: AgentId, data: StatusLineData) {
        self.send(Input::StatusLine {
            session_id: session.to_owned(),
            agent_id,
            data,
        });
    }
}

impl UsageReadings for UsageService {
    fn session_usage(&self, agent_id: AgentId) -> Option<SessionUsage> {
        self.shared.snapshot.read().session_usage(agent_id)
    }

    fn counted_since(&self, agent_id: AgentId, since: Timestamp) -> Result<u64, NoReading> {
        let now = self.shared.clock.now();
        self.shared
            .snapshot
            .read()
            .counted_since(agent_id, since, now)
    }

    fn session_plans(&self) -> Vec<(AgentId, PlanKey)> {
        self.shared.snapshot.read().session_plans()
    }

    fn agent_plans(&self) -> Vec<(AgentId, PlanKey)> {
        self.shared.snapshot.read().agent_plans()
    }

    fn subscribe(&self, listener: Arc<dyn UsageListener>) {
        self.shared
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(listener);
    }
}

impl AgentDeleteObserver for UsageService {
    fn agent_deleted(&self, agent_id: AgentId, name: &str) {
        UsageService::agent_deleted(self, agent_id, name.to_owned());
    }
}

/// The current names of the agents, from the agent store.
pub struct StoreAgentNames {
    agents: Arc<dyn AgentStore>,
}

impl StoreAgentNames {
    #[must_use]
    pub fn new(agents: Arc<dyn AgentStore>) -> Self {
        Self { agents }
    }
}

impl AgentNames for StoreAgentNames {
    fn name_of(&self, agent_id: AgentId) -> Result<Option<String>, UsageApplicationError> {
        let agent = self
            .agents
            .find(agent_id)
            .map_err(|error| UsageApplicationError::Storage {
                message: format!("the agents cannot be read: {error}"),
                is_disk_failure: false,
            })?;
        Ok(agent.map(|agent| agent.name.as_str().to_owned()))
    }
}

#[cfg(test)]
#[path = "usage_service.tests.rs"]
mod tests;
