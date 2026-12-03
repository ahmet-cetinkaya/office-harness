# 0031, 0032, and 0033 QA report

This report covers 0031 (window regions), 0032 (office building), and 0033 (window accessibility). The three changes release together. The precedent is the [0029 and 0030 report](../0029-card-editing/qa-report.md).

## Summary

- **Date:** 2026-12-03.
- **Build under test:** branch `feat/0031-p4-ship`, head `0171bf2` on Linux. The QA report commit adds only this file to `0171bf2`.
- **Real runs:** 79 rows ran in the real desktop app against the real server (51 rows for 0031 and 0033, 28 rows for 0032 and the modified 0005 requirements). The debug app and server were built at `2dbfabd` for the first runs, at `512642e` and `3e84626` for later runs, and at `0171bf2` for the final re-runs. Each row below names the build it used. The first runs of 0031 and 0033 ran on the real display and are marked "real display". Every run of the final pass used a private virtual display (Xvfb) and a private message bus. None used the owner's desktop.
- **Automated checks at `0171bf2`:** `bun run check` 0 errors and 0 warnings; lint clean; format clean; `bun test src` 995 passed, 0 failed; headless Playwright 550 passed, 0 failed. The Rust change of this work (the team creation time and its migration) was gated in phase 2 (PR #185). One Rust test changed after that gate: the test that reads the capability JSON (`commands.tests.rs`) now lists the window theme event permissions. It is checked by the Rust CI jobs. It was not run locally, because the system library dbus-1 is missing, so this report claims no cargo result.
- **Overall status:** not every requirement has a PASS. 19 rows are PARTIAL, 1 row is GAP, and 1 row is OWNER-HANDS-ON. Each of them states what was not proven. The table below counts the rows.
- **Bugs found by the real run:** four product defects. Three are fixed and re-run (see "Findings and deviations"). One is open as a PARTIAL row: live "reduce motion" turned off again is not followed. Four more findings are owner questions or notes.
- **Not run by decision or by nature:** the screen reader check on Linux (residual 0027/A13, WAIVED) and the macOS and Windows hand rows (WAIVED). Both are waived by the owner decision of 2026-11-28. They are not passes. Six checks need the owner's desktop (see "Owner hands-on rows").

### Counts

| Verdict | 0031 | 0032 | 0033 | Waived rows | Total |
|---|---|---|---|---|---|
| PASS | 22 | 26 | 12 | 0 | 60 |
| PASS (automated) | 3 | 1 | 1 | 0 | 5 |
| PARTIAL | 7 | 3 | 9 | 0 | 19 |
| GAP | 1 | 0 | 0 | 0 | 1 |
| OWNER-HANDS-ON | 0 | 0 | 1 | 0 | 1 |
| WAIVED | 0 | 0 | 0 | 2 | 2 |
| **Rows** | 33 | 30 | 23 | 2 | 88 |

### Verdict words

| Verdict | Meaning |
|---|---|
| PASS | The check ran in the real app and met the criterion. The evidence column names the build and what was seen. |
| PASS (automated) | No real run covers the row. An automated test whose name covers the criterion ran and passed at `0171bf2`. The evidence column names the test file. |
| PARTIAL | Part of the criterion was proven. The evidence column names the part that was not. |
| GAP | No check proved the criterion, and the reason is stated. |
| OWNER-HANDS-ON | The check needs the owner's real desktop. The steps are listed below. |
| WAIVED | The owner decided not to run it. It is not a pass. |

Evidence names: "real run" is the real-app run on Linux (the real desktop app, the real server, keyboard input through the WebDriver key actions, real X mouse events where a row says so, and stand-in CLI programs that print on demand). "e2e" is a Playwright spec in `src/apps/desktop/e2e` on the mock core in a browser. "bun" is a webview spec under `src/apps/desktop/src`. In the evidence column a row quotes an automated test only when the test name covers the criterion. A PARTIAL or GAP row keeps its verdict even when an automated test covers the missing part, because the real run is the evidence the plan asks for.

## Commands and results

| Command | Scope | Result |
|---|---|---|
| `bun run check` (svelte-check) | `src/apps/desktop` at `0171bf2` | PASS: 0 errors, 0 warnings |
| web lint | `src/apps/desktop` | PASS: no finding |
| web format check | `src/apps/desktop` | PASS: all files use the project style |
| `bun test src` | `src/apps/desktop` | PASS: 995 passed, 0 failed |
| `bunx playwright test` (headless) | the whole e2e suite | PASS: 550 passed, 0 failed |
| Rust gate of the team creation time | phase 2, PR #185 | Gated in phase 2. The capability test (`commands.tests.rs`) was updated after that gate for the window theme event permissions. It is checked by the Rust CI jobs and was not run locally (missing system library dbus-1). |

These results come from the gate run on the final fix commit `0171bf2`. The earlier fix commits `512642e` and `3e84626` ran their own gates before their real re-runs.

## Measured values

`e2e/layout-measure.spec.ts` renders the real components at 12 CSS px text and prints the numbers below. `src/shell/theme/contrast.spec.ts` measures the colours.

| Value | Measured | Design brief or plan | Source |
|---|---|---|---|
| Member column | 141 px | at least 141 px | `layout-measure.spec.ts` |
| Fixed part of a team floor | 266 px | 266 px | `layout-measure.spec.ts` |
| Two member columns need | 548 px | 548 px | `layout-measure.spec.ts` |
| Three regions with labels need | 1296 px | 1296 px | `layout-measure.spec.ts` |
| Icon navigation layout needs | 940 px | 940 px | `layout-measure.spec.ts` |
| CEO floor height | 254 px | 249 px in the brief | `layout-measure.spec.ts` |
| CEO floor pin height | 508 px (twice 254) | 500 px in the first draft | recorded in 0032 SPEC under Deviations |
| Lowest ANSI contrast, dark terminal | 4.99 | at least 4.5 | `contrast.spec.ts` |
| Lowest ANSI contrast, light terminal | 4.52 | at least 4.5 | `contrast.spec.ts` |
| Light primary `#1a58c4` | 4.72 | at least 4.5 | `contrast.spec.ts` |

The CEO floor is 5 px taller than the brief and over the 4 px tolerance of the plan. The pin moved from 500 to 508 px, and the move is Deviation 1 of 0032.

## Real-app run on Linux

**Setup.** One clean office data folder per run. The app started the server with its own Start server button. Keyboard input was real key events sent through the WebDriver key actions. A desk or a row got focus by a script call when a Tab walk needed many stops, and the row says so. Three rows used real X mouse events on the private display (the separator drag, and the hover, click, and drag of a desk), because the WebDriver pointer actions did not reach the element. Each agent ran a stand-in CLI program (named `claude`, `codex`, `gemini`, `opencode`, or a plain script) that prints, rings the terminal bell, exits, or posts a hook report on demand. The office had 8 agents in the 0031 runs. The 0032 runs used 12, 19, 30, and 100 agents.

**Which display.** The first runs of 0031 and 0033 (views, routes, attention timing, widths, themes) ran on the real display before the private display rule. They are valid observations and are marked "real display". Every later run used a private Xvfb and a private message bus. The private bus has no notification daemon and no window manager.

**Evidence folder.** The evidence folder outside the repository has one subfolder for the 0031 and 0033 rows and one for the 0032 rows. Each holds one JSON file for each row group, the run logs, and screenshots for the building rows. This report quotes the numbers.

## Results by requirement

### 0031 requirements

| Id | Verdict | Evidence |
|---|---|---|
| FR-001 | PASS | Real run, real display, `2dbfabd`: the navigation rows in the order Office, Agents (8), Needs you, Tasks, Team, Templates, Temps, Schedules, then Notifications, Safety, Settings; each row opened its view; counts as text on Agents, Needs you, and Notifications only. e2e `window-regions.spec.ts` "the navigation lists the 11 views in the fixed order" and "the navigation counts and the status bar show as text". |
| FR-002 | PARTIAL | Real run, `512642e`: groups as headings with counts in the order Failed (1), Waiting (3), Exited (1); each item had its name and wait time as text; the empty state said "No agent needs you" and the agent region offered no "Next that needs you". Not proven: the project in the accessible name, because the agents of that run had no project and the labels read "Crash, waiting 12 s, failed: ...". The desk name carries the project at `0171bf2` (0032/FR-002), but the short list was not re-run with agents in a project. |
| FR-003 | PASS | Real run, real display, `2dbfabd`: view tabs in navigation order, a close control on every tab except Office, no second tab when a row is activated again, closing Tasks shows Office; project switcher on Office, Agents, and Tasks; search on Office and Agents. e2e `window-regions.spec.ts` "activating a view tab shows its view, and the Tasks tab closes to the Office view" and "a view with a tab shows again by its row, and no second tab is added". |
| FR-004 | PASS | Real run at `0171bf2` (Xvfb): Space on a desk and on an Agents row kept focus on it with no search and with the search "a" (4 of 4); with the search "a", Enter opened the terminal and tab switches kept focus. Every route (row, desk, short item, shortcut, switcher, jump, "Next that needs you") opened the Terminal tab with terminal focus and the middle view kept (`512642e` and real display runs). The selected mark of a row or desk was not measured. |
| FR-005 | PARTIAL | Real run, `512642e`: a 62 character agent name fit the header with no sideways scroll; the working folder was cut with a visible sign in the line. Not proven: the header cut of a name wider than the region, because the server limits names to 64 characters and a 468 px region holds 62. The Details tab does not repeat the name. |
| FR-006 | PARTIAL | Real run, `512642e`: Hold from the Safety view showed "Office hold: on" in 0.07 s and "off" in 0.06 s, Ctrl+Shift+H also turned it on, and a new agent changed the count to 11 in 0.04 s. Not proven: the sweep text. After the server was killed and started again, the footer never showed that the office ends processes left from the last run within 25 s (polled every 50 ms). Either the sweep finished in under 50 ms or found nothing. |
| 0003/FR-008 (modified) | PASS | Real run, private Xvfb, `2dbfabd`: quit and restart restored the Agents view, the selected agent, the Details tab, and the project; the window was up 1.56 s after the session started. e2e `window-restore.spec.ts` "0031 edge case: a last view that names a deleted agent selects none". |
| 0005/FR-001 (modified) | PASS | Real run, real display, `2dbfabd`: Office is the default view and one action switches to and from it. e2e `window-restore.spec.ts` "with no last view the app shows the Office view and asks for a selection". |
| 0005/FR-006 (modified) | PASS | Real run, `512642e`: 20 switches among Office, Agents, Tasks, Team, Safety, and Settings kept the project, the search, the selected agent, and the Details tab, 20 of 20. e2e `agents-view.spec.ts` "0031/SC-003". |
| 0008/FR-004 (modified) | PASS | Real run, real display, `2dbfabd`: Space selected an agent and kept its item and banner; switching to the Terminal tab removed the item within 0.01 s (5 of 5); opening an agent removed its item. e2e `window-opening.spec.ts` "selecting each of 5 agents with Space on the Details tab leaves its item and shows its banner, and the Terminal tab removes the item within 2 seconds". |
| 0008/FR-010 (removed) | PASS | Real run, real display, `2dbfabd`: the jump from Agents, Tasks, Team, Safety, and Settings opened the top agent with terminal focus and the view unchanged, in 0.06 s to 0.13 s. |
| 0005/SC-005 (modified) | PASS | Real run, `512642e`: Agents view by F6, Tab, Enter; Office by F6, Shift+Tab, Enter; Enter on a desk opened the terminal; the focus shortcut returned; Agents again; Space on a row kept focus on the row and selected the agent. 0 pointer actions. The desk and the row got focus by a script call, because Tab to them takes many stops. |
| 0005/SC-006 (modified) | PASS | Real run, `512642e`: 20 round trips Agents, Office, Agents kept the project, the search, the selected agent, and the tab, 20 of 20. |
| 0005/PB-2 (changed) | PASS (automated) | e2e `agents-view.spec.ts` "0005/PB-2 as changed: the Agents view keeps every function of the agent list, and the Office view adds none that it lacks": one test per function in the Agents view and in the Office view. Not run in the real app. |
| 0027/PB-7 (changed) | PASS (automated) | e2e `board-last-view.spec.ts` "a stored view named ... opens the Office view (0027/PB-7)" and "the app opens the Agents view when the last view says so, never the board". `board.spec.ts` passes in the new window as part of the 550. Not run in the real app. |
| Hook status and worktree dependencies (Settings view, 0031/PB-2) | PASS (automated) | e2e `window-regions.spec.ts` "the Settings view holds the four sections, and showing it changes nothing" (the sections "Status from CLI hooks" and "Worktree dependencies"), `hook-status.spec.ts`, and `worktree-dependencies.spec.ts`. Not run in the real app. |

### 0031 success criteria

| Id | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | Real run, real display, `2dbfabd`: each of the 11 views reached from Office with one action, 11 of 11 with the keyboard and 11 of 11 with the pointer (two sessions, because mixing the two confused the web driver). The key path is F6, Tab to the row, Enter. e2e `window-regions.spec.ts` "0031/SC-001" for the pointer and for the keyboard. |
| SC-002 | PASS | Real run, `512642e`: 30 running agents, 20 of 20 opens from the Office view; the terminal had focus and output, Office stayed; the slowest open took 0.295 s. e2e `window-opening.spec.ts` "0031/SC-002". |
| SC-003 | PASS | Real run, `512642e`: 20 of 20 switches kept the project, the search, the selected agent, and the tab. e2e `agents-view.spec.ts` "0031/SC-003". |
| SC-004 | PASS | Real run, `512642e`: 5 items in 3 groups (Failed 1, Waiting 3, Exited 1); each of the 5 activated; the item was gone in 0.07 s to 0.08 s; the 3 running agents got terminal focus, and the failed and exited agent got the region heading (the edge case of 0031). The group order follows 0008/FR-003 as built: Failed, Waiting, Exited. |
| SC-005 | PASS | Real run, `512642e`: 20 of 20 samples; the status bar counts of agents and items equal the Agents row, the Agents view, and the Needs you view; 4 hints, all in the shortcut table; the hold state equals the Safety view. The office had 10 agents, not 12, and bells on 2 random agents changed the items for each sample. e2e `window-status-bar.spec.ts` "0031/SC-005" ran with 12 agents. |
| SC-006 | PASS | Real run, real display, `2dbfabd`: the jump from 5 middle views opened the top agent with focus within 0.15 s and kept the view, 5 of 5. Not checked in the real run: that the project choice stayed. e2e `window-opening.spec.ts` "0031/SC-006" checks the project choice. |
| SC-007 | PASS | Real run, private Xvfb, `512642e`: 5 close and restart cycles restored the view, the agent, the tab, and the project each time; the window was ready in 0.42 s to 1.44 s; the Tasks case reopened the Agents view. e2e `window-restore.spec.ts` "0031/SC-007" (5 states). |
| SC-008 | PARTIAL | Real run, real display, `2dbfabd`: the Settings tab of an agent showed 0 idle sleep fields. Not proven in the real app: the older tests of 0003, 0008, 0011, 0016, 0020, 0025, and 0027 are bun and Playwright suites, and the real run does not execute them. They pass in the whole suite at `0171bf2` (bun 995, Playwright 550). e2e `window-regions.spec.ts` "the Settings tab of an agent shows 0 idle sleep fields". |
| SC-009 | PARTIAL | Real run, `2dbfabd`: Space kept the item and the banner, 5 of 5; the Terminal tab removed the item, 5 of 5; 5 events on the Terminal tab in the focused window added 0 items and 0 banners; 5 events on the Details tab showed the banner. The events ran on the private bus with window focus held. The notification build `512642e` was not re-run for notifications. Not proven: OS notifications. The private bus has no notification daemon, so the monitor saw 0 notifications on both tabs and cannot tell the cases apart. The unfocused window case needs a window manager. This is owner step 4. e2e `window-opening.spec.ts` covers "5 attention events ... add 0 items and send 0 OS notifications" and "a window without the system focus gets the item and one OS notification". |

### 0031 preserved behavior

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | Real run, real display, `2dbfabd`: the Agents view held the rows, the project switcher, the search, and New agent. The full function list is an e2e (see 0005/PB-2 above). |
| PB-2 | PARTIAL | Real run, real display, `2dbfabd` and `512642e`: all 11 views opened; the hold worked from the Safety view; the Needs you and Agents counts were equal. Not proven in the real app: the behavior of Templates, Temps, Schedules, Notifications, and Team beyond opening them. 0031 asks for no change in behavior, which the existing module specs and e2e cover. |
| PB-3 | PASS | Real run, real display, `2dbfabd`: the Settings tab of an agent showed 0 idle sleep fields. |
| PB-4 | PASS | Real run, private Xvfb, `2dbfabd`: in a focused terminal only the focus shortcut left it, and the 7 keys reached the CLI (bytes read from a stand-in program that prints raw input). |
| PB-5 | PARTIAL | Real run, `512642e`: after the server was killed, the window showed "The office server is not running" and a Start server action with 0 regions; Start server brought the regions back in 0.6 s; the text contrast of that state is 6.55. Not proven: the "not authorized" state, because it needs a changed token while the window is open. |
| PB-6 | PASS | Real run, `512642e`: the app was closed 5 times; every agent was still waiting for input in the office list after each close. |
| PB-7 | PASS | Real run, all runs: status words (waiting for input, working) as text in desk names and in the lists; every action used in the runs was a key action. |
| PB-8 | GAP | No run observed the network for the 0031 window by itself. The 0032 run observed the network for 60 s with the same window (see 0032/PB-4), but that is not a check made for this row. |

### 0032 requirements

| Id | Verdict | Evidence |
|---|---|---|
| FR-001 | PARTIAL | Real run, `2dbfabd` and `3e84626`: 5 kinds were distinct; eyes by status including gaze (working: pupils low; waiting: forward; interrupted: half closed with pupils to the right; starting: half closed; stopped: open and faded); the art is inline SVG (22 inline `<svg>`, 0 `<img>`, 0 resource requests), so it cannot fail to load at run time. Not proven: the placeholder path, because the art is bundled as inline text in the shipped app and nothing can block it. The bun spec `character-kind.spec.ts` covers it, not a real run. The vendor likeness review is human work (owner step 3 of the 0032 list). |
| FR-002 | PASS | Real run at `0171bf2`: 7 desk kinds read by keyboard focus and by real mouse hover. CEO: "Boss, CEO, working, No team, project Beta". Lead: "lead1, lead, working, team mobile, project Alpha". Member with a project: "memA, working, member, team mobile, project Alpha". Member without a project: "memB, working, member, team plain". Temp: "tempX, temp, working, team mobile, project Alpha". Agent without a team: "loner, working, member, No team, project Alpha". Each name ends with ", last output: ...". The focus card (keyboard equals hover apart from the ticking last line) shows name and role, team, project, status, the Needs you line when there is one, and the last line; Escape hid it with keyboard focus kept; the pointer on the card kept it. Agents with no role are named "member" (owner call, see findings). The bun spec `src/shell/building/desk-text.spec.ts` covers the texts. |
| FR-003 | PASS | Real run, `2dbfabd`: 8 agents with items, 8 of 8 desks showed the dashed ring and the bell. e2e `office-building.spec.ts` "SC-003". |
| FR-004 | PASS | Real run, `2dbfabd`: Floors list rows "CEO 0 need you", "3 · billing 2 ..." from top to bottom; Enter on each row from the Settings view showed Office with the floor in view and focus on the floor's first desk, 5 of 5. The row of a floor with no desk (edge case) was not run. e2e `floors-list.spec.ts` covers a floor with no desk. |
| FR-005 | PASS | Real run, `3e84626`: 29 desks, 60 s: only bob, blink, breathe, and drift animations; at most 1.5 changes per second by keyframes; 0 animations on floors out of view; 0 minimized; the eye transition was 0 s; the sleep sign drifts only with reduce motion off. Turning reduce motion on live works. Turning it off again is not followed (see findings, row 0005/FR-009). e2e `building-motion.spec.ts` and `office-building-use.spec.ts`. |
| 0005/FR-002 (modified) | PASS | Real run at `0171bf2` and `2dbfabd`: one desk per agent of the choice (Alpha: 5 floors; Beta: 1 desk); plate line 1 holds the name and "CEO", "lead", or "temp", line 2 the status word; the selected desk had the selected mark (a shape) and `aria-current`; the last output line is not on the plate. At `0171bf2` the visible plate text is the start of the accessible name on 9 of 9 desks, so the label in name rule holds. |
| 0005/FR-003 (modified) | PASS | Real run, `3e84626`: order CEO, newest team on top, "0 · No team"; the lead office beside the rows at 1440 and above them at 360; a temp on its parent's floor; a CEO temp on the CEO floor outside the CEO office; the pin at 508 px and none at 507 px. |
| 0005/FR-007 (modified) | PASS | Real run, `3e84626` and `0171bf2`: the search "d" and "lead" and the project Alpha gave the same desks in the Office view and the same rows in the Agents view (3 of 3 equal; 23 of 23); "alb" typed key by key kept "alb" with focus in the field; "lea" typed at `0171bf2` kept "lea" with focus in the field; the no-match text and Clear search as before. |
| 0005/FR-008 (modified) | PASS | Real run, `3e84626`: keys as the spec says. The focus mark is a 2 px solid outline with contrast 13.21 to the floor and 14.23 to the desk. Up from the lead goes to the floor above. Up and Down between the lead and the first member row work, but the lead office is walked as its own row (owner question, see findings). e2e `office-building-use.spec.ts` "SC-004". |
| 0005/FR-009 (modified) | PASS | Real run, `3e84626`: reduce motion on at launch (GTK setting) and live: the body had `motion-off`, 0 animations, the sleep sign had `animation none` and an unchanged transform over 2.5 s, and 12 asleep characters had closed eyes. The reverse is open: see the PARTIAL row below. |
| Edge case: reduce motion turned on and off while the building shows | PARTIAL | Real run, `3e84626`: turning reduce motion on live works (the media query change event, body `motion-off`, 0 animations within 1.5 s). Not met: turning it off again. `matchMedia` reports reduce as false, but the platform web view sends no change event, so the body keeps `motion-off` and nothing moves until the window reloads. The switch was the setting of the private display, the same signal a real desktop gives. Owner step 5. e2e `building-motion.spec.ts` "reduced motion stops every animation, and the setting is followed live" uses an emulated setting. |

### 0032 success criteria

| Id | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | Real run, `2dbfabd`: CEO, billing (3), mobile (2), docs (1), No team with 2 desks; each lead in its lead office; members in the Agents view order on 3 of 3 teams; `TempM` on "2 · mobile" with "temp"; 10 of 10 samples equal; after a fourth team "4 · web" the floors 3, 2, and 1 kept their numbers. The samples are 10 reads of one office, not 10 offices. e2e `office-building.spec.ts` "SC-001". |
| SC-002 | PASS | Real run, `2dbfabd`: the plate showed the full words working, waiting for input, failed, asleep, stopped, starting, exited, and interrupted (8 of 8 seen across runs); 0 short forms. Not all 8 stood at one moment in one office. "A user names the status from the plates" is checked by text equality, not by a person. e2e `office-building.spec.ts` "SC-002". |
| SC-003 | PASS | Real run, `2dbfabd` and `0171bf2`: 8 items on 3 floors (the criterion asks for 5); 8 of 8 desks had the signs; the names say "needs you, ... waiting N s"; the floor headings "(2 need you)" and the Floors list numbers were equal in 20 of 20 samples. At `0171bf2` the names of `loner` and `memA` say "needs you, quiet for 5 s, waiting N s", the card of `memA` shows the same line, and the signs showed on 2 of 2. |
| SC-004 | PASS | Real run, `2dbfabd`: 30 desks; Tab landed on the first desk; Right reached each desk in order on 5 of 5 floors; Page Down moved to the floor below; 30 of 30 desks reached by keys; Home, End, Page Up, and Page Down were correct on 5 of 5 floors; Enter on a desk opened its terminal with focus; Space selected with focus kept and the selected mark; Tab after selecting went to the selected desk. 0 pointer actions. For the Up and Down, Home and End, and Enter and Space trials a script gave the desk focus first, then the real key was pressed. e2e `office-building-use.spec.ts` "SC-004". |
| SC-005 | PASS | Real run, `2dbfabd`: with Office and Agents tabs open, 14 start and stop toggles gave 21 live-region announcements for 21 status changes, none twice in a row. The live-region text was read by a mutation observer. The screen reader check on Linux is the waived residual. e2e `status-announcements.spec.ts` and `office-building-use.spec.ts` "SC-005" (20 changes, 20 announcements). |
| SC-006 | PASS | Real run, `3e84626`: 29 desks, 60 s scan: 12 to 28 animations running (follows floors in view), 0 non-character animations, per-floor delays distinct (5 of 5, and 12 of 13); 0 animations out of view; 0 when minimized; 40 pixel frames of the window over 8.5 s: mean luma change at most 0.00002 and at most 0.04 % of the pixels changed between frames, so no flash. An unnamed 800 ms animation of the first run did not appear again. |
| SC-007 | PARTIAL | Real run, `2dbfabd`: 5 kinds distinct and equal to the contact sheet; `GEMINI` in upper case gave the gemini art; 0 text and 0 `href` in the SVG. Not proven: the art blocked (it is inline SVG, see FR-001); the vendor likeness review is human work (owner step 3 of the 0032 list). e2e `office-building.spec.ts` "SC-007" covers the 5 kinds and the unchanged plate. |
| SC-008 | PASS | Real run, `3e84626`: a temp made by the CEO's own helper request sat on the CEO floor outside the CEO office with `temp`; a choice or search that hides the CEO showed "The CEO is outside the project choice or the search." and 0 "no CEO"; at 508 the floor stayed in view at scroll 300 and 600; at 507 it scrolled away; a middle region of 360 showed the lead above the members on 3 of 3 teams; 10 of 10 samples. A region of 360 needs a window of 375. |

### 0032 modified success criteria

| Id | Verdict | Evidence |
|---|---|---|
| 0005/SC-001 (modified) | PASS | Real run, `3e84626`: 12 agents in 3 teams; from the Agents view (Office row focused by a script call, Enter, Tab, Page Down twice, Right three times, Enter, 8 key presses) the terminal of d3 had focus in 1.49 s, including fixed 0.05 s pauses. e2e `office-building-timed.spec.ts` "0005/SC-001". |
| 0005/SC-002 (modified) | PASS | Real run, `3e84626` and `0171bf2`: the plate followed 50 of 50 status changes within 2 s (median 0.013 s, maximum 0.121 s); the last line in the accessible name followed 50 of 50 within 2 s (maximum 1.14 s, which includes the 1 s tick of the CLI). At `0171bf2` the last line in the name followed 20 of 20 within 2 s (maximum 0.78 s) and in the focus card 15 of 15 (maximum 0.42 s). e2e `office-building-timed.spec.ts` "0005/SC-002". |
| 0005/SC-003 (modified) | PASS | Real run, `3e84626`: 30 agents with quiet CLIs; status and last line were equal in the Office name and the Agents row in 50 of 50 samples. With CLIs that print every second, two reads cannot match (13 of 50), so the run used quiet CLIs. e2e `office-building-timed.spec.ts` "0005/SC-003". |
| 0005/SC-004 (modified) | PASS | Real run, `2dbfabd`: 100 agents in 10 teams (create 17 s, start 20 s with stand-in CLIs); after Enter on the Office row 100 desks showed in 0.024 s on 11 floors; the desk `t7m5` was reached by Tab, Page Down, and Right, and Enter opened its terminal with focus in 2.76 s. The window is 1440 by 900. The run used the keys route, because typing the name in the search was broken at that build (fixed in `3e84626`). Machine load stayed under 14. e2e `office-building-timed.spec.ts` "0005/SC-004". |
| 0005/SC-007 (modified) | PASS | Real run, `2dbfabd`: reduce motion on (GTK setting), 12 agents changing status (working, waiting for input, exited, failed, stopped): 0 running animations in 20 scans, 0 characters with an animation, 12 of 12 characters with the eyes of their status. e2e `office-building-timed.spec.ts` "12 agents change status and nothing moves, and each character keeps the eyes of its status". |

### 0032 preserved behavior

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | Real run, real X mouse events, `3e84626`: hover showed the card, click opened the agent with terminal focus, and a drag of 200 px changed no layout and opened no dialog or tab. |
| PB-2 | PASS | Real run, `3e84626`, with a stand-in `claude` that posts the CLI's hook reports (not a real `claude`): a permission request gave the plate "waiting for input" and the Agents row "asks permission"; a pre-compact report gave the plate "working" and the row "compacting"; the plate never shows the two words; the Details tab shows the plain status. The CLI side stays with the owner (owner step 4 of the 0032 list). |
| PB-3 | PASS | Real run, `2dbfabd`: the plate and the name followed the status and the last line with no user action, 49 of 49. |
| PB-4 | PASS | Real run, `3e84626`: 60 s with 35 status changes; TCP only to 127.0.0.1 (app, web view, server); no non-local connection; a system call trace of the web process showed 0 `connect()` calls and 0 opens for write in the data folder; the 30 changed files (the office database and output logs) were written by the server. |
| PB-5 | PASS | Real run, real X mouse events, `3e84626`: a drag of a desk left positions and order unchanged; desks are buttons only. |

### 0032 assumption settled by measurement

| Id | Verdict | Evidence |
|---|---|---|
| A12 (CEO floor pin height) | PASS (automated) | `layout-measure.spec.ts` "member column, fixed part, two columns, the regions, and the CEO floor": the CEO floor measures 254 px against 249 px in the brief; the pin is 508 px. The move from 500 px is Deviation 1 in the 0032 spec. Rows 0005/FR-003 and SC-008 ran at 508 and 507 in the real run. |

### 0033 requirements

| Id | Verdict | Evidence |
|---|---|---|
| FR-001 | PASS | Real run, private Xvfb, `2dbfabd`: F6 forward went to navigation, middle, agent, status; Shift+F6 backward went to agent, middle, navigation, status; the region order in the DOM is navigation, middle, agent, status. The view tabs and the header are inside the middle region. Re-run at `0171bf2` with the same order. e2e `window-accessibility.spec.ts` "SC-001". |
| FR-002 | PASS | Real run, private Xvfb: origin restore 10 of 10 (`512642e`, no search). At `0171bf2`: with the origin desk shown (search "Mia") focus landed on her desk; with the origin desk hidden (search "Zed" and "Nox", the desk list checked in the DOM) focus landed on the heading "Office building" with no later focus move; with the Agents row hidden it landed on the Agents heading; with the lead desk as origin it stayed on the lead. e2e `window-accessibility.spec.ts` "SC-002: the focus shortcut returns to the origin in 10 of 10 trials". |
| FR-003 | PASS | Real run, real display, `2dbfabd`: Left and Right moved between the view tabs and between the agent tabs; a close control is its own tab stop; Escape in the drawer closed it and moved focus to the "Navigation" button; the icon label hid on Escape. |
| FR-004 | PASS | Real run, real display, `2dbfabd`, window set through the WebDriver window rectangle: 1440 and 1300 showed three regions with a labelled navigation; 1299 and 960 showed the icon navigation of 80 px with counts as text and accessible names; 959 and 360 showed one region with the navigation as a drawer reached by keyboard, and Back and the focus shortcut returned to the middle region. e2e `window-accessibility.spec.ts` "SC-004" and `layout-measure.spec.ts`. |
| FR-005 | PASS | Real run, real display, `2dbfabd`: widths 1440 down to 360 showed 0 sideways scroll, 0 clipped text, and 0 text under 12 px in all 11 views and in the agent tabs; desk columns 4, 4, 4, 2, 6, and 1 (at 959 the one region is wide, so 6 columns). A real 200% zoom is owner step 2. |
| FR-006 | PASS | Real run, private Xvfb, `512642e`: 40 key presses moved the region from 360 to 774 px with `aria-valuenow` and "N pixels"; a real X mouse drag of 80 px widened the region by 79 px; both regions stay at least 360 px. e2e `window-accessibility.spec.ts` "SC-007". |
| FR-007 | PARTIAL | Real run, `512642e`: with no system setting the window showed `data-theme=dark` and `prefers-color-scheme` dark; the light tokens and the whole text measure fine under `data-theme=light` (set by a script). Not proven: following the real system setting (light at launch, live change). The private session has no theme source (no portal, and the GTK settings do not move `prefers-color-scheme`). This is owner step 1. e2e `window-theme.spec.ts` and bun `system-theme.spec.ts` cover both themes, the media change, and the Tauri theme event. |
| FR-008 | PARTIAL | Real run, `512642e`: in dark and light, the navigation link, view tab, close control, select, search, desk, floors button, short item, agent tab, separator, and a second agent tab all showed a 2 px outline with contrast 13.9 to 17 against the surface, offset 2 px. Stop agent button (fixed in `48596bb`, see finding 5): the red button now has an inner ring in its ink colour inside the outer ring. By calculation from the tokens, in dark and light, the outer ring has 14.76 and 15.35 against the page ground, the inner ring has 7.60 and 7.90 against the red fill, and the two rings have 14.68 and 17.04 between them; `contrast.spec.ts` holds these pairs. This was not re-measured in the real app. Not reached: the banner Dismiss button (the selector found none), so the row stays PARTIAL. |

### 0033 success criteria

| Id | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | Real run, private Xvfb: 3 of 3 regions each way from a fresh blur with 0 pointer actions; re-run at `0171bf2`: F6 forward navigation, middle, agent, status; Shift+F6 backward agent, middle, navigation, status. |
| SC-002 | PASS | Real run, private Xvfb: 10 of 10 origins (4 desks, 3 rows, 3 short items; `512642e`); 3 of 3 fallbacks at `0171bf2`: desk hidden by the search goes to the heading; row hidden goes to the Agents heading; opened by the shortcut with the desk hidden (search "Nox") goes to the heading; opened by the shortcut with the desk shown goes to its own desk. The 10 origin trials were not repeated at `0171bf2`. The fix of that build removed code that they do not touch, but they ran on the earlier build. |
| SC-003 | PASS | Real run, private Xvfb, `2dbfabd`: F6 `1b5b31377e`, Shift+F6 `1b5b31373b327e`, Up `1b5b41`, Down `1b5b42`, Right `1b5b43`, Left `1b5b44`, Escape `1b` reached the CLI as those bytes (read from a stand-in program that prints raw input), and the window did not change each time. e2e `window-accessibility.spec.ts` "SC-003". |
| SC-004 | PARTIAL | Real run, real display, `2dbfabd`: widths 1440, 1300, 1299, 960, 959, and 360 passed; at a device pixel ratio of 2 the widths 720, 650, 480, and 360 passed. Not proven: 1440 by 900 at a real 200% zoom. The virtual display is 1600 by 1000, a scale of 2 makes the window 1276 CSS px at most, and the zoom key does nothing under the web driver. Owner step 2. |
| SC-005 | PARTIAL | Real run, `512642e`: rendered text of all 11 views in both themes had 0 elements under 4.5 (3 for large text); lowest ratio 5.10 (dark) and 4.87 (light); focus marks measured (FR-008). Not run in this pass: plate signs measured 9.62 and 11.5 in dark only; the light plate signs and the terminal colours in both themes come from the earlier real-display run (see "Light terminal values"). The 34 design pairs are covered by the bun `contrast.spec.ts`. |
| SC-006 | OWNER-HANDS-ON | Earlier probes on the real display, build before `512642e`: no live change within 6 s (the desktop colour scheme, the GTK theme setting, and the GTK settings file were each tried and restored). Build `512642e` follows the Tauri theme event when the media query stays silent. A live desktop change cannot be made in a private session, so the 2 s check needs the owner's desktop (owner step 1). e2e `window-accessibility.spec.ts` "SC-006" and `window-theme.spec.ts` prove the 2 s switch with an emulated setting and with the emulated Tauri event. |
| SC-007 | PARTIAL | Real run, private Xvfb, `512642e`: arrow keys 10 of 10; pointer 6 of 10 drags moved in the asked direction (the first moved 79 of 80 px). Not proven: a clean 10 of 10 with the pointer. The mouse mapping of the virtual display drifts (pointer units are 0.96 of client px), so the 10 drags did not all land. The product path works with real mouse events. e2e `window-accessibility.spec.ts` "SC-007" passes 10 of 10 drags and 10 of 10 key presses. |
| SC-008 | PARTIAL | Real run, real display, `2dbfabd` and `512642e`: the DOM landmarks are NAV "Navigation", MAIN, ASIDE "Agent", and FOOTER. Not proven: the accessibility tree under the private bus shows only the application, the frame, and fillers (4 nodes), because the web content is not exposed without the desktop accessibility stack. A screen reader on the real desktop is an owner step (owner step 5). e2e `window-accessibility.spec.ts` "SC-008" lists the landmarks in the browser accessibility tree. |

### 0033 preserved behavior

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | Real run, private Xvfb, `2dbfabd`: the 7 keys of SC-003 reached the CLI unchanged. |
| PB-2 | PARTIAL | Real run, real display, `2dbfabd`: the shortcuts F1 to F11 acted as before. Not proven: a user-changed focus shortcut was not tried. |
| PB-3 | PARTIAL | Real run, real display, `2dbfabd`: the Tasks view at every width had 0 sideways scroll. Not proven: the board content at 360 px beyond the layout. |
| PB-4 | PASS | Real run, `512642e`, with the GTK setting that turns animations off in the private configuration: `prefers-reduced-motion` matched, the body had the class `motion-off`, and 0 animations ran (8 ran without the setting). |
| PB-5 | PASS | Real run, real display and private Xvfb: every action used was a key action, and statuses showed as text. |

### 0033 assumptions settled by measurement

| Id | Verdict | Evidence |
|---|---|---|
| A1 (breakpoints 1300, 960, 360) | PASS (automated) | `layout-measure.spec.ts`: the measured numbers in the table "Measured values" (three regions 1296, icons 940) agree with the constants `WIDE` 1300, `NARROW` 960, and `MIN_REGION` 360. The widths of FR-004 ran in the real app (rows FR-004 and SC-004). |
| A4 (terminal palettes) | PARTIAL | Automated: `contrast.spec.ts` measures all 16 ANSI colours of both palettes against the terminal background and the selection (lowest 4.99 dark, 4.52 light). Real run, real display: the colour values of the light terminal are in "Light terminal values". Not proven: the owner has not seen the light terminal. The screenshot is owner step 3. |

## Light terminal values

Real display, launch with the system light setting, build `2dbfabd`. Background `#fbfbfa`, default foreground `rgb(28,28,28)` (ratio 16.46). ANSI 0 to 15: `28,28,28`; `180,35,24`; `25,107,45`; `122,92,0`; `29,95,209`; `155,44,155`; `10,101,112`; `92,92,92`; `95,95,95`; `173,43,29`; `26,112,48`; `138,83,0`; `38,92,192`; `162,48,154`; `11,107,119`; `61,61,61`. The ratios on the background run from 5.62 (blue) to 16.46. A 24-bit `rgb(250,250,250)` printed as `rgb(105,105,105)` (corrected by the minimum contrast), and `rgb(60,60,60)` stayed. Dark terminal: background `rgb(17,17,17)`, foreground `rgb(243,244,246)`, ratios 6.8 to 18.88. The values match plan decision D20. A screenshot of the light terminal was not taken. A run on the real display captured an unrelated window, and that capture was deleted.

## Findings and deviations

1. **The Office view search took focus on every change (fixed in `3e84626`).** Typing in the search lost the field after the first key (the value stayed "a"). After the fix, "alb" typed key by key at 0, 0.15, and 0.4 s kept "alb" and focus in the field. Re-checked at `0171bf2` with "lea". The rows 0005/FR-007 and 0031/FR-004 passed on the re-run.
2. **The live system theme change did not reach the page under the automation harness (fixed in `512642e`).** `prefers-color-scheme` followed the system at launch but did not fire on a live change within 6 s. The build now also listens to the Tauri theme-changed event. The live 2 s check stays OWNER-HANDS-ON (0033/SC-006).
3. **The desk accessible name and the focus card lacked the role and the project (fixed in `0171bf2`).** They now carry role, team ("team x" or "No team"), and project, for the CEO, a lead, a member with and without a project, a temp, and agents with no team. Re-run at `0171bf2` by keyboard focus and by real mouse hover.
4. **Live reduce motion turned off again is not followed in the real app (open defect, not fixed; PARTIAL row "reduce motion turned on and off").** Behaviour: with the Office view open, turning the system animation setting on works (the body gets `motion-off` and the animations stop). Turning it off again is not followed: `matchMedia("(prefers-reduced-motion: reduce)").matches` reports false, but the body keeps `motion-off` and nothing moves until the window reloads. Cause: the platform web view (WebKitGTK) sends no `change` event for the media query when the GTK animation setting is switched off again, and `followMotionSettings` in `src/shell/building/motion.ts` re-reads the query only on that event and on `visibilitychange`. Not fixed here: a fix such as a re-read on window focus cannot be proven without the real desktop, and the owner decides the approach (a re-read on focus or on a timer, or a window event). It can become a card.
5. **The Stop agent button focus ring had low contrast against the button's own red fill (fixed in `48596bb`).** The ring measured 1.67 (dark) and 2.63 (light) against the fill and 13.9 and 14.3 against the surrounding surface, because it sat 2 px outside the button. The red button now has an inner ring in `--bad-ink` (`src/shared/ui/button.svelte`) and the outer ring touches the surface only. The pairs are in `contrast.spec.ts`. The real-app re-measure is not done.
6. **The lead office as its own Up and Down row.** The spec says Up and Down move to the desk above or below and, at the edge of a floor, to the nearest desk of the floor above or below. It does not say how the lead office beside the member rows is walked. The build treats the lead office as its own row: Down from the lead goes to the first member, Up from the first member goes to the lead, and Up from the lead leaves the floor. In the wide layout the first member row is 33 px higher than the lead desk, so "below" does not match the eye. At 360 px, with the lead above, the order is right. The owner decides: keep the row model, or put the lead beside the first member row (Left and Right only).
7. **The floors are drawn as plain bordered boxes next to the design scene.** The design page draws offices with walls, windows, plants, and orange characters. The app draws a bordered box per floor with a small office box. The characters of the app match the design contact sheet. This is an owner design note.
8. **Agents with no role are named "member".** An agent whose role is empty gets the word "member" in its desk name and focus card ("loner, working, member, No team"). 0032/FR-002 asks for the agent's role, and a no-role agent has none. The owner decides whether "no role" is the intended word.
9. **A pointer drag of the separator did not move under the WebDriver pointer actions (withdrawn).** The `aria-valuenow` stayed 500 in 10 of 10 drags. Real X mouse events moved it (80 px gave 79 px). The WebDriver pointer actions did not reach the element, so this is not a product defect.
10. **Deviation of 0032: the CEO floor pin height is 508 px, not 500 px.** Recorded as Deviation 1 in the 0032 spec. See "Measured values".
11. **A board card assignee is not a route to open an agent (withdrawn).** 0031/FR-004 lists the routes, and a card assignee is not one.
12. **The first run of the attention rule counted a notification as a failure.** When window focus dropped during an event, an agent on a Terminal tab got an item and a notification. That is the rule for an unfocused window. The private bus run with focus held showed 0 items and 0 notifications.
13. **Observations.** A 360 px window gives a 346 px middle region, and 375 px gives 360 px. The focus card of a desk can overlap the next desk row without being clipped. The automation driver resets connections now and then, and the helper retries (the count is in each run log).

## Owner hands-on rows

These checks need the owner's real desktop. None of them is a pass.

1. **Live theme switch within 2 s (0033/SC-006, FR-007).** Run the app. Change the desktop colour scheme from dark to light, time until the window turns light (it needs under 2 s), then change it back. Build `512642e` listens to the Tauri theme event. The earlier build did not change until restart.
2. **Real 200% zoom (0033/SC-004, FR-005).** Use a 200% display scale, or the zoom key in a window at 1440 by 900. Check one region at a time, Back, and no sideways scroll.
3. **Light terminal screenshot (0033/A4).** Set the system light theme, open an agent that prints the 16 ANSI colours, and take a screenshot. The owner reads it. In the same pass, read the character art against the art checklist for vendor likeness (0032/SC-007, FR-001), and judge the building scene against the design (finding 7) and the Up and Down walk of the lead office (finding 6).
4. **Real OS notification with an unfocused window (0031/SC-009).** Open an agent on the Terminal tab, focus another window, ring the bell of the agent, and confirm one OS notification and one Needs you item.
5. **Real screen reader (0033/SC-008, 0032/SC-005).** Read the landmarks Navigation, the main region, and Agent, then the floors, the desks, and each status change once. This stays with the Linux residual below.
6. **A real `claude` agent that asks permission and compacts (0032/PB-2).** Start a real `claude` agent in the app, trigger a permission prompt and `/compact`, and read "asks permission" and "compacting" in the Agents view row and in the Office desk name. The run used a stand-in that posts the CLI's hook reports.
7. **Real reduce motion toggle (finding 4).** Turn the system setting on and off while the Office view shows, and see whether the characters move again.

## Residuals and waived rows

| Row | Verdict | Reason |
|---|---|---|
| Linux screen reader (spec A13 of 0027): residual | WAIVED | The platform web view sends no screen reader event for live-region text. The live-region text was read from the page in the real run and in e2e. A person who uses a screen reader on Linux may not hear the announcements. The owner decision of 2026-11-28 waived the check. It is not a pass. |
| macOS and Windows hand rows | WAIVED | Waived by the owner decision of 2026-11-28. The code of this work is OS-neutral in the webview, the Rust change is OS-neutral, and CI runs the automated tests on all three systems. |

Not in the real run: the placeholder character with blocked art (the art is inline in the shipped app; covered by the bun spec), the "not authorized" state with a changed token, and the sweep text of the status bar. Each is named on its row above.
