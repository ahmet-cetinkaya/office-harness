# QA report: Exact status for Codex sessions (0057)

## Delivered state

- **System:** Linux only. No macOS or Windows machine was used. CI on macOS and Windows runs only after the owner authorizes the push.
- **`codex` version:** 0.166.0 for the hands-on run. 0.178.0 passed the T1 checks (see `research.md`), but `CHECKED_UP_TO` stays 0.166.0 (see the spec's Deviations).
- **Setup:** a scratch home and a scratch `CODEX_HOME` with a stub model server on the loopback address. No real office data, settings, or credentials were used.

## Results

| Criterion | Status | Evidence |
| --- | --- | --- |
| SC-001 | PARTIAL, Linux | `hands_on_codex` (ignored test, real `codex` 0.166.0): 5 turns end `exact`; each turn showed as ended within 0.71 s of its prompt, model reply included (evidence `t7-hands-on-codex.txt`). The 20 turns by hand in the app are open. Open on macOS and Windows, owner sign-off at ship. |
| SC-002 | PARTIAL | Host test `an_interrupt_ends_the_turn` (fake `codex`). The 10 Escapes by hand with a real `codex` are open. Open on macOS and Windows, owner sign-off at ship. |
| SC-003 | PARTIAL | Host test `a_helper_permission_ask_opens_an_ask_and_a_tool_use_ends_it` and the T6 unit tests (an ask is kept when the submit deadline ends). The 10 approvals and 50 directives by hand are open. Open on macOS and Windows, owner sign-off at ship. |
| SC-004 | PARTIAL | `hands_on_codex`: the `hooks/` folder stays empty. The changed-paths comparison with and without the options is open. |
| SC-005 | OPEN | T1 checks in `research.md` only; no host test with markers. |
| SC-006 | PARTIAL | Host test `a_hook_with_no_office_program_changes_nothing` and the T4 sender tests (exit 0, silent). A closed listener with a real `codex` is open. |
| SC-007 | MET | T3 unit and host tests (`hook_options_launch`, `hook_options_check`, `hook_options_cmd`, `hook_options_windows`): estimated with the reason and no options. |
| SC-008 | PARTIAL | T1 check and T3 tests for R12. |
| SC-009 | PARTIAL | `codex_options_retry`: rejected options start once more without them, estimated with R5, and R5 is cached after the run lives on. 20 sessions with 0 hook notices are open; see the A1 limit in the Deviations. |
| SC-010 | PARTIAL | T4 sender tests: the secret is on no command line. Sampling rows and the log on Windows is open. |
| SC-011 | PARTIAL | T2 scan tests for the folder name rules. A host test with a hostile folder name is open. |
| SC-012 | OPEN | Mapping unit tests only; the 10 compactions by hand are open. |
| SC-013 | PARTIAL | Host test `a_submit_with_no_report_turns_the_session_estimated_until_the_next_report` and the T6 unit tests. The `!cmd` check by hand is open. |

## Open checks

- The hands-on checks in the app (SC-001 to SC-003, SC-012, SC-013 by hand) were not run. Only the ignored `hands_on_codex` test ran against a real `codex`.
- macOS and Windows: no run. Windows stays estimated for every `codex` session (R16) until T1 check (g) passes on a real Windows machine.
- The T5 owner and timing cases that DV-5 names have no host test. Unit tests cover `PendingRetries`, the check that a retry still belongs to the latest running run, the stop of a waiting retry by a delete, and the gate.
- The two review notes on the retry are closed: the retry starts only for the latest running run, and a delete takes the waiting retry when its stop finds the child gone.

## Notes

- On a loaded computer, a full run of the `office-harnessd` tests had two time-bound failures in tests that 0057 does not change: `ten_kept_answers_are_typed_once_after_the_server_was_killed` and `an_answer_is_typed_as_one_line_with_its_heading_and_reported_submitted_once`. Both pass when their test files run alone.

## Known limits

- **A3:** `codex` reports no failed turn; a failed turn ends as a normal turn.
- **A4:** questions other than permission asks are guarded by the screen check and the late rule only.
- **OD-11, OD-13:** a `codex` newer than `CHECKED_UP_TO` is estimated until an office release raises it. A release inside the range that no check ran on is trusted.
- **R16 and the npm `codex.cmd` case (D8):** Windows sessions are estimated with a reason; owner follow-ups.
- **FR-006:** output that the person's shell start files print (`~/.zshenv`, `BASH_ENV`, or the files of a login shell when `codex` uses `$SHELL -lc`) reaches the output of the hook before the command runs. The hook text cannot silence it.
