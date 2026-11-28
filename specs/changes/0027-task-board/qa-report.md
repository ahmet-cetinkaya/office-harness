# 0027 and 0028 QA report

This report covers 0027 (task board) and 0028 (safe board changes). The two changes release together.

## Summary

- **Date:** 2026-11-29.
- **Build under test:** branch `feat/0027-p2-desktop`, head `5909a6f`, on Linux. The real-app run used a debug build of the desktop app and of the office server from that head.
- **After the fixes:** `bun test src` 574 passed, svelte-check, eslint, and prettier clean, Playwright whole suite 362 passed, `board.spec.ts` 14 of 14 and 140 of 140 with `--repeat-each=10`, at `ca7f459`. After the timer fix the real-app lost-server row was repeated on the debug build (5 of 5 trials, below).
- **After the verification fixes:** the readiness verification of `e2c0a04` found six more defects (finding 9). They are fixed in the commits up to `3e55a62`. At that head: `bun test src` 577 passed, svelte-check 0 errors and 0 warnings, eslint and prettier clean, Playwright whole suite 367 passed, `board.spec.ts` 19 of 19 and 190 of 190 with `--repeat-each=10`. After these fixes the real-app lost-server row, the 10 keyboard moves and the history check were rerun on a rebuilt debug app at `3e55a62` (evidence parts c-01, c-02, c-05): 5 of 5 hung-server trials returned the card at 1.502 s to 1.511 s, the only live element that held the refusal text was the status live region (no alert element appeared), the text reads "The background server is not reachable: it did not answer in time.", and the card was in To do on the server after the restart. The other real-app rows keep the build of their run.
- **Overall status:** every requirement that a Linux run can prove has a PASS, PARTIAL, or GAP row below. The real run found two defects, both fixed, and the later verification found six more, also fixed. This list is not claimed to be complete: a reader who finds a defect adds it to finding 9. Two other findings stay open: (fixed) the revert and the notice came at 2.00 s, not before it (0028/SC-001; real app now 1.50 s); (fixed) the empty board had no text of its own (0027/FR-002); (open) the pointer drop could not be driven in the real web view; (open) the 360 px check could not run in the real window. Each is in the table and in the findings list.
- **Not run by decision or by nature:** the cold machine start with 200 cards (0027/SC-005, by hand, PENDING owner: it needs a hand run or a recorded owner waiver, and it is not a PASS), the screen reader check on Linux (residual, WAIVED), and the macOS and Windows hand rows (WAIVED by the owner).

### Verdict words

| Verdict | Meaning |
|---|---|
| PASS | The check ran and met the criterion. The evidence column names where. |
| PARTIAL | Part of the criterion was proven. The evidence column names the part that was not. |
| GAP | No check proved the criterion, and the reason is stated. |
| WAIVED | The owner decided not to run it. It is not a pass. |
| NOT RUN | No check ran for this row in this report. |

Evidence names: "real run" is the real-app run on Linux (a real server, the real desktop app, keyboard input through the WebDriver key actions, and a second client on the real server socket). "host test" is `src/apps/office-harnessd/tests/board.rs`. "e2e" is `src/apps/desktop/e2e/board.spec.ts` on the mock core in a browser.

## Commands and results

| Command | Scope | Result |
|---|---|---|
| `bun test src` | `src/apps/desktop`, run again for this report at `5909a6f` | PASS: 571 passed, 0 failed |
| `bun test src`, svelte-check, eslint, prettier | `src/apps/desktop`, after the verification fixes, at `3e55a62` | PASS: 577 passed, 0 failed; svelte-check 0 errors and 0 warnings; eslint and prettier clean |
| Playwright, whole suite and `board.spec.ts` | after the verification fixes, at `3e55a62` | PASS: 367 passed; `board.spec.ts` 19 of 19, and 190 of 190 with `--repeat-each=10` |
| `cargo test -p office-harnessd --test board` | host tests, run again for this report at `5909a6f` | PASS: 10 passed, 0 failed |
| `svelte-check`, `eslint` | `src/apps/desktop`, from the gate run before this report | clean (not run again here) |
| `cargo test` for the workspace | from the phase 1 gate run | PASS (not run again here) |
| Playwright, whole suite | from the gate run at `5909a6f` | PASS: 362 passed (not run again here) |
| Playwright, `board.spec.ts` | from the gate run at `5909a6f` | PASS: 14 of 14, and 10 repeats with no failure (not run again here) |
| `bun run tauri build --debug --no-bundle` | desktop app and server at `5909a6f`, toolchain 1.100.0 | PASS: built |

## Real-app run on Linux

The texts below are the texts of the build under test (`5909a6f`, and `b9b6ec0` for the timer). Two of them changed later and the real app was rerun for the hung-server row only (see the summary): the reasons now read "The background server is not reachable: it did not answer in time." and "The background server is not reachable." (finding 9, D-6), and the live region is now the only spoken channel of a refusal (D-2).

**Setup.** One clean office data folder per run. The app started the server with its own Start server button. The keyboard input was real key events (Tab, Enter, Escape, Alt+Left, Alt+Right, typed text) sent through the WebDriver key actions. The second client was a socket client with the office token on the real server socket. Each run read the page text and the live region text from the page. A WebKit screenshot through the driver can hang, so no screenshot is part of the evidence.

**Evidence folder.** The folder `b-0027-board/` outside the repository holds the raw captures (one JSON file per row, a step log, and a short summary). This report quotes the numbers.

### Rows that the real run covered

| Row | What was run | Result |
|---|---|---|
| Make, read, move | With Tab and Enter only: opened the board from the panel (4 Tab presses and Enter), made a card with a title and a note, opened its details, closed them with Escape (focus returned to the card), and moved it with Alt+Right through To do, Doing, Blocked, Done, then back with Alt+Left. | The card was at the last place each time and kept focus. The live region said "Fix the login test, moved to Doing, 1 of 1" and the same for the other columns, 0.02 s to 0.10 s after the key. A move past the last or first column changed nothing and said "is already in the last column" or "first column". |
| Open from the scene | Switched to the scene, tabbed to Task board, pressed Enter. | The board opened with 4 columns, each with count 0 and "No cards." |
| Last view | Opened the board, closed the app, opened it again. | The panel opened, not the board (0027/PB-7). |
| 200 cards | Made 200 cards over the socket: 50 per column, titles of 200 characters, notes of 8,192 characters with line feeds and tabs. | All 200 were kept. `board.list` answered in about 1 ms with 61 KB. |
| Open time | Enter on Task board with the 200 cards loaded; and Start server pressed to 200 cards shown after a server restart. | 0.014 s to 0.022 s for the view; 0.55 s from the press of Start server to 200 cards in the app, the server start included. The 3 s limit holds with a wide margin. The Loading text did not show long enough to be seen. |
| 20 moves, app to client | 20 Alt+Arrow moves in the app. | The socket client got each `board.card_changed` event 0.021 s to 0.031 s after the key. |
| 20 moves, client to app | 20 moves by the socket client. | The app showed 20 of 20 in the new column 0.022 s to 0.027 s after the send. |
| Five server restarts | SIGTERM, SIGKILL, SIGTERM, SIGKILL, SIGTERM, each followed by Start server in the app. | A hash of every field of all 200 cards (notes included) in board order was equal to the hash before, 5 of 5. The app showed 200 cards with the same column counts each time. |
| Text rules and cap | 6 refused creates over the socket: empty title, 201 characters, 200 characters with a control character, only zero-width characters, a note of 8,193 characters, a note with an escape character. A 201st card over the socket and in the app form. | 6 of 6 refused with the field and the rule named, 0 cards added. The cap text in both is "the board already has 200 cards, the card cap". The form kept the typed text. |
| No token | 3 clients without the token (wrong proof, a request before the handshake, a proof from another token). | 3 of 3 got no card; the server closed each connection. |
| Owner-only files | Mode of every file in the office data folder. | The database, its journal files, the token, `server.json`, and the log are `0600`. The marker file for the login start is `0644` and holds no data. |
| Same card, two clients | 20 trials. The server was stopped, both clients sent a move of one card to a different column (the app first in 10 trials, the client first in 10), then the server continued. | 20 of 20: the card was in exactly 1 column, the same in the app and on the server, 0 cards lost or doubled. In 8 trials the client got `Conflict`; in 12 trials the app showed "the card changed in another window" and announced it. Never both, never neither. The real arrival order did not always follow the send order (the app request came first in 3 of 10 "app first" trials), so both orders happened. |
| Second window is silent | 5 moves by the socket client while the app showed the board. | The live region and the alerts of the app did not change: 0 announcements. |
| Ten keyboard moves | 10 Alt+Arrow moves of one card. | 10 of 10 had live region text; the longest delay was 0.234 s. |
| Repeat save | 5 trials: a new card saved while the server was stopped; after 2.04 s the form said "The card was not saved. The office did not answer within 2 seconds. The card may have been saved. Save again to check: a repeated save keeps one card." The server continued and kept the card; the same form was saved again. | The form kept the typed text. The board held 1 card with that title in 5 of 5 trials, on the server and in the app. No card showed in the app before an answer. |
| Alt+Left, Alt+Right | History of the page set to 3 entries; Alt+Left and Alt+Right on a focused card. | The page did not go back: the location and the board stayed. A control (Alt+Left with focus outside the card) did not go back either, so the driver key events do not trigger history navigation at all. This run does not prove that the web view blocks the key; the handler calls `preventDefault`, and e2e covers the keys. See finding 5. |
| No side effects | `needs_you.list` and `agent.list` before and after the board work. | 0 items before and after; the run had no agents. |

### The lost-server row (0028/SC-001, FR-002, FR-004)

The office server was stopped with a move in flight, in two ways, 5 trials in all. In both ways the server never kept the move: after the server started again, the card was in To do on the server in 5 of 5 trials.

**Server hung, then killed (trials 1 to 3 of the first run, and 5 more trials with page timing in a second run).** The server process was stopped (not answering) and the card was moved with Alt+Right. The card showed in Doing at once.
- Before the timer fix: at 2.00 s (2.002 s to 2.012 s in the timed run, 5 of 5) the card was back in To do and the board showed the notice "The board did not keep a change. Not confirmed: Hung may not have moved. The office did not answer within 2 seconds." In the same instant the live region took the same text.
- The server was then killed. About 1 s later the app showed "Connecting", then the 0001 view "The office server is not running" with the Start server button. The live region kept the notice text during that view. The board notice is outside the board view, so it did not go away.
- After Start server, the board came back with the card in To do, the notice still shown with its Dismiss button, and the live region holding the same text.

**Server killed 1 s after the move (trials 4 and 5).** The card showed in Doing; at 1.2 s the app showed "Connecting", then the 0001 not-reachable view. The live region took "Not confirmed: Fix the login test may not have moved. The office server is not connected." at 1.2 s. After Start server, the board showed with the card back in To do and the notice with this reason. No change was lost without a word.

What the person sees and hears: the 0001 view while the server is away, the notice and the live region text for the move, and the card in the column that the office keeps once the server is back. The one limit is that the 0001 view replaces the board when the connection drops, so in that case the card back in To do shows only after Start server; the text of the reason is there the whole time.

## Success criteria

### 0027

| SC | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | After the fix at `ca7f459`: e2e `the board opens from the panel and from the scene with four empty columns and no count while it loads` now also proves that the text "The board has no cards yet." is absent while the board loads, shows once it is loaded and empty, and goes away when the first card exists; the bun spec `empty board` covers the rule. The real app was not rerun after this fix. Earlier real run: with Tab and Enter, the board opened from the panel (1 Enter) and from the scene (1 Enter) with 4 columns, each with count 0, "No cards.", and the New card button. e2e `the board opens from the panel and from the scene with four empty columns and no count while it loads` proves 0 counts while it loads; the real run could not see the Loading text because the load takes under 0.1 s. The empty text was missing in that run (finding 2, fixed). |
| SC-002 | PARTIAL | After the verification fixes: e2e `a pointer drop moves five cards, and a drop on the card's own column says that it is already there` proves that a drop on the card's own column sends no move and says "One is already in Doing" in the live region and as text in the window, and that the next change clears the text; e2e `a card made from a column starts in that column` proves the per-column add control. Both ran on the mock core, not in the real app. Real run: with the keyboard alone, a card was made, its details opened and closed, and it moved through all 4 columns at the last place each time, with 0 pointer actions; a move past the last or first column changed 0 cards and said so. The pointer drop of 5 of 5 cards ran only in e2e on the mock core; in the real web view the WebDriver pointer actions did not drive a drag (finding 4). GAP for the real drop. |
| SC-003 | PASS | Real run: 10 of 10 keyboard moves had the live region text "title, moved to Column, n of m", longest delay 0.234 s; 5 moves by a second client gave 0 announcements. e2e `the live region says each of 10 moves and 3 refusals`. The residual of the Linux screen reader is stated below; the platform web view sends no screen reader event for live-region text (A13), so the text was read from the page. |
| SC-004 | PASS | Real run: 200 cards (50 per column, titles of 200 characters, notes of 8,192) shown in 0.014 s to 0.022 s after Enter, 0.55 s after Start server; 20 of 20 moves of the app reached the second client in at most 0.031 s, and 20 of 20 moves of the client showed in the app in at most 0.027 s. |
| SC-005 | PARTIAL, cold start PENDING owner | Real run: 5 of 5 server restarts (3 with SIGTERM, 2 with SIGKILL) kept all fields, columns, and places of 200 cards (hash equal). Host test `five_server_restarts_keep_every_field_and_the_order_of_200_cards` passed. The machine restart is a hand row and was not run: GAP. The owner waiver list does not name it, so it stays a GAP until someone runs it by hand or the owner records a waiver; it is not a PASS. |
| SC-006 | PASS | Real run: the 6 refusals (0 characters, 201, a control character, only zero-width, a note of 8,193, an escape character) 6 of 6 with the field and the rule and 0 cards added; titles of 200 characters and notes of 8,192 characters with line feeds and tabs were kept and read back unchanged. e2e `refused titles and notes keep the typed text ... markup and bidi text stay inert` proves the inert display. |
| SC-007 | PASS | Real run, in the app form and over the socket: the 201st card was refused with "the board already has 200 cards, the card cap", 0 cards added. Host test `the_201st_card_is_refused_with_the_cap`. |
| SC-008 | PASS | After the verification fixes: e2e `making and moving 10 cards sends no terminal input, no task change and nothing to Needs you or notifications` makes and moves 10 cards on the mock core and checks every request that the page sent: 20 or more requests, all of them `board.*`, so 0 terminal inputs, 0 task changes, and 0 Needs you or notification requests. e2e `the board is axe clean and has no sideways scroll at 360 px and at 200% zoom` now uses a 200-character unbroken title and also measures the New card form and the details dialog at 360 px (it found the dialog title overflow, fixed in `ec0adcd`). Both ran in a browser on the mock core. Real run: 0 Needs you items and 0 agents before and after the board work (the run had no agent, so no terminal input or task text could be read there); 3 of 3 clients without the token got no card. Host test `an_agent_connection_is_refused_the_board_and_the_refusal_is_recorded` (an agent connection on a real socket, host test, not the app). The tests of 0003, 0008, and 0025 pass unchanged in the whole e2e suite (362, from the gate run). The 360 px check did not run in the real window: the window rect call returned 1100 x 720 and ignored 360 x 800. e2e `the board is axe clean and has no sideways scroll at 360 px and at 200% zoom` covers it in a browser. |

### 0028

| SC | Verdict | Evidence |
|---|---|---|
| SC-001 | PASS | The reason text now says that the server is not reachable: bun specs `a lost connection is worded as a server that is not reachable` and `no answer in time says the same, with the reason that it was slow`, and e2e `a move refused because the connection is lost says that the background server is not reachable` and the no-answer rows below, which expect "The background server is not reachable: it did not answer in time." (no answer) and "The background server is not reachable." (disconnected). The real app was not rerun after the wording change. After the fix at `b9b6ec0` the timer is 1.5 s. The bun spec `board service not-confirmed timer` (fake timers) proves that the not-confirmed result comes at 1.5 s, and e2e `a move shows at once and a lost answer returns it ...` proves the card is back in under 2000 ms on the mock core. The real-app lost-server row was rerun after the fix (debug build): in 5 of 5 trials with the server hung, the card was back in To do at 1.502 s to 1.511 s, the notice showed at 1.501 s to 1.502 s, the live region took the same text in the same instant, and the card was in To do on the server after it restarted. The row was PARTIAL only because the reason text did not use the word of the criterion; the wording is fixed (the 2.002 s to 2.012 s below is from the run before the timer fix). Earlier real run: 5 of 5 moves with the server not answering or killed ended with the card in its old column on the server, and a text that gave the reason. With the server hung, the card was back in To do and the notice showed at 2.00 s (2.002 s to 2.012 s in 5 of 5), which is the timer itself, not before it; the criterion says within 2 seconds (finding 1). Before the wording fix the reason text for a hung server was "The office did not answer within 2 seconds" and for a killed server "The office server is not connected"; neither said "not reachable", which is the word of the criterion, so the row was PARTIAL. After the server started again, the board held 0 of those moves, 5 of 5. e2e `5 moves while the office does not answer return within 2 seconds with the reason`. |
| SC-002 | PASS | Real run: 20 of 20 trials with the app and a socket client ended with the card in exactly 1 column, the same in both, within 1.5 s of the server continuing; exactly 1 of the two clients was told that the card changed (the client in 8, the app notice in 12); 0 cards lost or doubled. Host test `two_connections_moving_one_card_at_once_keep_one_move_and_refuse_the_other` (20 trials in the test). The "same moment" was made by stopping the server while both requests arrived. |
| SC-003 | PASS | Real run: 5 of 5 trials, the board held 1 card with the title after the same form was saved again (details in the table above). Host test `a_repeated_create_with_one_key_keeps_one_card`. |
| SC-004 | PARTIAL | After the verification fixes, e2e `a refused move, a not confirmed move and a refused new card are each spoken by one live element` proves that each of the three texts sits in exactly one live element (the visible notice and the form error are plain text), and e2e `a refusal with the same text as the one before is spoken again` proves that a repeated refusal is a new node; both on the mock core. Since D-7, e2e `a refused, a not confirmed and a kept new card are each spoken by one live region that a screen reader reaches` reads the accessibility tree with the form open and finds exactly one live region holding the text for a blank title, a save that gets no answer and a kept save (mock core; 0028/FR-006 and 0027/FR-010 for a new card). Real run: a rule refusal (the cap) and a conflict put the card back, kept the typed text in the form for the rule refusal, and changed 0 other cards; the live region held the conflict text once. The third refusal, a store that fails, ran only as host test `a_store_failure_answers_internal_raises_storage_error_and_keeps_the_board` (a fake failing store), not in the real app. The Linux live-region residual applies. |
| SC-005 | PASS | `bun test src` 571 passed; the host board tests 10 passed; the whole e2e suite 362 passed (gate run); the tests of 0027 pass unchanged. |

## Preserved behavior

### 0027

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | After the verification fixes: the e2e row of 0027/SC-008 shows that 10 made and moved cards sent only `board.*` requests (no terminal input, no task change). Real run: the board work added no agent and sent no terminal input (no agents existed in the run). The panel and task line specs pass unchanged in the whole e2e suite (gate run). |
| PB-2 | PASS | Real run: `needs_you.list` held 0 items before and after 200 cards and 40 moves. The Needs you e2e specs pass unchanged. |
| PB-3 | PARTIAL | The schedule host tests and e2e specs pass unchanged (workspace and e2e gate runs). The real run did not make a schedule. |
| PB-4 | PASS | Host test `an_agent_connection_is_refused_the_board_and_the_refusal_is_recorded` (run again for this report). Not run through a real agent process. |
| PB-5 | PARTIAL | A search of the board crates and of the board module of the desktop app finds no network client and no URL. No traffic capture was made in the real run. |
| PB-6 | PASS | Real run: every action of the board (open, New card, details, each move, leave) was done with Tab, Enter, Escape, and Alt+Arrow keys; the column of a card shows as text in its description ("To do, 1 of 3"). |
| PB-7 | PASS | Real run: with the board open, the app was closed and opened again, and the panel showed. The scene case is covered by e2e `the scene opens again after the board, and the board is never stored as the last view`. |

### 0028

| PB | Verdict | Evidence |
|---|---|---|
| PB-1 | PASS | Every row of 0027 that the real run covered passed with the 0028 code in place. |
| PB-2 | PARTIAL | Real run: 0 Needs you items after the 200-card work. The refused changes of the lost-server and race trials did not check the Needs you list again; the e2e specs pass unchanged. |
| PB-3 | PASS | Host test `an_agent_connection_is_refused_the_board_and_the_refusal_is_recorded`, and PB-5 of 0027. |
| PB-4 | PARTIAL | Real run: the moves, the repeat save, and the recovery are keyboard actions, and each message is text. The Dismiss button of the notice was pressed by a script in the real run, not by the keyboard; e2e covers its keyboard path. |

## Findings and deviations

1. **FIXED at `b9b6ec0`, real app rerun: 1.502 s to 1.511 s in 5 of 5. The revert and the notice came at 2.00 s, not within it (0028/SC-001).** The 2 second timer of the board service equals the full budget of the criterion, so the card goes back at 2.002 s to 2.012 s. The timer is now 1.5 s (`CHANGE_TIMEOUT_MS`), and plan D9 says so. The reason text for no answer first read "within 2 seconds", the spec limit; finding 9 (D-6) replaced it.
2. **FIXED at `ca7f459`. The empty board had no text of its own (0027/FR-002, US1 scenario 1).** The view shows "No cards." in each of the four columns and the New card button, but no text that says that the board has no cards. The view now also says "The board has no cards yet. Use New card to add the first one." only when the board is loaded and empty; the New card button of the header is the offer.
3. **The Conflict card and the cap entry do not reach the webview.** The desktop core (`src-tauri/src/connection/session.rs`) passes `error.fields` only when it is an array of `{field, rule, message}`. The `Conflict` answer holds `fields.current` (the stored card) as an object, and the cap answer holds `[{cap: 200}]`, so the core drops both. The board controller then reverts the card and reloads the list, which shows the stored card. The real run shows this is enough for the two requirements in question. For 0028/FR-001 and FR-002, the person gets the reason text ("the card changed in another window") and the card in the column that the office keeps, in the app and on the server, 20 of 20 trials. For the cap, the value 200 is in the message text and the form shows it. So it is acceptable for 0027 and 0028 as written. It is a limit for later changes: 0028/FR-001 asks for who changed the card when an agent did it (0030), and a webview that needs the stored card without a second request needs the core to pass the whole `fields` value.
4. **The pointer drop could not be driven in the real web view.** The WebDriver pointer actions blocked for 12 s to 20 s on the first press, later calls failed with HTTP 500, and no drag event reached the page; the card stayed in its column and the page stayed responsive. This says nothing about a person's drag with a real pointer. The drop is proven in e2e on the mock core in a browser only. The action list and the Alt+Arrow keys are the full path (0027, Accessibility). GAP for the real drop; no global input was injected into the desktop.
5. **Alt+Left and Alt+Right.** The real window did not navigate back, but the control shows that WebDriver key events do not trigger history navigation, so the run does not prove that the web view blocks a real Alt+Left. PARTIAL.
6. **Both Board buttons are named "Task board".** The panel and the scene both use this name for the button that opens the board. The scene button sits in the top row of the app, beside "To the panel", because the scene region holds every desk as a button.
7. **The mock core mirrors the server.** `e2e/support/mock-core.ts` copies the answers of the server (versions, request keys, the cap, the text rules). The real run checked the same rows against the real server: the answers, the texts, the order, and the timing agree for every row that both ran. The mock holds no row that the real run contradicted.
8. **The 360 px check and the pointer drop were not run in the real window.** The window manager ignored the resize to 360 px.

9. **FIXED. The readiness verification of `e2c0a04` found six defects that this report did not list, and a second verification found a seventh (D-7).** The earlier list was not complete. Each has a test now. The real app was rerun for D-2 and D-6 (hung-server row, 5 of 5, one spoken channel, new reason text); D-1, D-3, D-4, D-5 and D-7 have e2e and bun tests only, and the real app was not rerun for D-7.

| Id | Defect | Fix | Proof |
|---|---|---|---|
| D-1 | A drop on the card's own column said nothing (0027/FR-007, SC-002). | The drop always calls the controller, which sends nothing for the own column and says so. | e2e `a pointer drop moves five cards ...` |
| D-2 | Every refusal was spoken twice: by the live region and by a `role="alert"` element (0028/FR-006). | The live region is the one spoken channel; the notice and the form error are plain visible text. | e2e `a refused move, a not confirmed move and a refused new card are each spoken by one live element` |
| D-3 | A refusal with the same text as the one before was not spoken again (0028/FR-006). | The board state counts its announcements and the live region keys its node on the count too. | bun `two identical refusals are two announcements`, e2e `a refusal with the same text as the one before is spoken again` |
| D-4 | No New card in a column (0027/FR-006, US1 scenario 2). | Each column has "Add a card to <Column>", which opens the form with that column; the header New card starts in To do. | e2e `a card made from a column starts in that column ...` |
| D-5 | The already-there result was only in the live region (0027/FR-007). | The window shows the text; the next change clears it. | e2e own-column drop, bun `the already there text clears on the next move` |
| D-6 | The reason texts did not say "not reachable" (0028/SC-001). | The two texts quoted in the 0028 SC-001 row. | bun and e2e rows of 0028/SC-001 |
| D-7 | The New card form is a modal dialog, which hides the board's live region from a screen reader, and D-2 had made the form error plain text: a refused or not confirmed new card was heard 0 times (0028/FR-006, SC-004), and the "added" text of a kept card (0027/FR-010) could land in the hidden region too. Found by the second verification from the accessibility tree; the first e2e counted page elements and could not see it. | While the form is open, the form holds the one live region and the board view's region is not mounted, so one region is in the tree. A kept card closes the form, so its "title, added to Column" text is written 150 ms after the save, into the board view's region, which is back in the tree. The typed title is trimmed in the refusal text. | e2e `a refused, a not confirmed and a kept new card are each spoken by one live region that a screen reader reaches` reads the accessibility tree (CDP) with the form open; bun `a blank title is trimmed in the refusal text`, `a new card is not shown before the answer, and is announced after` |

The verification also asked for two test fixes, which are in: the 360 px check uses a 200-character unbroken title and measures the form and the details dialog, and an e2e check shows that making and moving 10 cards sends only `board.*` requests (0027/SC-008, PB-1). The first check found that a long card title in the details dialog scrolled sideways; it is fixed in `ec0adcd`.

## Residuals and waived rows

- **Linux screen reader (spec A13, plan D18): residual.** The platform web view sends no screen reader event for live-region text. The live region text was read from the page in the real run and from the page in e2e. A person who uses a screen reader on Linux may not hear the announcements. This stays open and is not a PASS.
- **macOS and Windows hand rows: WAIVED by the owner decision of 2026-11-28.**
- **Cold machine start with 200 cards (0027/SC-005, machine restart): PENDING owner (hand run, waiver, or stated gap).** It is a hand row and was not run. It is not on the owner waiver list, so it stays pending, not a PASS, until someone runs it or the owner records a waiver.
- **Real pointer drop and the 360 px window: GAP in the real window** (findings 4 and 8).
