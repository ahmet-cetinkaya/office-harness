# 0029 and 0030 QA report

This report covers 0029 (card editing) and 0030 (board agent access). The two changes release together. The precedent is the [0027 and 0028 report](../0027-task-board/qa-report.md).

## Summary

- **Date:** 2026-11-30.
- **Build under test:** branch `feat/0029-p3-desktop`, head `3fea866` on Linux. The head adds only a documentation change to `c7658d0`. The real-app run used a debug build of the desktop app and of the office server from this head.
- **Automated checks at this head:** `cargo test --workspace --exclude office-harness-desktop` 2296 passed, 0 failed, 2 ignored (148 test binaries); `cargo clippy --workspace --exclude office-harness-desktop --all-targets -- -D warnings` clean; `bash scripts/check-boundaries.sh` "boundaries ok"; `bun test src` 624 passed, 0 failed; svelte-check 0 errors and 0 warnings; eslint clean; prettier clean; Playwright whole suite 389 passed.
- **Real run:** 7 groups of rows ran in the real app against the real server (keyboard edit and delete, the shared project choice, three kinds of gone link, two real clients, a server stopped with an edit in flight, real agent sessions through the helper, the F2 and Delete keys). Every row that ran has a PASS. The run found no defect in the product. After the review of the pull request, the findings were fixed and the browser tests were added; the automated results below are from the fixed head.
- **Overall status:** every requirement of both specs has a PASS or WAIVED row below. No row is GAP. No row is PARTIAL.
- **Not run by decision or by nature:** the screen reader check on Linux (residual 0027 A13, WAIVED) and the macOS and Windows hand rows (WAIVED). Both are waived by the owner decision of 2026-11-28. They are not passes.

### Verdict words

| Verdict | Meaning |
|---|---|
| PASS | The check ran and met the criterion. The evidence column names where. |
| PARTIAL | Part of the criterion was proven. The evidence column names the part that was not. |
| GAP | No check proved the criterion, and the reason is stated. |
| WAIVED | The owner decided not to run it. It is not a pass. |

Evidence names: "real run" is the real-app run on Linux (the real desktop app, the real server, keyboard input through the WebDriver key actions, a second client on the real server socket, and agent sessions that call the helper). "host test" is a test in `src/apps/office-harnessd/tests` with a real server and real sockets: `board_editing.rs`, `board_agent.rs`, `board.rs`, `temps.rs`, `agent_secrets_redaction.rs`. "unit" is a Rust unit test in `src/modules/**`. "bun" is a webview spec under `src/apps/desktop/src/modules`. "e2e" is `src/apps/desktop/e2e/board-editing.spec.ts`, `board.spec.ts`, or `hold.spec.ts` on the mock core in a browser.

## Commands and results

| Command | Scope | Result |
|---|---|---|
| `cargo test --workspace --exclude office-harness-desktop -- --test-threads=4` | the workspace at `3fea866` | PASS: 2296 passed, 0 failed, 2 ignored. The count equals the count before the desktop work. |
| `cargo clippy --workspace --exclude office-harness-desktop --all-targets -- -D warnings` | the workspace | PASS: no warning |
| `bash scripts/check-boundaries.sh` | the module boundaries | PASS: "boundaries ok" |
| `bun test src` | `src/apps/desktop` | PASS: 624 passed, 0 failed |
| `bun run check` (svelte-check) | `src/apps/desktop` | PASS: 597 files, 0 errors, 0 warnings |
| `bunx eslint .` and `bunx prettier --check .` | `src/apps/desktop` | PASS: no finding; all files use the Prettier style |
| `bunx playwright test` | the whole e2e suite | PASS: 406 passed; the two board files repeated 10 times: 300 passed |
| `cargo build -p office-harnessd`, then `bun run tauri build --debug --no-bundle` | the server and the desktop app at `3fea866`, toolchain 1.100.0 | PASS: built. The before-build command of the app builds a release server first. No release server existed, so the build ran with `--config` that set the before-build command to `bun run build`, and the debug server was copied to the sidecar path by hand. |

## Real-app run on Linux

**Setup.** One clean office data folder per run. The app started the server with its own Start server button. The keyboard input was real key events (F2, Delete, Escape, Enter, Shift+Tab, arrow keys, typed text) sent through the WebDriver key actions. A card was given focus by a script call, as in the 0027 run, not by Tab. The second client was a socket client with the office token on the real server socket. Each agent ran a stand-in program. A line typed into its terminal ran `office-harnessd agent-call ...` inside that session, so the helper used the credential and the environment of the session. Each run read the page text and the live region text from the page. No screenshot is part of the evidence.

**Evidence folder.** The folder `b-0029-board-editing/` outside the repository holds one JSON file for each row group and a short `summary.txt`. This report quotes the numbers.

### Rows that the real run covered

| Row | What was run | Result |
|---|---|---|
| a1 Edit with the keyboard | Focus on a card, F2, typed a new title and a note, moved the column, project, and assignee with the arrow keys, Enter. | The form closed in 0.03 s. The card showed "Project: Docs", "Assigned to: <agent>", and "Changed by you" in its new column. The server held the same fields (version 2, changer person). The live region said "<title>, saved: title, note, column, project, assignee". PASS. |
| a2 Delete with Escape | Delete key on a card, Escape, five times. | The confirmation named the card each time, Cancel had focus, Escape closed it, and the card stayed: 5 of 5. PASS. |
| a3 Delete confirmed | Delete key, Shift+Tab to Delete, Enter. | The card left the window and the server in 0.03 s. Focus moved to the next card of the column. The live region said "<title>, deleted". PASS. |
| b1 Open from the scene | Panel, scene, Task board, with no pick. | The board showed the select with "All projects" and all 3 cards. PASS. |
| b2 One project choice | Picked a project in the board, went back to the panel, picked another there, opened the board, picked All projects with the arrow keys. | The panel switcher showed the board's pick. The board showed the panel's pick, with "This project has no cards." for a project with no cards. All projects showed every card again. PASS. |
| c1 Agent deleted | An agent that was the assignee of 3 cards was deleted. | The window showed no assignee 0.052 s later. 3 events arrived 0.01 s to 0.05 s after the delete. Title, note, column, place, version, and project were equal. The changer was the office and the revision rose by 1. PASS. |
| c2 Temp ends | The same with a temp that was ended (`temp.end`). | The window showed no assignee 0.382 s later. 3 events at 0.373 s. Other fields equal. PASS. |
| c3 Project deleted | The same with a deleted project. | 0.050 s. The assignee of the 3 cards stayed. Other fields equal. PASS. |
| d1 Live update | The socket client edited a card, then the app edited a card. | The app showed the client's edit within the first poll (0.002 s). The client got the event for the app's edit 0.041 s after Enter. PASS. |
| d2 Stale edits | The app form was open on a card. The client changed the card (5 trials), then deleted a card (5 trials). The client also sent 10 edits with an old version. | The app refused 5 of 5 with "the card changed in another window" and 5 of 5 with "the card was deleted in another window". The form stayed open and kept the typed text. The client was refused 10 of 10 with `conflict` and the stored card. PASS. |
| e Server stopped | The server was stopped (SIGSTOP) after Enter on an edit, and killed 3.5 s later. | At 1.53 s the window said "Not confirmed: <title> may not have been saved. The background server is not reachable: it did not answer in time." in the live region and in the form. No alert element appeared. After the kill the app showed "The office server is not running". After Start server the card had its old title (version 1): the edit was not applied. The board showed the not-confirmed notice again. PASS. |
| f1 Team lead | A team lead read the board, made, read, edited (title and assignee), moved, and deleted one card. | 6 of 6 kept. The card showed in the window 0.001 s to 0.002 s after each answer, with "Changed by <agent name>". The live region said nothing for the make, edit, and move. It said "<agent name> deleted <title>" once for the delete. PASS. |
| f2 Member and no role | A member made 5 requests (list, get, create, update, delete). An agent with no role made 2 (list, create). | 5 of 5 and 2 of 2 refused with "the board is for CEO and team lead agents; this agent is a member" or "has no role". 5 and 2 refusals were in `agent.actions`. 0 cards changed. PASS. |
| f3 Holds | A hold on the lead, then a hold on the office. | A change and a read were refused with "the agent <id> is on hold". A change was refused with "the office is on hold". No card was made. PASS. |
| f4 Limit | A CEO agent made 5 cards, deleted 5, made 10 more (20 kept changes), then made a 21st. | The 21st was refused with `the limit "board changes by one agent" allows 20 per 60 seconds` and was in the record. A read at the limit worked. The setting was changed to 30. The next change was kept. PASS. |
| f5 Stale version | The lead made 20 changes with an old version, then 5 with the current version. | 20 of 20 refused with `conflict` ("the card changed after you read it") and the current card. 5 of 5 kept. The board held 1 card before and after. PASS. |
| f6 Delete record | The CEO agent deleted 5 cards. | 5 entries in `agent.actions` with kind `board_card_delete`, the title, and the time. Each delete was announced once in the open window ("<agent name> deleted <title>"). When the focused card was deleted by an agent, focus moved to the next card. PASS. |
| f7 Name kept | A second team lead made 5 cards, then was deleted. | The 5 cards kept the agent's name in the server and in the window ("Changed by <agent name>") after the agent was gone. PASS. |
| f8 No side effects | The whole run of the f rows. | The stand-in programs received exactly the lines that the run typed (39, 23, 5, 2, 5 lines for 39, 23, 5, 2, 5 calls). A plain agent terminal received 0 bytes. The Needs you list held no new item: its 4 items at the end were the stand-ins' own "waiting for input" items from before the board work. PASS. |
| f9 Other requests | The lead called `agent.actions`, `board.unknown`, and `board.list` with an `actor` field. | All three refused with the reason. PASS. |
| g1 Keys | F2 on a focused card; Delete in the title field; F2 and Delete on the board heading and in the panel; Ctrl+Shift+F1 with the board open. | F2 opened Edit card only. Delete in the field removed one character and nothing else. F2 and Delete on the heading and in the panel changed no view and opened no dialog. The panel shortcut Ctrl+Shift+F1 did nothing in the board view. As a control, the same chord in the panel moved focus to the agent terminal, so the key events do reach the app. 0 bytes reached an agent terminal. PASS. |

### Rows that no real run can cover

- A gone project or agent while the form is open (0029 scenario 5): host test `a_title_a_note_a_project_and_an_assignee_that_break_a_rule_are_each_refused` and the unit and bun specs only. The real run did not do it.
- A card made before the upgrade shows the person: host test `the_changer_is_the_name_at_the_change_and_an_old_card_shows_the_person_and_a_clear_the_office` and the upgrade test in `migrations.rs`. The real run used clean data folders.
- A rename of an agent: the product has no rename, so 0030/SC-005 is proven by a delete only.

## Results by requirement

### 0029 requirements

| Id | Verdict | Evidence |
|---|---|---|
| FR-001 | PASS | Real run a1 (edit of title, note, column, project, assignee). Host test `a_title_a_note_a_project_and_an_assignee_that_break_a_rule_are_each_refused`. e2e `board-editing.spec.ts`: 5 refusals with field and rule, the card unchanged. |
| FR-002 | PASS | Host tests of a changed missing link and of an untouched gone link (the save goes on). Real run c1 to c3 (the current names, a cleared link). e2e: a link deleted while the form is open names the field and keeps the typed text. |
| FR-003 | PASS | Real run c1 (agent), c2 (temp end), c3 (project): other fields equal, 0.05 s to 0.38 s. |
| FR-004 | PASS | Real run a2 (Escape keeps the card, 5 of 5) and a3 (confirmed delete, focus on the next card). e2e: one confirmation after two fast presses; focus after the delete. |
| FR-005 | PASS | Real run d2 (10 of 10 refused, 5 changed and 5 deleted). e2e: 10 stale or deleted edits refused with the reason. |
| FR-006 | PASS | Real run a1, a3, e (live region texts for kept and not confirmed). e2e: live region for an edit, a delete, a refusal, a not-confirmed edit and delete; a card deleted in another window under the focus. |
| FR-007 | PASS | Real run b1 (All projects from the scene) and b2 (one choice in the board and the panel). e2e `board-editing.spec.ts` and `board-last-view.spec.ts` (the pick is stored in the last view, never the board). |
| FR-008 | PASS | e2e with 3 projects: 3 picks show exactly their cards, column counts and places count visible cards, All shows every card, a card with no project shows under All only. Real run b2. |
| FR-009 | PASS | e2e: a new card starts in the picked project; the cap text names all projects. Bun specs of the cap text. Not run in the real app. |
| FR-010 | PASS | e2e `board-agents.spec.ts`: a card taken out of the choice by an agent or another window shows the text, with no announcement, and the text survives an office update. e2e: the window's own save adds it to the announcement. |

### 0029 success criteria

| Id | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | Real run a1, d1 (keyboard edit of title, note, column, project, assignee; the client got the event in 0.041 s). Host test `an_edit_reaches_another_connection_within_two_seconds_with_links_and_changer`. e2e `the keyboard alone edits the title, note, project, assignee, and column of a card, and each is kept`. |
| SC-002 | PASS | Host test `a_title_a_note_a_project_and_an_assignee_that_break_a_rule_are_each_refused` (6 of 6 refused with field and rule, card unchanged). e2e `a save that changes nothing sends nothing, and a refused title or project names the field and keeps the text`. Not run in the real app. |
| SC-003 | PASS | Real run c1, c2, c3 (3 cards each, 0.05 s to 0.38 s, other fields equal). Host tests `deleting_an_agent_clears_its_cards_and_keeps_every_other_field`, `a_subtree_delete_clears_the_cards_of_every_agent_it_removes`, `deleting_a_project_clears_its_cards_and_keeps_every_other_field`, and `a_temp_that_ends_clears_the_assignee_of_its_cards`. e2e `a card whose agent or project is deleted keeps its text and loses only that link`. |
| SC-004 | PASS | Real run a2 (Escape keeps the card, 5 of 5) and a3 (confirmed delete, 0.03 s, focus on the next card). e2e `a delete asks to confirm, names the card, stays after Escape in 5 of 5, and leaves after the confirmation with focus on the next card`. |
| SC-005 | PASS | Real run d2 (10 of 10 refused with the reason: 5 changed, 5 deleted; the client stale edit 10 of 10). Host test `a_stale_edit_is_refused_ten_of_ten_and_an_edit_of_a_deleted_card_is_refused_as_deleted`. e2e `an edit or a delete of a card that another window changed or deleted is refused with the reason`. |
| SC-006 | PASS | Real run a1 and a3 (the live region held "saved: title, note, column, project, assignee" and "<title>, deleted" 0.4 s after the dialog closed). e2e `board-agents.spec.ts` and `board-editing.spec.ts`: one counted trial of 10 edits and 10 deletes, each live-region text holds the title and the change within 1 s (20 of 20), with 0 non-board requests; repeated 10 times with the other board rows (300 passed, evidence `repeat10.txt`). No terminal input: a plain agent terminal received 0 bytes in the real run (g1, f8). The Linux live-region residual applies. |
| SC-007 | PASS | e2e `with 3 projects, 10 cards in each and 5 with no project, each pick shows exactly its cards, the counts add up, All shows every card` (35 cards: the criterion text says both 30 cards with 5 unassigned and 30 of 30; the test uses 10 per project plus 5 with no project, and All shows all 35) and `a new card starts in the picked project, and a card saved under another project says it is kept but not visible`. Real run b2 covered 2 projects and All projects. |

### 0029 preserved behavior

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | The host tests of `board.rs` (the 0027 and 0028 rows) and `board.spec.ts`, and the whole e2e suite (389) and bun suite (613) pass with the new code. |
| PB-2 | PASS | Real run f8: no new Needs you item, 0 terminal bytes after card work with assignees. e2e `making and moving 10 cards sends no terminal input, no task change and nothing to Needs you or notifications`. The panel, Needs you, and schedule specs pass in the whole suite. |
| PB-3 | PASS | Superseded by 0030/FR-001 and FR-002. Host tests `members_and_agents_with_no_role_are_refused_with_the_reason_and_the_refusals_are_recorded` and `an_agent_connection_is_refused_the_board_and_the_refusal_is_recorded` (in `board.rs`). |
| PB-4 | PASS | Real run: every action of a1 to b2 and g1 was a keyboard action, and project and assignee show as text. e2e `the edit form, the delete confirmation, and the card details are axe clean and fit 360 px`. The screen reader check is the waived residual. |
| PB-5 | PASS | Real run b2 (the panel switcher and the board show one choice). e2e `a pick in the board is the pick of the panel's switcher and the other way round`. The panel specs pass unchanged. |

### 0030 requirements

| Id | Verdict | Evidence |
|---|---|---|
| FR-001 | PASS | Real run f1 (a team lead reads, makes, edits, moves, deletes; 6 of 6 kept). Host test `a_team_lead_reads_makes_edits_moves_and_deletes_a_card_and_the_window_sees_each`. |
| FR-002 | PASS | Real run f2 (member 5 of 5, no role 2 of 2), f3 (agent hold, office hold), f4 (the 21st change); all refused with the reason and recorded. |
| FR-003 | PASS | Real run f1 (the window shows each change 0.001 s to 0.002 s after the answer, the live region silent except for the delete). e2e `board-agents.spec.ts`: an agent create, edit, and move shown silently. |
| FR-004 | PASS | Real run f5 (20 of 20 stale refused, 5 of 5 current kept). Host test of a deleted card. |
| FR-005 | PASS | Real run f1 and f7 (the name stays after the agent is deleted). e2e: the changer texts for the person, an agent, and the office. Host test of an old card. |
| FR-006 | PASS | Real run f6 (5 entries in `agent.actions`, each announced once, focus moved). e2e: the delete announced once, also while a delete confirmation is open. |

### 0030 success criteria

| Id | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | Real run f1 (6 of 6 kept, in the window 0.001 s to 0.002 s after the answer, changer shown, live region silent except for the delete) and f8 (0 terminal bytes, no new Needs you item). Host test `a_team_lead_reads_makes_edits_moves_and_deletes_a_card_and_the_window_sees_each`. e2e `an agent's change shows the agent as the changer and says nothing; its delete is said once; a conflict names the agent`. |
| SC-002 | PASS | Real run f2 (5 of 5 and 2 of 2 refused with the reason, 7 refusals in the record, 0 cards changed). Host test `members_and_agents_with_no_role_are_refused_with_the_reason_and_the_refusals_are_recorded`. |
| SC-003 | PASS | Real run f3 (agent hold and office hold) and f4 (the 21st change refused with the limit and its value; a changed setting applied to the next change). Host tests `a_hold_on_the_agent_and_a_hold_on_the_office_refuse_the_board` and `a_hold_and_the_limit_refuse_a_board_agent_and_the_limit_counts_kept_changes_only`. |
| SC-004 | PASS | Real run f5 (20 of 20 stale refused, 5 of 5 current kept, 1 card before and after). Host test `a_change_with_an_old_version_is_refused_twenty_of_twenty_and_a_current_one_is_kept`. |
| SC-005 | PASS | Real run f1 and f7: 5 cards kept the agent's name in the server and the window after the agent was deleted. A cleared link showed the office (c1 to c3, changer office). Host test `the_changer_is_the_name_at_the_change_and_an_old_card_shows_the_person_and_a_clear_the_office` (a card from before the change shows the person). No rename exists, so the rename case cannot run. |
| SC-006 | PASS | Real run f6 (5 of 5 deletes in `agent.actions` with the title and the time; each announced once; the answer and the window were within 0.002 s). Host test `a_delete_by_an_agent_is_in_its_record_with_the_title_and_each_window_gets_the_event`. e2e (the same test as SC-001). |
| SC-007 | PASS | The whole suite passes: cargo 2296, bun 624, Playwright 406. Unit tests of the limit (`board_changes_pass_up_to_the_limit_and_the_next_is_refused_with_its_value`, `a_changed_board_limit_applies_to_the_next_change`). |

### 0030 preserved behavior

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | The same suites as 0029/PB-1 pass unchanged. |
| PB-2 | PASS | Unit test `the_third_board_limit_refusal_holds_the_caller` and the hold tests of 0007 pass. Not run in the real app. The panel and Needs you specs pass. |
| PB-3 | PASS | Real run f9 (`agent.actions`, `board.unknown`, and a frame with `actor` refused with the reason) and f8 (no terminal input). Host test `an_agent_still_cannot_use_other_requests_a_smuggled_actor_or_an_unknown_board_request`. |
| PB-4 | PASS | Review evidence, as the plan names it: a search of every added line of the change, the board crates, the desktop board module, and the host board files finds no network client, no URL, and no beacon. The e2e trial of SC-006 also checks that a board session sends no request outside the app's own core calls. No traffic capture was made; the row rests on the search. |

### Modified requirements

| Requirement | Verdict | Evidence |
|---|---|---|
| 0002/FR-008 | PASS | Real run f1, f2, f9. Host tests `a_team_lead_reads_makes_edits_moves_and_deletes_a_card_and_the_window_sees_each`, `members_and_agents_with_no_role_are_refused_with_the_reason_and_the_refusals_are_recorded`, and `an_agent_still_cannot_use_other_requests_a_smuggled_actor_or_an_unknown_board_request`. |
| 0007/FR-007 | PASS | Real run f4 (refusal text names the limit and its value 20; a read counted none). Unit tests `board_changes_pass_up_to_the_limit_and_the_next_is_refused_with_its_value` and `a_released_slot_is_free_again_and_a_read_takes_none`. Host test `a_hold_and_the_limit_refuse_a_board_agent_and_the_limit_counts_kept_changes_only` (an invalid, stale, empty, or repeated change frees its slot). |
| 0007/FR-009 | PASS | Real run f4 (`settings.set` of `limit_board_changes_per_agent` applied to the next change). Bun `the board changes limit is listed last, defaulting to 20`. e2e `hold.spec.ts` (the settings entry "Board changes by one agent"). |
| 0001/FR-011 | PASS | Real run f6 (the entries are in `agent.actions`, the request that the details read, with the title and the time). e2e `board-agents.spec.ts` opens the details of an agent after it deleted a card: the entry reads as the delete with the card's title. Bun `a board card delete by an agent reads as text with the card's title`, host test `a_delete_by_an_agent_is_in_its_record_with_the_title_and_each_window_gets_the_event`, and the audit unit tests. The dialog was opened in the browser test with a mock record, not in the real window. |

## Findings and deviations

1. **No defect found by the real run.** Every row of the real run met its criterion. This list is not claimed to be complete: a reader who finds a defect adds it here.
2. **The before-build command of the app builds a release server.** `bun run tauri build --debug --no-bundle` fails when no release server exists. This is a build-procedure note, not a product defect. The run built the debug server first and set the before-build command for this build only.
3. **Focus on a card was set by a script.** The real run gave the card focus with a script call and then pressed the keys. A Tab walk to each card was not repeated. The 0027 run covered the Tab path to the board.
4. **A server that stops with an edit in flight is not applied.** In this run the stopped server never read the request, so the card kept its old title. A server that applies the request and loses the answer is covered by the "repeated save keeps one card" host test of 0028, not by this run.

## Residuals and waived rows

- **Linux screen reader (spec A13): residual.** The platform web view sends no screen reader event for live-region text. The live region text was read from the page in the real run and in e2e. A person who uses a screen reader on Linux may not hear the announcements. This stays open and is not a PASS.
- **macOS and Windows hand rows: WAIVED by the owner decision of 2026-11-28.** The Rust code is OS-neutral and CI runs the automated tests on all three systems.
- **A gone project or agent while the form is open:** covered by host tests, unit tests, and a browser test; the real run did not do it.
