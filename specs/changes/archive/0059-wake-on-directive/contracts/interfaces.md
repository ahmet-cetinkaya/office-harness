# Interfaces: Wake an asleep agent on a directive or a report (0059)

The plan (`../PLAN.md`) names these shapes; the tasks build them. Names of symbols are the intended Rust and TypeScript names. Line numbers are not given because they drift.

## 1. Wake book (host, in memory)

`H/bridges/wake_book.rs`. One entry per agent while a wake of that agent runs or waits. It is the only place that decides whether a wake starts or joins one that exists (FR-001, SC-003).

```rust
pub enum WakeCause {
    Directive { sender: AgentId, sender_name: String },
    Report { sender: AgentId, sender_name: String },
    Person,              // wake.start
    Answer,              // 0055/FR-003; the person's wake
    Schedule(ScheduleId),
}

pub enum WakeStage { GoingToSleep, Waking, Checking }

pub enum Claim {
    /// The caller runs the wake and must call `finish` once.
    Started(WakeTicket),
    /// A wake of the agent runs or waits; the caller's entry joins it.
    Joined {
        cause: WakeCause,
        stage: WakeStage,
        person_joined: bool,
        /// True only for the `claim_for_person` call that made a wake on
        /// directive the person's (it records contracts section 5 row 4).
        joined_now: bool,
        ended: WakeEnded,
    },
}

/// Gives the final result of the joined wake once `finish` ran, or `None`
/// when the wake ended with no final result.
pub struct WakeEnded(tokio::sync::watch::Receiver<Option<Option<ResumeResult>>>);

impl WakeBook {
    /// Waits while the agent's wake is settling, then starts or joins, in one
    /// step under the mutex. Callers claim after their push (D2).
    pub async fn claim(&self, agent: AgentId, cause: WakeCause) -> Claim;
    /// For `Person` and `Answer`, in one step under the mutex: a wake on
    /// directive that is not settling and not yet joined becomes the person's
    /// (`Joined { person_joined: true, joined_now: true }`); a settling wake
    /// is awaited and the step runs again; no wake gives `Started`; any other
    /// wake gives `Joined { joined_now: false }`.
    pub async fn claim_for_person(&self, agent: AgentId, cause: WakeCause) -> Claim;
    /// At a fallback or hold point of a wake on directive, called inside the
    /// settle step (queue lock held): false when the person joined;
    /// otherwise marks the wake settling and answers true.
    pub fn begin_settle(&self, ticket: &WakeTicket) -> bool;
    /// Marks the wake settling whatever its cause, for a `Held` end or a
    /// session that did not start (D8). Always true.
    pub fn mark_settling(&self, ticket: &WakeTicket) -> bool;
    /// The pre-start sweep or a `DirectiveWake` settle step found a person
    /// entry: the wake becomes the person's. No later claim answers
    /// `joined_now` for it, so the runner writes row 4 itself.
    pub fn mark_person_joined(&self, ticket: &WakeTicket);
    pub fn stage(&self, agent: AgentId) -> Option<WakeStage>;
    pub fn set_stage(&self, ticket: &WakeTicket, stage: WakeStage);
    pub fn person_joined(&self, ticket: &WakeTicket) -> bool;
    /// Disarms the ticket's drop handler, then removes the entry of this
    /// ticket's generation only, sends `final_result` on `WakeEnded`, and
    /// notifies the waiters. Called after the settle step of D8 for that wake.
    pub fn finish(&self, ticket: WakeTicket, final_result: Option<ResumeResult>);
}
```

A wake on directive is a wake whose cause is `Directive` or `Report` and that is not person-joined. The map mutex is held only for reads and writes of the map and is the innermost lock: callers may hold the queue lock when they call `begin_settle`, `mark_settling`, `mark_person_joined`, or `stage`, and no code takes another lock while holding it. Waiters build and enable the entry's `tokio::sync::Notify` waiter before they release the mutex. Each entry has a generation. `WakeTicket` is not `Clone` and is moved into the `watch` of its wake; `ResumeContext::wake`, `wake_and_wait`, and `wake_with_result` give it back with a Failure answer. Dropping it without `finish` logs an error and removes the entry, so a panic in a wake task can never leave an agent with a wake that never ends; `finish` disarms that handler first, so it never runs inside `finish`.

## 2. Hierarchy ports (`HI/application/src/common/ports/directive_ports.rs`)

```rust
pub enum Receiving {
    Runs,
    /// Asleep or going to sleep, and its CLI can continue its last session.
    Wakes { going_to_sleep: bool },
    /// Asleep or going to sleep, and its CLI cannot continue (0001/FR-025).
    CannotContinue { reason: String },
    NotRunning,
}

pub trait DirectiveTarget {
    // existing methods stay
    fn receiving(&self, agent_id: AgentId) -> Result<Receiving, String>;
}

/// Implemented by the host (`DirectiveWakeBridge`). Called after the queue
/// lock is released, once per accepted entry for a `Wakes` receiver.
pub trait ReceiverWakes: Send + Sync {
    fn wake_for(&self, receiver: AgentId, cause: EntryWakeCause);
}

pub enum EntryWakeCause {
    Directive { sender: AgentId, entry: EntryId },
    Report { sender: AgentId, entry: EntryId },
}

/// Given by the host for one wake and called inside the queue lock; the
/// wake book's lock is the innermost lock.
pub trait WakeMarks {
    /// `begin_settle` or `mark_settling`; false: remove nothing.
    fn settle(&mut self) -> bool;
    /// A person entry waits at the sweep or at a `DirectiveWake` settle
    /// step: the wake becomes the person's.
    fn person_entry(&mut self);
    /// `WakeBook::finish` of this wake, run inside the queue-lock step of
    /// `finish_if_no_entries`.
    fn finish(&mut self);
}

/// Chosen by the kind of wake, not by how it ended.
pub enum SettleScope {
    /// A wake on directive that the person did not join (every
    /// `not_continued`, a sign-in refusal included). A waiting person entry
    /// makes the step call `person_entry` and remove nothing.
    DirectiveWake,
    /// The person's, an answer's, or a schedule's wake, or a joined wake on
    /// directive (`Held`, or a session that did not start): every entry of
    /// the wake.
    HeldWake,
}

pub enum WakeActor { Sender { id: AgentId, name: String, report: bool }, Schedule(ScheduleId), Person, Office }

pub enum SweepEnd {
    /// Start with this actor; `person_joined` when a person entry waits.
    GoOn { actor: WakeActor, person_joined: bool },
    /// Settled in the decision step (no entry, or a hold on the receiver).
    Settled { reason: String, row_two_actor: WakeActor },
}

impl SendDirectiveHandler {
    /// D7 step 1: under the queue lock, true while an entry of the wake of
    /// `receiver` waits; otherwise calls `marks.finish()` in the same step
    /// and answers false.
    pub fn finish_if_no_entries(&self, receiver: AgentId, marks: &mut dyn WakeMarks) -> bool;
    /// The actor of PLAN OD-15, for a wake whose sweep was skipped.
    pub fn wake_actor(&self, receiver: AgentId) -> WakeActor;
    /// D7 step 4; `hold` is the receiver's hold read before the last step.
    pub fn sweep_before_wake(&self, receiver: AgentId, hold: Option<String>, marks: &mut dyn WakeMarks) -> SweepEnd;
    /// D8: under the queue lock, the mark, then the snapshot of the entries
    /// of the wake (by scope) and their removal; outside it, `withdrawn_with`
    /// once per entry the removal found. False when the mark answered false.
    pub fn settle_wake(&self, receiver: AgentId, reason: &str, scope: SettleScope, marks: &mut dyn WakeMarks) -> bool;
}
```

`WaitCause` (0058) gets one variant, checked before every other cause of the head entry:

```rust
WaitCause::BeingWoken(WakeStage)  // maps to Readiness::Busy
```

`DirectiveTarget::wait_cause` answers it while `WakeBook::stage(target)` is `Some`, or with stage `GoingToSleep` while `SleepingAgents` holds the target. An asleep target with no wake answers 0058's `NotRunning { status_word: "asleep", drains: false }`, which maps to `Busy`, not `Gone` (D6).

`ScheduledOutcome` gets `WakeFailed(String)`: the run result `failed` with the wake's reason (MODIFIED 0025/FR-010). `SendDirectiveHandler::withdrawn_with(entry, reason, outcome)` passes it for a scheduled entry, sends an answer to 0055's `AnswerOutcomes::withdrawn(entry, reason)`, and records a directive and a report as `withdrawn` does; `withdrawn` keeps sending `Withdrawn`.

`queue_scheduled(.., joined: bool)` answers a new `ScheduledQueue::Asleep` for a `Wakes` target when `joined` is false (nothing is pushed), and `DirectiveOutcome::WaitingForWake { position }` when `joined` is true or when a `Runs` push finds the target asleep at the re-read (D5).

## 3. Agent module

`M/application/src/commands/resume_agent/resume_agent_handler.rs`:

```rust
/// 0059/FR-001: continues the last session or refuses; never a new session.
pub fn wake_continue_only(&self, agent_id: AgentId, detail: &str)
    -> Result<ResumeOutcome, ApplicationError>;   // Conflict with the reason of `continuation_of`

/// The check at sending (0059/FR-001). `going_to_sleep` skips the
/// "the session is still running" clause of `continuation_of` only.
pub fn can_continue_last(&self, agent_id: AgentId, going_to_sleep: bool)
    -> Result<(), String>;
```

`agent.wake` gets two optional fields that only the server sends (clients cannot send `agent.wake`, `connection.rs`): `continue_only: bool` and `detail: string`. With `continue_only`, the gateway calls `wake_continue_only`; the record entry of the start is `AgentAction::Wake` with `detail` as its reason.

## 4. Wire

### 4.1 Answer to the sender (agent call)

`DirectiveOutcome::WaitingForWake { position }` and the same through `ReportDelivery::Parent`:

```json
{"delivery": "waiting", "position": 2, "wake": "asleep_being_woken"}
{"receiver": "parent", "delivery": "waiting", "position": 1, "wake": "asleep_being_woken"}
```

An agent that reads only `delivery` and `position` sees the shape of today. The answer is the same when the entry joins a wake that waits for the CLI to continue. Once the continue has started, the receiver is running and the entry gets the ordinary answer of a running receiver, `delivery` and `position` only; it still waits behind the wake's result.

### 4.2 Refusal at sending

Error code `refused` (as `wire_code` maps the asleep refusal of today; the new error joins that arm), message from the new `HierarchyError::AsleepCannotContinue { name, reason }`:

`the agent is asleep and its session cannot be continued: <name> (<reason>)`

`<reason>` is the text of `continuation_of`, for example "the agent's command does not support continuing a session".

### 4.3 `wake.result` event

Two result names are added; every other field is as today.

| `result` | `is_final` | `reason` | When |
|---|---|---|---|
| `waking` | false | none | The wake on directive is claimed, and again when the person joins it (D9). |
| `not_continued` | true | the wake's reason | FR-004, for a wake on directive only, also when its first start fails (PLAN D4) and when the person joined it before that failed start. |
| `no_longer_asleep` | true | none | A wake on directive finds the receiver no longer asleep before its start (another route woke it, or it stopped). |

### 4.4 `wake.start` answer when it joins

`{"joined": true}`, only when `claim_for_person` answers `joined_now`: the press that makes a wake on directive the person's. The server then publishes the current stage of that wake as a `wake.result` (`waking` or `checking`), so the person sees it at once (FR-001 "SHALL show the person that wake's result"). Any other `Joined` answers a Conflict (PLAN OD-14, OD-17): "the agent is no longer asleep" once the stored status left `asleep`, and "the agent is already being woken" while the wake is in the stage `going_to_sleep` or `waking`.

### 4.5 Waiting list (0058 section 3)

New code `being_woken` with a field `stage` (`going_to_sleep`, `waking`, `checking`), first in the order of 0058 section 3, for the head entry only. Text: "the agent is being woken: going to sleep", "the agent is being woken: waking", "the agent is being woken: checking".

## 5. Action record texts

| Event | Record | Actor | Text |
|---|---|---|---|
| Wake on directive starts the CLI | receiver | the wake's actor (PLAN OD-15) | kind `wake`, reason "a directive from `<sender name>`" or "a report from `<sender name>`"; with a schedule or the person as actor, the text that wake writes today |
| Wake on directive cancelled before the start (the runner sent no `agent.wake`), or a start that failed with no entry from the agent module | receiver | the wake's actor, or the office for a cancel with no entry left (PLAN OD-15) | kind `wake`, reason "a directive from `<sender name>`; not continued: `<reason>`" ("a report from" for a report); with the office as actor, "a wake on directive; not continued: `<reason>`" |
| `wake_continue_only` refuses (no continuation any more) | receiver | the wake's actor (PLAN OD-15) | the text of row 1 followed by "; not continued: `<reason>`", written by the agent module as the start's one entry |
| The person joins (Wake or answer, `joined_now`) | receiver | person | kind `wake`, reason "joined the wake of a directive from `<sender name>`" (or "of a report from") |
| Refusal at sending | as 0002/FR-011 and 0015/FR-009 | sender | the text of 4.2 |
| Withdrawal by FR-004 | as `withdrawn` writes it today for each entry kind (sender and target for a directive, sender and parent for a report, schedule history for a scheduled directive) | the office; an answer through `AnswerOutcomes`, with the person as actor (0055/FR-007) | "the wake did not continue the session: `<reason>`", or the hold reason before the start, or "the wake ended on hold: `<reason>`" for a joined wake, or "the continue did not start: `<message>`" or "the wake did not start: `<message>`" for a first start that failed (PLAN D4) |

Each wake writes exactly one entry with the wake's actor: the `record_start` entry of the start (rows 1 and 3, a failed start included), or row 2 when no start was sent. The actor is the sender of the earliest entry that remains after the pre-start sweep and whose cause is a directive or a report; when none remains, the schedule of the earliest remaining scheduled directive (recorded as its own wake records it today), else the person (as the person's Wake records it today). Row 2 takes the same actor and detail (for a cancel and for a start that failed with no entry from the agent module); only a cancel with no entry left names the office (PLAN OD-15). The runner writes row 2; the caller whose `claim_for_person` answered `joined_now` writes the person's join row, and the runner writes it when its sweep or a `DirectiveWake` settle step made the wake the person's. A fallback after a join is recorded with the office as actor, as every fallback is today (PLAN OD-16).

## 6. Reasons of `not_continued`

| Case | Reason |
|---|---|
| No entry waits at the pre-start check | "no entry waits for the wake" |
| A hold covers the receiver at the pre-start check | the hold's reason |
| The continued session ends by itself in the check period | "the wake did not continue the session: " and the agent module's `refusal_reason` of that session |
| The continue does not start (spawn error, the sign-in refusal of 0019/FR-002 included, which answers Success with a `spawn-error:` exit result), or its first request fails while the agent stays asleep (PLAN D4) | "the continue did not start: `<text>`"; "the wake did not start: `<text>`" when the person joined the wake |
| The continue is refused by the agent module (no continuation any more) | the `continuation_of` text |

## 7. Desktop

- `D/modules/sleep/models/sleep.ts`: `WakeResultKind` adds `"waking"`, `"not_continued"`, and `"no_longer_asleep"`; texts "Waking" (exists), "Not continued: `<reason>`", and "This agent is no longer asleep" (exists as `NO_LONGER_ASLEEP_TEXT`).
- `D/modules/sleep/state/sleep-controller.ts`: `describeWakeFailure` shows "This agent is already being woken" for the Conflict with the fixed words "the agent is already being woken" (PLAN OD-17) and "This agent is no longer asleep" for every other Conflict, so a second press while the agent is asleep no longer shows the false text.
- `D/modules/sleep/services/sleep-service.ts`: `wake` accepts the `joined` answer as a success.
- `D/modules/waiting/models/waiting-entry.ts` (0058): the `being_woken` code and its three texts.
- `D/modules/needs-you/models/needs-you.ts` (0055): `answer.wake_result` is read with `readWakeResult`, so it also shows `waking` and `no_longer_asleep` (an answer's wake is the person's and ends `not_continued` only when it joined a wake on directive whose first start failed, PLAN D4).
