---
status: completed
spec: specs/changes/archive/0093-question-on-screen/SPEC.md
commits: per-task
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-22
---

# Plan: A question on the screen shows as asks permission (0093)

## Summary

The check that keeps office text out of a question learns four marks of a live dialog, also behind a frame. That is the first task and can ship alone. Then the watcher of each terminal reports when such a line has stood still for the quiet period and when it is gone. The status bridge turns that into the permission ask that every session record already has, so the list, the item, the sleep gate, and the typing gate follow with no code of their own. The desktop app, the API, and the database do not change.

**Effort:** short, one PR. **Main risk:** a false match calls the person; the marks are narrow and tested on cleaned copies of the recorded screens, work screens included.

## Context (paths found)

- **Check:** `src/modules/terminal/domain/src/services/open_question.rs`. `shows_open_question_with` reads the 15 bottom rows. It is used by the queue (`directive_bridges.rs`), the start prompt (`typed_input.rs`), and the sleep gate (`idle_sleep_gate.rs`).
- **Quiet period:** `src/modules/terminal/infrastructure/src/services/terminal_session.rs`. `run_quiet_monitor` ticks at most every 100 ms; `handle_output` knows whether a cell changed.
- **Status:** `src/apps/office-harnessd/src/bridges/agent_status_bridge.rs` applies terminal events under the status order; `hook_sessions.rs` keeps one record per session, also for CLIs without reports, with `ask_open`. The clients, the typing gate, and the sleep gate already read that field.
- **Item and notification:** `notification_bridge.rs` turns a `waiting_for_input` frame with the detail `permission_asked` into the item; `record_permission_ask` covers an agent that already waits. `wait_tracker.rs` tells prompted changes from redraws.

## Decisions

- **D1, question lines:** a pure function `question_lines(screen)` in `open_question.rs` returns the text of the rows that match the spec's Terms, without frame and spaces. The check of 0012 is true when its old rules match or this list is not empty. The old rules stay as they are, so the wide use of ">" still keeps text out.
- **D2, standing question:** a pure type `StandingQuestion` (terminal domain) gets the question lines with a time and answers `Shown` once, when one line kept its text for the quiet period, and `Gone` once, when no line showed for 1 second. After `Shown`, only `Gone` ends it, so a moved mark does not.
- **D3, where it runs:** in `run_quiet_monitor`, before the quiet report of the same tick, so a still dialog gives one event and not two. A new line counts from the last cell change, which is never before it appeared. The screen is read only after a cell change, or while a line shows.
- **D4, events:** `TerminalEvent::QuestionShown` and `QuestionGone`, for every CLI. Who may use them is decided in the bridge.
- **D5, opening:** `HookSessions` stores that a question stands. In a session that is not exact it sets `ask_open`; the bridge then applies `QuietPeriodElapsed` with the detail `permission_asked`, or calls `record_permission_ask` when the status does not change. In an exact session only the fact is stored. When an exact session turns late or estimated while a question stands, the ask opens at that moment.
- **D6, while open:** `OutputResumed` and `QuietPeriod` are dropped. The first accepted report makes the session exact and clears the ask, as today.
- **D7, ending:** `QuestionGone` clears `ask_open`. When the terminal has been quiet for less than the quiet period, the bridge applies `Output`; otherwise the status stays, and an item that still says `asks permission` gets the event of a plain wait, with no notification. A dismissed item does not come back.
- **D7b, lost events:** the terminal also answers on request whether a question stands now. When the status bridge missed events (`RecvError::Lagged`), it asks for every running session and opens or ends the ask from the answer.
- **D8, prompted:** `WaitTracker` gets `mark_prompted`, which does what a wait end does but calls no listener, because the listeners clear the item.
- **D9, test data:** one small text file per case under `src/modules/terminal/domain/tests/fixtures/questions/`: only the bottom rows, with invented commands and names, and no path, session name, or id. The moving sign and the times are made by the test. No raw recording enters the repo.
- **Constitution check:** the domain stays free of I/O; module boundaries, SPDX headers, and the public text rules hold; no new dependency.

## Scope

In: the requirements of the spec. Out: its Out of scope list, the desktop app, the API, and any mark for one CLI only.

## Tasks

### T1: The check finds framed and unmarked choices (D1, D9; FR-003, 0012/FR-002)

Files: `open_question.rs`, its tests, the fixtures. **Acceptance:** one test per row of the Context table says what `question_lines` and the check find; the choice and sign in of `gemini` and the question of `opencode` fail on the old code; an answer that starts with "● 1." over "2." is written as a known match (A3); all old tests pass, with one change: the test that says that only the marks of `pi` find its input dialog now finds it by its key hint too; the screens of SC-007 give 0 question lines; a server test keeps a directive out of a framed choice and types it after the choice is gone. **Can ship alone** as a fix.

### T2: The terminal reports a standing question (D2, D3, D4)

Files: `standing_question.rs` and tests (new), `terminal_event.rs`, `terminal_session.rs` and tests. **Acceptance:** tests with a made clock: a sign that changes every 100 ms beside the line; a line shown for less than the quiet period; a moved mark; a gap under and over 1 second; two dialogs in a row. A session test sees `QuestionShown` before `QuietPeriod`. After T2 the status does not change yet.

### T3: The bridge opens and ends the ask (D5 to D8; FR-001, FR-002, the other MODIFIED entries)

Files: `hook_sessions.rs`, `agent_status_bridge.rs`, `hook_status_bridge.rs`, `notification_bridge.rs`, `wait_tracker.rs`, and their tests. **Acceptance:** unit tests for estimated, late, exact, turned late with a question on the screen, first report during an ask, exit during an ask, dismissed item, an end with and without work, a lost `QuestionShown`, and a lost `QuestionGone`. Before the commit an independent read-only review of the diff, because it moves gates of typing and sleep.

### T4: Tests with a stub CLI

File: `src/apps/office-harnessd/tests/screen_question.rs` (new), on the helpers of `needs_you_waits.rs`. **Acceptance:** SC-002, SC-003, SC-004, and SC-006 with short periods; `hook_status`, `codex_hook_status`, `pi_status`, `idle_sleep`, `needs_you`, `needs_you_waits`, and `answer_from_needs_you` pass unchanged (SC-005).

### T5: Hands-on, docs, ship

A hands-on run of the desktop app in a scratch home with a stub that shows the `opencode` approval beside a moving sign. `docs/using-the-app.md` and `CHANGELOG.md`. The change goes into the living specs and the folder to the archive, with a QA report that names what was not seen: macOS, Windows, other releases. **Acceptance:** links resolve, living spec limits hold.

**Order:** T1, T2, T3, T4, T5. No task runs beside another.

## Commit strategy

One signed commit per task: `fix(terminal): find a framed choice before the office types (0093)`, `feat(terminal): report a question that stands on the screen (0093)`, `feat(agent): show a question on the screen as asks permission (0093)`, `test(agent): cover the screen question end to end (0093)`, `docs(spec): ship the question on the screen (0093)`.

## Final verification

Format, clippy of the workspace, `scripts/check-boundaries.sh`, the tests of the terminal, agent, and notification modules, and the server tests named in T4, once on the last commit. CI runs the full suites on the three systems.

## Rollback

Revert the commits. Nothing is stored, so no data step is needed. T3 can be reverted alone; T1 keeps its value without it.

## Traceability

| ID | Task | Evidence |
| --- | --- | --- |
| FR-001, 0001/FR-014, 0008/FR-002, 0024/FR-015, 0024/FR-021 | T2, T3 | tests of `StandingQuestion` and the bridge; `screen_question.rs` |
| FR-002 | T2, T3 | the same; end with and without work |
| FR-003, 0012/FR-002, 0055/A7 | T1 | fixture tests; directive test |
| 0018/FR-002, 0024/FR-025 | T3, T4 | sleep test; temp test |
| 0024/FR-018, 0050/FR-002 | T3 | bridge tests: event of the item; output during an ask |
| SC-007 | T1 | held screens of the CLIs and made screens |
| 0024/SC-008, PB-2, PB-4 | T4 | existing status and start tests, unchanged |
| PB-1, SC-005 | T3, T4 | exact session tests, unchanged and with a question line |
| PB-3 | T1 | all old check tests, one changed as T1 says |
| PB-5 | T3 | no new status; source test |
| US1/S1 to S4, SC-002 | T4, T5 | `screen_question.rs`; hands-on |
| US2/S1, S2, SC-003, SC-004 | T1, T4 | directive and sleep tests |
| US3/S1 to S3, SC-006 | T1, T4 | work screens in the fixtures; `screen_question.rs` |
| SC-001 | T1, T2 | each fixture through `StandingQuestion` with a moving sign |
