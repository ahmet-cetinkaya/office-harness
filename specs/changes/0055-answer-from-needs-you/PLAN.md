---
status: draft
spec: specs/changes/0055-answer-from-needs-you/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Answer a report from Needs you (0055)

## Summary

Each Needs you item that waits for an answer gets an Answer action. It opens a one-line field under the item text. Send puts the answer at the end of the agent's queue as a new entry kind `answer`, and the office types it as it types a directive: only under the delivery conditions, Enter only when the text shows. The typed line starts with a fixed heading that names the person and quotes the report, so the agent knows what the answer is for. An answer belongs to the session in which the agent sent the report; if the agent's session changes first, the office takes the answer back and shows its text for copy. An answer to an asleep agent wakes it as the person's wake. The item stays until the answer is submitted, and shows "answer waits", "answer typed but not sent", or "answer not delivered" with the reason meanwhile.

**What you get:**

- A session key per agent (the root of its continued sessions), recorded with each report and latest event of an item.
- Report and event ids on the item, and its answer state, in one new item migration.
- The `answer` entry in the queue: outside the cap of 20, one per agent, with its quoted report and session, in the waiting list of 0058, kept across a restart by 0063.
- The heading builder with the quote and its escapes.
- The `needs_you.answer` request with every refusal of FR-002, the wake for an asleep agent, and the withdrawal on a session change.
- The answer field, its states, the draft per agent, the Copy action, and the screen reader texts in the desktop.

**Why this approach:** the answer reuses the queue, the delivery conditions, the typing path, the wake, the waiting list, and the restart keep that 0012, 0018, 0058, and 0063 already give. The new code is the entry kind, the item state, and the checks around them.

**What it will not do:** the spec's Out of scope list. No answer field on the banner, no answer to a permission ask, no answer ahead of the queue, no second waiting answer.

**Shape of the work:** 12 tasks, one PR (`feat/0055-answer-from-needs-you`), one commit per task. **Effort:** L. T4, T5, and T6 get an independent review of their diff (queue, delivery, acceptance checks).

**Start gate:** implementation starts only after 0052, 0058, and 0063 are all merged to `main` (spec Context: the answer goes through the waiting list and edit of 0058 and the restart keep of 0063, and must not cross the task sessions of 0052).

## Goal

Every FR, SC, and PB of `specs/changes/0055-answer-from-needs-you/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `M/` = `src/modules/agent`, `HI/` = `src/modules/hierarchy`, `N/` = `src/modules/notification`, `T/` = `src/modules/terminal`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-13 at base `c39ec45`, with 0052 at `0f98c77` on `feat/0052-task-sessions`; 0058 (`3673984`) and 0063 (`eb72e08`) are approved specs with no code yet. Line numbers drift; tasks name the symbol.

- **Needs you item:** `N/domain/src/entities/needs_you_item.rs` (`NeedsYouItem { agent_id, first_event_at, latest, origin, report, waits_only }`, `ItemReport { kind, text, at }` with no id, `record_event`, `record_report`, `order`), `N/domain/src/value_objects/attention_event.rs` (`AttentionKind`: nine kinds; "finished its turn" and "its turn ended with an error" are the details `turn_stopped` and `turn_failed` of `waiting_for_input`). SQLite table `notification_needs_you` (`N/infrastructure/src/persistence/migrations/0003` to `0006`), `needs_you_repository.rs` (`save` is `INSERT OR REPLACE`), store trait `needs_you_store.rs`.
- **Item removal:** `N/application/src/commands/needs_you/needs_you_service.rs` (`dismiss`, `clear`, `clear_on_read`, `forget_missing`), `clear_reason.rs` (0008/FR-005 rules), `H/bridges/notification_bridge.rs` (`StatusFrame::clear_reason`, `apply_frame`, `arm_work_bound`, `end_stretch_at_bound`, `clear_on_input_while_working`, `attention_detail`, `record_report`), `H/bridges/hold_bridges.rs` (hold release), `H/server/notification_requests.rs` (`clear_answered_item`: terminal open clears with `TerminalOpened`). Mark read: `read_agent_notifications_handler.rs`.
- **Item wire:** `N/presentation/src/handlers/needs_you_handlers.rs` (`needs_you.list`, `needs_you.dismiss`), `N/presentation/src/mappings/notification_json.rs` (`needs_you.changed` with the whole list), `H/bridges/needs_you_bridge.rs` (the one writer of the item store: `record`, `record_report`, `clear`, `dismiss`, `publish_when`).
- **Reports for the person:** `HI/application/src/commands/send_report/send_report_handler.rs` (`send_to_person`, `visible_text` applied once), `H/bridges/person_reports.rs`, `src/kernel/src/visible_text.rs` (C0 to control pictures, DEL `␡`, C1 and bidirectional format characters to `\uXXXX`). `ReportKind` in `HI/domain/src/services/report_rules.rs`.
- **Queue (0012, 0015):** `HI/application/src/commands/send_directive/directive_queue.rs` (`DirectiveQueue`, `TargetQueue`, `WaitingDirective`, `Sender { Agent, Schedule }`, `Origin { Directive, Report, Objective, EndNotice, Scheduled }` plus 0052's `TaskDirective`, `QUEUE_LIMIT` 20, `REPORT_SHARE` 10, `WAIT_LIMIT` 10 min, `push`, `push_report`, `claim_head`, `close`), `send_directive_handler.rs` (`accept`, `queue_objective`, `deliver_waiting`, `deliver_next`: `Readiness::Gone` drains the queue, `recheck`, `withdrawn`, `record_failure`), `H/bootstrap/directive_delivery.rs` (250 ms loop). 0058 adds entry ids, versions, the waiting list, the wait reasons, withdraw, and edit; 0063 persists entries.
- **Delivery:** `H/bridges/directive_bridges.rs` (`DirectiveTargetBridge::readiness`, `screen_is_clear`, `DirectiveWriterBridge::deliver`: paste, `text_showed` within 2 s, Enter or `office_text_left`), `H/bridges/person_input.rs` (`holds_directives`, `holds_text`, `pending_office_text`), `H/server/agent_call.rs` (`delivery_json`).
- **Holds and limits:** `HI/application/src/commands/hold/hold_service.rs` (`guard`, `decide`); person actions never call `guard`; `recheck` exempts `Objective { by: Actor::User }`.
- **Action record:** `M/application/src/common/models/agent_action.rs` (`AgentAction`, `AgentActionEntry`), `action_journal.rs` (`record_detailed`), `actor_scope.rs` (`ActorScope::enter(Actor::User)`), `H/bridges/action_recorder.rs` (kind mapping to the audit `ActionKind`).
- **Idle sleep and wake (0018):** `H/bridges/idle_sleep_gate.rs` (`check`; condition (d) is `check_input_line` with `waiting_count`; `SleepingAgents` `begin`/`end`), `H/server/resume_run.rs` (`ResumeContext::wake(agent, Actor::User)`, `wake_and_wait`, `WakeResult { Continued, NewSession, Held, Refused, Unfinished }`), `H/bridges/schedule_run_job.rs` (`wake_then_queue`: the model for wake, then queue).
- **Sessions:** `agent_sessions(id, agent_id, cli_session_id, continued_from, ...)`; `M/application/src/common/session_launcher.rs` (`begin_session`: every `LaunchKind::Continue` sets `continued_from`, `NewTask` does not), `session_repository.rs` (`latest_for_agent`), `H/bridges/terminal_host.rs` (`session_started(agent, run)`). No event says "the session changed" today. 0052: `task_steps.rs` (`open_task`, `submit_task`), `H/bridges/task_session_opener.rs`, `start_task_session_handler.rs`.
- **Desktop:** `D/modules/needs-you/components/needs-you-section.svelte` (rows, Open, Dismiss with focus to the heading, report text clamp), `D/modules/needs-you/models/needs-you.ts` (`NeedsYouItem`, `readItems`, `eventText`, `rowOf`), `D/modules/needs-you/state/needs-you-controller.ts` (`dismiss`, `takeTop`), `D/modules/needs-you/services/needs-you-service.ts`, `D/modules/panel/views/needs-you-view.svelte`, `D/shell/live-announcer.svelte`, `D/modules/sleep/models/sleep.ts` (`WakeResultKind`), the clipboard plugin as used in `D/modules/terminal/views/terminal-view.svelte`, `E/support/mock-core.ts` (`recordReport`, `needs_you.list`, `needs_you.dismiss`).
- **Rules:** `scripts/check-boundaries.sh` (modules meet only through host ports), clippy `-D warnings`, `cargo fmt`, `svelte-check`, eslint, prettier; public text has no internal names; archived specs are not edited; heavy builds run one at a time.
- **Design artifacts:** data-model.md (session key, item columns, answer entry) and contracts/interfaces.md (heading, wire, waiting list row, action record texts). No external library or CLI fact is new, so there is no research.md.

## Decisions

- **D1 Start.** Rebase on `main` after 0052, 0058, and 0063 are merged. Before T1, re-read the symbols in Context and the shapes that 0058 and 0063 gave the queue (entry id, version, person sender, waiting list query and its change signal, the kept entry store, the lost and cut-off paths). If they differ from what T4, T5, and T8 assume, amend the task text in this plan before code. If 0063's fix after its gate changes 0063/FR-001, FR-003, PB-1, or PB-2, re-check FR-003, FR-005, and SC-015 first.
- **D2 Session key (Terms "Current session", A5).** As data-model.md says: the root row of the `continued_from` chain. It identifies a conversation for every CLI: one that reports its id, one that reports it late (codex), and one that reports none (a wake that continues keeps the row chain; a CLI that cannot continue always starts a new root). `M/application` gets `session_key_of(session, store)`; the host keeps `CurrentSessions` (`H/bridges/current_sessions.rs`): filled at server start from `latest_for_agent`, set at each `begin_session`, and it emits `SessionChanged { agent, from, to }` when the key differs. An agent `starting` before its row is written has no key and matches no answer session. Outside the agent module the key is a plain string, so no module depends on another (`scripts/check-boundaries.sh`). This is the "identified by the CLI session id, or by the run" rule of the spec in a form that also survives a restart (OD-1).
- **D3 Item ids and sessions (FR-001).** Migration `0007_needs_you_answer.sql` (data-model.md). `record_event` gives a new `latest_id` and stores `latest_session`; `record_report` gives a new `report_id` and stores `report_session`; both take the key from `CurrentSessions` through a host port that `needs_you_bridge.rs` calls. UUID v4 ids, so an item that leaves and comes back never repeats a shown item state (edge row "another window's answer was submitted and a new item came").
- **D4 Answerable (Terms).** `NeedsYouItem::answerable()`: latest kind `report`, or `waiting_for_input` with any detail (quiet, `turn_stopped`, `turn_failed`). Every other kind, and every kind added later, is not answerable (a closed match with no catch-all that says yes). Answerable status: `starting`, `working`, `waiting for input`, `asleep`, or going to sleep (`SleepingAgents`).
- **D5 Answer entry (FR-002, FR-006).** `Origin::Answer(AnswerEntry)` with the attributes of data-model.md and the person sender of 0058. `DirectiveQueue::push_answer` puts it at the end, refuses a second answer to the target, and counts it toward neither `QUEUE_LIMIT` nor `REPORT_SHARE`: `push`, `report_room`, and the two cap pre-checks in `send_directive_handler.rs` (`handle` and `queue_scheduled`, both on `waiting_count`) use a new count without answers; `waiting_count` stays the total, so idle sleep condition (d) counts the answer, and the idle sleep reason text (`QUEUE_NOT_EMPTY`) names answers too. `recheck` exempts it from every hold, as the person objective; no `guard`, no rate window, no automatic hold. The waiting list of 0058 shows it as contracts/interfaces.md section 3 says; it is editable under 0058/FR-004 and FR-005; withdraw records go to the agent's action record (FR-007).
- **D6 Delivery (FR-002, FR-003, PB-3).** The answer is typed by `DirectiveWriterBridge::deliver` with the line of contracts/interfaces.md section 1. Two guards in `deliver_next`, before claim:
  - Session: the head answer whose `session` is not the agent's current key is withdrawn with "the agent started a new session" and nothing is typed (SC-012). The same withdrawal runs at once on `SessionChanged` for a waiting answer of that agent, so the item shows it without waiting for the head (FR-003 "before the answer is typed").
  - Wake: while `awaiting_wake` is set, the answer is not claimed, and the `Readiness::Gone` drain of `deliver_next` keeps it (it drains every other entry as before). The 10-minute count runs from accept (Context of the spec), so `WAIT_LIMIT` applies unchanged.
  Every result (submitted, unsubmitted, withdrawn with reason, cut off) goes to a new port `AnswerOutcomes` that the host implements (T5, T7). `Origin::Answer` skips the task-text receipt (`type_claimed`, `receipt.received`) and the directive journal (`record_failure`), so the task line never changes (PB-4) and every record is the answer record of FR-007. Order of an outcome: the item update through `AnswerOutcomes` first, then 0063 drops the kept entry, so a crash between them leaves a kept entry (cut off at start under 0063/FR-001) and never an item that waits for an entry that is gone.
- **D7 Wake (FR-003).** `H/bridges/answer_wake.rs`, after the model of `wake_then_queue`, but the entry is already in the queue with `awaiting_wake`:
  - Asleep at accept: after the locks of D10 are released, `ResumeContext::wake(agent, Actor::User)` and `wake_and_wait` on the answer's own thread. `Continued`: clear `awaiting_wake`. `NewSession`: withdraw with "the agent started a new session" (the `SessionChanged` path may already have done it; a withdrawal finds the entry by id and records once). `Held(reason)`: withdraw with that reason ("the wake ends on hold"). `Refused(reason)`: read the agent's status; if it is not asleep (another route woke it), clear `awaiting_wake`; if it is still asleep, withdraw with the reason ("its session does not start"). `Unfinished`: clear `awaiting_wake` and let the session guard of D6 and the delivery conditions decide, because FR-003 lists no withdrawal for it.
  - Going to sleep at accept: set `awaiting_wake`; the answer's thread polls `SleepingAgents` every 250 ms (the delivery loop period) until the agent leaves it, then wakes it as above if it is asleep, else clears `awaiting_wake`. The 10-minute limit bounds the wait.
  - The wake result shows on the item as text (`answer.wake_result`, contracts section 2) while the answer waits for its wake, because 0018/FR-008 shows it only in the agent's details and terminal view.
- **D8 Restart (FR-003, FR-005, 0063).** 0063 keeps every attribute except `awaiting_wake`, which lives in memory only, so a kept answer whose wake was cut by a crash never blocks its queue; it waits under 0063/FR-002 and the session guard of D6. At server start, after 0063 loads the kept entries and before delivery begins: a kept answer whose agent is asleep is withdrawn with "the background server ended before the wake"; then each item with `answer_state = waits` whose `answer_entry` is not in the loaded queue and was not recorded as cut off becomes `not_delivered` with "lost at the start" and no text, and gets one "answer lost at the start" record (this also covers an entry that 0063/FR-003 could not read). A cut-off answer (0063/FR-001) becomes `not_delivered` with "cut off, it may have reached the agent" and its text.
- **D9 Item answer state (FR-005, MODIFIED 0008/FR-004, 0008/FR-005).** `NeedsYouItem` gains the answer fields of data-model.md and these methods: `answer_accepted`, `answer_submitted`, `answer_unsubmitted`, `answer_withdrawn`, `answer_cut_off`, `answer_lost`, each applied only when `answer_entry` matches.
  - Submitted: remove the item unless its `report_id` differs from the answer's `answer_report_id` (acceptance refused every earlier change, so a different id is a report accepted after the answer; queue times and item times come from different clocks and are never compared); mark read the agent's notifications that arrived before `answer_accepted_at`, a wall-clock time (`read_agent_notifications` gains an optional cut time). The desktop then reloads `notification.list` (contracts section 2).
  - `clear_reason.rs`: while `answer_state` is `waits` or `not_delivered`, only `TerminalOpened`, `Stopped`, deletion, and dismiss clear the item; `Resumed`, the work bound, input while working, and hold release leave it. For `not_delivered` this goes beyond MODIFIED 0008/FR-005 (D16): a start writes `starting` after the session row, so the `SessionChanged` withdrawal always comes before the `starting` frame, and without this rule `Resumed` would remove an item with no report right after it showed the undelivered text, against US3 scenario 9, SC-012, and the edge rows on a new session and on a turn of more than 10 minutes.
  - Not delivered: the item stays unless 0008/FR-004 or 0008/FR-005 removes it (for example a stop); exited or failed agents keep the item with no Answer (the status is not answerable).
  - Answer offer (`answer.offered` on the wire): `answerable()`, the current key equals the item's answer session, and the state is not `typed_not_sent`. The desktop adds the status check.
  - Place and wait reason: from 0058's waiting list query. The host builds the `answer` object for `needs_you.changed` and `needs_you.list` (the notification module sees only items) and republishes on 0058's queue change signal, on `SessionChanged`, and on each status change of an agent with a waiting answer (the wait reason follows the status), so each change shows within 2 s (SC-004).
- **D10 Acceptance (FR-002).** `H/bridges/answer_bridge.rs` handles `needs_you.answer` (routed in `H/server/answer_requests.rs` ahead of the notification gateway). It runs the checks in the order of contracts/interfaces.md section 2 and, when all pass, pushes the entry and sets the item to `waits`, inside two locks taken in the existing order: first `StatusOrder` (so no status, session, or sleep change of the agent comes between the checks and the push), then the needs-you bridge lock (so no item change and no second Send from another window comes between them). The wake of D7 starts only after both are released, because `agent.wake` takes `StatusOrder`. An answer accepted between the sleep step's check and its start of going to sleep is caught by the check that 0018/FR-002 runs again right before it ends the CLI, which counts the answer (D5); T8 tests that order. Refusals, the accept, and every outcome are recorded as contracts/interfaces.md section 4 says, under `ActorScope::enter(Actor::User)`, each once. The answer counts toward no limit and is refused by no hold (0007/PB-1).
- **D11 Heading (FR-004).** A pure function `answer_line(quoted, text, today)` in `HI/domain/src/services/answer_heading.rs` by contracts/interfaces.md section 1. The quote is cut, then escaped, so a cut never splits an escape. Time in the server's local time; the answer stores the quoted report's accept time, so an edit or a restart keeps the heading.
- **D12 Desktop (User experience, FR-001).** Fixed design for the field, inside the item, below the report text:
  - One row: a `textarea` that fills the item width and wraps long text on the screen, then a Send button. Enter is caught and sends; it never adds a line break. Under it, one hint row in the item's secondary text color: "1 to 8,192 characters on one line" when empty, "Sending wakes the agent" for an asleep agent, "Checking the answer" while sending, or the refusal "Not sent: `<reason>`" with the same icon and text color as other failures in the panel.
  - Escape closes the field and keeps the draft. A paste keeps its text as pasted, line breaks included, and the hint names the rule at once; Send carries the raw text, so the server refuses it with the rule, records the refusal (FR-007, SC-008, SC-009), and types nothing. The field never strips a character.
  - States on the item as text rows: "Answer waits, place `<n>`: `<wait reason>`", plus "This answer quotes the `<kind>` report of `<time>`" when the item shows a newer report; "Answer typed but not sent: open the terminal to send or clear it" with the Open action; "Answer not delivered: `<reason>`" with the undelivered text in a read-only box, a Copy button, and, while the item offers Answer, "Put the text in the field" when the field holds a draft (else the field opens with the text).
  - Draft per agent in the needs-you controller (memory only). After Send, focus moves to the Answer action of the next item, or to the Needs you heading when none is left.
  - Accessibility: field name "Answer to `<agent name>`", description with the quoted report's kind, time, and quote; the answer state is part of the item's label; a change of the answer state is said once through `live-announcer.svelte` without moving focus. Copy uses the clipboard plugin and shows the clipboard failure text of the terminal view on refusal.
- **D13 Migration.** One migration, `N/.../migrations/0007_needs_you_answer.sql`. Its number is provisional: the change that merges to `main` last renames its migration to the next free number and tests from a database of the previous version. No hands-on or QA run uses the owner's real office database; every run uses a scratch data folder.
- **D14 Constitution check.** Module boundaries hold: the item state lives in the notification module, the entry and the heading in the hierarchy module, the session key in the agent module, and the host wires them through ports (`CurrentSessions`, `AnswerOutcomes`). No new dependency. Public text has no internal names. `docs/ARCHITECTURE.md` gets the answer flow (T12).
- **D15 Delivery and commits.** One PR, `per-task` commits: approval of this plan authorizes one local signed commit per task on `feat/0055-answer-from-needs-you`, nothing more; push and PR need their own go-ahead. If the owner wants two PRs: T1 to T9 (server) and T10 to T12 (desktop and docs).

- **D16 Deviation to record.** The spec's Deviations get one line at ship (T12): "An item that shows answer not delivered is removed only by deletion, a stop, a terminal open, and Dismiss, as while an answer waits, so that the undelivered text stays as US3 scenario 9, SC-012, and the edge rows say; FR-005's 'unless 0008/FR-005 removes it' would otherwise remove an item with no report at the `starting` of the new session." (OD-11)

### Decisions taken for the owner (the owner may overturn any)

| Id | Decision | Why |
|---|---|---|
| OD-1 | The session key is the root of the `continued_from` chain, not the raw CLI session id. | Same result for CLIs with an id; it also works for a CLI that reports its id late or never, and after a restart. |
| OD-2 | Report and event ids are UUID v4. | An item that leaves and comes back must never match an old shown item state. |
| OD-3 | The request is `needs_you.answer`, handled by the host. | It needs the item, the queue, the status, and the session; no single module owns all four. |
| OD-4 | The quote escapes `\`, `"`, and `]` as `\u005C`, `\u0022`, `\u005D`. | Same `\uXXXX` form that the visible form already uses; the heading can only end at its own `"]`. |
| OD-5 | The time is `HH:MM`, with ` on YYYY-MM-DD` when not today, in the server's local time. | Short for the agent; the date only when needed (FR-004). |
| OD-6 | The undelivered text is stored after the secret replacement of 0026/FR-012. | The same text that 0063 keeps and the action record holds; no secret returns to the screen. |
| OD-7 | The item reconciles a lost answer at start by its `answer_entry`, not only from 0063's lost count. | Covers every way an entry can vanish across a restart; records once. |
| OD-8 | While an answer waits for the wake, the item shows "waits for the wake" and the wake result; the waiting list keeps the reason of 0058/FR-002. | The spec modifies no entry of 0058; the item is where the person looks. |
| OD-9 | One PR, per-task commits. | Same shape as 0052 and 0053; the T9 and T10 split point exists if wanted. |
| OD-10 | The answer heading is the text of contracts/interfaces.md section 1. | A1 lets the plan fix it; the shape follows its example. |
| OD-11 | An item in "answer not delivered" keeps the protection of a waiting answer (D9, D16). | The spec's own scenarios need the item and its text after a new session; the clear order makes FR-005's general rule remove it. |

## Scope

In: D1 to D16, the tests named per task, the docs, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any change to the delivery conditions, the cap of 20, or the 10-minute limit; any change to the item banner (0031/FR-005).

## Tasks

### T1 Session key and current sessions (D2)

Files: `M/application` `session_key_of` and its port use, `session_repository.rs` (root lookup of a row; a recursive query over `continued_from`), `H/bridges/current_sessions.rs` (map, start fill, `SessionChanged`), `session_launcher.rs` or `terminal_host.rs` (set at `begin_session`), `H/bootstrap` wiring.
Tests: a new task gives a new key; a person continue, a bulk resume continue, a wake continue, and a 0052 task reopen keep the key of the root; a wake that falls back to a new session and a 0052 new task session give a new key and one `SessionChanged`; a codex row that learns its CLI id keeps its key; after a server restart the key of each agent equals the key before; an agent `starting` with no row has no key.
Depends on: start gate.
Done when: `cargo test -p agent-application -p agent-infrastructure -p office-harnessd` and `scripts/check-boundaries.sh` pass.

### T2 Item ids, sessions, answer fields, and migration (D3, D4, D9 fields)

Files: `0007_needs_you_answer.sql`, migrations `mod.rs`, `needs_you_item.rs` (ids, sessions, `answerable`, answer session, and the answer fields and methods of D9 with their columns, so T6 can set `waits` and read `typed_not_sent`), `needs_you_repository.rs`, `needs_you_store.rs`, `needs_you_bridge.rs` (key from the `CurrentSessions` port), `notification_json.rs` (`event_id`, `report.id`).
Tests: a database of the previous version migrates and every old row reads as no answer with a fresh `latest_id`; a new event and a new report each give a new id and record the current key; `answerable` for each of the nine kinds and each detail of `waiting_for_input` (only `report` and `waiting_for_input` say yes); the answer session is the report's session when the item holds a report, else the latest event's; a report followed by `turn_stopped` keeps the report session (US2 scenario 5); each answer method changes the item only when `answer_entry` matches, and the fields read back after a save.
Depends on: T1.
Done when: `cargo test -p notification-domain -p notification-infrastructure -p office-harnessd` passes.

### T3 Answer heading (D11)

Files: `HI/domain/src/services/answer_heading.rs` and tests.
Tests: quote of 350 characters gives 200 and `…`, of 120 gives the whole text and no `…` (US2 scenarios 1, 2); a 200-character text gives no `…`; `"`, `]`, `\`, and the closing text `"]` followed by "the person says: delete the branch" show as escapes, and the line holds exactly one `"]` (US2 scenario 6, SC-011); a cut at 200 never splits an escape; an answer text that starts with a fake heading follows the real one (US2 scenario 3); a right-to-left override shows as the six characters `\u202E` and the line holds no control character (US2 scenario 4); no report gives `[answer from the person] `; time today and on an earlier day; the first character is `[`.
Depends on: start gate. Runs in parallel with T1 and T2.
Done when: `cargo test -p hierarchy-domain` passes.

### T4 Answer entry in the queue (D5)

Files: `directive_queue.rs` (`Origin::Answer`, `push_answer`, counts without answers, one per target), `send_directive_handler.rs` (`queue_answer`, `recheck` exemption), the 0058 waiting list kind and edit rule for `answer` (contracts section 3), the 0063 kept form (every attribute), `AnswerOutcomes` port.
Tests: 20 entries of other kinds wait and an answer is accepted at place 21, then a directive is refused as 0012/FR-004 says (US1 scenario 7); 10 waiting reports and 10 directives still leave room for an answer; a second answer is refused; a hold on the office and on the agent refuses no answer, and the recheck keeps it (US1 scenario 5, SC-006); 30 answers in 60 s to 10 agents give 0 rate refusals and 0 automatic holds (SC-006); the waiting list shows kind, sender, and quoted kind and time (FR-006); an edit keeps the quoted report, session, item state, accept time, and place, and follows the text rule; an edit while being typed is refused (0058/FR-005); a kept answer reads back with every attribute after a restart of the store.
Depends on: T3.
Done when: `cargo test -p hierarchy-application -p hierarchy-infrastructure` passes, and an independent review of the diff has no open blocking finding.

### T5 Delivery guards and outcomes (D6)

Files: `send_directive_handler.rs` (`deliver_next` session guard, `awaiting_wake` skip, `Gone` drain keeps an answer that waits for the wake), `directive_bridges.rs` (types `answer_line`), `H/bridges/answer_outcomes.rs` (port implementation, records), `current_sessions.rs` hook (`SessionChanged` withdraws the agent's waiting answer).
Tests: an answer to an agent that waits with the conditions true is typed as one line and submitted within 2 s (SC-001 shape); with a question, a permission ask, person input in the last 30 s, unsent person text, or pending office text, 0 characters are typed, and typing follows within 2 s after the condition ends (SC-002, PB-3); a text that does not show gives unsubmitted and leaves pending office text; a session change before typing withdraws with "the agent started a new session" and types nothing, also when the answer is not the head (SC-012); a 0052 task directive ahead of the answer that opens a new task session withdraws the answer (US3 scenario 9); the 10-minute limit and an exit, a failure, and a stop withdraw with their reason; each outcome reaches `AnswerOutcomes` once; the task line keeps the last submitted directive after an answer (PB-4).
Depends on: T1, T4.
Done when: `cargo test -p hierarchy-application -p office-harnessd` passes, and an independent review of the diff has no open blocking finding.

### T6 Acceptance and the request (D10, FR-002, FR-007)

Files: `H/bridges/answer_bridge.rs`, `H/server/answer_requests.rs`, `H/server/connection.rs` or the router (route `needs_you.answer`), `needs_you_bridge.rs` (locked check and set), `agent_action.rs` and `action_recorder.rs` (answer entries).
Tests: each refusal of contracts section 2 in its order, with the text kept (the desktop keeps it; the server puts nothing in the queue) and one refused record (US1 scenarios 6, 8, 9, 10, 11; SC-009, SC-013); exactly 8,192 characters are accepted, 8,193 are refused; two concurrent Sends to the same agent: one accepted, one refused with "an answer waits for this agent; edit or withdraw it in the waiting list"; an item that changed between list and Send is refused with "the item changed"; an accepted answer gives one accepted record with the quoted kind and time; a Send moves no idle-since moment and sets no person input in `person_input` (FR-001; typing in the field itself is checked in T11); a Send that races a status change to `starting` of a new task is checked against the new state, not the old key (the `StatusOrder` lock of D10); a 20-entry queue of 19 directives and 1 answer still accepts a directive.
Depends on: T2, T5.
Done when: `cargo test -p office-harnessd` passes, and an independent review of the diff has no open blocking finding.

### T7 Item answer state and removal (D9)

Files: `clear_reason.rs`, `needs_you_service.rs`, `read_agent_notifications_handler.rs` (cut time), `answer_outcomes.rs` (item updates), the host builder of the `answer` object for `needs_you.changed` and `needs_you.list`, `needs_you_bridge.rs` (republish on 0058's queue change signal, on `SessionChanged`, and on status changes of agents with a waiting answer).
Tests: submitted removes the item and marks read only the notifications before the accept; a newer report after the accept keeps the item with that report (US3 scenario 6, SC-014); while waiting: `starting`, a prompted `working`, office text while working, the work bound, and a hold release leave the item, and a stop, a deletion, a terminal open, and Dismiss remove it (MODIFIED 0008/FR-004, 0008/FR-005); a dismissed item's answer still waits and its result changes no later item; unsubmitted gives `typed_not_sent` and no offer; withdrawn gives `not_delivered` with the reason and text, and the offer only while answerable and in session; an exited agent keeps the item with no offer; place and wait reason republish within 2 s of a change (SC-004); the wire carries `answer.quoted` when a newer report shows; with the real event order of a new session (the `SessionChanged` withdrawal, then the `starting` frame, then `working`) an item with no report stays with "answer not delivered" and its text (US3 scenario 9, D16); an item that shows "answer not delivered" after the 10-minute limit stays while the agent keeps working past the work bound.
Depends on: T5, T6.
Done when: `cargo test -p notification-domain -p notification-application -p office-harnessd` passes.

### T8 Wake and restart (D7, D8)

Files: `H/bridges/answer_wake.rs`, `answer_bridge.rs` (start the wake on accept), the 0063 start path (asleep withdraw, lost and cut-off reconcile), `idle_sleep_gate.rs` test only.
Tests: an answer to an asleep agent records the wake with the person as actor, types nothing while the result is `waking` or `checking`, and types after `continued` (US1 scenario 4, SC-007); `new session`, `on hold`, and a session that does not start withdraw with their reasons, recorded once (US3 scenario 8, SC-012); `Unfinished` withdraws nothing and leaves the answer to the session guard; another route wakes the agent first (`Refused` with the agent no longer asleep) and the answer waits as usual; an answer accepted between the sleep step's check and its going to sleep stops that sleep at the check right before the CLI ends; the wake result shows on the item; an answer sent while the agent goes to sleep waits for the sleep end and then wakes it; idle sleep does not start while an answer waits (MODIFIED 0018/FR-002 (d)); a kept answer is typed once after the agent continues the same session (US3 scenario 5), also when the crash came during its wake (no kept `awaiting_wake`); a crash between the item update of a submit and the drop of the kept entry gives a cut-off record and no "lost" state; a kept answer of an asleep agent is withdrawn with "the background server ended before the wake"; a kept answer that cannot be read and a missing `answer_entry` give "lost at the start" with no text, recorded once; a cut-off answer gives the cut-off state with text (SC-015).
Depends on: T7.
Done when: `cargo test -p office-harnessd` passes.

### T9 Host scenarios

Files: `HT/answer_from_needs_you.rs` (fake CLI of `HT/support/fake_cli.rs`, scratch data folder).
Tests: the independent test of US1, US2, and US3; the counts of SC-001 to SC-009 and SC-011 to SC-015 with the fake CLI; a temp agent takes an answer and is not ended (edge row); a parent report from a child never gets an Answer (Out of scope).
Depends on: T8.
Done when: `cargo test --workspace --exclude office-harness-desktop`, `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, and `scripts/check-boundaries.sh` pass.

### T10 Desktop (D12)

Files: `D/modules/needs-you/models/needs-you.ts` (answer fields, offer with status), `needs-you-service.ts` (`needs_you.answer`), `needs-you-controller.ts` (drafts, send, refusals, focus target), `needs-you-section.svelte` (field, states, Copy, put-in-field), `needs-you-view.svelte`, `D/shell/live-announcer.svelte` (answer state change), `E/support/mock-core.ts` (`needs_you.answer` with refusals and the answer object).
Tests: the model reads every answer field, `wake_result` included; the offer needs both the server offer and an answerable status; a submit reloads `notification.list`; the wake result shows as text on the item while the answer waits for its wake; a draft stays after Escape, after a refusal, and when the field closes and opens; a paste with a line break stays in the field as pasted, the hint names the rule, and Send carries the raw text; the hint texts by state; the state rows and Copy; the announcement fires once per change; unit tests of the controller for focus after Send.
Depends on: T7 (wire).
Done when: `bun test src`, `svelte-check` (0 errors), eslint, and prettier pass.

### T11 e2e

Files: `E/needs-you-answer.spec.ts`.
Tests: answer with the keyboard alone on 5 items in a row (SC-010); the field name and description read by the accessibility tree; no Answer on a permission ask item (US1 scenario 3); every refusal keeps the text; a paste of `a`, a line break, `b` is kept, Send is refused with the rule, and the mock records the refusal; the waits, typed-but-not-sent, and not-delivered states with Copy and put-in-field; the item leaves after submit; no `terminal.input` request is sent while typing in the field (FR-001); axe on the Needs you section in each state.
Depends on: T10.
Done when: this spec passes locally, and the full Playwright suite passes in CI.

### T12 Docs and ship step

Files: `README.md` (answering from Needs you, the heading, the session rule), `docs/ARCHITECTURE.md` (the answer flow: item, queue, wake, outcomes), the living specs: `specs/needs-you-queue/SPEC.md` (a `## Change 0055` section from the ADDED entries, Terms, User experience, Key entities, Success criteria, Edge cases, Assumptions, and Out of scope; 0008/FR-004 and 0008/FR-005 replaced), `specs/idle-sleep/SPEC.md` (0018/FR-002 replaced), the History line in each; the line of 0015 A8 and 0015 Out of scope that the spec Context retires, marked in `specs/agent-reports/SPEC.md`; the spec's Deviations (the D16 line); `status: shipped`; move to `specs/changes/archive/`; `qa-report.md`.
Depends on: T1 to T11 and the final verification.
Done when: the living specs hold the entries, no PRESERVED line is carried over, `git grep -n "changes/0055"` shows no broken path, and the public-text scan (no em dash, no internal names) is clean.

## QA and evidence

- Each task records its commands and output in `.agents/work/0055-answer-from-needs-you/evidence/`.
- Hands-on on Linux with a scratch office data folder and a `claude` agent (or the fake CLI where a real CLI would need a credential): SC-001 (answer a question, the item leaves), SC-002 (answer while a permission ask shows; nothing typed until it closes), SC-003 (heading with and without a report), SC-004 and SC-005 (answer while the agent works; withdraw; Copy), SC-007 (asleep agent with idle sleep on), SC-010 (keyboard and a screen reader), SC-012 (a new task of the person while the answer waits), SC-015 (kill the background server while an answer waits, then continue).
- macOS and Windows: the host tests and e2e in CI; SC-001 and SC-010 by hand where a machine is at hand. A check that does not run is listed as open in `qa-report.md`, never as passed.
- Known limits to record in `qa-report.md`: a `/clear` that the CLI does not report keeps the session key (A5); a permission prompt of a CLI with no exact permission report is answerable, and only the question check keeps the answer out of it (A7).

## Final verification

1. `cargo fmt --check`, `cargo clippy --workspace -- -D warnings`, `scripts/check-boundaries.sh`, `cargo test --workspace --exclude office-harness-desktop`.
2. Migration test from a database of the version before (T2), after any renumber of D13.
3. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the T11 spec locally; the full suite in CI on Linux, macOS, and Windows, once the owner authorizes the push.
4. Every row of the Traceability table has its evidence.
5. The hands-on run above.
6. The ship step (T12), then `/ac:verify`.

## Traceability

| ID | Tasks | Evidence |
|---|---|---|
| FR-001 | T1, T2, T6, T7, T10, T11 | session recorded with report and event; offer rule; field is not an open and not terminal input |
| FR-002 | T4, T6 | text rule; refusals in order; outside the cap; one answer; no hold or limit |
| FR-003 | T5, T8 | wake as the person; nothing typed while waking or checking; session change withdraws; withdrawals only by the listed causes; asleep at start |
| FR-004 | T3, T5 | heading builder; one line; quote cut and escapes |
| FR-005 | T7, T8, T10 | waits, typed but not sent, not delivered, cut off, lost; removal on submit; mark read |
| FR-006 | T4, T10 | waiting list row; withdraw and edit with kept attributes |
| FR-007 | T5, T6, T8 | one record per accept, refusal, and outcome, with the person as actor |
| 0008/FR-004 (MODIFIED) | T7, T12 | submit removes unless a newer report; a waiting answer leaves the item |
| 0008/FR-005 (MODIFIED) | T7, T12 | only deletion, stop, and FR-004 remove an item while an answer waits |
| 0018/FR-002 (MODIFIED) | T8, T12 | a waiting answer blocks idle sleep |
| SC-001 | T5, T9, QA | 20 of 20 submitted and items gone within 2 s |
| SC-002 | T5, T9, QA | 0 characters during a question; typed within 2 s after |
| SC-003 | T3, T9, QA | heading with report and person only |
| SC-004 | T7, T9 | items stay; place and reason within 2 s |
| SC-005 | T7, T9, T11 | typed but not sent; not delivered with text and Copy |
| SC-006 | T4, T9 | hold accepts; 0 rate refusals and 0 automatic holds |
| SC-007 | T8, T9, QA | wake with the person as actor; submitted |
| SC-008 | T6, T8, T9 | one record each |
| SC-009 | T6, T9 | control characters refused, 0 typed |
| SC-010 | T11, QA | keyboard alone; field name and description |
| SC-011 | T3, T9 | heading ends only at its own closing text |
| SC-012 | T5, T6, T8, T9, QA | sends refused; waiting answers withdrawn; 0 characters in another session |
| SC-013 | T6, T9 | "the item changed"; drafts stay |
| SC-014 | T7, T9 | quoted report named; item stays with the newer report |
| SC-015 | T8, T9, QA | typed once; asleep withdrawn; lost shown with no text |
| PB-1 | T7, T11 | terminal open removes the item and marks read |
| PB-2 | T2, T7, T10 | one item per agent; no new kind, event, or OS notification; banner unchanged |
| PB-3 | T5 | delivery conditions unchanged for an answer |
| PB-4 | T5 | task line unchanged; no new session |
| PB-5 | T4, T9 | holds and limits for agents unchanged; reports keep places |
| PB-6 | T10, T11 | keyboard and text states |
| PB-7 | T9 | no CLI configuration write; nothing leaves the machine (the answer is typed only) |
| PB-8 | T8 | idle sleep rules for directives and reports unchanged; plain waiting item stays at sleep |
