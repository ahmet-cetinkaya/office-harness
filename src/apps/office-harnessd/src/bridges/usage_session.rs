// SPDX-License-Identifier: AGPL-3.0-or-later

//! The state of one running session in the usage worker: its ids, its
//! reading state, its read schedule, and its context share. Only the worker
//! touches it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use kernel::{AgentId, Timestamp};
use usage_application::common::interfaces::{ContextReading, ReadingState, SessionUsage};
use usage_application::common::models::PlanId;
use usage_domain::{NoReading, PlanKey};
use usage_infrastructure::record_reader::{CallChange, RecordReadState, SessionRecords};

/// A session takes at most this many CLI session ids (a later new id is not
/// read and the session shows `record_check_failed`).
pub(super) const MAX_CLI_SESSION_IDS: usize = 32;

/// The configuration folder of a `claude` session as its plan key names it,
/// and the folder it runs in, which names the CLI's project folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaudeFolders {
    pub plan_folder: PathBuf,
    pub working_folder: PathBuf,
}

/// Which running sessions carry each CLI session id. An id of two running
/// sessions is read for neither.
#[derive(Debug, Default)]
pub(super) struct IdRegistry {
    carriers: HashMap<String, Vec<String>>,
}

impl IdRegistry {
    pub(super) fn carry(&mut self, cli_session_id: &str, session_id: &str) {
        self.carriers
            .entry(cli_session_id.to_owned())
            .or_default()
            .push(session_id.to_owned());
    }

    /// Frees the id of an ended session and returns the sessions that are
    /// alone with an id they shared.
    pub(super) fn release(&mut self, session_id: &str, ids: &[String]) -> Vec<String> {
        let mut now_alone = Vec::new();
        for id in ids {
            let Some(carriers) = self.carriers.get_mut(id) else {
                continue;
            };
            carriers.retain(|carrier| carrier != session_id);
            match carriers.as_slice() {
                [] => {
                    self.carriers.remove(id);
                }
                [alone] => now_alone.push(alone.clone()),
                _ => {}
            }
        }
        now_alone
    }

    pub(super) fn is_shared(&self, cli_session_id: &str) -> bool {
        self.carriers
            .get(cli_session_id)
            .is_some_and(|carriers| carriers.len() > 1)
    }

    /// The other sessions that carry the id.
    pub(super) fn carriers_of(&self, cli_session_id: &str) -> Vec<String> {
        self.carriers
            .get(cli_session_id)
            .cloned()
            .unwrap_or_default()
    }
}

/// When a session's reads run: at most one per interval, one waiting at a
/// time, and the later of the trailing requests kept.
#[derive(Debug)]
pub(super) struct ReadGate {
    interval: Duration,
    last_read: Option<Instant>,
    due: Option<Instant>,
    follow_up: Option<Instant>,
}

impl ReadGate {
    pub(super) fn new(interval: Duration) -> Self {
        Self {
            interval,
            last_read: None,
            due: None,
            follow_up: None,
        }
    }

    /// A request while a read waits joins it.
    pub(super) fn request(&mut self, now: Instant) {
        if self.due.is_some() {
            return;
        }
        self.due = Some(match self.last_read {
            Some(last) if now < last + self.interval => last + self.interval,
            _ => now,
        });
    }

    /// One more request at `at`; a later call replaces an earlier one.
    pub(super) fn ask_follow_up(&mut self, at: Instant) {
        self.follow_up = Some(at);
    }

    /// True when a read is to run now; it counts as run.
    pub(super) fn take_due(&mut self, now: Instant) -> bool {
        if self.follow_up.is_some_and(|at| at <= now) {
            self.follow_up = None;
            self.request(now);
        }
        if self.due.is_some_and(|due| due <= now) {
            self.due = None;
            self.last_read = Some(now);
            return true;
        }
        false
    }

    pub(super) fn next_deadline(&self) -> Option<Instant> {
        [self.due, self.follow_up].into_iter().flatten().min()
    }
}

/// What a session with a source reads from.
#[derive(Debug)]
pub(super) struct Reading {
    pub(super) folders: ClaudeFolders,
    pub(super) records: SessionRecords,
    /// The ids the main reports carried, in the order they came.
    pub(super) ids: Vec<String>,
    pub(super) id_states: HashMap<String, RecordReadState>,
    pub(super) over_limit: bool,
    pub(super) gate: ReadGate,
    /// A reason that the plan of the status line named at the start; the
    /// context share keeps it for the life of the session.
    pub(super) fixed_context_reason: Option<NoReading>,
    pub(super) context_deadline: Option<Instant>,
    pub(super) stop_seen: bool,
}

impl Reading {
    pub(super) fn new(
        folders: ClaudeFolders,
        fixed_context_reason: Option<NoReading>,
        interval: Duration,
    ) -> Self {
        Self {
            folders,
            records: SessionRecords::new(),
            ids: Vec::new(),
            id_states: HashMap::new(),
            over_limit: false,
            gate: ReadGate::new(interval),
            fixed_context_reason,
            context_deadline: None,
            stop_seen: false,
        }
    }

    /// The state of the whole session from its ids. A forged or over-limit
    /// id fails the check; otherwise the worst id wins, and an id that is
    /// not found yet only counts when no other id was read.
    pub(super) fn derive_state(&self, registry: &IdRegistry) -> ReadingState {
        if self.over_limit || self.ids.iter().any(|id| registry.is_shared(id)) {
            return ReadingState::Stale {
                reason: NoReading::RecordCheckFailed,
            };
        }
        self.ids
            .iter()
            .filter_map(|id| self.id_states.get(id))
            .copied()
            .max_by_key(|state| rank(*state))
            .map_or(
                ReadingState::Stale {
                    reason: NoReading::NotYet,
                },
                |state| match state {
                    RecordReadState::Counting => ReadingState::Counting,
                    RecordReadState::Stale(reason) => ReadingState::Stale { reason },
                },
            )
    }
}

/// The badness of one id's state; the highest rank shows.
const fn rank(state: RecordReadState) -> u8 {
    match state {
        RecordReadState::Stale(NoReading::NotYet) => 0,
        RecordReadState::Counting => 1,
        RecordReadState::Stale(NoReading::UnknownForm) => 2,
        RecordReadState::Stale(NoReading::RecordUnreadable) => 3,
        RecordReadState::Stale(_) => 4,
    }
}

/// The worse of two chain states; `None` says nothing new.
pub(super) fn worse(
    first: Option<RecordReadState>,
    second: Option<RecordReadState>,
) -> Option<RecordReadState> {
    match (first, second) {
        (Some(a), Some(b)) => Some(if rank(b) > rank(a) { b } else { a }),
        (one, other) => one.or(other),
    }
}

/// One running session.
#[derive(Debug)]
pub(super) struct Session {
    pub(super) id: String,
    pub(super) agent_id: AgentId,
    pub(super) plan: Option<PlanKey>,
    pub(super) plan_id: Option<PlanId>,
    pub(super) started_at: Timestamp,
    pub(super) counted: i64,
    pub(super) cache_read: i64,
    pub(super) state: ReadingState,
    pub(super) read_at: Option<Timestamp>,
    pub(super) had_reading: bool,
    pub(super) context: ContextReading,
    pub(super) context_reason: Option<NoReading>,
    pub(super) reading: Option<Reading>,
    /// The calls the store did not take yet; the next write applies them.
    pub(super) pending: Vec<CallChange>,
    /// False when the store refused the start, so the session has no row.
    pub(super) has_row: bool,
}

impl Session {
    pub(super) fn usage(&self) -> SessionUsage {
        SessionUsage {
            agent_id: self.agent_id,
            session_id: self.id.clone(),
            plan: self.plan.clone(),
            started_at: self.started_at,
            counted: u64::try_from(self.counted).unwrap_or(0),
            cache_read: u64::try_from(self.cache_read).unwrap_or(0),
            state: self.state,
            read_at: self.read_at,
            context: self.context,
            context_reason: self.context_reason,
        }
    }

    /// The reason of a session with a source that never read anything, for
    /// its row at the end.
    pub(super) fn unread_reason(&self) -> Option<NoReading> {
        if self.had_reading || self.reading.is_none() {
            return None;
        }
        match self.state {
            ReadingState::Stale { reason } => Some(reason),
            ReadingState::Counting | ReadingState::NoSource { .. } => None,
        }
    }
}
