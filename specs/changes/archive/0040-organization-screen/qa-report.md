# 0040 QA report

## Summary

- **Date:** 2026-12-13.
- **Build under test:** branch `feat/0040-c-switch` (Phase C), on the umbrella branch `feat/0040-organization-view` after Phase A (server) and Phase B (the view) merged into it.
- **Overall status:** every SC has automated evidence that names a test, except the rows marked PARTIAL or BLOCKED below. No hands-on run of the packaged app was made for this phase.

### Verdict words

| Verdict             | Meaning                                                                                                                           |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| PASS (automated)    | An automated test proves the criterion. The evidence column names the test.                                                       |
| PARTIAL (automated) | An automated test proves the rule, but on a smaller scale or another trigger than the criterion names. The row says what differs. |
| BLOCKED             | The check was not run. It is never counted as a pass.                                                                             |

### Scope of the automated evidence

- The host tests in `src/apps/office-harnessd/tests/place_change_running.rs` run the real server with real CLI processes. They prove that a change of place keeps each process and types nothing.
- The Playwright tests run the desktop app in a headless browser against the mock core (`e2e/support/mock-core.ts`). They prove the window, not the server. The mock keeps its state per page, so it cannot show one change in two windows.

### Local gates

All gates ran once on the delivered state of Phase C, in `src/apps/desktop`:

| Gate                               | Result                           |
| ---------------------------------- | -------------------------------- |
| `bun test src`                     | 1356 pass, 0 fail                |
| `svelte-check`                     | 1304 files, 0 errors, 0 warnings |
| `eslint .`                         | 0 problems                       |
| `prettier --check .`               | clean                            |
| `playwright test` (the full suite) | 832 passed, 0 failed             |

Phase C changes no Rust code. The Rust gates of Phases A and B are in their pull requests.

## Success criteria

| Criterion   | Verdict             | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| ----------- | ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| SC-001      | PASS (automated)    | `e2e/organization-inventory.spec.ts` (26 tests, one or more inventory rows each) together with the tests that the [inventory](inventory.md) rows name in `organization.spec.ts`, `agents-view.spec.ts`, `hierarchy.spec.ts`, and the other migrated files.                                                                                                                                                                                                                                    |
| SC-002      | PASS (automated)    | `organization-criteria.spec.ts`: "0040/SC-002: from Office, Needs you and the top agent open in 2 actions within 5 s, 20 of 20 trials" and "in 20 samples the filter counts equal the status bar and the Needs you view within 2 s".                                                                                                                                                                                                                                                          |
| SC-003      | PARTIAL (automated) | "0040/SC-003: 1 CEO, 2 team leads, and 12 members are built from the Organization view by keyboard in under 10 minutes". A script presses the keys, not a person.                                                                                                                                                                                                                                                                                                                             |
| SC-004      | PARTIAL (automated) | `place_change_running.rs`: `ten_moves_of_a_running_member_keep_its_process_and_type_nothing`, `five_moves_out_from_under_a_held_lead_keep_the_member_held_by_its_own_hold`, and `a_move_withdraws_what_waited_on_the_old_lead_and_the_next_report_goes_to_the_new_one`. The host tests prove the process and the session; no test shows the new place in two open windows, because the mock core keeps its state per page.                                                                    |
| SC-005      | PARTIAL (automated) | `organization.spec.ts`: "0040/SC-005: 10 renames of a project, a team, and an agent each show at once and leave every agent running" and "an agent renamed to another agent's name, ignoring case, shows the reason and keeps the old name". The new name is shown in one window only; the mock core keeps its state per page.                                                                                                                                                                |
| SC-006      | PASS (automated)    | `organization-criteria.spec.ts`: 7 tests, one for each row kind (CEO, project, team, lead, member, agent without a role, temp), with 0 pointer events.                                                                                                                                                                                                                                                                                                                                        |
| SC-007      | PASS (automated)    | "0040/SC-007: axe finds 0 serious or critical violations with every row kind, no match, the project detail, the team detail, the row menu, and the Move to choice".                                                                                                                                                                                                                                                                                                                           |
| SC-008      | PASS (automated)    | Three SC-008 tests with 200 agents in 20 teams and 10 projects: search and filter within 1 s, a status change within 2 s, an arrow key within 100 ms, 20 of 20 each.                                                                                                                                                                                                                                                                                                                          |
| SC-009      | PASS (automated)    | "0040/SC-009: temps 3 deep under a member show under their parents at aria-level 4, 5, and 6".                                                                                                                                                                                                                                                                                                                                                                                                |
| SC-010      | PASS (automated)    | `place_change_running.rs`: `a_team_delete_keeps_five_running_agents_running_with_no_team`; `organization-criteria.spec.ts`: the two SC-010 tests (the delete within 2 s, and the cancel).                                                                                                                                                                                                                                                                                                     |
| SC-011      | PASS (automated)    | The full suite passes; [replaced-tests.md](replaced-tests.md) lists each of the 56 replaced tests and the test that now proves the same fact, and each kept test whose assertions changed, restored or with the requirement that changed it.                                                                                                                                                                                                                                                  |
| SC-012      | PARTIAL (automated) | `place_change_running.rs`: `ten_lead_changes_of_a_running_team_keep_every_process_and_reparent_the_team` and `five_lead_changes_with_the_old_lead_held_keep_every_held_agent_held`; `organization-criteria.spec.ts`: the two SC-012 tests. The "every window within 2 seconds" part is shown in one window only. The host test `ten_lead_changes_of_a_running_team_keep_every_process_and_reparent_the_team` also checks one `place_change` entry per changed agent with the person as actor. |
| SC-013      | PASS (automated)    | `organization-criteria.spec.ts`: the three SC-013 tests; `src/core/shortcuts/app-shortcuts.spec.ts`: the stored `agent_3` is dropped and the other changes are kept.                                                                                                                                                                                                                                                                                                                          |
| 0031/SC-001 | PASS (automated)    | `window-regions.spec.ts`, with 10 middle views (see Deviations of the spec).                                                                                                                                                                                                                                                                                                                                                                                                                  |
| 0002/SC-002 | PARTIAL (automated) | `hierarchy.spec.ts`: "the tree shows each agent under its parent with role and status as text", and the parent in each agent row's accessible name in `organization.spec.ts` ("0040 smoke: the tree shows the CEO, the project, the team, its lead, and its member"). The trees have fewer than 30 agents in 3 levels.                                                                                                                                                                        |
| 0033/SC-004 | PASS (automated)    | `layout-measure.spec.ts`: 7 tests, one for each width and the 200% zoom, "10 of 10 views and the agent region".                                                                                                                                                                                                                                                                                                                                                                               |

## Unproven items

- **Hands-on:** BLOCKED. No run of the packaged app against the real server was made for Phase C. The host tests above cover the server side of each change of place.
- **SC-004, SC-005, and SC-012, two windows:** the mock core cannot share one office between two pages. One window is checked; the host tests check the server side.
- **0002/SC-002 at full scale:** no test shows 30 agents in 3 levels at the same time.
- **SC-003 with a person:** the keyboard build is scripted and timed. No person was timed.

## Changes during Phase C

- A refused create, move, lead change, or delete in the Organization view now leads with "The hierarchy did not change.", as the inventory row of the Team view promises.
- The layout check skips screen-reader-only text, which is cut on purpose. The About view's announcer showed as cut text before.
- The spec ships as the new living spec [organization-view](../../../living/organization-view/SPEC.md), because `agent-panel` was at its size limit. Spec 0036 shipped first, into the new living spec [keyboard-shortcuts](../../../living/keyboard-shortcuts/SPEC.md), because this change modifies 0036/FR-001.
