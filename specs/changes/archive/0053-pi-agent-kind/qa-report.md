# 0053 QA report

## Summary

- **Date:** 2026-12-14.
- **Build under test:** branch `feat/0053-pi-agent-kind`, Linux, Pi 1.10.0.
- **Overall status:** the automated evidence passes on Linux; CI on macOS and Windows runs after the owner authorizes the push. The hands-on runs in the desktop app did not run, and no macOS or Windows machine was at hand. Each check that did not run is OPEN, never PASS. The spec's Deviations list each open check for the owner's sign-off at ship.
- **Test data (plan D11):** every real-Pi run used a scratch home folder with Pi's default folder inside it, a scratch working folder, a scratch office data folder, `PI_OFFLINE=1`, and a stub model that the test serves on the loopback address, declared as a custom provider in the scratch `models.json`. The login environment of the office held only the scratch variables, so no credential of the machine reached Pi. No folder of the person's Pi and no office database of the person was read or written.

### Verdict words

| Verdict | Meaning |
|---|---|
| PASS (real Pi) | `tests/hands_on_pi.rs` proves the criterion with the installed Pi on that system. |
| PASS (automated) | A test with the fake Pi or an e2e test proves it. The fake prints the screens and reports that Pi 1.10.0 showed in plan T1. |
| OPEN | The check did not run. |

## Results

| Criterion | Linux | macOS | Windows | Evidence |
|---|---|---|---|---|
| SC-001 | OPEN | OPEN | OPEN | Not run in the app. Start, prompt, and continue through the office terminal pass with the real Pi in `hands_on_pi.rs`; Escape and Ctrl+C in the attached terminal did not run. |
| SC-002 | PASS (real Pi), PASS (automated) | CI | CI | `a_real_pi_answers_twenty_turns_exactly_and_continues_its_own_session`: Pi stored the session under the id that the office recorded, and the continue added the 21st turn to the same file, with no second session file. `sc002_ten_sessions_have_ten_ids_and_ten_continues_use_their_own_id`: 10 ids, 5 picks, 3 bulk resumes, 2 wakes, each on its own id. |
| SC-003 | PASS (real Pi) | OPEN | OPEN | 20 of 20 turns: `working` within 1 s of the prompt and `waiting for input` at the end of the answer, source `exact` each time. Windows depends on D8. |
| SC-004 | PASS (real Pi, trust and extension dialog), PASS (automated) | CI (fake), OPEN (real) | CI (fake), OPEN (real) | Real Pi: the trust question is an ask, no character of the startup prompt is typed while it shows, Pi sends no model request; after the person answers, the prompt is in the editor, unsent; an extension select dialog is an ask until the person picks. Fake Pi: `sc004_a_trust_a_setup_and_an_extension_question_hold_all_typing_and_all_sleep`, `sc004_false_idle_and_done_reports_during_a_dialog_type_nothing`, `sc004_custom_dialogs_without_a_blocked_report_type_nothing`. Idle sleep for 3 times the idle time with the real Pi: OPEN. |
| SC-005 | PASS (automated) | CI | CI | `us1_a_pi_older_than_1_6_1_runs_as_a_general_command_and_says_why`, `us2_with_the_hook_status_off_the_session_is_estimated_and_says_why`, and the `PI_PROGRAM_STATUS` cases of `tests/pi_status.rs`. In the app: OPEN. |
| SC-006 | PASS (real Pi), PASS (automated) | CI | CI | Real Pi: a task directive opens a new session whose first submitted input holds the task text and whose stored session name (the `session_info` line that Pi's `/resume` list reads; the list itself was not opened) is `<task name> <task id>`, and whose id is the one on the task's session line. Fake: `sc006_ten_task_directives_are_first_inputs_of_new_sessions_with_their_names`. |
| SC-007 | PASS (automated) | CI | CI | Desktop unit tests and e2e (plan T9, T10, T11). |
| SC-008 | PASS (automated) | CI | CI | e2e `agent-form.spec.ts`, 10 of 10 for `pi --x` and `pi`. In the app by hand: OPEN. |
| SC-009 | OPEN (tree listing), PASS (automated, bad reports) | CI | CI | The listing of Pi's tree before and after an office run did not run. The presence check opens files read-only (`pi_sessions.tests.rs`); reports that cannot be read, too large, or too many are no event (`program_status_scanner.tests.rs`, `program_status_gate.tests.rs`). |
| SC-010 | PASS (automated) | CI | CI | `sc010_twenty_hostile_task_names_run_nothing_and_are_read_as_no_option`; on Windows `sc010_a_cmd_pi_starts_a_task_session_without_the_name_and_marks_it`. |

## Known limit

A custom extension dialog that shows neither a choice list nor question words and sends no blocked report is not found by any check (FR-006). Dialogs built with Pi's own components are found (plan T1 (f), T7).

## How to run the real-Pi test

`cargo test -p office-harnessd --test hands_on_pi -- --ignored --test-threads=1`, with `pi` and `node` on the `PATH`. Result on 2026-12-14 with Pi 1.10.0: 3 passed, 0 failed.
