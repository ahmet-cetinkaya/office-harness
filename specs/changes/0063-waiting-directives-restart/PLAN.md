---
status: draft
spec: specs/changes/0063-waiting-directives-restart/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Keep waiting directives across a restart (0063)

## Summary

Every waiting entry is written to one new table in `office.db` at the moment the queue accepts it, and every queue change writes the same change under the queue lock, so the table always equals the queue. A normal stop no longer withdraws the entries: it lets the typing that has begun end, starts nothing new, saves the counts, and keeps the rest. At the next start, before any delivery, the office reads the table: an entry whose typing had begun is recorded as cut off and never typed again, an entry that cannot be read is counted as lost with one notification for the start, an entry that the tree or a hold now refuses is withdrawn, and the rest go back into their queues in order, with their 10-minute count paused. While a target shows `interrupted`, or a bulk resume still checks it, its kept entries wait untyped; when it runs again, the count goes on; after 24 hours without a run, they are withdrawn.

**What you get:**

- One table `hierarchy_kept_entries` (migration hierarchy `0004`, provisional) and a store port that the queue calls at each change.
- A paused 10-minute count per entry, with a checkpoint every 30 seconds, so a crash loses at most 30 seconds of count.
- A normal stop that ends the current typing or task step and keeps every other entry.
- One start step that settles cut-off, lost, and refused entries, keeps the schedule runs of kept entries `waiting`, and records one "kept" entry per target.
- A guard on the targets of a bulk resume during its check periods, and the 24-hour bound.
- Two action record kinds, one notification kind, and their desktop labels.

**Why this approach:** the office already keeps one owner-only SQLite file with secure delete, a migration ledger per module, and a start sequence that runs before any agent can start. Writing through on each queue change gives the durability of FR-004 with no second copy to reconcile. The queue, the delivery loop, the records, and the schedule settle stay as they are; the change adds a store under them and a "keeps entries" branch in front of the drain.

**What it will not do:** the spec's Out of scope list. No wake or start at a server start, no change of the cap or the 10-minute limit other than the pause, no new view.

**Shape of the work:** 8 tasks, one PR (`feat/0063-waiting-directives-restart`), one commit per task. **Effort:** L. T2, T4, and T5 get an independent review of their diff (lock order, at-most-once typing, record counts).

**Start gate:** implementation starts only after 0052 and 0058 are merged to `main` (0058 ships before 0063; this plan uses its entry id, version, accepted wall time, sender name, typing begun, the `typing` entry, the person-change records, the waiting list query, and `directive.waiting.changed`). 0055 builds on this change and ships after it. 0060 also modifies 0012/FR-005 and 0012/FR-003: see D14.

## Goal

Every FR, SC, and PB of `specs/changes/0063-waiting-directives-restart/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations as in the 0058 plan: `M/` = `src/modules/agent`, `HI/` = `src/modules/hierarchy`, `S/` = `src/modules/schedule`, `N/` = `src/modules/notification`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-13 at base `c39ec45`, with 0052 at `0948c91` on `feat/0052-task-sessions` and the 0058 plan at `ea5dc61`. Line numbers drift; tasks name the symbol.

- **Queue:** `HI/application/src/commands/send_directive/directive_queue.rs`: `DirectiveQueue { queues: Mutex<Queues>, work: Condvar }`, `Queues { by_target, closed }`, `TargetQueue { waiting, delivering, last_typed }` (0058 adds `typing`). `claim_head` takes out entries with `at_least(accepted_at, now, WAIT_LIMIT)` and claims the head; it does not check `closed` today because `close` drains every queue. `close` sets `closed` and drains; `push` and `push_report` answer `Closed` after it. The queue is in memory only ("spec A4" comment).
- **Delivery:** `send_directive_handler.rs` `deliver_next`: `claim_head`, then readiness; `Readiness::Gone` drains the target's queue with "`<name>` is no longer running" or the asleep reason. `type_claimed` calls `queue.finish` before `settle_typed` records the outcome. `withdraw_all(reason)` closes and withdraws. `recheck` runs the tree rule (`tree_refusal`: directive and task directive need a descendant, report and end notice need the child rule, objective and scheduled have none), the schedule owner rule (`owner_refusal`), and the hold rule (the person's temp objective skips the hold). `withdrawn` releases a task delivery, writes `record_failure`, and settles a scheduled run. `task_steps.rs` (0052): `open_task` and `submit_task`; the step map `task_steps` is in memory.
- **Stop:** `H/bootstrap/interrupt_agents.rs` `interrupt_running_agents`: stops the sweep gate, `withdraw_waiting_directives` (`H/bootstrap/directive_delivery.rs`, reason `SERVER_STOPPED` "the office server stopped"), then under the status order lock sets `stopping` and interrupts every running agent (`StatusEvent::ServerStopped` gives `interrupted`, the only way to that status in `M/domain/src/services/status_machine.rs`). The delivery thread (`spawn_directive_delivery`) polls every 250 ms while entries wait.
- **Start:** `H/bootstrap/services.rs` `start_with`: `open_database` (owner-only through `private_fs`, WAL, `secure_delete = ON`), each module's migrations (hierarchy migrations run in `H/bootstrap/hierarchy_services.rs` on the ledger `hierarchy_schema_version`, scripts `0001` to `0003`), `mark_running_as_interrupted` for agents and sessions, `clear_freed_text` (truncates the write log), `build_agent_services`, then `cut_off_open_deliveries` (0052: ends every open task delivery as `cut_off` and records `TaskCutOff` with `task <id>` in the sender's and the target's records), then notification, hierarchy, template, secret, and schedule services. `H/bootstrap/schedule_services.rs` calls `RunBook::fail_open_runs` (`S/application/src/services/run_book.rs`, reason `SETTLED_AT_START_REASON` "the server stopped"), which fails every open run and every `waiting` run (`schedule_repository.rs` `fail_open_runs`).
- **Bulk resume:** `H/server/resume_run.rs`: `run_resume` starts each agent (`first_start`) and spawns `watch`, which waits one check period (`ResumeContext.check_period`, `RESUME_CHECK_PERIOD`) for an end by itself; for a refused continue it calls `fall_back` (0013/FR-004) and watches the new session for one more check period; `Flow::Wake` shares the code.
- **Schedule wiring:** `ScheduledOutcomeRelay` (`H/bridges/schedule_links.rs`) does nothing until `schedule_gateway` (`H/server/running_server.rs`) connects the bridge, just before `ScheduleRunner` is spawned and before the server serves. `ScheduleBridge::settled` acts only for a run in its in-memory `state.waiting` map (`register_waiting`), and `ScheduleLabels` is in memory; both are empty after a restart.
- **Delivery thread:** spawned in `H/bootstrap/hierarchy_services.rs` when the hierarchy services are built; it runs rounds every 250 ms while any entry waits. Only `push` and `push_report` notify the `work` condvar today.
- **Lock order today:** the status order lock, then the queue lock (the idle sleep gate calls `waiting_count` under the status order, `idle_sleep_gate.rs`). No path holds the SQLite connection and then calls the queue.
- **Schedules:** `H/bridges/schedule_bridge.rs` `settled` and `notifies` (a `Withdrawn` run notifies unless the reason is `SERVER_STOPPED` or `is_loss_notice`; `Failed` with `SETTLED_AT_START_REASON` does not notify). `ScheduledOutcome { Submitted, Unsubmitted, Withdrawn }` in `directive_ports.rs` (0058 adds `WithdrawnByPerson`).
- **Records:** `ActionJournal::record_detailed`, `AgentAction` (0052 added `TaskCutOff`), `H/bridges/action_recorder.rs`, audit kinds in `audit/domain/src/action_kind.rs`. Office-level entries: `audit_actions.target_agent_id` null, read by `ActionRepository::list_office_level`, shown by `D/modules/hold/components/office-hold-bar.svelte`.
- **Notifications:** `notification_notifications` (`agent_id` nullable since `0006`, `event` free text, `detail`); the missed-runs notice of 0025 D14 has no agent.
- **Secrets:** agent text is replaced at the agent call frame (`H/server/agent_call.rs`), so queue text is already replaced (0026/FR-012 (f)). New text columns must be classified in `HT/agent_secrets_redaction.rs`.
- **Rules:** `scripts/check-boundaries.sh`, clippy `-D warnings`, `cargo fmt`, public text has no internal names, archived specs are not edited, heavy builds one at a time, host tests use a scratch data folder.
- **Design artifacts:** `data-model.md` (table, body, lifecycle), `contracts/interfaces.md` (entry fields, ports, record texts, run results, notification, desktop texts). No external fact is new, so no research.md.

## Decisions

- **D1 Start.** Rebase on `main` after 0052 and 0058 are merged. Before T1, re-read the symbols in Context and the 0058 shapes (`EntryId`, `typing`, `begin_steps`, `take_head_untyped`, `withdraw_by_person`, `edit_by_person`, the record-target table, `WaitCause`). If they differ from what T2 and T5 assume, amend the task text in this plan before code. 0058 contracts section 1 says `typing_begun` never goes back to false; D8 step 3 changes that for a normal stop, so T4 amends that line of the 0058 contracts in the living docs.
- **D2 Store (FR-001, FR-004, data-model).** One table, one row per entry, written through: every queue method that changes an entry calls `KeptEntryStore` inside the queue lock, before it answers (contracts section 2, data-model lifecycle). Common fields are columns; kind data is a versioned JSON body, so 0055 adds its kind without a migration. The store lives in `HI/infrastructure` (`kept_entry_repository.rs`) on the shared connection; `hierarchy-infrastructure` gains `serde` and `serde_json` (workspace dependencies already). Lock order is the status order lock, then the queue lock, then the connection lock; the store never calls the queue, and no caller holds the connection while it calls the queue (T2 checks the callers). `recheck`, `TaskSessionOpener::abandoned`, `keeps_entries`, and every record run outside the queue lock.
- **D3 Write failures.** A failed insert refuses the push: the sender gets "the office could not keep the entry: `<store message>`" (a new `HierarchyError::NotKept`, error code `Storage`), and nothing waits, because FR-004 promises that an answered entry survives a kill. A failed `typing_begun` write fails the take: the round releases and types nothing, so a crash can never retype it. A person's withdraw or edit (0058) writes the store first under the lock: when the write fails, the entry stays unchanged and the person gets the refusal `not_kept` (contracts section 2), so a withdrawn entry never comes back and an old text is never typed after a crash (SC-005). A failed remove after a settle is logged through `StorageAlerts`; the row keeps `typing_begun = 1`, and the next start removes it with no record when its run or task delivery is already settled, and otherwise records a cut off (a second record, never a second typing). Other failed office writes (expiry, drain, checkpoint) are logged and the in-memory queue goes on.
- **D4 Bulk resume guard (FR-002, US1 scenario 11, SC-008).** A host registry `ResumeGuard` (`H/server/resume_guard.rs`, a `Mutex<HashSet<AgentId>>`) shared by `ResumeContext` and the directive target bridge. `run_resume` adds the agent before it calls `first_start`, because a continue that the CLI refuses at once can show `exited` before the start answers; it removes the agent when `first_start` fails or answers a new session (not `continued`), and otherwise moves an owned guard value into `watch`, which removes the agent when it drops, whichever way `watch` ends. So it covers the check period of the continue, the fallback start of 0013/FR-004, and the check period of that start. A server stop during the watch gives `interrupted`, the watch ends, and the next start keeps the entries again. `Flow::Wake` and a resume that starts a new session leave no guard. `DirectiveTarget::keeps_entries` is `status == interrupted || guard.contains(target)`.
- **D5 Delivery while kept (FR-002, MODIFIED 0012/FR-005).** `deliver_next` asks `keeps_entries` before `claim_head`:
  - `Err`: the round does nothing for that target (never a drain).
  - true: no claim and no typing; every entry of the target is rechecked with `recheck` at most once per second per target (one tree snapshot per round, outside the queue lock), and each refused entry is removed by id under the lock and recorded through `withdrawn` only when the removal found it, so a person's withdrawal and an office withdrawal never both record (scenario 12); then each entry with `kept_since` older than 24 hours is withdrawn the same way with the reason of contracts section 3 (SC-004); nothing drains.
  - false and `runs` true: `queue.runs_again(target, now)` sets `count_from = now` for each paused entry and clears `kept_since`, and calls `KeptEntryStore::runs_again` once; then the round goes on as today.
  - false and `runs` false: as today (`starting` stays `Busy`; a stopped, exited, failed, or missing target drains). A missing agent drains with "the target was deleted" instead of the "no longer running" text (edge row).
  The 0058 wait cause reads the same guard: `wait_cause` gives `not_running` with the status for an `interrupted` target and the new code `resume_check` while the guard holds a running target (contracts section 2), so the list never shows `ready` while nothing is typed.
  The count of an entry is paused while `count_from` is `None`, so a paused entry never expires in `claim_head` (A1). An entry pushed during a check period counts from its push, as today.
- **D6 Count checkpoint (SC-007).** The delivery thread writes `counted_ms` of every entry whose count runs every 30 seconds (`KeptEntryStore::save_counts`, one transaction), and a normal stop writes the exact counts. After a crash the count is at most 30 seconds behind, inside the 1-minute tolerance of SC-007.
- **D7 Closed queue.** `close` no longer drains: it sets `closed`, and `claim_head` and `claim_empty` give nothing while `closed`. `finish` and `release` notify the `work` condvar, so the stop wait of D8 ends when the last delivery ends. The only caller of `close` is `withdraw_all`, which D8 replaces. `push`, `push_report` still answer `Closed`. Person withdraw and edit (0058) still work while closed, so FR-004's "withdrawn entry never comes back" holds up to the end.
- **D8 Normal stop (FR-004, SC-006).** `withdraw_waiting_directives` becomes `stop_delivery` in `directive_delivery.rs`, called at the same place in `interrupt_running_agents`, before the agents are interrupted:
  1. `queue.close()` (D7): no new claim, so no new typing and no new task step.
  2. Wait on the `work` condvar until no target has `delivering`, at most `STOP_DELIVERY_WAIT` = 30 seconds (a typing round ends within 2 seconds of its last character; a task open step within the 10 seconds of 0052/FR-006 plus one start). At the cap, log and go on; an entry still being typed keeps `typing_begun` and is cut off at the next start.
  3. For each task directive with `typing_begun` and an `Opened` or `RetryAfter` step: clear `typing_begun` in memory and in the store, forget the step, and call `TaskSessionOpener::abandoned` for an opened session, so the entry stays kept with its text untyped and is opened again after the restart.
  4. `save_counts` with the exact counts.
  The entries stay in the table. `SERVER_STOPPED` stays only for the schedule `notifies` rule (the stop no longer produces it for directives; kept as the 0060 compaction-run reason, D14).
- **D9 Start step (FR-001, FR-002, FR-003, A6).** New `H/bootstrap/kept_entries.rs` `restore_kept_entries`, called inside `schedule_gateway` right after `scheduled_outcomes.connect` and before `ScheduleRunner` is spawned, so the schedule bridge settles runs and the server does not serve yet. `RunBook::fail_open_runs` moves from `schedule_services.rs` into step 3, and `cut_off_open_deliveries` moves from after `build_agent_services` into step 8. Order:
  1. `KeptEntryStore::load`. When the table cannot be read at all: log, record one office-level `EntriesLost` with an unknown count, send one notification with "an unknown number", keep the rows (a later start may read them), and go on with no kept rows.
  2. `ScheduleBridge::adopt_waiting(run_id, target)` for each readable scheduled row (directive and 0034 objective): it loads the run's schedule, calls `register_waiting`, and `labels.remember`s its name, so every later settle of that run, the 0035 owner rule, and the record labels work after the restart. A run that is no longer `waiting` is not adopted.
  3. `RunBook::fail_open_runs_except(adopted run ids)`: every open run and every `waiting` run without an adopted row fails as today ("the server stopped", no notification); the adopted runs stay `waiting` (A6).
  4. Lost rows (unreadable, data-model): per target one `EntriesLost { count }` in the target's record, or in the office record when the target is unknown; a readable `run_id` settles `LostAtStart` (the bridge adopts it first); a readable `delivery_id` ends through `TaskRegistry::withdrawn` with no record; remove the rows; collect the schedule names.
  5. Cut off: each readable row with `typing_begun`. When its run is no longer `waiting` or its task delivery is no longer open, the entry was typed before the crash: remove the row with no record. Otherwise `record_failure` with the cut-off text (a task directive gets `task <id>: ` from `record_failure`), `TaskRegistry::cut_off(delivery_id)` for a task directive, `settle` with `Unsubmitted` and the cut-off reason for a scheduled run, and remove the row.
  6. Start withdrawals: each remaining row through `recheck` with one tree snapshot; each refused one through `withdrawn`; remove the row.
  7. Cap: per target, rows beyond the first 20 in order are lost and counted with step 4 (cannot happen through the queue, since a row with `typing_begun` left in step 5).
  8. `cut_off_open_deliveries` skips the delivery ids of the remaining task directives; every other open delivery is cut off as 0052 does.
  9. `stamp_kept_since(now)`; per target with remaining entries, one `EntriesKept { count }`; when step 1 or 4 lost entries, one `entries_lost` notification (contracts section 5).
  10. Last, `DirectiveQueue::restore` loads the remaining rows in `(target, seq)` order with `count_from = None` and no store write, so the delivery thread, which already runs, sees no kept entry before its records are written.
  Records run under `ActorScope::enter(Actor::Office)`. No client is connected yet, so nothing is published; the desktop reads the records when it connects. A cut-off task directive gets exactly one record per action record, because step 5 ends its delivery before step 8 runs (FR-001 "once also when 0052/FR-010 records it").
- **D10 Lost-run notification (FR-003, MODIFIED 0025/FR-011).** `ScheduleBridge::settled` maps `LostAtStart` to `withdrawn` with its reason, and `notifies` returns false for it; the start step sends the one notification of contracts section 5 through a new `NotificationBridge::entries_lost`. The 0025/FR-011 exception for a server stop is gone from the spec; the code keeps the `SERVER_STOPPED` test only because 0060 still uses that reason (D14).
- **D11 Records (Key entities).** `AgentAction::EntriesKept { count }` and `EntriesLost { count }` with audit kinds `entries_kept`, `entries_lost`. Cut off and the 24-hour, tree, hold, and deleted-target withdrawals use `record_failure` with the texts of contracts section 3, which already writes to the records that 0058/FR-003 names per kind (OD-3).
- **D12 Desktop.** No new view. `D/modules/audit/models/action-entry.ts` gets the two kind labels; the notification view gets the title of `waiting_entries_lost`. The waiting list of 0058 shows a kept head as `not_running` with `interrupted` without change (scenario 8).
- **D13 Migration.** `0004_kept_entries.sql` on the hierarchy ledger, provisional number: the change that merges last renumbers. No test and no hands-on run uses the owner's real office database.
- **D14 Merge order with 0060.** 0060 also modifies 0012/FR-005 and 0012/FR-003. Whichever merges second carries the other's clauses into both living requirements (T8). In code, a compaction run of 0060 is never kept: if 0060 merges first, T2 excludes its kind from the store (no insert) and D8 withdraws it with "background server ended" at the stop as 0060/FR-005 says; if 0063 merges first, 0060's plan does the same against this store.
- **D14a Archive (edge row, 0044/FR-002).** 0044 is a spec with no code on the 0052 branch. Its archive withdraws the queue of the archived agent and the entries it sent through `drain` and a removal by sender, which do not pass `keeps_entries`, so the kept exception does not block it. Whichever of 0044 and 0063 merges second adds the test: archive a kept target and a kept sender; the entries are withdrawn at once with "archived" and recorded, and their rows are removed (T3 when 0044 is on `main` first; otherwise named in the 0044 plan).
- **D14b Task directive after a new-session start (edge row).** `readiness_for_task` (0052) ignores the unsubmitted startup prompt of a new session and 0052/FR-002 submits it with the task, so a kept task directive does not wait for the person to clear that prompt. 0052 owns task sessions; recorded as a Deviation (OD-12). Every other kept kind waits on the prompt as the edge row says (T7 test).
- **D15 Constitution check.** Module boundaries hold: store port and queue changes in the hierarchy module, store adapter in hierarchy infrastructure, the guard and the start step in the host, the action variants in the agent module, the schedule result in the host bridge, the notification through the host bridge. No new external dependency (`serde`, `serde_json` are workspace dependencies). Public text has no internal names. `docs/ARCHITECTURE.md` gets the kept-entry flow (T8).
- **D16 Delivery and commits.** One PR, `per-task` commits: approval of this plan authorizes one local signed commit per task on `feat/0063-waiting-directives-restart`, nothing more; push and PR need their own go-ahead. Split point if wanted: T1 to T5 (server) and T6 to T8 (desktop, tests, docs).

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | Kept entries live in a table of `office.db`, written through under the queue lock. | The file is already owner-only with secure delete and a migration ledger; a write per change meets FR-004 with no second copy. |
| OD-2 | A push whose row cannot be written is refused with a storage reason. | FR-004 promises that an answered entry survives; an answer without a row would break it. |
| OD-3 | Cut off and the restart withdrawals use the existing failure records of each kind, with new texts; only "kept" and "lost" counts get new action kinds. | The failure path already writes the records that 0058/FR-003 names, with the text and the task id; fewer new kinds for the desktop. |
| OD-4 | The office record is the office-level action list (entries with no target agent). | 0058 does not define it; the office already writes and shows office-level entries. |
| OD-5 | The count checkpoint runs every 30 seconds. | Keeps a crash inside the 1-minute tolerance of SC-007 with one small write per 30 seconds. |
| OD-6 | A normal stop waits at most 30 seconds for the current delivery. | Covers 2 seconds of typing and the 10-second session wait of a task step with margin; a stuck terminal cannot hold the stop for ever. |
| OD-7 | The restart recheck uses `recheck` as shipped: a temp objective has no sender rule, as 0020 gives it. | FR-002 names a descendant check for every kind except scheduled directives and reports; a temp is always its creator's child while both exist, and a removed creator already leaves the objective (0020/FR-007). Recorded as a Deviation at ship. |
| OD-8 | The guard of a bulk resume covers only a continue and its fallback, not a resume that starts a new session. | The spec names the continue; a new session already waits on its unsubmitted startup prompt. |
| OD-9 | A row that was typed but whose remove failed is cut off at the next start. | At most once beats a missing record; the storage alert names the failure. |
| OD-10 | A text that was removed stays out of the kept table at once (secure delete); no extra checkpoint of the write log. | The same text stays in the action records by design (0012/FR-005 records it); the start already truncates the log. |
| OD-11 | One PR, per-task commits. | Same shape as 0052, 0055, and 0058. |
| OD-12 | A kept task directive does not wait for the unsubmitted startup prompt of a new session; 0052 submits the prompt with the task. | 0052/FR-002 already defines that prompt as not pending for a task directive; recorded as a Deviation of the edge row. |
| OD-13 | A person's withdraw or edit whose store write fails is refused with `not_kept`, and the entry stays as it was. | FR-004 and SC-005 promise that a done withdrawal or edit survives a kill. |
| OD-14 | A whole-table read failure keeps the rows and notifies once per such start. | A later start may read them; deleting would lose entries that could still arrive. |
| OD-15 | SC-009 "0 kept texts remain" means the kept row is deleted with secure delete; the write log holds old pages until the next start truncates it. | The same text stays in the action records by design. |

## Scope

In: D1 to D16, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; persistence of anything other than queue entries (the 0052 step map, the 0058 watch digest); a change of the delivery conditions.

## Tasks

### T1 Kept entry store and migration (D2, D13, data-model)

Files: `HI/infrastructure/src/persistence/migrations/0004_kept_entries.sql` and `mod.rs`; `HI/application/src/common/ports/kept_entry_ports.rs` (`KeptEntryStore`, `KeptLoad`, `KeptRow`, `LostRow`) and its in-memory fake with call log and named failures; `HI/infrastructure/src/persistence/repositories/kept_entry_repository.rs` (JSON body of data-model, every unreadable rule); `HI/infrastructure/Cargo.toml` (`serde`, `serde_json`); `HT/agent_secrets_redaction.rs` (classify the new columns).
Tests: repository round trip of every origin kind and every field of FR-001; order by `(target, seq)`; a replaced report keeps its `seq`; each unreadable rule gives a `LostRow` with the target and run id when those columns are readable, and the other rows stay readable; a 21st row of one target is lost; `clear` and `remove_all` are one transaction; a migration test from version 3 to 4 on a scratch file.
Depends on: start gate.
Done when: `cargo test -p hierarchy-application -p hierarchy-infrastructure` and `cargo test -p office-harnessd --test agent_secrets_redaction` pass.

### T2 Queue writes, paused count, closed queue (D2, D3, D5 count part, D7, D14)

Files: `directive_queue.rs` (`DirectiveQueue::with_store`, the write at each lifecycle event of data-model, `counted`/`count_from`/`kept_since` in place of `accepted_at`, `waited`, `runs_again`, `restore`, `close` without drain, `claim_head` and `claim_empty` refuse while closed, `entries_counting` for the checkpoint, `in_flight` wait on the condvar), `send_directive_handler.rs` (store-failure refusal through `HierarchyError::NotKept`, the row removal after `settle_typed`), `task_steps.rs` (`begin_steps` writes `typing_begun`), `H/bootstrap/hierarchy_services.rs` (wire the repository).
Tests (fake store): each lifecycle event writes exactly its call, in queue order, inside the lock; a failed insert refuses the push with `NotKept` and nothing waits; a failed `typing_begun` write types nothing and releases; the row of a typed entry is removed only after its outcome is recorded; a paused entry never expires, and after `runs_again` it expires at `WAIT_LIMIT - counted`; a closed queue claims nothing and keeps every entry; the 0058 person withdraw and edit write the store first and refuse `not_kept` when it fails, with the entry unchanged; `finish` and `release` wake the stop wait; no caller holds the connection when it calls the queue (review of every call site, named in the commit text). Existing queue assertions pass with the store fake; the 0058 test builder sets the new fields.
Depends on: T1.
Done when: `cargo test -p hierarchy-application -p office-harnessd` and `scripts/check-boundaries.sh` pass.

### T3 Kept targets in delivery: guard, recheck, 24 hours, checkpoint (D4, D5, D6)

Files: `directive_ports.rs` (`keeps_entries`, `runs`, `WaitCause::ResumeCheck`), `H/bridges/directive_bridges.rs` (both from the stored status and the guard, and the guard inside `wait_cause`), `H/server/resume_guard.rs` (new), `H/server/resume_run.rs` (add on a continued `first_start`, drop guard in `watch`), `H/server` and `H/bootstrap` wiring of one shared guard, `send_directive_handler.rs` (`deliver_next` branch, the per-second recheck of all kept entries, the 24-hour withdrawal, the deleted-target reason), `H/bootstrap/directive_delivery.rs` (30-second checkpoint).
Tests: an `interrupted` target keeps its entries for any time below 24 hours, types nothing, and drains nothing (US1 scenario 2); a hold set and a sender moved while kept withdraw at once with that reason, and the 24 hours do not delay it (scenario 12); a continue in a bulk resume that the CLI refuses within the check period keeps every entry through the fallback start until its check period ends, types nothing into the ended session, and withdraws none for "stopped running" (scenario 11, SC-008 at handler level with a fake guard and at host level in T7); a continue that ends before `first_start` answers still finds the guard and nothing drains; a resume that starts a new session, a refused first start, and a wake leave no guard; `keeps_entries` failing drains nothing; the head of a guarded running target lists `resume_check`; a person's withdraw racing an office withdrawal of the same kept entry records once; a new directive to an `interrupted` target is refused and the kept entries stay; with 20 kept entries, a new directive after the target runs again is refused "queue full"; after `runs`, the count continues from the counted time (SC-007 at handler level with a fake clock: 8 minutes counted, withdrawn at 2 minutes); entries older than 24 hours from `kept_since` are withdrawn with the reason and their runs settle `withdrawn`, none at 23 hours 59 minutes (SC-004 with a fake clock); a deleted target drains with "the target was deleted"; the checkpoint writes the counts of running counts only, every 30 seconds.
Depends on: T2.
Done when: `cargo test -p hierarchy-application -p office-harnessd` passes.

### T4 Normal stop (D8, FR-004, SC-006)

Files: `H/bootstrap/directive_delivery.rs` (`stop_delivery` in place of `withdraw_waiting_directives`, `STOP_DELIVERY_WAIT`), `H/bootstrap/interrupt_agents.rs` (call it at the same place, update the doc comment), `send_directive_handler.rs` (`stop_for_server_end`: close, wait, clear task directives between steps, save counts), `task_steps.rs` (forget and abandon a step at stop).
Tests: a stop that begins while an entry is typed lets it end submitted or unsubmitted before the agents are interrupted, and the entry is not kept (scenario 9); a stop while the head waits for the delivery conditions starts no typing and keeps the entry; a stop during the open step of a task directive lets the step end, starts no submit, clears `typing_begun`, and keeps the entry (SC-006 second half); a stop at the cap logs and goes on; after the restart, `begin_steps` sets `typing_begun` again on the first step; the stop wait ends within 1 second of the last delivery ending (no 30-second wait); counts are saved exactly; no `withdrawn` record is written for any entry by the stop.
Depends on: T2.
Done when: `cargo test -p hierarchy-application -p office-harnessd` passes.

### T5 Start step (D9, D10, D11, FR-001, FR-002, FR-003)

Files: `H/bootstrap/kept_entries.rs` (new), `H/server/running_server.rs` (`schedule_gateway` calls it), `H/bridges/schedule_bridge.rs` (`adopt_waiting`), `H/bootstrap/services.rs` (move `cut_off_open_deliveries` with a skip set), `H/bootstrap/schedule_services.rs` and `S/application` `RunBook::fail_open_runs_except` plus `ScheduleStore::fail_open_runs` with a keep list (`schedule_repository.rs`, test support), `task_ports.rs` and its host adapter (`TaskRegistry::cut_off`), `directive_ports.rs` (`ScheduledOutcome::LostAtStart`), `H/bridges/schedule_bridge.rs` (`settled`, `notifies`), `M/application` `AgentAction::{EntriesKept, EntriesLost}`, `audit/domain` action kinds, `H/bridges/action_recorder.rs`, `H/bridges/notification_bridge.rs` (`entries_lost`), the office-level record writer.
Tests (host level with a scratch file and the real schedule bridge, not a fake `ScheduledOutcomes`): the start with no row records and notifies nothing (Empty row); three kept entries of one target come back in order with one `EntriesKept` of 3 (scenario 1); a row with `typing_begun` is recorded once as cut off with its text in each record of its kind, never typed, and a scheduled run becomes `unsubmitted` with the reason (scenario 4, SC-002); a task directive cut off gives one record per action record (not also the 0052 `TaskCutOff`), and its delivery ends `cut_off`; a kept untyped task directive keeps its delivery open; unreadable rows give per-target counts, the office record for an unknown target, removed rows, runs `withdrawn` with no schedule notification, and exactly one `waiting_entries_lost` notification naming two schedules (scenario 6, SC-003); a table that cannot be read gives one notification with an unknown count and an empty table; the runs of kept entries stay `waiting`, a `waiting` run without a row fails as today, and later runs of a kept run's schedule are skipped with "previous run still waiting" (edge row, A6); a hold set before the end and a sender moved out of the tree withdraw at start with the reason (edge rows); `kept_since` survives a second restart (the 24 hours count from the first start); a kept scheduled run settles `submitted` when typed after the restart, and the next run of its schedule is then not skipped; a 0034 objective run that waited is skipped as "previous temp still exists" until it settles; a crash after a scheduled entry was typed and settled leaves no cut-off record; a lost task directive ends its delivery withdrawn with no `TaskCutOff`; the lost notification names the schedules (labels adopted); `EntriesKept` is written before any delivery round sees the entries; a table that cannot be read keeps its rows.
Depends on: T3, T4.
Done when: `cargo test --workspace --exclude desktop` passes (heavy run).

### T6 Desktop labels and notification (D12)

Files: `D/modules/audit/models/action-entry.ts` (two labels), the 0058 waiting reason text for `resume_check`, the notification text map in `D/modules/notification` for `waiting_entries_lost`, their specs; `E/support/mock-core.ts` (the notification and the two record kinds), `E/kept-entries.spec.ts`.
Tests: unit specs for the labels and the title; e2e: the lost notification shows its title and detail and opens no terminal; the action record shows "Kept across restart" and "Lost at start" entries as text; the waiting list of a mocked `interrupted` target with 2 entries shows "the agent does not run: interrupted" on the head (scenario 8).
Depends on: contracts section 6 (can run in parallel with T1 to T5).
Done when: `bun test src`, `bun run check`, `bun run lint`, `bun run format:check`, and `bun run e2e` pass in `src/apps/desktop`.

### T7 Restart host tests (SC-001 to SC-009)

Files: `HT/kept_entries.rs` (new), `HT` support for "open the same scratch data folder again" after a normal stop and after a crash (the office dropped without the stop path), the fake CLI's continue if it lacks one.
Tests: SC-001 (10 restarts, 5 normal and 5 crash, 3 targets with 5 entries each in two groups 60 seconds apart under a fake clock or with the rate limit raised as the SC allows, each target continued; 15 of 15 typed once in order after it runs again, 0 withdrawn, 0 typed before); SC-002 (10 crashes during typing, held by a fake writer that blocks mid-paste: 10 cut off, 0 retyped); SC-003 (5 starts with damaged rows of 2 schedules); SC-004 (10 targets never run, fake wall clock past 24 hours: withdrawn within 1 minute, none before); SC-005 (20 crashes within 1 second after an accept, a withdraw, or an edit: 0 missing, 0 come back, 0 old texts); SC-006 (10 normal stops during typing, 5 during a task step); SC-007 (5 targets with 8 minutes counted, crash, run again 1 hour later: withdrawn between 1 and 3 minutes); SC-008 (5 bulk resumes with a refused continue); US1 scenario 8 at host level (the list of a kept target answers `not_running` with `interrupted`); a target that shows `exited` during a guarded check period when the server stops is drained at the next start (documented, not kept); a kept directive to a target that starts in a new session waits until the startup prompt is submitted; SC-009 (the file and its write-log files are owner-only on Unix, mode `0600`, and on Windows the access list holds only the owner, through the `private_fs` checks; after each way an entry leaves, its row is gone); US1 scenario 7 and 10.
Depends on: T5.
Done when: `cargo test -p office-harnessd --test kept_entries` passes, and the full host suite passes (heavy run).

### T8 Docs and ship step

Files: `docs/ARCHITECTURE.md` (kept entries: store, write points, lock order, start step, stop, guard); `specs/agent-hierarchy/SPEC.md` (ADDED FR-001 to FR-004, PB, entities, MODIFIED 0012/FR-005 with the 0060 clauses if 0060 is already merged, the reversed 0012 Out of scope line, the Key entity "Waiting directive" no longer in memory only, 0012 A4 removed); `specs/scheduled-directives/SPEC.md` (MODIFIED 0025/FR-011 "(modified by 0058, 0063)", the reversed 0025 edge rows); the 0034 edge row in its living spec; the spec's Deviations (OD-7, and any rebase change); the checklist; the archive move of the change folder as earlier changes did.
Depends on: T1 to T7.
Done when: the living specs read as the spec says, a word diff of each MODIFIED entry shows only the 0063 words (and the 0060 words when 0060 merged first), and no internal name or em dash is in the diff.

## QA and evidence

- Hands-on run in a scratch office (own data folder, never the owner's real office database), with the built server and desktop: a lead and a member with a long turn; send 3 directives, a report, and a scheduled directive; stop the server normally, start it, read the waiting list (head "the agent does not run: interrupted"), continue the member, watch the entries typed in order; repeat with `kill -9` of the server; damage one row with `sqlite3` on the scratch file and start again (one notification); a bulk resume with a continue that the CLI refuses. Screenshots of the waiting list, the action records, and the notification.
- File mode check of `office.db`, `office.db-wal`, `office.db-shm` on Linux and macOS; access list on Windows.
- CI green on Linux, macOS, and Windows.

## Final verification

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- The Traceability table below has evidence for every row.
- An independent review of the T2, T4, and T5 diffs (lock order, at-most-once typing, record counts, start order) before the PR.

## Traceability

| Item | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T2, T5, T7 | T1 round trip of every field; T2 write points; T5 cut-off records; T7 SC-001, SC-002, SC-009 |
| FR-002 | T3, T5, T7 | T3 kept branch, recheck, count pause, 24 hours; T5 start withdrawals and kept count; T7 SC-001, SC-004, SC-007, SC-008 |
| FR-003 | T1, T5, T6, T7 | T1 unreadable rules; T5 lost counts and one notification; T6 notification text; T7 SC-003 |
| FR-004 | T2, T4, T7 | T2 write before answer; T4 stop tests; T7 SC-005, SC-006 |
| MODIFIED 0012/FR-005 | T3, T8 | T3 exception scope tests; living spec word diff |
| MODIFIED 0025/FR-011 | T5, T7, T8 | `LostAtStart` adds no schedule notification; SC-003 count; living spec tag |
| SC-001 | T7 | host test |
| SC-002 | T5, T7 | bridge test; host test |
| SC-003 | T5, T7 | bridge test; host test |
| SC-004 | T3, T7 | handler test with fake clock; host test |
| SC-005 | T7 | host test |
| SC-006 | T4, T7 | stop tests; host test |
| SC-007 | T3, T7 | handler test; host test |
| SC-008 | T3, T7 | guard tests; host test |
| SC-009 | T1, T7 | redaction classification; file mode and row removal host test |
| PB-1 | T2 | existing queue assertions pass unchanged with the store fake |
| PB-2 | T3, T5 | no start, wake, or typing for a kept target; the start step starts no agent (review and tests) |
| PB-3 | T6, T7 | the 0058 list, withdraw, and edit on kept entries (T2 store writes; T7 scenario 10; T6 scenario 8) |
| PB-4 | T1 to T8 | no CLI configuration write and no network call added (review of the diff) |

## Blockers

None. Every open choice is an OD above, which the owner may overturn.
