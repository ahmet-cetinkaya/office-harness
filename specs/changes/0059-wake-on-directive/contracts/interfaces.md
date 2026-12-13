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
    Joined { cause: WakeCause, stage: WakeStage, person_joined: bool },
}

impl WakeBook {
    /// Waits while the agent's wake is settling, then starts or joins.
    pub async fn claim(&self, agent: AgentId, cause: WakeCause) -> Claim;
    /// Makes a wake on directive the person's wake (FR-001). Answers false
    /// when the wake is not a wake on directive, was already joined, or is
    /// settling.
    pub fn join_as_person(&self, agent: AgentId) -> bool;
    /// One step under the mutex: false when the person joined; otherwise
    /// marks the wake settling and answers true.
    pub fn begin_settle(&self, ticket: &WakeTicket) -> bool;
    /// The same mark, for the pre-start sweep that holds the queue lock.
    pub fn begin_settle_from_sweep(&self, agent: AgentId) -> bool;
    pub fn stage(&self, agent: AgentId) -> Option<WakeStage>;
    pub fn set_stage(&self, ticket: &WakeTicket, stage: WakeStage);
    /// True from the moment `join_as_person` succeeded.
    pub fn person_joined(&self, ticket: &WakeTicket) -> bool;
    /// Removes the entry of this ticket's generation only. Called after every
    /// withdrawal of FR-004 for that
    /// wake, so the delivery loop never sees the receiver without a wake and
    /// with entries that FR-004 still has to withdraw.
    pub fn finish(&self, ticket: WakeTicket);
}
```

A wake on directive is a wake whose cause is `Directive` or `Report` and that `join_as_person` has not changed. The map mutex is held only for reads and writes of the map; waiters await a `tokio::sync::Notify` of the entry. Each entry has a generation. `WakeTicket` is not `Clone` and is moved into the `watch` of its wake; dropping it without `finish` logs an error and removes the entry, so a panic in a wake task can never leave an agent with a wake that never ends.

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
```

`WaitCause` (0058) gets one variant, checked before every other cause of the head entry:

```rust
WaitCause::BeingWoken(WakeStage)  // maps to Readiness::Busy
```

`DirectiveTarget::wait_cause` answers it while `WakeBook::stage(target)` is `Some`, or with stage `GoingToSleep` while `SleepingAgents` holds the target. An asleep target with no wake answers `NotRunning("asleep")`, which maps to `Busy`, not `Gone` (D6).

`ScheduledOutcome` gets `WakeFailed(String)`: the run result `failed` with the wake's reason (MODIFIED 0025/FR-010). `SendDirectiveHandler::withdrawn_with(entry, reason, outcome)` passes it; `withdrawn` keeps sending `Withdrawn`.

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

An agent that reads only `delivery` and `position` sees the shape of today. The answer is the same when the entry joins a wake that runs or waits.

### 4.2 Refusal at sending

Error code `refused` (as `wire_code` maps the asleep refusal of today; the new error joins that arm), message from the new `HierarchyError::AsleepCannotContinue { name, reason }`:

`the agent is asleep and its session cannot be continued: <name> (<reason>)`

`<reason>` is the text of `continuation_of`, for example "the agent's command does not support continuing a session".

### 4.3 `wake.result` event

Two result names are added; every other field is as today.

| `result` | `is_final` | `reason` | When |
|---|---|---|---|
| `waking` | false | none | The wake on directive is claimed, and again when the person joins it (D9). |
| `not_continued` | true | the wake's reason | FR-004, for a wake on directive only. |
| `no_longer_asleep` | true | none | A wake on directive finds the receiver no longer asleep before its start (another route woke it, or it stopped). |

### 4.4 `wake.start` answer when it joins

`{"joined": true}`. The server then publishes the current stage of that wake as a `wake.result` (`waking` or `checking`), so the person sees it at once (FR-001 "SHALL show the person that wake's result").

### 4.5 Waiting list (0058 section 3)

New code `being_woken` with a field `stage` (`going_to_sleep`, `waking`, `checking`), first in the order of 0058 section 3, for the head entry only. Text: "the agent is being woken: going to sleep", "the agent is being woken: waking", "the agent is being woken: checking".

## 5. Action record texts

| Event | Record | Actor | Text |
|---|---|---|---|
| Wake on directive starts the CLI | receiver | sender | kind `wake`, reason "a directive from `<sender name>`" or "a report from `<sender name>`" |
| Wake on directive cancelled before the start (the runner sent no `agent.wake`) | receiver | sender | kind `wake`, reason "a directive from `<sender name>`; not continued: `<reason>`" |
| `wake_continue_only` refuses (no continuation any more) | receiver | sender | the same text, written by the agent module as the start's one entry |
| The person joins (Wake or answer) | receiver | person | kind `wake`, reason "joined the wake of a directive from `<sender name>`" (or "of a report from") |
| Refusal at sending | as 0002/FR-011 and 0015/FR-009 | sender | the text of 4.2 |
| Withdrawal by FR-004 | as `withdrawn` writes it today for each entry kind (sender and target for a directive, sender and parent for a report, schedule history for a scheduled directive) | the office | "the wake did not continue the session: `<reason>`", or the hold reason before the start, or "the wake ended on hold: `<reason>`" for a joined wake |

Each wake writes exactly one entry with the sender as actor: the `record_start` entry of the start (rows 1 and 3, a failed start included), or row 2 when no start was sent. The sender is the first one whose entry remains after the pre-start sweep. The runner writes row 2 and the person's join row itself.

## 6. Reasons of `not_continued`

| Case | Reason |
|---|---|
| No entry waits at the pre-start check | "no entry waits for the wake" |
| A hold covers the receiver at the pre-start check | the hold's reason |
| The continued session ends by itself in the check period | "the wake did not continue the session: " and the agent module's `refusal_reason` of that session |
| The continue does not start (spawn error, the sign-in refusal of 0019/FR-002 included, which answers Success with a `spawn-error:` exit result) | "the continue did not start: `<text>`" |
| The continue is refused by the agent module (no continuation any more) | the `continuation_of` text |

## 7. Desktop

- `D/modules/sleep/models/sleep.ts`: `WakeResultKind` adds `"waking"`, `"not_continued"`, and `"no_longer_asleep"`; texts "Waking" (exists), "Not continued: `<reason>`", and "This agent is no longer asleep" (exists as `NO_LONGER_ASLEEP_TEXT`).
- `D/modules/sleep/services/sleep-service.ts`: `wake` accepts the `joined` answer as a success.
- `D/modules/waiting/models/waiting-entry.ts` (0058): the `being_woken` code and its three texts.
