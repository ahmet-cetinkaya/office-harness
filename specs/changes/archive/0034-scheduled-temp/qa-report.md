# 0034 QA report

## Summary

- **Date:** 2026-12-03.
- **Build under test:** branch `feat/0034-scheduled-temp`, one commit per task: T1 a6f0cf4 (schedule domain, service, store), T3 0b54df3 (agent module, creator label), T2 c545ec0 (schedule wire), T6 8223eb9 (desktop), T4 and T5 e77875d (host run path, parent removal).
- **Overall status:** every FR, SC, and PB has automated evidence that names a test. Three criteria are PARTIAL (automated): SC-002 (5 days on a fake clock), SC-010 (own worktree off), and SC-013 (persistence tests, not 5 server restarts). No hands-on run with the real server and a real agent CLI was made.
- **Status of this file:** the verdicts rest on the test runs of the task commits. For this file, only the existence of each named test was checked, by a search of the sources; the test suites were not run again. The CI result of the pull request is not in this file.

### Verdict words

| Verdict             | Meaning                                                                                                                           |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| PASS (automated)    | An automated test proves the criterion. The evidence column names the test.                                                       |
| PARTIAL (automated) | An automated test proves the rule, but on a smaller scale or another trigger than the criterion names. The row says what differs. |
| GAP                 | No test proves the criterion.                                                                                                     |
| BLOCKED             | The check was not run. It is never counted as a pass.                                                                             |

### Scope of the automated evidence

- The wire tests in `src/apps/office-harnessd/tests/schedules.rs` run the real server with fake CLIs and a fake clock and zone (`ServerOptions`). The agent calls use the real `office-harnessd agent-call` helper.
- The module tests run in the crates `schedule-domain`, `schedule-application`, `schedule-infrastructure`, `schedule-presentation`, and `agent-*`, on in-memory or temporary SQLite files.
- The desktop tests run against the mock core of the e2e suite (`e2e/schedules.spec.ts`), not the real server.

### Counts

| Test group                                                                                       | Before | Now | Added |
| ------------------------------------------------------------------------------------------------ | ------ | --- | ----- |
| Wire tests, `tests/schedules.rs`                                                                 | 33     | 49  | 16    |
| Added Rust unit tests, `schedule-*` (domain 5, application 8, infrastructure 5, presentation 13) |        |     | 31    |
| Added Rust unit tests, `agent-*`                                                                 |        |     | 16    |
| Added Rust unit tests, `office-harnessd/src`                                                     |        |     | 11    |
| Desktop e2e, `e2e/schedules.spec.ts` (block "new temp target": 7)                                | 17     | 24  | 7     |
| Added desktop unit tests (`bun test`)                                                            |        |     | 12    |

The added counts come from the test attributes in the diff of `origin/main..HEAD`, not from a test run.

### Local gates

| Gate                                                                 | Result                                                                                                  |
| -------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Link scan over `specs/` and `docs/` (relative markdown links)        | PASS: 228 relative links checked, 0 broken                                                              |
| `prettier --write` on the changed markdown that was formatted before | done on the files that were formatted before (the two living specs were not, and are left as they were) |
| `cargo clippy --workspace --all-targets -- -D warnings`              | NOT RUN locally; CI is the check                                                                        |
| `cargo check` of `office-harness-desktop` (the desktop shell crate)  | NOT RUN locally (system library `libdbus-1` missing); CI builds it                                      |
| Rust, desktop, and Playwright suites                                 | not rerun for this file; see the task commits                                                           |

## Success criteria

| Criterion | Verdict             | Evidence                                                                                                                                                                                                                                                                                                                               |
| --------- | ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| SC-001    | PASS (automated)    | `sc_001_a_run_makes_a_member_temp_in_its_own_worktree_and_types_the_text` (fake CLI)                                                                                                                                                                                                                                                   |
| SC-002    | PARTIAL (automated) | `sc_002_five_daily_runs_make_five_temps_that_end_by_done_and_the_schedule_stays_on`: 5 daily runs on a fake clock, not 5 real days; asserts 5 temps, 5 ends, the schedule on with its next due time, and 0 schedule notifications                                                                                                      |
| SC-003    | PASS (automated)    | `sc_003_a_temp_that_works_skips_two_runs_with_one_notice_and_the_next_run_after_its_end_creates`                                                                                                                                                                                                                                       |
| SC-004    | PASS (automated)    | `sc_004_the_cap_fails_three_runs_with_its_value_one_notice_and_no_automatic_hold`                                                                                                                                                                                                                                                      |
| SC-005    | PASS (automated)    | `sc_005_an_office_hold_refuses_five_runs_and_makes_no_temp_also_after_the_release`, `sc_005_a_hold_on_the_parent_refuses_five_runs_and_makes_no_temp`                                                                                                                                                                                  |
| SC-006    | PASS (automated)    | `sc_006_deleting_the_parent_switches_the_schedule_off_with_one_notice_and_no_later_run`, `sc_006_a_subtree_delete_that_holds_the_parent_switches_the_schedule_off`                                                                                                                                                                     |
| SC-007    | PASS (automated)    | `sc_007_a_restart_makes_no_temp_and_an_interrupted_last_temp_skips_the_next_run`                                                                                                                                                                                                                                                       |
| SC-008    | PASS (automated)    | `sc_008_a_removed_folder_fails_the_run_and_leaves_nothing_behind`, `sc_008_a_folder_outside_a_repository_gives_a_temp_without_a_worktree_and_no_failure`                                                                                                                                                                               |
| SC-009    | PASS (automated)    | `sc_009_a_cli_that_is_not_signed_in_fails_the_run_and_the_temp_ends_with_its_entry`                                                                                                                                                                                                                                                    |
| SC-010    | PARTIAL (automated) | `sc_010_ten_schedules_due_together_with_a_cap_of_8_make_8_temps_and_fail_2`: runs with own worktree off, so it proves the cap, 8 temps, and 2 `failed` results, not 8 worktrees                                                                                                                                                        |
| SC-011    | PASS (automated)    | e2e `the keyboard alone makes a new-temp schedule, runs it, and opens its temp` and `the row opens the finished entry of a temp that ended`, against the mock core; results and reasons are asserted as text                                                                                                                           |
| SC-012    | PASS (automated)    | `the_end_of_a_temp_that_is_the_target_switches_the_schedule_off`, `an_asleep_target_is_woken_by_the_schedule_and_then_gets_the_directive`                                                                                                                                                                                              |
| SC-013    | PARTIAL (automated) | `both_target_kinds_survive_a_reopen_with_the_last_temp_and_the_off_reason`, `the_history_keeps_the_temp_of_a_run_across_a_reopen`, `rows_of_every_old_kind_and_result_load_as_agent_schedules_after_the_migration` (`schedule-infrastructure`). The tests reopen the store; no run restarted the real server 5 times with 10 schedules |

## Functional requirements

| Requirement | Verdict          | Evidence                                                                                                                                                                                                                                                                                                                                                                                                 |
| ----------- | ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-001      | PASS (automated) | `every_blank_template_field_is_named_in_field_order` (`schedule-domain`); `each_template_field_names_its_rule`, `every_broken_template_field_and_the_name_are_named_together`, `a_failed_edit_leaves_the_new_temp_schedule_as_it_was` (`schedule-application`); `each_broken_template_field_is_named_with_its_wire_field` (`schedule-presentation`); e2e `each failing field shows its own rule as text` |
| FR-002      | PASS (automated) | `sc_001_a_run_makes_a_member_temp_in_its_own_worktree_and_types_the_text`; `a_scheduled_temp_takes_the_lowest_free_number_and_keeps_the_label`, `a_scheduled_temp_name_is_cut_to_64_characters`, `a_scheduled_temp_that_loses_a_name_race_takes_the_next_number` (`agent-application`); `the_lowest_free_number_fills_a_gap`, `a_number_that_a_temp_returned_is_taken_again` (`agent-domain`)            |
| FR-003      | PASS (automated) | `sc_003_a_temp_that_works_skips_two_runs_with_one_notice_and_the_next_run_after_its_end_creates`; the open run: `a_run_now_while_the_first_run_has_no_result_is_skipped`                                                                                                                                                                                                                                 |
| FR-004      | PASS (automated) | `sc_004_the_cap_fails_three_runs_with_its_value_one_notice_and_no_automatic_hold`, `sc_005_an_office_hold_refuses_five_runs_and_makes_no_temp_also_after_the_release`, `sc_005_a_hold_on_the_parent_refuses_five_runs_and_makes_no_temp`                                                                                                                                                                 |
| FR-005      | PASS (automated) | `sc_008_a_removed_folder_fails_the_run_and_leaves_nothing_behind`, `sc_008_a_folder_outside_a_repository_gives_a_temp_without_a_worktree_and_no_failure`, `sc_009_a_cli_that_is_not_signed_in_fails_the_run_and_the_temp_ends_with_its_entry`                                                                                                                                                            |
| FR-006      | PASS (automated) | `the_end_of_a_scheduled_temp_leaves_the_schedule_on_with_its_next_due_time`, `sc_006_deleting_the_parent_switches_the_schedule_off_with_one_notice_and_no_later_run`, `a_schedule_switched_off_for_its_parent_is_refused_a_switch_on` (`schedule-application`)                                                                                                                                           |
| FR-007      | PASS (automated) | The notification counts in `sc_002_five_daily_runs_make_five_temps_that_end_by_done_and_the_schedule_stays_on` (0), `sc_003_...` (1), `sc_004_...` (1), `sc_009_...` (1), and the 0 notices of the hold tests `sc_005_...`                                                                                                                                                                               |
| FR-008      | PASS (automated) | e2e block "new temp target" in `e2e/schedules.spec.ts` (7 tests): the form, `without a team lead the form says so and Save stays off`, the row, `the row opens the finished entry of a temp that ended`, `a schedule whose parent was removed says why, in text`; desktop unit tests of the draft and the row. Against the mock core                                                                     |
| FR-009      | PASS (automated) | `the_creator_label_of_a_temp_stays_after_the_schedule_is_renamed_and_deleted`; `a_schedule_label_survives_a_reopen_on_the_temp_mark`, `rows_from_before_the_label_column_read_with_no_label` (`agent-infrastructure`); `a_schedule_temp_shows_the_label_beside_its_creator` (`agent-presentation`); desktop unit test `a finished temp keeps the label of its schedule`                                  |

## Preserved behaviors

| Behavior | Verdict          | Evidence                                                                                                                                                                                                       |
| -------- | ---------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| PB-1     | PASS (automated) | The 33 wire tests of 0025 in `tests/schedules.rs`, unchanged; `no_target_kind_is_an_agent_schedule` (`schedule-presentation`); `rows_of_every_old_kind_and_result_load_as_agent_schedules_after_the_migration` |
| PB-2     | PASS (automated) | The same 0025 wire tests (repeat, missed runs, Run now, cap, history); `a_run_now_while_the_first_run_has_no_result_is_skipped`                                                                                |
| PB-3     | PASS (automated) | `sc_007_a_restart_makes_no_temp_and_an_interrupted_last_temp_skips_the_next_run`                                                                                                                               |
| PB-4     | PASS (automated) | `sc_009_...` (a temp whose CLI failed ends with its finished entry), `sc_002_...` (a temp ends by `done`), and the existing cases of `tests/temps.rs`                                                          |
| PB-5     | PASS (automated) | `an_agent_that_asks_for_any_schedule_request_is_refused_and_recorded_and_nothing_changes`; `a_target_agent_with_a_new_temp_is_refused_and_so_is_a_template_field_with_an_agent` (`schedule-presentation`)      |
| PB-6     | PASS (automated) | `sc_005_...` (holds), `sc_009_...` (sign-in check), `an_asleep_target_is_woken_by_the_schedule_and_then_gets_the_directive` (wake of an agent schedule)                                                        |
| PB-7     | PASS (automated) | `a_person_create_that_conflicts_still_fails_with_a_temp_choice` (`agent-application`), `a_person_or_the_office_shows_as_before_whatever_the_label` (host), and the existing cases of `tests/temps.rs`          |
| PB-8     | PASS (automated) | e2e `the keyboard alone makes a new-temp schedule, runs it, and opens its temp`; `the form has no serious axe violation and no horizontal scroll at 360 px`; results and reasons are asserted as text          |

## Gaps and notes

- No run with a real agent CLI. The wire tests use fake CLIs.
- SC-013 is proven by persistence and migration tests that reopen the store. They cover both target kinds, the last temp, the off reason, the history with the temp of a run, and old rows after migration 0003. They do not restart the real server 5 times with 10 schedules (5 on, 5 off).
- SC-002 runs 5 daily runs on a fake clock, not over 5 real days.
- SC-010 runs with own worktree off.
- The desktop is checked against the mock core only. The 200% zoom of the new form is not tested; the 360 px width and an axe scan are.
- Clippy was not run locally, and the desktop Rust crate was not built locally; CI is the check.
- Windows and macOS are covered only by CI.
- The seven deviations from the spec are in its Deviations section.
