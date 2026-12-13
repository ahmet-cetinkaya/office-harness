---
status: draft
spec: specs/changes/0059-wake-on-directive/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Wake an asleep agent on a directive or a report (0059)

## Summary

A directive or a report to an asleep agent, or to one that is going to sleep, is no longer refused. The office puts the entry in the receiver's queue, answers the sender with its place and that the receiver is being woken, and wakes the receiver by continuing its last session. One in-memory wake book holds at most one wake per agent: a second entry, a schedule run, the person's Wake, or an answer joins the wake that runs or waits. While a wake runs, the queue types nothing and the head entry shows "the agent is being woken: `<stage>`". A wake on directive never falls back to a new session and never sets a hold: when the continue fails, the office shows `not continued`, withdraws every waiting entry once with the wake's reason, and adds no notification of its own. A receiver whose CLI cannot continue its last session is refused at sending, as today.

**What you get:**

- A wake book in the host that every wake path (directive, report, person, answer, schedule) claims or joins, so an agent has one wake at a time.
- A continue-only wake in the agent module, and a check at sending that names why a session cannot be continued.
- The accept path for asleep and going-to-sleep receivers in the directive and report handlers, with a new sender answer field and one new refusal.
- An asleep target whose queue holds entries no longer drains; the entries wait, count their 10 minutes from the accept, and leave only by FR-004 or 0012/FR-005.
- The wake result `not_continued`, the wait reason `being_woken`, the schedule run result `failed` with the wake's reason for a run that joined a failed wake, and the person's join of a wake on directive.
- Desktop texts for the new wake results and the wait reason.

**Why this approach:** the wake (`ResumeContext::wake`, its watch, the sign-in check), the queue, the delivery conditions, the waiting list, and the records already exist. The new code is the wake book, one flow of the watch without fallback and hold, and the accept branch. No storage changes: the wake book is memory only, and the kept entries of 0063 need no new field.

**What it will not do:** the spec's Out of scope list. No fallback for a wake on directive, no wake at a server start, no "Wake all", no wake for agent requests other than a directive and a report to a parent.

**Shape of the work:** 10 tasks, one PR (`feat/0059-wake-on-directive`), one commit per task. **Effort:** L. T2, T4, and T5 get an independent review of their diff (wake book races, lock order, record counts).

**Start gate:** implementation starts only after 0052, 0058, 0063, and 0055 are merged to `main` (spec Context: 0058 and 0055 ship before this change; 0055 builds on 0063). The 0052 amendment that A6 needs is in the 0052 code at `3665413` ("only a run that started a new session holds a task", SPEC Deviations of 0052); T7 proves it with US1 scenario 6.

## Goal

Every FR, SC, and PB of `specs/changes/0059-wake-on-directive/SPEC.md`, the MODIFIED and REMOVED entries included, proven by unit, host, and e2e tests and by a hands-on run in a scratch office, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `M/` = `src/modules/agent`, `HI/` = `src/modules/hierarchy`, `S/` = `src/modules/schedule`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-13 at base `c39ec45`, with 0052 at `c27247a` on `feat/0052-task-sessions` (task commits up to `3665413`), the 0058 plan at `ea5dc61`, the 0055 plan at `58ea70e`, and the 0063 plan as drafted on `spec/0063-waiting-directives-restart` after `2b553da`. Line numbers drift; tasks name the symbol.

- **Refusal today.** `HI/application/src/commands/send_directive/send_directive_handler.rs`: `handle` runs `admitted` (tree snapshot, `check_descendant`, `validate_directive_text`, then `targets.is_running(target)`, refused through `not_running_error`, then `waiting_count >= QUEUE_LIMIT`), then `reserve_slot` (holds and rate limit), then `accept` (types at once when the queue is empty and `readiness == Ready`, else pushes). `not_running_error` gives `HierarchyError::Asleep { name }` ("the agent is not running, it is asleep: `<name>`") when `targets.is_asleep`. Reports: `send_report/send_report_handler.rs` `handle` (`report_receiver`, `validate_report_text`, `send_to_parent`, `check_running` with the same helper), then `SendDirectiveHandler::send_report` (room, holds, readiness). `DirectiveOutcome { Submitted, Waiting { position }, Unsubmitted }`; `H/server/agent_call.rs` `delivery_json` and `report_answer`.
- **Going to sleep** is not a status: `H/bridges/idle_sleep_gate.rs` `SleepingAgents` (a set from the office's last check until the CLI has ended), set by `GateScope` in `M/application/src/commands/sleep_agent/sleep_agent_handler.rs`. `H/bridges/directive_bridges.rs`: `is_running` is `status.is_running() && !sleeping.contains`, `is_asleep` is `status == Asleep || sleeping.contains`. The gate's condition (d) refuses sleep while `waiting_count > 0` (`check_input_line`).
- **Drain of an asleep target.** `readiness_of_target` answers `Gone` for every status that is not running, `asleep` included; `deliver_next` then drains the queue with the asleep reason. `after_failed_start` retries a `Gone` only when the target is not asleep.
- **Wake.** Clients send `wake.start` (`H/server/resume_requests.rs` `wake`), never `agent.wake` (`H/server/connection.rs` `WAKE_THROUGH_WATCH`). `H/server/resume_run.rs`: `ResumeContext::wake(agent, actor)` sends `agent.wake` through the agent gateway under `ActorScope` (with the schedule label for a schedule), spawns `watch(Flow::Wake, ..)`; `watch` publishes `checking`, waits one check period (`RESUME_CHECK_PERIOD` 20 s), on an end by itself calls `fall_back` (a new session as the office) and then `hold` (`hold_by_office`, `resume_hold` notification); `wake_and_wait` waits for the final `wake.result` (two check periods plus 10 s). `ResumeResult { Checking, Continued, NewSession, Held, Skipped }`, `WakeResult { Continued, NewSession, Held, Refused, Unfinished }`. `agent.wake` is an ordered request (status order) and a starting request (sign-in check ahead, `agent_requests.rs` `check_sign_in_ahead`, refused while stopping). The agent module: `resume_agent_handler.rs` `wake` (Conflict "the agent is no longer asleep"), `continue_or_start_new` (`continuation_of` or `start_new_session`), `launch_and_record(agent, kind, action, detail)`, `AgentAction::Wake`. Two wakes at once start the agent once (`HT/idle_sleep.rs` `two_wakes_at_once_start_the_agent_once`) because the second sees a status that is not asleep.
- **Continue check.** `M/application/src/common/continuation.rs` `continuation_of(session, adapter, origin)`: `supports_continue`, "the session is still running", "the session never started", other origin, no CLI session id.
- **Schedule wake.** `H/bridges/schedule_run_job.rs` `walk_agent` (polls `GOING_TO_SLEEP_POLL` 250 ms up to `GOING_TO_SLEEP_LIMIT` 600 s), `target_state`, `wake_then_queue` (`wake_and_wait` as the schedule, then `queue`), `queue_if_running`, `Ended::failed`.
- **Notifications.** `H/bridges/notification_bridge.rs` `notification_event` notifies on every `exited` and `failed` status; `record_resume_hold` writes the hold notification from `hold_bridges.rs`.
- **Temps.** `H/server/temp_run.rs` ends an asleep temp at its idle limit (`judge_quiet`); `H/bridges/temp_endings.rs` refuses `agent.wake` for an ending temp with "the temp is ending". No wake code is specific to temps.
- **0058 (plan `ea5dc61`).** `WaitCause` and `DirectiveTarget::wait_cause` with `readiness` derived from it; `EntryId`, `typing`, `take_head_untyped`, `withdraw_by_person`, the waiting list and `directive.waiting.changed` from a 500 ms digest pass; `D/modules/waiting/`.
- **0063 (plan draft).** `KeptEntryStore` written under the queue lock; `close` no longer drains; kept entries load paused (`count_from = None`) and count on at `runs_again`; `keeps_entries` for `interrupted` targets and the bulk resume guard (`Flow::Wake` adds nothing to the guard); `deliver_next` "false and runs false: as today" drains.
- **0055 (plan `58ea70e`).** `H/bridges/answer_wake.rs` wakes as `Actor::User` after the model of `wake_then_queue`; the answer entry has `awaiting_wake` in memory; at server start a kept answer of an asleep agent is withdrawn.
- **Rules.** `scripts/check-boundaries.sh` (modules meet only through host ports), clippy `-D warnings`, `cargo fmt`, public text has no internal names, archived specs are not edited, heavy builds run one at a time, host tests use a scratch data folder, new text columns are classified in `HT/agent_secrets_redaction.rs` (none here).
- **Design artifacts.** `contracts/interfaces.md` (wake book, ports, agent module calls, wire, records, reasons, desktop). No table, so no data-model.md; no new external fact, so no research.md.

## Decisions

- **D1 Start.** Rebase on `main` after 0052, 0058, 0063, and 0055 are merged. Before T1, re-read the symbols in Context and the shapes that 0058 (`WaitCause`, `withdrawn`, `take_head_untyped`), 0063 (`deliver_next` keep branch, `count_from`, `runs_again`, `close`), and 0055 (`answer_wake.rs`, `awaiting_wake`, the start step for kept answers) gave the code. If they differ from what T3, T4, and T5 assume, amend the task text in this plan before code.
- **D2 Wake book (FR-001, SC-003, Key entities "Wake").** `H/bridges/wake_book.rs`, contracts section 1: a `std::sync::Mutex<HashMap<AgentId, WakeState>>` held only for map reads and writes, plus one `tokio::sync::Notify` per entry for waiters, shared by every wake path. `claim` is async and answers `Started` or `Joined` atomically, so two senders, a schedule run, and the person can never start two wakes. The mutex is a leaf lock: no code takes the status order or the connection while it holds it, and the only lock taken before it is the queue lock in the one step of D8 (queue lock, then book mutex; never the reverse). Each entry carries a generation; `finish` removes only the entry of its own ticket's generation. A wake in its settling step (D8) is not joinable: `claim` awaits the entry's `Notify` until `finish`, and after `SETTLE_WAIT` = 5 s logs and waits again; it never starts a second wake while one is in the book. The book is memory only: a server end loses it, and the edge rows on a server end need nothing more (the receiver is `interrupted` or still `asleep` at the next start; PB-1).
- **D3 Continue-only wake (FR-001, A1, A2).** The agent module gets `wake_continue_only(agent, detail)` and `can_continue_last(agent, going_to_sleep)` (contracts section 3). `agent.wake` with `continue_only` uses them; the start is recorded once as `AgentAction::Wake` with the detail as its reason. It never calls `start_new_session`, so a wake on directive never starts a new session even when the continuation vanished after the check at sending. `wake_continue_only` records its own refusals as that one wake entry (a vanished continuation included, Conflict with the `continuation_of` text, detail "`<cause>`; not continued: `<reason>`"), because `launch_and_record` already writes `record_start` for a failed start (`action_journal.rs` `record_start`). The sign-in check ahead and the stopping refusal apply unchanged, because the request kind stays `agent.wake`. A sign-in refusal (0019/FR-002) is no refusal response: `fail_never_started` answers Success with a `spawn-error:` exit result and status `failed`, so the watch sees `did_not_start` (contracts section 6 merges the two rows).
- **D4 Watch without fallback, and the ticket owner (FR-003, FR-004, MODIFIED 0018/FR-008, PB-1, A7).** `Flow` gets `DirectiveWake`, which publishes `wake.result` like `Flow::Wake`. `ResumeContext::wake` takes `Option<WakeTicket>` and moves it into `watch`, so every wake (person, answer, schedule, directive) keeps its book entry through the check period: `watch` sets stage `Checking`, and at its end calls settle (D8) for `Held`, `NotContinued`, or a session that did not start, and `finish` for every other end. At each point where `Flow::Wake` would fall back or hold, a `DirectiveWake` calls `WakeBook::begin_settle(&ticket)`, which in one step under the book mutex answers false when the person joined, and otherwise marks the wake settling (so `join_as_person` answers false from then on). False: it goes on as `Flow::Wake` (fallback once, then hold; FR-001). True: it publishes `ResumeResult::NotContinued { reason }` and settles, with no `fall_back`, no `hold`, and no notification. The reason uses the agent module's `refusal_reason` text of the continued session ("the wake did not continue the session: `<refusal_reason>`"), not `hold_reason`, which speaks of a new session. `ResumeContext::wake_directive` awaits `watch` inline and returns its final `ResumeResult`, so a wake on directive has no `Unfinished` path and does not depend on the event bus. `WakeResult` gets `NotContinued(String)`. `ResumeResult` gets `Waking` (not final), `NotContinued` (final), and `NoLongerAsleep` (final), contracts section 4.3.
- **D5 Accept (FR-001, FR-002, MODIFIED 0018/FR-005, 0015/FR-005, 0012/PB-1).** `DirectiveTarget::receiving` replaces the `is_running` check at its place in `admitted` and `check_running`, so the check order and every other refusal stay as they are (PB-2):
  - `Runs`: as today.
  - `Wakes`: the entry goes through room, holds, and rate limit as today, and is then pushed without the `claim_empty` and type-at-once step of `accept`, so nothing is typed into a CLI that is ending; the answer is `DirectiveOutcome::WaitingForWake { position }` (contracts 4.1). After the queue lock is released, the handler calls `ReceiverWakes::wake_for(receiver, cause)` with the entry's `EntryId`. Task directives (0052) take the same path; the task steps run only after the wake, because the head is not claimed while the wake runs. `queue_scheduled` (a schedule run) uses `receiving` too: `Wakes` pushes without typing and calls no `wake_for`, because the schedule run job owns its claim (D9).
  - `Runs` and the sleep step: a sleep can begin between `receiving` and the push. After a `Runs` push, the handler re-reads `is_asleep` and calls `wake_for` when it is true; and the sleep step re-checks condition (d) of 0018/FR-002 after `GateScope::begin` and gives up the sleep when entries wait. Together they close the window in which an entry would wait for no wake (MODIFIED 0018/FR-005, SC-007).
  - `CannotContinue { reason }`: refused with `HierarchyError::AsleepCannotContinue` (contracts 4.2), recorded as 0002/FR-011 and 0015/FR-009 record a refusal, nothing starts. For a receiver that is going to sleep only the CLI's `supports_continue` and the stored session id are checked (its session still runs); a later failure of the continue is a `not_continued` of FR-002 and FR-004 (OD-4).
  - `NotRunning`: refused as not running, as today (PB-3).
  The bridge computes `receiving` from the stored status, `SleepingAgents`, and the agent module's `can_continue_last` through a host port, so the hierarchy module depends on no other module.
- **D6 Queue while asleep or waking (FR-003, MODIFIED 0018/FR-005).** `WaitCause::BeingWoken(stage)` comes first for the head entry while the wake book has a wake of the target, or while `SleepingAgents` holds the target (stage `GoingToSleep`; the stored status still reads `waiting_for_input` during the grace period of the stop, and `readiness_of_target` ignores the set today); it maps to `Busy`, so nothing is claimed, typed, or drained (an `exited` or `failed` status during the check period included). An asleep target with no wake answers `NotRunning("asleep")`, which now maps to `Busy`, not `Gone`: its entries stay in place and leave only by FR-004, by the 10 minutes of 0012/FR-005 (counted from the accept by the existing `claim_head` expiry), or by another condition of 0012/FR-005. With 0063, a kept entry of an asleep target is not paused: at the first delivery round after the load, `deliver_next` calls the count-on step that 0063 calls `runs_again` for an asleep target too, so the count goes on from the time already counted (spec edge row on a server end before the wake). `after_failed_start` is unchanged. No wait reason changes after the wake result is final: the 0058 reasons apply again.
- **D7 Directive wake runner (FR-001, FR-002, FR-004).** `H/bridges/directive_wake.rs` implements `ReceiverWakes`. `wake_for` spawns one task on the server's tokio handle and returns at once (the handler runs in `spawn_blocking`). The task:
  1. `claim(receiver, Directive or Report)`. `Joined`: nothing more (the entry is already in the queue; the running wake settles it). `Started`: under the queue lock, check that the claiming entry (by `EntryId`) still waits; if not (a settle or a person withdrawal took it between the push and the claim), `finish` with no record and no event.
  2. Going to sleep: stage `GoingToSleep`; poll `SleepingAgents` every 250 ms, up to the schedule's `GOING_TO_SLEEP_LIMIT` (both constants move to one shared place). If the receiver did not become `asleep` (it runs, or the limit passed): `finish` and return; the entries wait under the delivery conditions (FR-002). A receiver that became `stopped` or was deleted: `finish`; 0012/FR-005 withdraws (edge rows).
  3. Read the status. Not `asleep`, or the agent is missing: `finish`, no record, no `waking` event. `asleep`: stage `Waking`; publish `wake.result` `waking`.
  4. Unless `person_joined`: the pre-start sweep, `SendDirectiveHandler::sweep_before_wake(receiver, book)`: each entry through `recheck` (tree, schedule owner, and holds of the sender and the receiver), each refused one removed by id under the queue lock (with 0063's store write) and recorded through `withdrawn` only when the removal found it. Then, in the same queue-lock step, when no entry is left or a hold covers the receiver, it calls `begin_settle` (queue lock, then book mutex), so an entry pushed after that step meets a settling wake and its claim waits for a new wake (D2), and an entry pushed before it is seen here. When `begin_settle` answers true: withdraw the rest (D8) with the receiver's hold reason or "no entry waits for the wake", publish `not_continued`, record the wake entry of contracts section 5 row 2, `finish`, and leave the receiver `asleep`. The wake's actor and detail come from the first entry that remains after the sweep, so a held sender is never the actor.
  5. Start: `ResumeContext::wake_directive(receiver, ticket, sender, detail, continue_only)` with `Actor::Agent(sender)`, `continue_only = !person_joined`, and `Flow::DirectiveWake` (D4). The answer:
     - Success: the watch runs inline and owns the ticket from here (D4).
     - `Stopping`: `finish` only, no record, no event; 0063 keeps the entries.
     - Conflict "the temp is ending" (`temp_endings.rs`), or a status that is not `asleep` (another route woke it, `stopped`, `exited`, missing): `finish` and publish the final `no_longer_asleep`; the delivery loop then types or withdraws the entries as for any target (0012/FR-005).
     - Conflict from `wake_continue_only` with status `asleep`: `begin_settle`. True: settle with `not_continued` and the `continuation_of` text (the agent module already recorded the wake entry, D3). False (the person joined meanwhile): start once more with `continue_only = false`, and go on.
  6. The final `ResumeResult` of the inline watch: `Continued` or `NewSession`: `finish` (by `watch`), and the entries are typed under the delivery conditions (after a new session of a joined person's wake they wait with `pending_office_text`, FR-003 edge row). `NotContinued`, `Held`, or a session that did not start: settled by `watch`.
  The agent gateway applies no agent-made guard to `agent.wake`, so the wake takes no rate slot and is checked by no hold at that point (PB-2, A4); the holds were checked at sending and in step 4. Row 2 of contracts section 5 is written only when the runner sent no `agent.wake` (step 4).
- **D8 Settle (FR-004).** One function, used by every wake that has waiting entries (directive wakes, and every wake that entries joined), always after the book entry is marked settling (`begin_settle`, or the step-4 mark): `SendDirectiveHandler::withdraw_for_wake(receiver, reason)` removes every entry of the receiver's queue by id under the queue lock, with 0063's store write in the same step (nothing is being typed while the wake runs, D6), and calls a new `withdrawn_with(entry, reason, outcome)` once per entry that the removal found, so each kind is recorded where its rules record a withdrawal and never again under another condition (a person withdrawal of 0058 that removed the entry first leaves nothing to record); a scheduled entry passes `ScheduledOutcome::WakeFailed(reason)` instead of the `Withdrawn` that `withdrawn` sends today, because `ScheduleBridge::settled` takes the waiting run only once; then `finish`. The person's wake, a schedule's wake, and an answer's wake settle only for `Held` and a session that did not start (FR-004 clause 3), with "the wake ended on hold: `<reason>`" or the wake's reason. No settle path calls `hold_by_office` or the notification bridge; the person gets only the notification that 0003/FR-006 (or 0019/FR-005) writes for the end of the CLI (SC-004, A7).
- **D9 Joins (FR-001, PB-4, PB-7, MODIFIED 0025/FR-010).**
  - Person's Wake: `ResumeGateway::wake` first calls `join_as_person`, which answers false once the wake is settling (D4). Joined: record the person's wake entry (contracts section 5 row 3), answer `{"joined": true}`, publish the current stage. The runner sees `person_joined` at its next decision point: before step 4 it skips the sweep; before step 5 it starts with `continue_only = false`, so the normal wake (with its new-session start when no continuation exists) runs; after the start, `begin_settle` answers false and `watch` goes on as `Flow::Wake`. Not joined: `claim(Person)`; `Joined` (a person, answer, or schedule wake runs) gives the same answer; `Started` passes the ticket to `ResumeContext::wake`, whose `watch` owns it (D4).
  - Answer (0055/FR-003): `answer_wake.rs` uses the same `join_as_person` then `claim(Answer)`; joined or not, it then follows the final result of the wake that runs. Its `awaiting_wake` flag is replaced by `WaitCause::BeingWoken` (one source for "waits for a wake"), so the 0055 delivery guard reads the wake book.
  - Schedule: `wake_then_queue` calls `claim(Schedule)`. `Started`: the ticket goes to `wake_and_wait`, whose `watch` owns it (D4), and the run goes on as today. `Joined`: no wake; `queue` at once (through `queue_scheduled`, which accepts a `Wakes` target, D5), so the run result is `waiting` with the place, then `submitted`, `unsubmitted`, or `failed` with the wake's reason through `WakeFailed`; `walk_agent` treats a target that has a wake as `Asleep` for this choice, also while it is going to sleep.
- **D10 Records (FR-001, Key entities "Action record entry").** As contracts section 5. The sender is the actor of the wake entry through `ActorScope::enter(Actor::Agent(sender))` in `ResumeContext::ask`; the detail passes through `agent.wake` `detail`. Withdrawals use the existing `withdrawn` and `record_failure` paths, with the office as actor, as every withdrawal of 0012/FR-005 today.
- **D11 Answers to agents (FR-001, PB-9).** `delivery_json` adds `"wake": "asleep_being_woken"` for `WaitingForWake`; `report_answer` keeps `receiver: parent` (contracts 4.1). Agents get no later event.
- **D12 No migration.** No table and no column. The wake book and the stage are memory only; 0063 keeps the entries as they are, and a kept entry needs no "waits for a wake" field because D6 derives it from the book.
- **D13 Constitution check.** Module boundaries hold: the accept branch, the wait cause, the sweep, and the withdraw live in the hierarchy module behind `DirectiveTarget` and `ReceiverWakes`; the continue-only wake and the continue check in the agent module; the wake book, the runner, and the joins in the host. No new dependency. Public text has no internal names. `docs/ARCHITECTURE.md` gets the wake book (T10).
- **D14 Deviation to record at ship.** The spec's Deviations get one line at T10 only if the hands-on run or T7 shows a different behavior than the spec; none is planned.
- **D15 Delivery and commits.** One PR, `per-task` commits: approval of this plan authorizes one local signed commit per task on `feat/0059-wake-on-directive`, nothing more; push and PR need their own go-ahead. Split point if the owner wants two PRs: T1 to T7 (server) and T8 to T10 (desktop, e2e, docs).

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | One wake book in the host for every wake path, memory only. | FR-001 needs one wake per agent across five causes; the status order alone refuses a second wake instead of joining it. A server end ends every wake anyway (PB-1). |
| OD-2 | The wake on directive is recorded once: by the start of the CLI (`record_start` with a detail, refusals of `wake_continue_only` included), or by the runner only when it sent no `agent.wake` (cancelled before the start). | One entry per wake in every path (SC-003); `record_start` already writes an entry for a failed start. |
| OD-3 | When the person joins before the start, the start is the normal wake (continue, else a new session), still with the sender as the actor of the start entry, plus one person entry. | FR-001 gives the joined wake the rights of the person's wake, which starts a new session when no continuation exists. |
| OD-4 | For a receiver that is going to sleep, the check at sending looks only at the CLI's continue support and the stored session id; a later failure is a `not_continued`. | Its session still runs, so `continuation_of` would always refuse it. |
| OD-5 | An asleep target's entries no longer drain; they wait for a wake or their 10 minutes. | MODIFIED 0018/FR-005 and the edge row on a server end before the wake; nothing else could wake them later. |
| OD-6 | The sender's answer keeps `delivery: waiting` and adds `wake: asleep_being_woken`. | Agents that read today's shape keep working; the new field says the receiver is asleep and is being woken. |
| OD-7 | A claim that meets a settling wake waits for its `finish`, then starts a new wake; it never starts a second wake while one is in the book. | An entry that comes after the withdrawal must not wait for a wake that already ended, and must not make two wakes. |
| OD-8 | The `waking` stage is published as a non-final `wake.result`, also for the person's join. | 0018/FR-008 lists `waking`; the person did not press anything, so the desktop has no local "Waking" for a wake on directive. |
| OD-9 | 0055's `awaiting_wake` is replaced by the wake book's stage and the going-to-sleep set (D6). | One source for "waits for a wake"; an answer that joins a wake on directive then needs no second flag. |
| OD-11 | A wake that finds the receiver no longer asleep (another route woke it, or it stopped) ends with the final result `no_longer_asleep` and no record. | 0018/FR-008 lists "no longer asleep"; the desktop must not show "Waking" with no end. |
| OD-12 | The sleep step re-checks condition (d) after it marks the agent as going to sleep and gives up the sleep when entries wait. | Closes the window between the accept check and the sleep start without a change of 0018/FR-002's conditions; it is the last check of that requirement. |
| OD-10 | One PR, per-task commits. | Same shape as 0052, 0055, and 0058; the T7 and T8 split point exists if wanted. |

## Scope

In: D1 to D15, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to the delivery conditions, the cap of 20, the report share, the 10-minute limit, or 0018/FR-002; any wake at a server start.

## Tasks

### T1 Continue-only wake and continue check (D3, contracts section 3)

Files: `M/application/src/commands/resume_agent/resume_agent_handler.rs` (`wake_continue_only`, `can_continue_last`), `M/application/src/common/continuation.rs` (a form that skips the still-running clause for a going-to-sleep receiver), `M/presentation/src/contracts/agent_requests.rs` (`agent.wake` allows `continue_only` and `detail`), `M/presentation/src/handlers/agent_handlers.rs` (dispatch to `wake_continue_only`), and the fakes.
Tests: a continuable asleep agent continues and records one `Wake` entry with the detail; no continuation gives Conflict with the `continuation_of` text, starts nothing, and records exactly one `Wake` entry with "; not continued: `<reason>`"; a failed start records exactly one entry; a CLI without continue support, a session that never started, another origin, and a missing CLI session id each give their text from `can_continue_last`; `going_to_sleep = true` passes a running session with an id and refuses a CLI without continue support; the normal `wake` is unchanged (existing tests).
Depends on: start gate.
Done when: `cargo test -p agent-application -p agent-presentation -p office-harnessd`, `cargo check --workspace`, and `scripts/check-boundaries.sh` pass.

### T2 Wake book and the watch without fallback (D2, D4, contracts sections 1 and 4.3)

Files: `H/bridges/wake_book.rs`, `H/server/resume_run.rs` (`Flow::DirectiveWake`, `ResumeResult::Waking`, `NotContinued`, and `NoLongerAsleep`, `WakeResult::NotContinued`, `final_wake_result`, `wake` and `wake_and_wait` take `Option<WakeTicket>`, `watch` owns the ticket and calls settle or `finish`, `begin_settle` at the fallback and hold points, `wake_directive` awaiting `watch` inline, the `refusal_reason` text for `not_continued`), `H/bootstrap` wiring. Settle is a callback that T4 fills; T2 tests it with a fake.
Tests: 50 tasks claim one agent, exactly one `Started`; a claim during settling waits for `finish` and then starts, also after the 5 s log; `finish` with an old generation removes nothing; a dropped ticket frees the agent and logs; `join_as_person` is true once for a directive wake, false for a person, schedule, or answer wake, and false once `begin_settle` answered true; `begin_settle` after a join answers false; a `DirectiveWake` whose continue ends by itself publishes `not_continued`, calls no `fall_back` and no `hold`, and calls settle once; the same with the person joined before the end falls back once and holds as `Flow::Wake` does; a person's wake keeps its book entry through the check period and calls settle on `Held`; a lagged event bus does not end `wake_directive` early; `final_wake_result` reads `not_continued`; every existing resume and wake test passes unchanged.
Depends on: T1 (the `continue_only` field).
Done when: `cargo test -p office-harnessd` and `cargo check --workspace` pass.

### T3 Accept, wait cause, sweep, and withdraw in the hierarchy module (D5, D6, D8, contracts section 2)

Files: `directive_ports.rs` (`Receiving`, `DirectiveTarget::receiving`, `ReceiverWakes`, `EntryWakeCause`, `WaitCause::BeingWoken`, `ScheduledOutcome::WakeFailed`), `HI/domain` `HierarchyError::AsleepCannotContinue`, `send_directive_handler.rs` (`admitted`, `accept`, `send_report`, `queue_scheduled`, `DirectiveOutcome::WaitingForWake`, the re-read after a `Runs` push, `sweep_before_wake` with its one-step settling mark, `withdraw_for_wake`, `withdrawn_with`, the `Gone` drain no longer for an asleep target, the count-on step of 0063 for an asleep target), `send_report_handler.rs` (`check_running`), `task_steps.rs` (no claim while waking, through the wait cause), the test builders and fakes, and a stub `receiving` in the host bridge so the workspace builds before T4.
Tests: an asleep continuable target accepts a directive, a task directive, and a report, answers `WaitingForWake` with the place, calls `wake_for` once per entry with its `EntryId` after the lock, and types nothing; a going-to-sleep target whose stored status reads `waiting_for_input` with a clear screen does the same and types nothing; a `Runs` push that finds the target asleep after the push calls `wake_for`; `queue_scheduled` to a `Wakes` target pushes without typing and calls no `wake_for`; `CannotContinue` refuses with the text of contracts 4.2 and records the refusal; `stopped`, `exited`, `failed`, and `interrupted` refuse as not running (SC-005 at unit level); a full queue, a broken text, a hold, and a rate limit refuse before any `wake_for` (PB-2); while `BeingWoken` nothing is claimed, also when the status reads `exited`; an asleep target with no wake keeps its entries and expires each after 10 minutes from its accept with the 0012/FR-005 reason; `sweep_before_wake` withdraws the entries of a held sender and of a sender that left the subtree once each and keeps the rest; `withdraw_for_wake` records each entry once in the records its kind names and settles a scheduled entry `WakeFailed`, so the run reads `failed`; a person withdrawal (0058) racing the sweep or `withdraw_for_wake` in 200 rounds records each entry exactly once; the sweep that finds no entry marks the wake settling in the same queue-lock step, and a push after it is not withdrawn; the 0058 wait reasons come back after the wake.
Depends on: start gate (parallel with T1 and T2; disjoint files).
Done when: `cargo test -p hierarchy-domain -p hierarchy-application`, `cargo check --workspace`, and `scripts/check-boundaries.sh` pass.

### T4 Directive wake runner and bridges (D5, D7, D8, D10, D11)

Files: `H/bridges/directive_wake.rs` (`ReceiverWakes` and settle), `H/bridges/directive_bridges.rs` (`receiving`, the `BeingWoken` cause from the wake book and from `SleepingAgents`, asleep maps to `Busy`), `M/application/src/commands/sleep_agent/sleep_agent_handler.rs` or the sleep step in the host (the re-check of condition (d) after `GateScope::begin`, OD-12), a host port for `can_continue_last`, `H/server/agent_call.rs` (`delivery_json`, `report_answer`), `H/bridges/schedule_bridge.rs` (`WakeFailed` to run result `failed`), the shared going-to-sleep constants, `H/bootstrap` wiring.
Tests (host bridge level, fake CLI scripts, short check period): the runner's steps 1 to 6 each with one failing condition; a hold on the receiver set after the accept withdraws every entry with the hold reason, shows `not_continued`, keeps `asleep`, writes no notification; a held sender's entries go and the wake goes on for the rest; the person withdraws the only entry before the start (0058) and nothing starts; a sign-in refusal (Success with a `spawn-error:` exit result) settles with `not_continued` and leaves `failed`; a `Stopping` answer finishes with no record, no event, and the entries kept; a receiver found running or `stopped` at step 3 or 5 finishes with `no_longer_asleep` and no `waking` left open; an ending temp's Conflict finishes and 0012/FR-005 withdraws; a Conflict from `wake_continue_only` with the person joined meanwhile starts once more without `continue_only`; a claim whose entry was already taken finishes with no record; the wake's actor is the first remaining sender after the sweep; a going-to-sleep receiver that stays awake drops the wake and keeps the entries; the sleep step gives up the sleep when an entry was pushed after its first check; exactly one wake entry with the sender as actor in every path; no path calls `hold_by_office`.
Depends on: T2, T3.
Done when: `cargo test -p office-harnessd` and `cargo check --workspace` pass.

### T5 Joins: person, answer, schedule (D9)

Files: `H/server/resume_requests.rs` (`wake`), `H/bridges/answer_wake.rs` (0055) and its delivery guard, `H/bridges/schedule_run_job.rs` (`walk_agent`, `wake_then_queue` inside a claim, the joined branch), the person's wake path inside a claim.
Tests: the person's Wake during the going-to-sleep wait, before the start, and during the check period each give one `Joined`, one person wake entry, no second start, and the fallback on a continue that ends by itself (SC-006 at bridge level); an answer does the same; a schedule run during a wake on directive (stages `going_to_sleep`, `waking`, and `checking`) makes no wake, queues at once with `waiting`, and ends `submitted` or `failed` with the wake's reason plus its 0025/FR-011 notification; a directive during a person's wake joins it and, when that wake ends on hold, is withdrawn once with "the wake ended on hold"; a directive during a schedule's wake that falls back to a new session waits with `pending_office_text`; the existing schedule wake tests pass unchanged.
Depends on: T4.
Done when: `cargo test -p office-harnessd` passes.

### T6 Agent call wiring and refusal records end to end (D10, D11, contracts sections 4.1, 4.2, 5)

Files: `H/server/agent_call.rs` (refusal journal for the new error), `H/bridges/action_recorder.rs` (the wake detail texts), `HT/agent_calls.rs` or the nearest existing host test file.
Tests: through the agent call path: the answer JSON of contracts 4.1 for a directive and a report; the refusal of contracts 4.2 in the sender's record with error code `refused` (`wire_code` gets `AsleepCannotContinue` in its `refused` arm); the wake entry with the sender as actor and the reason text; agent requests other than a directive and a report to a parent still treat an asleep agent as not running (PB-8: `agent.start` stays a start, `agent.stop` makes it `stopped`).
Depends on: T4.
Done when: `cargo test -p office-harnessd` passes, `agent_secrets_redaction` included (no new column).

### T7 Host scenarios and success criteria (US1, US2, SC-001 to SC-010)

Files: `HT/wake_on_directive.rs` (scratch data folder, fake CLI scripts that continue or end within 1 s and never show an input prompt before they end, because a `waiting_for_input` status adds its own notification under 0003/FR-006, a fake sign-in check, check period shortened for the run time where the criterion allows, rate limit raised as each SC needs).
Tests: SC-001 (20 leads, 20 asleep continuable members, each directive submitted in the last session, 0 person actions; timing at the real 20 s check period in one test, shortened in the others); SC-002 (10 reports); SC-003 (3 directives and 2 reports within 5 s: 1 wake entry, 5 delivered in accept order); SC-004 (10 ends within 1 s and 10 sign-in refusals, 2 directives each: 40 withdrawn, 0 characters typed, each withdrawal once per record, 0 new sessions, exactly 1 notification per failed wake, counted in `notification_notifications`); SC-005; SC-006; SC-007 (accept after the last check of 0018/FR-002, one wake, 0 withdrawn because of the sleep); SC-008; SC-009; SC-010 (5 asleep temps end as 0020/FR-005 says, 0 holds); US1 scenario 6 (task T-3 opens a new task session after the wake continued T-2, A6); the edge rows on a stop and a delete during the wake, an asleep temp at its idle limit, a newer report replacing the waiting one, idle sleep off with an agent still asleep (A3), and a server end before the wake (kept entries count on, no wake at the start, a later directive makes the wake).
Depends on: T5, T6.
Done when: `cargo test -p office-harnessd` passes.

### T8 Desktop texts (contracts section 7, MODIFIED 0018/FR-008, FR-003)

Files: `D/modules/sleep/models/sleep.ts` (`waking`, `not_continued`, `no_longer_asleep`, texts), `D/modules/sleep/services/sleep-service.ts` (joined answer), `D/modules/sleep/state/sleep-controller.ts` (a `waking` event for an agent with no pending press shows the result), `D/modules/waiting/models/waiting-entry.ts` (`being_woken` with its three stages), the colocated `*.spec.ts`.
Tests: `readWakeResult` reads the three new kinds; "Not continued: `<reason>`" and "This agent is no longer asleep" show as text; a `waking` event for an agent the person did not press shows "Waking"; the joined answer resolves `wake`; each `being_woken` stage gives its text; an unknown stage shows the code.
Depends on: contracts section 7 (can run in parallel with T1 to T7).
Done when: `bun test src`, `bun run check`, `bun run lint`, and `bun run format:check` pass in `src/apps/desktop`.

### T9 End-to-end (User experience, US1 scenario 7, US2 scenarios 5 and 6)

Files: `E/support/mock-core.ts` (the new `wake.result` kinds, the `being_woken` reason, the joined answer), `E/wake-on-directive.spec.ts`.
Tests: the receiver's details and terminal view show waking, checking, continued, and `not_continued` with the reason as text; the waiting list head shows "the agent is being woken: checking"; the person's Wake during a wake on directive shows that wake's result and starts nothing new; a wake cancelled before the start shows `not_continued` and the agent stays asleep; every state is readable by a screen reader name and is not shown by color only (0018/PB-7).
Depends on: T8.
Done when: `bun run e2e` passes for the new spec and the existing specs.

### T10 Docs and ship step

Files: `docs/ARCHITECTURE.md` (wake book, wake on directive, settle), `specs/idle-sleep/SPEC.md` (ADDED FR-001 to FR-004 as the next free numbers with their text, MODIFIED 0018/FR-004, FR-005, FR-008, REMOVED 0018/SC-009, PB, entities), `specs/agent-reports/SPEC.md` (MODIFIED 0015/FR-005), `specs/agent-hierarchy/SPEC.md` (MODIFIED 0012/PB-1), `specs/scheduled-directives/SPEC.md` (MODIFIED 0025/FR-010 with "(Modified by change 0034 and 0059.)", REMOVED 0025/PB-6), the spec's Deviations (D14), the checklist, and the archive move of the change folder as earlier changes did.
Depends on: T1 to T9.
Done when: the living specs read as the spec says, a word diff of each MODIFIED entry shows only the 0059 words, and no internal name, em dash, or arrow is in the diff.

## QA and evidence

- Hands-on run in a scratch office (own data folder, never the owner's real office database), with the built server and desktop and idle sleep at 5 minutes: a lead and two `claude` members; let one member sleep; send a directive from the lead and a report from the other member to the lead after it sleeps; watch waking, checking, continued, the waiting list reason, and the typing. Then a member whose CLI is not signed in: a directive gives the sign-in refusal, `failed`, withdrawals in both records, and one notification. Then press Wake during a wake on directive. Screenshots of each state of the User experience table.
- Keyboard and screen reader pass: Orca on Linux over the details view and the waiting list for the new texts.
- CI green on Linux, macOS, and Windows.

## Final verification

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- The Traceability table below has evidence for every row.
- An independent review of the T2, T4, and T5 diffs (wake book races, lock order, one record per withdrawal) before the PR.

## Traceability

| Item | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T2, T3, T4, T5, T6 | T3 accept and refusal tests; T2 one claim of 50; T5 joins; T6 answer and records; T7 SC-001 to SC-003, SC-006, SC-008 |
| FR-002 | T3, T4, T7 | T4 going-to-sleep wait and drop; T7 SC-007 |
| FR-003 | T3, T8, T9 | T3 `BeingWoken` blocks claim; T8 texts; T9 US1 scenario 7; T3 expiry from accept |
| FR-004 | T2, T3, T4, T5, T7 | T4 pre-start and settle tests; T5 joined wake on hold; T7 SC-004, SC-009, SC-010 |
| MODIFIED 0018/FR-004 | T3, T7 | asleep until a directive or report wakes it; T7 edge rows |
| MODIFIED 0018/FR-005 | T3, T6 | accept, answer, refusal, no drain while going to sleep |
| MODIFIED 0018/FR-008 | T2, T8, T9 | `not_continued` event, desktop text, e2e |
| MODIFIED 0015/FR-005 | T3, T6 | report to an asleep parent accepted; not running refused |
| MODIFIED 0012/PB-1 | T3 | asleep and going-to-sleep descendants accepted; every other check unchanged |
| MODIFIED 0025/FR-010 | T5, T7 | joined schedule run: `waiting`, then `submitted` or `failed` with the wake's reason |
| REMOVED 0018/SC-009 | T10 | living spec; replaced by SC-001 and SC-002 evidence |
| REMOVED 0025/PB-6 | T10 | living spec |
| SC-001 | T7 | host test |
| SC-002 | T7 | host test |
| SC-003 | T7 | host test |
| SC-004 | T7 | host test with the notification count |
| SC-005 | T3, T7 | unit and host test |
| SC-006 | T5, T7 | bridge and host test |
| SC-007 | T7 | host test |
| SC-008 | T3, T7 | unit and host test |
| SC-009 | T7 | host test with the typed-text log of the fake CLI |
| SC-010 | T7 | host test with temps |
| PB-1 | T4, T7 | no wake at a server start; every wake has a recorded cause |
| PB-2 | T3 | refusals before `wake_for`; no rate slot for the wake |
| PB-3 | T3, T7 | not-running refusals |
| PB-4 | T5 | schedule wake with fallback unchanged; join only when a wake exists |
| PB-5 | T7 | a temp end notice to an asleep parent wakes nothing (existing 0020/FR-007 path, one host test) |
| PB-6 | T3 | existing tests with idle sleep off pass unchanged |
| PB-7 | T5, T9 | person's Wake unchanged and joins a wake on directive |
| PB-8 | T6 | other agent requests treat asleep as not running |
| PB-9 | T6 | answer only; no event to agents |
| PB-10 | T1 to T10 | no CLI configuration write, no startup prompt submit added (review of the diff) |

## Blockers

None. Every open choice is an OD above, which the owner may overturn.
