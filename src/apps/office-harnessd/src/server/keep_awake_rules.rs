// SPDX-License-Identifier: AGPL-3.0-or-later

//! The rule of the keep-awake loop (0088 FR-002 to FR-005): for one CEO with
//! the switch on, what the loop does on this tick. It is pure, so every case
//! of the spec is a unit test; the loop only gathers the input and acts.

use std::time::Duration;

use agent_domain::enums::AgentStatus;
use agent_domain::value_objects::{KeepAwakeRow, SessionId};
use kernel::Timestamp;

/// The short runs in a row after which the office stops trying (A3).
pub(super) const MAX_SHORT_RUNS: u8 = 3;

/// How the loop starts the CEO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StartKind {
    /// The resume path of 0013: continue the last session, else a new one.
    Continue,
    /// The wake path of 0018 for an asleep CEO.
    Wake,
}

/// Why the loop starts the CEO, as the record names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum StartReason {
    #[default]
    ServerStart,
    EndedByItself,
}

impl StartReason {
    pub(super) const fn detail(self) -> &'static str {
        match self {
            Self::ServerStart => "kept awake: server start",
            Self::EndedByItself => "kept awake: the CLI ended by itself",
        }
    }
}

/// The keep-awake state that the window shows (FR-005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StateKind {
    Awake,
    Starting,
    RetryWait,
    StoppedByPerson,
    Held,
    OfficeHeld,
    GaveUp,
    MayStillRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct KeepAwakeState {
    pub(super) kind: StateKind,
    pub(super) short_runs: u8,
    pub(super) next_start_at: Option<Timestamp>,
    pub(super) hold_reason: Option<String>,
}

/// The hold that covers the CEO now, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum HoldCover {
    Office {
        reason: Option<String>,
    },
    Agent {
        reason: Option<String>,
        is_by_office: bool,
    },
}

/// What the loop read for one CEO on this tick.
#[derive(Debug, Clone)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the independent facts of one tick"
)]
pub(super) struct Input {
    pub(super) status: AgentStatus,
    /// The switch of the CEO.
    pub(super) keep_awake: bool,
    pub(super) is_archived: bool,
    pub(super) hold: Option<HoldCover>,
    pub(super) row: KeepAwakeRow,
    /// The first tick after the sweep: the start pass of FR-002.
    pub(super) is_start_pass: bool,
    /// The newest session of the CEO, whoever started it.
    pub(super) latest_session: Option<SessionId>,
    pub(super) latest_session_started_at: Option<Timestamp>,
    /// When the last session ended; for an end by a server stop.
    pub(super) last_end_at: Option<Timestamp>,
    /// The leftover mark of 0013/FR-008 on the last session.
    pub(super) may_still_run: bool,
    pub(super) now: Timestamp,
}

/// What the loop keeps between ticks for one CEO. It is dropped with the
/// server, so a waiting start is dropped too (the edge case of DV-3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent marks of one CEO"
)]
pub(super) struct Memory {
    pub(super) last_status: Option<AgentStatus>,
    /// The newest session that the loop has accounted for.
    pub(super) session: Option<SessionId>,
    /// The loop saw the switch off: a switch that turns on now starts the CEO
    /// (FR-002).
    pub(super) switch_was_off: bool,
    /// An agent hold covered the CEO after the office gave up: only the
    /// release of that hold restarts the count, so a failed hold write is no
    /// release.
    pub(super) saw_give_up_hold: bool,
    /// The time of a keep-awake start that has not reached a running status.
    pub(super) pending_since: Option<Timestamp>,
    /// Whether the running session is one the loop started.
    pub(super) is_own_run: bool,
    pub(super) next_start_at: Option<Timestamp>,
    pub(super) next_reason: StartReason,
    /// The start pass found a process that may still run: the CEO waits for
    /// the person, and the person was told once.
    pub(super) waits_for_person: bool,
}

impl Memory {
    /// The memory of a CEO that the loop meets for the first time. A CEO that
    /// was made, started, and ended since the last round was `stopped` before
    /// its start, so its end counts (FR-003). Every other one keeps an empty
    /// memory: a restore or a new role is no end.
    pub(super) fn of_first_meeting(input: &Input, last_round_at: Option<Timestamp>) -> Self {
        let is_started_since_last_round = last_round_at.is_some_and(|last_round_at| {
            input
                .latest_session_started_at
                .is_some_and(|started_at| started_at >= last_round_at)
        });
        Self {
            last_status: is_started_since_last_round.then_some(AgentStatus::Stopped),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Timing {
    /// The waits after 0, 1, and 2 short runs in a row.
    pub(super) waits: [Duration; 3],
    pub(super) healthy_run: Duration,
    /// The check period of 0013: a start that has not run by then failed.
    pub(super) check_period: Duration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    Nothing,
    Start {
        kind: StartKind,
        reason: StartReason,
    },
    /// Hold the CEO with the reason of the 3 short runs and tell the person.
    GiveUp,
    /// Tell the person once that a process of the last session may still run.
    WarnLeftover,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Outcome {
    pub(super) action: Action,
    /// `None` for an archived CEO: it shows no keep-awake state.
    pub(super) state: Option<KeepAwakeState>,
    pub(super) row: KeepAwakeRow,
    pub(super) memory: Memory,
}

pub(super) const GAVE_UP_REASON: &str = "kept awake: stopped trying after 3 short runs";

/// How many check periods after a keep-awake start the office treats a new
/// session or an end as part of that start: the fallback of 0013 starts a
/// second session inside the first one.
const OWN_START_CHECK_PERIODS: u32 = 2;

/// Decides one tick for one CEO. A CEO with the switch off, or archived,
/// shows no state and starts nothing; its memory still records that the loop
/// saw it, so a later switch change starts it and a restore does not.
pub(super) fn decide(input: &Input, memory: &Memory, timing: &Timing) -> Outcome {
    let seen = Memory {
        last_status: Some(input.status),
        session: input.latest_session,
        switch_was_off: !input.keep_awake,
        ..Memory::default()
    };
    if !input.keep_awake || input.is_archived {
        return quiet(None, input.row, seen);
    }
    if input.status == AgentStatus::Stopped {
        let state = state_of(StateKind::StoppedByPerson, &input.row, None, None);
        // A session that is new while the CEO still reads `stopped` started
        // between the two reads, so the next tick must still find it new.
        let seen = Memory {
            session: memory.session,
            ..seen
        };
        return quiet(Some(state), input.row, seen);
    }
    let (row, memory) = restarted_by_someone_else(input, memory, timing);
    let (row, memory) = released(input, row, memory);
    if row.gave_up {
        let state = given_up_state(input, &row);
        let saw_give_up_hold = memory.saw_give_up_hold || is_held_by_agent_hold(input);
        let seen = Memory {
            saw_give_up_hold,
            ..seen
        };
        return quiet(Some(state), row, seen);
    }
    if input.status.is_running() {
        return running(input, &memory, row, timing);
    }
    not_running(input, &memory, row, timing)
}

fn is_held_by_agent_hold(input: &Input) -> bool {
    matches!(input.hold, Some(HoldCover::Agent { .. }))
}

/// A start of the person or of a schedule that the loop did not ask for
/// starts the count again (FR-003): a running status after a status that was
/// not running, or a session that the loop does not know. The session shows a
/// start that failed within one tick, when the status reads `exited` both
/// before and after.
fn restarted_by_someone_else(
    input: &Input,
    memory: &Memory,
    timing: &Timing,
) -> (KeepAwakeRow, Memory) {
    if !is_started_by_someone_else(input, memory, timing) {
        return (input.row, memory.clone());
    }
    let memory = Memory {
        last_status: memory.last_status,
        session: memory.session,
        ..Memory::default()
    };
    (KeepAwakeRow::default(), memory)
}

fn is_started_by_someone_else(input: &Input, memory: &Memory, timing: &Timing) -> bool {
    let Some(last_status) = memory.last_status else {
        return false;
    };
    if input.is_start_pass
        || memory.pending_since.is_some()
        || is_in_own_start(&input.row, input.now, timing)
    {
        return false;
    }
    let is_new_session = memory.session != input.latest_session;
    let is_running_again = input.status.is_running() && !last_status.is_running();
    is_new_session || is_running_again
}

/// The office's own start is still in its check period, with the fallback.
fn is_in_own_start(row: &KeepAwakeRow, now: Timestamp, timing: &Timing) -> bool {
    row.is_in_flight
        && row.last_start_at.is_some_and(|started| {
            elapsed(started, now) < timing.check_period * OWN_START_CHECK_PERIODS
        })
}

/// A release of the hold after the third short run starts the count again
/// and keeps the CEO awake again (FR-003). The person's switch-on with no hold
/// is a release too (FR-002): a switch that was off drops the memory of the
/// hold.
fn released(input: &Input, row: KeepAwakeRow, memory: Memory) -> (KeepAwakeRow, Memory) {
    let is_still_held = is_held_by_agent_hold(input);
    let is_person_release = memory.saw_give_up_hold || memory.switch_was_off;
    if !row.gave_up || is_still_held || !is_person_release {
        return (row, memory);
    }
    let memory = Memory {
        next_start_at: Some(input.now),
        next_reason: StartReason::EndedByItself,
        ..memory
    };
    (KeepAwakeRow::default(), memory)
}

fn running(input: &Input, memory: &Memory, mut row: KeepAwakeRow, timing: &Timing) -> Outcome {
    let is_own_run = memory.pending_since.is_some() || memory.is_own_run;
    let ran_long = row
        .last_start_at
        .is_some_and(|started| elapsed(started, input.now) >= timing.healthy_run);
    if is_own_run && ran_long {
        row.short_runs = 0;
    }
    let kind = if input.status == AgentStatus::Starting {
        StateKind::Starting
    } else {
        StateKind::Awake
    };
    let memory = Memory {
        last_status: Some(input.status),
        session: input.latest_session,
        is_own_run,
        ..Memory::default()
    };
    quiet(Some(state_of(kind, &row, None, None)), row, memory)
}

fn not_running(input: &Input, memory: &Memory, mut row: KeepAwakeRow, timing: &Timing) -> Outcome {
    let mut next = Memory {
        last_status: Some(input.status),
        session: input.latest_session,
        switch_was_off: false,
        ..memory.clone()
    };
    // The resume hold of 0013/FR-005 held the CEO after a keep-awake start:
    // the office stops trying, and that hold already told the person.
    let is_held_by_office = matches!(
        input.hold,
        Some(HoldCover::Agent {
            is_by_office: true,
            ..
        })
    );
    if is_held_by_office && (memory.pending_since.is_some() || memory.is_own_run) {
        return give_up(input, row, &next);
    }
    if let Some(since) = memory.pending_since
        && elapsed(since, input.now) < timing.check_period
    {
        return quiet(
            Some(state_of(StateKind::Starting, &row, None, None)),
            row,
            next,
        );
    }
    if input.is_start_pass {
        return start_pass(input, row, next, timing);
    }
    if next.waits_for_person {
        let state = state_of(StateKind::MayStillRun, &row, None, None);
        return quiet(Some(state), row, next);
    }
    if memory.is_own_run
        && is_ended_by_itself(input.status)
        && is_in_own_start(&row, input.now, timing)
    {
        // The fallback of 0013 may start a new session; the end counts later.
        let state = state_of(StateKind::Starting, &row, None, None);
        return quiet(Some(state), row, memory.clone());
    }
    if memory.switch_was_off {
        // The switch turned on: FR-002 starts the CEO within 10 seconds.
        next.next_start_at = Some(input.now);
        next.next_reason = StartReason::ServerStart;
    } else if has_ended(input, memory) {
        let is_short = memory.pending_since.is_some()
            || (memory.is_own_run && ran_short(&row, input.now, timing));
        row.short_runs = if is_short { row.short_runs + 1 } else { 0 };
        row.is_in_flight = false;
        if row.short_runs >= MAX_SHORT_RUNS {
            return give_up(input, row, &next);
        }
        next.pending_since = None;
        next.is_own_run = false;
        next.next_start_at = Some(after(input.now, timing.waits[usize::from(row.short_runs)]));
        next.next_reason = StartReason::EndedByItself;
    }
    start_when_due(input, row, next)
}

fn is_ended_by_itself(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Exited | AgentStatus::Failed)
}

/// A start that never reached a running status, a running status that went
/// away, or an `exited` or `failed` session that the loop has not accounted
/// for. The statuses `interrupted` and `asleep` are never an end: a server
/// stop sets the first before the loop stops, and the start pass of the next
/// server start counts that end from the record; a sleep is no end by itself.
/// A CEO that the loop never saw has no session to compare with, unless its
/// session started since the last round (`Memory::of_first_meeting`).
fn has_ended(input: &Input, memory: &Memory) -> bool {
    if memory.pending_since.is_some() {
        return true;
    }
    if matches!(input.status, AgentStatus::Interrupted | AgentStatus::Asleep) {
        return false;
    }
    let Some(last_status) = memory.last_status else {
        return false;
    };
    let is_uncounted_session =
        is_ended_by_itself(input.status) && memory.session != input.latest_session;
    last_status.is_running() || is_uncounted_session
}

/// The start pass of FR-002, once after the sweep. An end that the loop did
/// not count before the server stopped counts here, from the end of the
/// last session and the time of the keep-awake start (A3).
fn start_pass(input: &Input, mut row: KeepAwakeRow, mut next: Memory, timing: &Timing) -> Outcome {
    let has_ended = input.status == AgentStatus::Interrupted || is_ended_by_itself(input.status);
    if has_ended && row.is_in_flight {
        let ended_at = input.last_end_at.unwrap_or(input.now);
        row.short_runs = if ran_short(&row, ended_at, timing) {
            row.short_runs + 1
        } else {
            0
        };
        row.is_in_flight = false;
        if row.short_runs >= MAX_SHORT_RUNS {
            return give_up(input, row, &next);
        }
    }
    if input.status == AgentStatus::Interrupted && input.may_still_run {
        next.waits_for_person = true;
        let state = state_of(StateKind::MayStillRun, &row, None, None);
        return outcome(Action::WarnLeftover, Some(state), row, next);
    }
    next.next_start_at = Some(input.now);
    next.next_reason = StartReason::ServerStart;
    start_when_due(input, row, next)
}

fn start_when_due(input: &Input, mut row: KeepAwakeRow, mut next: Memory) -> Outcome {
    if let Some(cover) = &input.hold {
        let (kind, reason) = match cover {
            HoldCover::Office { reason } => (StateKind::OfficeHeld, reason),
            HoldCover::Agent { reason, .. } => (StateKind::Held, reason),
        };
        let state = state_of(kind, &row, None, reason.clone());
        return quiet(Some(state), row, next);
    }
    let Some(due) = next.next_start_at else {
        return quiet(
            Some(state_of(StateKind::Awake, &row, None, None)),
            row,
            next,
        );
    };
    if due > input.now {
        let state = state_of(StateKind::RetryWait, &row, Some(due), None);
        return quiet(Some(state), row, next);
    }
    let kind = if input.status == AgentStatus::Asleep {
        StartKind::Wake
    } else {
        StartKind::Continue
    };
    let reason = next.next_reason;
    row.last_start_at = Some(input.now);
    row.is_in_flight = true;
    next.pending_since = Some(input.now);
    next.next_start_at = None;
    let state = state_of(StateKind::Starting, &row, None, None);
    outcome(Action::Start { kind, reason }, Some(state), row, next)
}

fn give_up(input: &Input, mut row: KeepAwakeRow, next: &Memory) -> Outcome {
    row.gave_up = true;
    row.is_in_flight = false;
    let memory = Memory {
        last_status: next.last_status,
        session: next.session,
        ..Memory::default()
    };
    let state = given_up_state(input, &row);
    outcome(Action::GiveUp, Some(state), row, memory)
}

/// The resume hold can end the tries before the third short run; the CEO then
/// shows that hold with its reason and no count that never happened (FR-005).
fn given_up_state(input: &Input, row: &KeepAwakeRow) -> KeepAwakeState {
    match &input.hold {
        Some(HoldCover::Agent { reason, .. }) if row.short_runs < MAX_SHORT_RUNS => {
            state_of(StateKind::Held, row, None, reason.clone())
        }
        _ => state_of(StateKind::GaveUp, row, None, None),
    }
}

fn ran_short(row: &KeepAwakeRow, ended_at: Timestamp, timing: &Timing) -> bool {
    row.last_start_at
        .is_some_and(|started| elapsed(started, ended_at) < timing.healthy_run)
}

fn elapsed(from: Timestamp, to: Timestamp) -> Duration {
    let millis = to.as_unix_millis().saturating_sub(from.as_unix_millis());
    Duration::from_millis(u64::try_from(millis).unwrap_or(0))
}

fn after(from: Timestamp, wait: Duration) -> Timestamp {
    let wait = i64::try_from(wait.as_millis()).unwrap_or(i64::MAX);
    Timestamp::from_unix_millis(from.as_unix_millis().saturating_add(wait))
}

fn state_of(
    kind: StateKind,
    row: &KeepAwakeRow,
    next_start_at: Option<Timestamp>,
    hold_reason: Option<String>,
) -> KeepAwakeState {
    KeepAwakeState {
        kind,
        short_runs: row.short_runs,
        next_start_at,
        hold_reason,
    }
}

fn quiet(state: Option<KeepAwakeState>, row: KeepAwakeRow, memory: Memory) -> Outcome {
    outcome(Action::Nothing, state, row, memory)
}

fn outcome(
    action: Action,
    state: Option<KeepAwakeState>,
    row: KeepAwakeRow,
    memory: Memory,
) -> Outcome {
    Outcome {
        action,
        state,
        row,
        memory,
    }
}

#[cfg(test)]
#[path = "keep_awake_rules.tests.rs"]
mod tests;
