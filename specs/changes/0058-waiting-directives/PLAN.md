---
status: draft
spec: specs/changes/0058-waiting-directives/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: See and withdraw waiting directives (0058)

## Summary

Each entry in an agent's queue gets an entry id and a version. The Details tab of an agent shows its waiting list: one line per entry with its place, kind, sender, accept time, age, the start of its text, and why it waits. The person can show the whole text, withdraw any entry after one confirmation, and change the text of a directive, a task directive, a temp objective, or a scheduled directive. A withdraw or an edit names the entry by id and version, so it acts on one exact entry and is refused when the typing has begun, the entry has left the queue, or another window changed it. Each withdraw and edit goes into the action records with the person as actor. A scheduled directive that the person withdraws settles its run as `withdrawn` with no schedule notification.

**What you get:**

- Entry id, version, wall accept time, sender name, and a "typing has begun" state on every waiting entry.
- One wait reason per entry, computed from the same checks that decide delivery, so the list never disagrees with the delivery loop.
- Three person requests (`directive.waiting.list`, `.withdraw`, `.edit`) and one change event, none open to agents.
- Two new action record kinds, the schedule run result "withdrawn by the person" with no notification, and the edited objective in the temps view.
- The waiting list in the Details tab with its states, confirmation, one-line edit field, keyboard use, and screen reader texts.

**Why this approach:** the queue, the delivery conditions, the records, and the schedule settle already exist. The change adds identity to the entries, exposes the delivery checks one by one, and adds two person actions under the queue lock. No storage changes: the queue stays in memory until 0063.

**What it will not do:** the spec's Out of scope list. No queue persistence, no reorder, no move, no agent view, no edit of a report or end notice.

**Shape of the work:** 9 tasks, one PR (`feat/0058-waiting-directives`), one commit per task. **Effort:** L. T1, T3, and T4 get an independent review of their diff (queue lock and race rules).

**Start gate:** implementation starts only after 0052 is merged to `main`, with the specs that 0052 waits for (its desktop task waits for 0040). 0058 then ships before 0063 and 0055, which build on it.

## Goal

Every FR, SC, and PB of `specs/changes/0058-waiting-directives/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `M/` = `src/modules/agent`, `HI/` = `src/modules/hierarchy`, `S/` = `src/modules/schedule`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-13 at base `c39ec45`, with 0052 at `3665413` on `feat/0052-task-sessions`. Line numbers drift; tasks name the symbol.

- **Queue:** `HI/application/src/commands/send_directive/directive_queue.rs`: `WaitingDirective { sender, target, text, accepted_at, origin, from_temp }` with `accepted_at` from `DirectiveClock::steady_now`; `Sender { Agent, Schedule }`; `Origin { Directive, Report, Objective { by }, EndNotice, Scheduled { run_id }, TaskDirective(QueuedTask) }`; `TargetQueue { waiting, delivering, last_typed }`; `push`, `push_report` (a newer report replaces the sender's waiting one in place, never the claimed head), `claim_head` (takes out expired entries, claims the head), `take_head` (pops the head by whole-struct equality before typing), `finish`, `release`, `drain`, `close`. No accessor lists the entries today.
- **Delivery:** `send_directive_handler.rs`: `deliver_next` (claim, readiness, `Gone` drains the queue), `deliver_head` (`recheck`, task steps, `take_head`, `type_claimed`, `settle_typed`), `withdrawn` (task withdrawn, `record_failure`, `settle`), `record_failure` (schedule sender to `record_scheduled`, report to `ReportJournal::refused`, else `DirectiveJournal::record`), `recheck` (exempts `Objective { by: Actor::User }`). `task_steps.rs` (0052): `open_task` runs while the head stays in the queue and the claim is released between the steps; `submit_task` takes the head. `queue_objective`, `push_end_notice`, `queue_scheduled`, `queue_scheduled_objective`, `accept_scheduled` build the entries. `H/bootstrap/directive_delivery.rs`: the loop waits up to 1 s for work, then runs `deliver_waiting` every 250 ms.
- **Delivery conditions:** `H/bridges/directive_bridges.rs` `readiness_of_target`: stored status (not running gives `Gone`), then `held_by_person` from `H/bridges/person_input.rs` `holds_directives` (person typed within `PERSON_TYPING_PAUSE` 30 s, unsent draft, office text in the current run via `has_waiting_text`), then `status != WaitingForInput`, `held_by_person`, or `hooks.blocks_typing` (`H/bridges/hook_sessions.rs`: `ask_open || compacting`) gives `Busy`, then `screen_is_clear` (`T/domain/src/services/open_question.rs`). `Readiness { Ready, Busy, Gone }` in `HI/application/src/common/ports/directive_ports.rs` carries no cause. `DirectiveWriterBridge::deliver` marks `directive_typed`, pastes, waits for the text, then Enter or `office_text_left`.
- **Records:** `directive_ports.rs` `DirectiveJournal { record, record_objective, record_scheduled }`, `ReportJournal`, `ScheduledOutcome { Submitted, Unsubmitted, Withdrawn }`, `ScheduledOutcomes { settled, refusal }`. `H/bridges/directive_bridges.rs` `DirectiveJournalBridge`. `M/application/src/common/models/agent_action.rs` (`AgentAction`, `AgentActionEntry` with `detail` and `actor_label`), `action_journal.rs` `record_detailed`, `actor_scope.rs` (`enter`, `enter_labeled`, `enter_schedule`). `H/bridges/action_recorder.rs` maps each action to an audit kind; the audit `action` column is free text.
- **Schedules:** `H/bridges/schedule_bridge.rs` `settled` (writes the run result, then `after_result`), `notifies` (a `Withdrawn` result notifies unless the reason is `SERVER_STOPPED` or a loss notice), `H/bridges/schedule_run_job.rs` builds `ScheduledDirective` and calls `queue_scheduled_objective` for a new-temp run.
- **Temp objective storage:** `agent_agents.temp_objective` (`M/infrastructure/.../migrations/0009_agent_temp.sql`), `TempMark.objective`, read by `H/bridges/temp_ledger.rs` for the temps view (0020/FR-009).
- **Routing:** `H/server/connection.rs` dispatch chain (`X::accepts(&request.kind)` per gateway, as `hold_requests.rs`). `H/server/agent_call.rs` `ALLOWED_REQUESTS`: any other kind from an agent is logged, refused `NotAllowed`, and journaled through `journal_refusal`. Person requests run under `ActorScope::enter(Actor::User)` (as `schedule_requests.rs`). Events are published through `recorded_and_published`.
- **Text rules:** `HI/domain/src/services/call_rules.rs` `validate_directive_text`: not blank, at most `DIRECTIVE_MAX_CHARS` (8,192), no `char::is_control` (C0, DEL, C1).
- **Desktop:** `D/shell/agent-region/details-tab.svelte` renders `D/modules/agent/components/agent-details.svelte` (loading, failure with "Try again", sessions, action record). Module layout `D/modules/<name>/{components,models,services,state,views}` with `index.ts`. Service and event pattern: `D/modules/needs-you/services/needs-you-service.ts`, `state/needs-you-controller.ts` (`client.watchEvents`, `client.sendRequest`). `D/modules/agent/components/confirm-dialog.svelte`, `D/shared/ui/text-field.svelte` (one-line input), `D/shared/ui/announcer.svelte` (polite region), `D/modules/agent/models/task-text.ts` (`visibleText`, `taskLine` with 80 graphemes, `taskAge`), `D/modules/audit/models/action-entry.ts` (action kind labels). Focus after a row leaves: `needs-you-section.svelte`. Tests: colocated `*.spec.ts` with `bun test src`; e2e in `E/*.spec.ts` with `E/support/mock-core.ts` (`pushEvent`, request switch, `refusals`). Commands: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- **Rules:** `scripts/check-boundaries.sh` (modules meet only through host ports), clippy `-D warnings`, `cargo fmt`, public text has no internal names, archived specs are not edited, heavy builds run one at a time.
- **Design artifacts:** `contracts/interfaces.md` (entry fields, wire, reason codes, refusal codes, record texts, desktop texts). No new table and no external fact, so no data-model.md and no research.md.

## Decisions

- **D1 Start.** Rebase on `main` after 0052 is merged. Before T1, re-read the symbols in Context, mainly `task_steps.rs` and `take_head`, because 0052 may change them before it merges. If they differ from what T1 and T3 assume, amend the task text in this plan before code.
- **D2 Entry identity (FR-003, FR-005, Key entities).** `EntryId` is a UUID v4 value object in `HI/domain` (that crate already depends on `uuid`). It is restart-safe, so 0063 can keep it and no later entry repeats it. `version` starts at 1 and an edit raises it by 1. `take_head` and `begin_steps` match the head by `entry_id` and `version`, not by whole-struct equality, so an edit between the claim and the take makes the take fail and the round releases with nothing typed; the next round claims the new text.
- **D3 Being typed (Terms, FR-002, FR-005).** Two states, both set under the queue lock:
  - `take_head` moves the head into `TargetQueue.typing` instead of dropping it; `finish` and `release` clear it. The list shows it at place 1 with `being_typed`. `drain`, `close`, and expiry never see it, as today.
  - A task directive gets `typing_begun = true` through a new `begin_steps(entry_id, version) -> bool` that `open_task` calls before `TaskSessionOpener::open` on the first step. When it returns false (the person withdrew or edited the entry after the claim), `open_task` calls `release(target)` and returns without calling `open` and without any record: the person's action already recorded. `typing_begun` stays true between the steps and through a retry (0052/FR-006). Office withdrawals (`withdraw_head`, `Gone`, expiry, `close`) still remove it as today.
  - `withdraw_head` uses a new `take_head_untyped` that pops the head without setting `typing`, so an office withdrawal never shows a false "being typed" and never causes a false `typing_begun` refusal.
  - An entry is being typed when it is the `typing` entry or has `typing_begun`. Both show as `being_typed` in the list and neither offers Withdraw or Edit (contracts section 2).
  The person's withdraw and edit take the same lock, so "whichever comes first wins" holds: a withdrawal before `take_head` makes the take fail (0 characters typed); a `take_head` before the withdrawal makes it `typing_begun`.
  - Place: the `typing` entry counts as place 1 in the list and in the place that `push` and `push_report` answer, so the sender's answer and the list agree.
- **D4 Wait reason (FR-002).** A new `WaitCause` enum in `directive_ports.rs` with the codes of contracts section 3, and `DirectiveTarget::wait_cause(target, for_task) -> Result<WaitCause, String>`. The bridge computes it in the order of the spec, one check per cause; `readiness` and `readiness_for_task` become `wait_cause(..).map(WaitCause::readiness)`, so both paths share one source and the existing readiness tests keep passing. The map back: `Ready` gives `Ready`; `NotRunning(status)` gives `Gone` only when the agent is missing or `!status.is_running()`, and `Busy` otherwise (so `starting` stays `Busy` and the queue of a starting temp is never drained); every other cause gives `Busy`. `readiness_for_task` keeps its `ignore_waiting_startup_prompt` rule inside the `pending_office_text` check. A screen that cannot be read gives `question_on_screen`, as `screen_is_clear` treats it today; the bridge test names that case. Sleep is unchanged: an asleep agent is not running and its queue drains as today (PB-6). `person_input.rs` gets one query that returns which of its three holds applies. The head uses the task form when it is a task directive, as `deliver_next` does.
- **D5 List view (FR-001).** `DirectiveQueue::entries(target) -> Vec<WaitingDirective>` (the `typing` entry first, then the deque) and `SendDirectiveHandler::waiting_list(target) -> Result<WaitingList, HierarchyApplicationError>` with place, kind, display sender, `editable`, and the reason code for each entry. The kind map is a closed match over `Origin` with no catch-all, so a kind that a later change adds (0055) must name its kind, its editability, and its records. The server sends raw text; the desktop makes the visible form with `visibleText` and the first 80 graphemes with the cut rule of `taskLine` (FR-001, edge row on bidirectional characters).
- **D6 Accept data.** Each push sets `accepted_wall` (new `DirectiveClock::wall_now`) and `sender_name`: the agent's name through `DirectiveTarget::name_of`, the schedule's name through a new `schedule_name` field on `ScheduledDirective` that `schedule_run_job.rs` and the new-temp run fill, and the empty string for the person. `queue_scheduled_objective` sets `Origin::Scheduled { run_id, objective: true }` so the list shows "temp objective" with the schedule as sender.
- **D7 Withdraw (FR-003).** `SendDirectiveHandler::withdraw_by_person(target, entry_id, version) -> Result<(), EntryRefusal>` removes the entry under the lock in the check order of contracts section 4, then, outside the lock: `task_withdrawn` for a task directive (0052 registry), the records of contracts section 5 through a new `DirectiveJournal::record_by_person(entry, PersonChange::Withdrawn)`, and for `Origin::Scheduled` a new `ScheduledOutcome::WithdrawnByPerson`. It never calls `record_failure` and never calls `HoldService` (PB-2). The removal itself notifies the queue's `work` condvar, so the event of D9 follows.
- **D8 Edit (FR-004).** `SendDirectiveHandler::edit_by_person(target, entry_id, version, text) -> Result<u32, EntryRefusal>`: `validate_directive_text` first (outside the lock, so a refused text changes nothing), then under the lock the checks of contracts section 4, then replace `text` (and the record text of the origin when it has one), raise `version`, keep every other field. Then the records through `record_by_person(entry, PersonChange::Edited { old, new })`, and for a temp objective a new host port `TempObjectives::replace(temp, text)` that calls a new `AgentStore::update_temp_objective` (store port, `port_adapters.rs`, `agent_repository.rs`, and the store fakes) and publishes `agent.changed`, so open temps views show the edited objective (A2). The edit record holds two texts of up to 8,192 characters each, so `entry_edited` uses a detail bound of twice `DIRECTIVE_MAX_CHARS` plus the fixed words instead of the 8,192 bound of `capped_at_journal_bound`. A scheduled directive edit changes the entry only; the schedule keeps its text (US2 scenario 5).
- **D8a One person change at a time.** `SendDirectiveHandler` gets a `person_changes: Mutex<()>` that `withdraw_by_person` and `edit_by_person` hold from the check to the last record and store write. Person changes are rare, so this costs nothing, and two quick edits from two windows can never write the stored objective or the records out of order. The queue lock stays short inside it.
- **D9 Live list (FR-001, A4).** `H/bridges/waiting_list_watch.rs`, a thread that every 500 ms, for each target with waiting entries and each target whose list was not empty at the last pass, builds a digest of the list answer (ids, versions, places, typing, reason codes) and publishes `directive.waiting.changed { agent_id }` when it differs. It needs no wake-up from the queue: the 500 ms pass meets the 2-second limit on its own. A window that shows that agent reads `directive.waiting.list` again. Reason changes without a queue change (status, the 30-second pause ending) are caught by the 500 ms pass, so each change shows within 2 s. The pass costs nothing while every queue is empty.
- **D10 Requests (PB-3).** `H/server/waiting_requests.rs` with `WaitingGateway::accepts` for the three kinds of contracts section 2, added to the dispatch chain in `connection.rs`, under `ActorScope::enter(Actor::User)`, with withdraw and edit wrapped in `recorded_and_published` so every record entry, including the run result entry that `ScheduleBridge::settled` writes, reaches open windows. The kinds stay out of `ALLOWED_REQUESTS`, so an agent request is refused and recorded by the existing path. The withdraw and edit answers carry the fresh list, so a refusal shows the current queue (FR-005).
- **D11 Schedule result (MODIFIED 0025/FR-011, FR-012).** `ScheduleBridge::settled` handles `WithdrawnByPerson`: run result `withdrawn` with the reason "withdrawn by the person", written once into the target's record under `ActorScope::enter(Actor::User)` as the run result entry, with the schedule's name and short id in the detail text (contracts section 5), because the desktop shows the actor label only for a schedule actor; and `notifies` returns false for it. When the run no longer exists (the schedule was deleted, 0025 A13), `settled` reports that back and the handler writes the same entry without a run result (edge row). The skip rule of 0025/FR-008 then sees a settled run, so the next run is not skipped (US2 scenario 9).
- **D12 Desktop (User experience).** New module `D/modules/waiting/` (`models/waiting-entry.ts`, `services/waiting-service.ts`, `state/waiting-controller.ts`, `components/waiting-list.svelte`, `components/waiting-line.svelte`, `components/waiting-edit.svelte`). `details-tab.svelte` renders the list under `AgentDetails`. Fixed design, no design file:
  - A heading "Waiting entries" (focusable for focus return), then a list. Each line: place, kind label, sender, accept time (`HH:MM`) and age (`taskAge`, refreshed every 30 s), the visible start of the text, the reason text, and the buttons "Show whole text", "Withdraw", and "Edit" when `editable`. The being-typed line shows no Withdraw or Edit.
  - Withdraw opens `confirm-dialog.svelte` with the text of contracts section 6. Edit replaces the line text with `text-field.svelte` (one line), with Save and Cancel; Enter saves, Escape cancels.
  - A paste or a drop whose text has a carriage return or a line feed is stopped in the field: `text-field.svelte` gets `onbeforeinput` and `onkeydown` pass-through props, the waiting edit refuses `insertFromPaste` and `insertFromDrop` with such data, nothing is inserted, and the field names "the text has a line break" (US2 scenario 3). A plain `input` would otherwise join the lines without a word.
  - Each bidirectional format character shows in the field as its escape text, the form that `visibleText` uses. The map is reversible: before the field opens, the backslash of any escape text already in the entry that names a bidirectional format character is doubled; on Save, a single-backslash escape of that set turns back into the character and a doubled backslash turns back into one. A text saved unchanged comes back equal to the entry's text, character for character (OD-6).
  - Refusals and the person's own results are announced through one `announcer.svelte` in the list; list changes are not announced. When the focused line leaves, focus goes to the same action of the next line, or to the heading.
  - `D/modules/audit/models/action-entry.ts` gets labels for `entry_withdrawn` and `entry_edited`.
- **D13 No migration.** The change adds no table and no column: the queue stays in memory (0012 A4 until 0063), and the audit kind is free text. If a rebase ever needs one, the number is provisional, the change that merges last renames it, and no run uses the owner's real office database.
- **D14 Constitution check.** Module boundaries hold: entry, list, and person actions live in the hierarchy module; the action record variants in the agent module; the schedule result in the host bridge; temp objective storage through a host port. No new dependency (`uuid` is already a workspace dependency). Public text has no internal names. `docs/ARCHITECTURE.md` gets the waiting list flow (T9).
- **D15 Delivery and commits.** One PR, `per-task` commits: approval of this plan authorizes one local signed commit per task on `feat/0058-waiting-directives`, nothing more; push and PR need their own go-ahead. Split point if the owner wants two PRs: T1 to T5 (server) and T6 to T9 (desktop, e2e, docs).

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | Entry ids are UUID v4. | Never repeated, also across the restart keep of 0063; the hierarchy domain already uses `uuid`. |
| OD-2 | The server sends a reason code; the desktop owns the texts. | One place for the person's words; the server tests check codes. |
| OD-3 | The live list is a change event plus a re-read, from a 500 ms digest pass. | Wait reasons change on time and status, not only on queue changes; the event stays small even with 20 texts of 8,192 characters. |
| OD-4 | A task directive counts as being typed from its first step to the end of its submit, including a retry of 0052/FR-006. | Terms "Being typed"; a withdraw between the steps would leave an opened task session. |
| OD-5 | The temp objective edit updates the stored objective, so the temps view shows it. | A2. |
| OD-6 | In the edit field a bidirectional format character shows as its escape text, with a doubled backslash for escape text that was already in the entry, and Save maps both back. A person who types a single-backslash escape of that set by hand gets the character. | A one-line input cannot draw the character visibly; the escape form is the one the visible form already uses; the doubling keeps an unchanged text equal. |
| OD-7 | The person's withdrawal of a scheduled run is written once, by the schedule bridge, as the run result entry with the person as actor and the schedule's name and short id in the detail text. | FR-003 and MODIFIED 0025/FR-012 ask for one entry that names the schedule; the desktop shows an actor label only for a schedule actor. |
| OD-10 | Person withdrawals and edits run one at a time in the office (D8a). | Keeps the stored objective and the records in edit order with no per-target lock table. |
| OD-8 | The waiting list goes into its own desktop module under the Details tab, not into `agent-details.svelte`. | It has its own service, event, and states; the details component stays one job. |
| OD-9 | One PR, per-task commits. | Same shape as 0052 and 0055; the T5 and T6 split point exists if wanted. |

## Scope

In: D1 to D15, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to the delivery conditions themselves, the cap of 20, the report share, or the 10-minute limit; persistence (0063).

## Tasks

### T1 Entry identity and typing state (D2, D3, D5, D6)

Files: `HI/domain` `EntryId`; `directive_queue.rs` (new fields, `Origin::Scheduled { objective }`, `typing`, `begin_steps`, `take_head` and `begin_steps` by id and version, `entries`, `finish`/`release` clear `typing`); `directive_ports.rs` (`DirectiveClock::wall_now`); `send_directive_handler.rs` and `task_steps.rs` (set the new fields at each push, call `begin_steps` in `open_task`); `ScheduledDirective.schedule_name` and its builders in `H/bridges/schedule_run_job.rs` and the new-temp run; `H/bridges/system_clock.rs`.
Tests: each push gives a new id and version 1; the being-typed head lists at place 1 until `finish`, and a push behind it answers the same place the list shows; a task directive keeps `typing_begun` across the release between steps and a retry; `begin_steps` after the entry was withdrawn or edited returns false, `open` is never called, and no step is kept; `take_head` fails after the head's version changed, and the round types nothing; `withdraw_head` never sets `typing`; a replaced report has a new id at the same place; two entries with the same text have different ids; `drain`, `close`, and expiry behave as before. Existing assertions stay unchanged; the 13 `WaitingDirective` literals and the `ScheduledOutcomes` fakes move to one test builder first, in this task.
Depends on: start gate.
Done when: `cargo test -p hierarchy-domain -p hierarchy-application -p office-harnessd` and `scripts/check-boundaries.sh` pass.

### T2 Wait causes (D4)

Files: `directive_ports.rs` (`WaitCause`, `DirectiveTarget::wait_cause`), `H/bridges/directive_bridges.rs` (`wait_cause_of_target`, readiness derived from it), `H/bridges/person_input.rs` (which hold applies), `H/bridges/hook_sessions.rs` (ask open and compacting apart).
Tests: one host bridge test per code of contracts section 3 except `being_typed` and `behind`, each with exactly one failing condition, plus two failing conditions that give the earlier code; `not_running` carries `starting` and still reads as `Busy`, so the queue is not drained; an unreadable screen gives `question_on_screen`; the task form ignores the waiting startup prompt as `readiness_for_task` does; every existing readiness test passes unchanged.
Depends on: start gate (parallel with T1; disjoint files except `directive_ports.rs`, which T1 touches only for the clock: run T1 first or merge by hand).
Done when: `cargo test -p hierarchy-application -p office-harnessd` passes.

### T3 Withdraw by the person (D7, D11, FR-003, FR-005, MODIFIED 0025/FR-011, FR-012)

Files: `send_directive_handler.rs` (`withdraw_by_person`, `EntryRefusal`), `directive_queue.rs` (remove by id and version under the lock), `directive_ports.rs` (`PersonChange`, `DirectiveJournal::record_by_person`, `ScheduledOutcome::WithdrawnByPerson`, `ScheduledOutcomes::settled` reports a missing run), `M/application` `AgentAction::EntryWithdrawn`, `H/bridges/directive_bridges.rs` (`record_by_person`: the record table of contracts section 5 under `Actor::User`), `H/bridges/action_recorder.rs` (`entry_withdrawn`), `H/bridges/schedule_bridge.rs` (`WithdrawnByPerson`, `notifies`).
Tests: each kind writes exactly the records of contracts section 5 with the person as actor and the reason "withdrawn by the person"; a withdrawn task directive releases its registry delivery; the refusal order (`typing_begun` for the typing entry and a stepped task directive, `left_queue`, `changed`); a hold on the office and on the target refuses nothing and no rate slot is taken (PB-2); a scheduled run settles `withdrawn` with that reason, writes one entry, adds no notification, and the next due run is not skipped; a deleted schedule gives one target record and no run result; two entries with the same text, withdraw the second, the first is typed once (SC-007); a withdraw racing `take_head` in 200 rounds never both types and records a withdrawal; a withdraw between `claim_head` and `begin_steps` of a task directive gives 0 `open` calls and no kept step; a withdrawn task directive writes the person's records only, not also the `record_failure` withdrawal record; a schedule-made temp objective (`Origin::Scheduled { objective: true }`) writes the schedule row of contracts section 5.
Depends on: T1.
Done when: `cargo test -p hierarchy-application -p agent-application -p office-harnessd` passes.

### T4 Edit by the person (D8, FR-004, FR-005, PB-4)

Files: `send_directive_handler.rs` (`edit_by_person`, `person_changes`), `directive_queue.rs` (replace under the lock), `AgentAction::EntryEdited`, `action_recorder.rs` (`entry_edited`), `directive_bridges.rs` (`record_by_person` for `Edited`, its detail bound), new host port `TempObjectives` in `directive_ports.rs` and its bridge, `M/application` store port `update_temp_objective`, `M/infrastructure` `agent_repository.rs` and `port_adapters.rs`, the store fakes, and the `agent.changed` publish.
Tests: blank, 8,193 characters, a line feed, DEL, and a C1 character are refused with the rule and change nothing; 8,192 characters are accepted; a report and an end notice are refused `not_editable`; an edit keeps id, place, accept times, task id and name, and raises the version; the typed text is the new text only and the task line shows it only after submit (PB-4); a second edit with the old version is refused `changed`; an edit after `take_head` is refused `typing_begun`; a scheduled edit leaves the schedule's text; a temp objective edit shows in the temps view and publishes `agent.changed`; two edits from two windows leave the stored objective at the newer text; records hold old and new text in the records of contracts section 5, also when both are 8,192 characters long.
Depends on: T3 (shares `record_by_person`).
Done when: `cargo test -p hierarchy-application -p agent-application -p office-harnessd` passes.

### T5 Requests, refusals, and live event (D9, D10, FR-001, PB-3)

Files: `H/server/waiting_requests.rs`, `H/server/connection.rs` (dispatch), `H/bridges/waiting_list_watch.rs`, `H/bootstrap` wiring, JSON of contracts section 2.
Tests (host, `HT/waiting_list.rs`, scratch data folder): SC-001 (20 entries of 5 kinds across targets, each listed within 2 s with place, kind, sender, age data, reason; rate limit set to 10 as the SC says); SC-002 (20 withdrawals, 0 characters typed, records, 4 scheduled runs `withdrawn`, 0 schedule notifications); SC-003 (10 edits typed with the new text only); SC-004 (5 each of `typing_begun`, `left_queue`, `changed`; 0 entries change; the `typing_begun` cases use a task directive held between its steps by a fake opener, which is reliably reachable); SC-006 (10 agent requests of the three kinds refused and recorded, 0 entries change); the event follows a push, a withdraw, an edit, a take, and a status change within 2 s; `Unreadable` when the status store fails.
Depends on: T2, T3, T4.
Done when: `cargo test -p office-harnessd` passes, including `agent_secrets_redaction` (no new text column, so it must stay green unchanged).

### T6 Desktop model, service, and controller (D12)

Files: `D/modules/waiting/models/waiting-entry.ts` (parse the list answer, kind labels, sender text, reason texts, line text with `visibleText` and the 80-grapheme cut, refusal texts, bidirectional escape map for the field), `services/waiting-service.ts`, `state/waiting-controller.ts` (load, retry, reload on `directive.waiting.changed` for the shown agent, withdraw, edit, one state per agent), `index.ts`.
Tests (`*.spec.ts`): every reason code and both `behind` forms; every kind label including `report (question)` and `task directive T-12`; an unknown kind shows raw and is not editable; a text of 81 characters is cut with an ellipsis; control and bidirectional characters show in visible form; the field map round-trips a text with each bidirectional format character, and a text that holds literal escape text and a real bidirectional character comes back equal when saved unchanged; refusal texts.
Depends on: contracts section 2 (can run in parallel with T1 to T5).
Done when: `bun test src`, `bun run check`, `bun run lint`, and `bun run format:check` pass in `src/apps/desktop`.

### T7 Desktop list, actions, and accessibility (D12, User experience)

Files: `D/modules/waiting/components/*.svelte`, `D/shell/agent-region/details-tab.svelte`, `D/shared/ui/text-field.svelte` (`onbeforeinput` and `onkeydown` pass-through), `D/modules/audit/models/action-entry.ts` (two kind labels).
Tests: component specs where the repo has them; the e2e of T8 covers the flow.
Depends on: T6.
Done when: the same four desktop checks pass.

### T8 End-to-end (US1, US2, SC-005)

Files: `E/support/mock-core.ts` (the three requests, the event, scripted refusals), `E/waiting-list.spec.ts`.
Tests: US1 scenarios 1 to 7; US2 scenarios 1 to 10 at the desktop side (the server side is in T5); keyboard only: read, withdraw, and edit in 3 agents with 0 pointer actions (SC-005); accessible names of 10 lines carry place, kind, sender, age, and reason; focus moves to the next line or the heading when the focused line leaves; only refusals and own results are announced; a paste and a drop with a line break are both refused and insert nothing; the action record shows the schedule's name and short id for a withdrawn scheduled directive.
Depends on: T5, T7.
Done when: `bun run e2e` passes for the new spec and the existing specs.

### T9 Docs and ship step

Files: `docs/ARCHITECTURE.md` (waiting list, entry identity, person actions, live event), `specs/agent-hierarchy/SPEC.md` (ADDED FR-001 to FR-005, PB, entities, reversed out-of-scope line and the narrowed 0012 A7), `specs/scheduled-directives/SPEC.md` (MODIFIED 0025/FR-011 and FR-012 with "(Modified by change 0034 and 0058.)" on FR-012), the spec's Deviations, the checklist, and the archive move of the change folder as earlier changes did.
Depends on: T1 to T8.
Done when: the living specs read as the spec says, a word diff of each MODIFIED entry shows only the 0058 words, and no internal name or em dash is in the diff.

## QA and evidence

- Hands-on run in a scratch office (own data folder, never the owner's real office database), with the built server and desktop: a lead and a member with a long turn; send 3 directives, a report, and a scheduled directive; read the list; withdraw one, edit one, open a second window and edit the same entry from it; check the typed text, the action records, the schedule history, and the absence of a schedule notification. Screenshots of each state of User experience.
- Keyboard and screen reader pass: Orca on Linux over the Details tab (labels, announcements, focus return).
- CI green on Linux, macOS, and Windows.

## Final verification

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- The Traceability table below has evidence for every row.
- An independent review of T1, T3, and T4 diffs (queue lock, race, record count) before the PR.

## Traceability

| Item | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T5, T6, T7, T8 | T5 list and event tests; T6 model tests; T8 US1 scenarios 1 to 3, 5, 7 |
| FR-002 | T1, T2, T5, T6 | T2 one test per cause; T1 being typed; T8 US1 scenarios 4 and 6 |
| FR-003 | T3, T5, T8 | T3 record table per kind; T5 SC-002; T8 US2 scenarios 1, 8, 9, 10 |
| FR-004 | T4, T6, T7, T8 | T4 rule and record tests; T8 US2 scenarios 2 to 5 |
| FR-005 | T1, T3, T4, T5, T8 | T3 and T4 refusal order; T5 SC-004; T8 US2 scenario 6 |
| MODIFIED 0025/FR-011 | T3, T5 | no notification for `WithdrawnByPerson`; SC-002 count |
| MODIFIED 0025/FR-012 | T3, T9 | one run result entry with the person as actor; living spec tag |
| SC-001 | T5 | host test |
| SC-002 | T5 | host test |
| SC-003 | T5 | host test |
| SC-004 | T5 | host test |
| SC-005 | T8 | keyboard-only e2e and label checks; Orca pass in QA |
| SC-006 | T5 | host test through the agent call path |
| SC-007 | T3 | handler test with two equal texts |
| PB-1 | T1, T3 | existing queue assertions unchanged (constructors through one builder); a withdrawal frees a place, an edit frees none |
| PB-2 | T3 | hold and rate tests |
| PB-3 | T5 | agent refusal test; the subtree read is unchanged (existing tests) |
| PB-4 | T4 | task line test |
| PB-5 | T1 to T9 | no CLI configuration write and no network call added (review of the diff) |
| PB-6 | T1 | the sleep drain of `deliver_next` is unchanged (existing tests) |

## Blockers

None. Every open choice is an OD above, which the owner may overturn.
