---
status: completed
spec: specs/changes/archive/0094-answer-key-draft/SPEC.md
commits: per-task
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
---

# Plan: An answer key is not a half-typed line (0094)

## Summary

The office keeps counting every key as today. When the first key of a question arrives, it also remembers the line as it was before. When the question is over and its keys were an answer key, the remembered line counts again. So a mistake can only be as large as one character, and nothing else in the delivery, the sleep, or the wait reasons changes. The desktop app, the API, and the database do not change.

**Effort:** short, one PR. **Main risk:** the office takes a real character for an answer; the spec accepts one character per question and the tests pin that bound.

## Context (paths found)

- **The keys:** `src/apps/office-harnessd/src/server/terminal_requests.rs` `input` gives each input to `PersonInput::stamp` before the bytes reach the terminal.
- **The line:** `src/apps/office-harnessd/src/bridges/person_input.rs` keeps one `InputDraft` (`src/modules/terminal/domain/src/services/input_draft.rs`) per agent. Only keys and a new session change it. `directive_hold_at` and `holds_text` read it; the second one serves the idle sleep.
- **The ask of an exact session:** `src/apps/office-harnessd/src/bridges/hook_sessions.rs`. `apply_locked` applies every report. `input_ends_ask` clears `ask_open` at the first key, so that field cannot tell whether the question is over.
- **The question on the screen:** `StandingQuestion` (terminal domain) sees the question lines at each tick of the monitor in `terminal_session.rs`, but it tells only of a question that stood for the quiet period. A person can answer before that.

## Decisions

- **D1, two lines:** at the first question key `PersonInput` stores a copy of the draft as the line before the question. Question keys go into the draft alone. Any other input goes into the draft and into the copy. When the question is over and the run is an answer key, the copy becomes the draft; otherwise the copy is dropped. After a key is let go, Enter alone reads as an empty line, so the listener of sent lines is not told of a real line of one character (A2). While the question is open the draft holds the key as today (FR-002).
- **D2, the run:** a pure type `QuestionKeys` in the terminal domain takes the inputs of one question and says whether they are an answer key. It accepts exactly one key, a printable character or a lone Escape; a second key and every other input end the answer. Arrows and Tab are no answer, because they can bring back or complete a whole line that this count cannot see. Terminal replies and focus or mouse reports are no keys and do not reach it.
- **D3, the question of an ask:** each session record gets the number of its open question: an applied permission ask gives a new number, every other applied report removes it. The first key, the quiet period, and a late session do not touch it.
- **D4, the question on the screen:** `StandingQuestion` counts the questions: lines that show after at least 1 second without any start a new number. This number and that of D3 count within one run of the terminal, so they are compared together with the id of the run. The runtime answers, for one agent, the number, whether a line shows now, and whether the question is over. The answer reads the screen at that moment, so a key right after the question is drawn finds it. It publishes no event and does not change when `QuestionShown` or `QuestionGone` come.
- **D5, which one counts:** a question number of an ask first; else none for an exact session; else the screen. The run keeps the kind and the number with which it began, so a session that turns exact or late does not change the end of its question.
- **D6, when it ends:** no new event. `PersonInput` asks whether the question of the run is over before each key and at each read of the hold. A new number means that the old question is over, so an end that nobody read is not lost. The question is asked for outside the lock of `PersonInput`, and the answer is used only when the stored run still has the same question; otherwise an old answer could end a newer run.
- **D7, order with a report:** a report that was on its way when the key came can end the question of that key early. A second key that arrived before that report has already made the run no answer, so the error stays one character (A2), and no time stamp is needed.
- **D8, an ask beside running tools:** when a report of another tool comes while the ask still shows, the question is over for this rule, and a later key counts as today. It errs to the safe side.
- **Rejected:** arrows and Tab before the answer (Escape, then Up, then a late report would let go a whole recalled prompt; a person who uses arrows mostly ends with Enter, which empties the line); forget all keys of a question (a typed line would go out with a directive); read the input line from the screen (out of scope since 0012); an event from the hooks to `PersonInput` (a new link between two parts that lazy reading does not need).
- **Constitution check:** the domain stays free of I/O; no new dependency, no new module; SPDX headers and the public text rules hold.

## Scope

In: the requirements of the spec. Out: its Out of scope list, the desktop app, the API, the 30-second pause, and the question checks themselves.

## Tasks

**T1, the pure rules.** Files: `question_keys.rs` with tests (new), `standing_question.rs` with tests, `services/mod.rs`, all in `src/modules/terminal/domain`. **Acceptance:** a table test of `QuestionKeys` covers `1`, `y`, `é`, and Escape as answers, and as no answer each arrow in both forms, Tab, Shift+Tab, an arrow then `1`, `12`, `1` then an arrow, Escape then Up, a paste of one character, Enter, Backspace, Ctrl+C, and an Alt chord; the count of `StandingQuestion` stays for a gap under 1 second and rises after 1 second; its old tests pass unchanged.

**T2, the question of the screen on request.** Files: `terminal_runtime.rs` (application), `portable_terminal_runtime.rs`, `terminal_session.rs`, `tests/terminal_runtime.rs` (infrastructure). Needs T1. **Acceptance:** with the fixture CLI, a question drawn less than one monitor tick ago is found; it is over 1 second after it left; the events of the run are the same as without the calls.

**T3, the question of an ask.** Files: `hook_sessions.rs` with tests. **Acceptance:** an ask gives a number; the first key and a silent turn keep it; each other applied report removes it; a second ask gives another number; a report that is not applied (a helper of `claude`, an older run) changes nothing.

**T4, the line before the question.** Files: `person_input.rs` with tests, `terminal_services.rs` (gives it the runtime). Needs T2 and T3. **Acceptance:** unit tests with a stand-in for both sources for every row of SC-002, for FR-001 and FR-002, for a question that ends with no read in between, for Enter and Ctrl+U in the run, for a new session whose question has the same number, and for an old end that arrives after a new run began; the old tests pass unchanged.

**T5, the server tests.** File: `src/apps/office-harnessd/tests/answer_key.rs` (new), with short pauses and stand-in CLIs, the hook reports through the test poster. Needs T4. **Acceptance:** SC-001 to SC-003 as written, 10 of 10 and 0 of 10; the rows of SC-001 fail before T4 and pass after it. The rows run in parallel and the runs of one row share an office. The target is under 2 minutes; it decides nothing.

**T6, ship.** Files: `CHANGELOG.md`; `specs/living/directive-delivery/SPEC.md` (0012/FR-002, 0012/SC-008, the new entries, and the terms, with the definition of unsent person text that it lacks today); `specs/living/idle-sleep/SPEC.md` and `specs/living/screen-question/SPEC.md` (the notes that name 0094, for 0018/FR-002 e and 0093/PB-3); the move of this folder to `archive/` with `qa-report.md`. Needs T5. **Acceptance:** the living text equals the spec's MODIFIED text; the links resolve.

T1 and T3 are independent. The rest runs in order.

**Order with other work:** the change that puts the events of a terminal into one ordered list touches `terminal_session.rs` too. Start T2 after it is in main.

## QA and evidence

- Per task: format, clippy, and the tests of the touched crates.
- Once at the end: `screen_question`, `kept_entries`, `agent_directive`, `agent_sleep_wake`, `answer_from_needs_you`, `hook_status`, `codex_hook_status`, `pi_question_hold`.
- Built app, scratch folders, stand-in CLI: a framed choice answered with `1`; the waiting directive arrives after the pause. Then a half-typed line before the choice; it stays held.
- A real CLI is a check for the person, because it needs a sign-in: press `1` at a permission question while a directive waits.
- Roll back by reverting the PR; no stored data changes.

## Final verification

All checks above on the final commit, each criterion with evidence in `qa-report.md`, and a read of the diff for work that no criterion asks for.

## Commit strategy

One local commit per task: T1 `feat(terminal): tell an answer key from other keys of a question (0094)`, T2 `feat(terminal): tell which question the screen shows (0094)`, T3 `feat(agent): number the open question of a permission ask (0094)`, T4 `feat(agent): stop counting an answer key as unsent text (0094)`, T5 `test(harnessd): answer keys and waiting directives (0094)`, T6 `docs(specs): archive 0094`.

## Traceability

| Criterion | Tasks | Evidence |
|---|---|---|
| FR-001 | T1 to T4 | unit tests of T4, SC-001 in T5 |
| FR-002 | T1, T4 | unit tests of T4, SC-002 in T5 |
| 0012/FR-002 (modified) | T4, T6 | T5; living text in T6 |
| 0012/SC-008 (modified) | T5, T6 | SC-002; living text in T6 |
| SC-001 | T5 | `answer_key.rs`, exact and estimated |
| SC-002 | T5 | `answer_key.rs` |
| SC-003 | T5 | `answer_key.rs` with idle sleep on |
| PB-1 | T4, T5 | SC-002, old tests of `person_input` and `agent_directive` |
| PB-2 | T4 | old pause tests, one new for an answer key |
| PB-3 | T4 | the wait reasons in T5, old tests of `directive_bridges` |
