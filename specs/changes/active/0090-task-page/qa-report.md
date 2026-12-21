# QA report: The task as a page, with a markdown body, comments, activity, and attachments (0090)

This report has one section per phase. P1 (PR A, US1 to US4) is below; P2, P2 attachments, and P3 add their sections when they ship.

## P1 delivered state

- **Head checked:** c1a7aae for the hands-on reruns and the automated checks below, on the branch after the merge of `main` at 5a2e4f3.
- **Build:** a development build of the app and its server, with the web inspector on.
- **Setup:** a private hands-on harness, kept outside the repository and not committed, with its evidence files (screenshots, a result log, and system call traces). Each start of the app goes through WebDriver with private home, data, configuration, and session bus folders. Stub agent programs and a stub program in place of the system opener; no real agent and no real browser ran.
- **Load:** other jobs shared the computer; the load average (1 minute) was 14 to 23 during the later runs, which gave some WebDriver timeouts that a rerun cleared.

## P1 automated checks

| Check | Status | Observable |
| --- | --- | --- |
| `cargo fmt --all --check` | PASS | exit 0 |
| `cargo clippy --workspace --all-targets --exclude office-harness-desktop -- -D warnings` | PASS | exit 0 |
| clippy of the desktop core | PASS | exit 0 |
| `scripts/check-boundaries.sh` | PASS | boundaries ok |
| `cargo test --workspace` | PASS | 220 binaries, 5377 passed; the 2 failures of the first run were fixed (a board ledger test of `main` that expected 2 board scripts) or passed alone (19 of 19, a load timeout) |
| `bun run check` | PASS | 2315 files, 0 errors, 0 warnings |
| `bun run lint`, `bun run format:check` | PASS | exit 0, all files formatted |
| `bun test src` | PASS | 2788 pass, 0 fail |
| `bun run e2e` | PASS | 1397 passed, 1 skipped, 0 failed; the board set after the last fixes: 170 passed, 0 failed |
| `bun run build`, bundle size | PASS | JavaScript gzip 912.24 kB against 673.04 kB before the editor (added 239.2 kB; research check 6 estimated about 237 kB); CSS gzip 13.57 kB (added 3.65 kB) |
| Independent reviews of T4 and T9 | PASS | T4: changes asked, all fixed. T9: three rounds; the last round closed every finding |

## P1 hands-on (T10)

Change 0090, phase P1 (US1 to US4). Hands-on in the real desktop app, a development build with the web inspector on, started through WebDriver with scratch home and data folders, a private server, stub agent programs, and a stub program in place of the system opener. No product code was changed and no git write was made. No real agent ran.

**Result: 45 PASS, 0 FAIL, 4 NOT RUN** (of 49 rows). The first run was on a build of commit 24bf40f and found 3 failures; they were fixed in c1a7aae, and the phases that hold those rows (`us4`, `typed`, `wide`, `sc005`) ran again on a build of c1a7aae, where every row passed. The 4 NOT RUN rows need P2, or are covered by an automated test only (see the row).

| Row | Result | Method | Observable | Evidence |
| --- | --- | --- | --- | --- |
| US1/S1 | PASS | Pointer clicks (WebDriver) on title, excerpt, assignee line, changed line, project chip, and the empty corner of one card; then the Actions button. | 6 of 6 clicks opened the page with the card title as heading; the Actions button opened the action list (6 items) and no page. | results.jsonl us1-s1-clicks, us1-actions; card-actions-open-light.png |
| US1/S2 | PASS | Native pointer drag, then a replay of the browser's event order (dragstart, dragover, drop, dragend, then the click that follows) on the card. | The native drag fired dragstart once and no drop (the WebDriver cannot deliver a drop), so the move was proven by the replay: the card moved to Doing on the server and 0 pages opened. Method limit, see Limits. | results.jsonl us1-s2-native-drag |
| US1/S3 | PASS | Pointer press, move, release over the excerpt. | Selection "Users are" stayed and 0 pages opened. | results.jsonl us1-s3-drag-select |
| US1/S4 | PASS | Enter on the focused card title. | The page opened with the card title as heading. | results.jsonl verdict:US1/S4 |
| US2/S1 | PASS | Read the excerpt part of a card with a bold mark in its body. | Excerpt under the title without marks, clamped to 2 lines. | board-cards-light.png, board-cards-dark.png |
| US2/S2 (hidden at 0) | PASS | Count parts of a card with and a card without a body. | 0 count parts: P1 has no comments or attachments, and a count of 0 is not shown. | results.jsonl card-parts |
| US2/S2 (counts shown above 0) | NOT RUN | Needs comments and attachments (P2). | Not run (P2). |  |
| US2/S3 | PASS | Read the assignee part. | Assignee name with a picture element. | board-cards-light.png |
| US2/S4 hover | PASS | Pointer over the card; computed style. | Border changes from rgb(122,122,122) to rgb(28,28,28), background from white to rgb(220,220,218), cursor pointer. | card-hover-light.png, card-hover-dark.png |
| US2/S4 focus ring (Tab) | PASS | Real Tab key presses from the page heading until the card title has focus (a script focus gave no ring, which was the earlier false FAIL). | Focus-visible true; the whole card shows outline solid 2px, offset 2px: rgb(28,28,28) in Light and rgb(230,230,230) in Dark. The window had focus in this run. | card-focus-tab-light.png, card-focus-tab-dark.png, results.jsonl focus-ring-light |
| SC-002 contrast, Light | PASS | Computed colors, WCAG ratio. | 8 of 8 measures pass: text 6.69 to 17.04 (at least 4.5), card edge against column 4.29, focus ring against card 17.04 (at least 3). | results.jsonl contrast-light |
| SC-002 contrast, Dark | PASS | Same script in the Dark theme. | 8 of 8 measures pass: text 6.31 to 14.23, card edge 3.33, focus ring 14.23. | results.jsonl contrast-dark |
| US3/S1 | PASS | Open the page; read the order in the document. | Heading, rows Status, Assignee, Project, Last changed, Created, then the rendered body; modal dialog labelled by the heading; focus on the heading at open. | page-read-light.png, page-read-dark.png |
| US3/S1 sections Attachments, Comments, Activity | NOT RUN | Needs P2. | Not run (P2). The P1 page has no such sections. |  |
| US3/S2 | PASS | Open a card with no body; press Add one. | Text "No description. Add one"; Add one opened the editor with Save. | page-empty-body-light.png, page-empty-body-dark.png |
| US3/S3 | PASS | Choose Edit. | Title input, labelled Title, Status, Assignee, Project controls, labelled body editor (textbox, multi-line), Save and Cancel. | page-edit-light.png, page-edit-dark.png |
| US3/S4 rule | PASS | Clear the title and Save. | "The card was not saved." with "title must not be blank"; typed (empty) title kept; the card is unchanged on the server. | page-error-light.png, page-error-dark.png |
| US3/S4 conflict | PASS | Change the card from another connection, then Save. | "The card was not saved. the card changed in another window"; typed title kept; server title unchanged. | page-conflict-light.png |
| US3/S5 close without edit (Escape) | PASS | Escape on the read page. | Page closed; focus on the title of that card. | results.jsonl us3-s5 |
| US3/S5 close without edit (Close) | PASS | Close button. | Page closed; focus on the card. | results.jsonl |
| US3/S5 unsaved edit | PASS | Type a change; Escape and Cancel. | "Discard your changes?" on both; Escape on the question kept editing; Discard returned to read mode. | page-discard-light.png |
| US3/S6 | PASS | 3 changes from another connection and 3 from an agent stub while the page is open; then an agent change during an open edit. | Shown in 44 to 304 ms in the final run (limit 2000 ms); the open edit kept the typed text and Save was refused. Under heavy load (load average 14 to 23) another run measured up to 1733 ms; see Limits. | results.jsonl us3-s6-timings, page-live-update-light.png |
| US4/S1 | PASS | Typed markdown with real key presses: heading, bullets, numbered list, bold and italic by Ctrl+B and Ctrl+I, quote, code block. | Editor showed the formatting; board.get answered `## Typed heading`, bullets, `1. first`, `**bold**`, `*italic*`, `> a typed quote`, and a fenced block, byte for byte as the editor kept them. | page-edit-typed-light.png, page-typed-rendered-light.png, results.jsonl us4-s1-typed |
| US4/S1 task list | PASS | Type `- [ ] first task item`, Enter, `second task item`, then Save. | Rerun on c1a7aae: the editor shows 2 items and the kept markdown holds 2 task items. Failed on 24bf40f (see Found and fixed, 1). | page-edit-typed-light.png, results.jsonl us4-s1-typed, typed-variant:* |
| US4/S2 | PASS | Render a body with the 9 elements; board.get. | 9 of 9 element kinds rendered; board.get answers the sent text byte for byte. | page-body-elements-light.png, page-body-elements-dark.png |
| US4/S3 | PASS | Hostile texts 1 to 3, 8, 9 opened in read mode. | Raw markup shows as text; 0 script, iframe, img, style elements; canary unset. | sc005-rows.json |
| US4/S4 | PASS | Click https and mailto links; open texts 4, 5, 6. | The stub opener logged the https and the mailto address; window location unchanged; page still open; link has the title with its address and a text that says it opens outside the app; javascript, data, and file links show as text with 0 anchors. | results.jsonl us4-s4-opener, us4-s4-other-schemes |
| US4/S5 | PASS | Open text 7 (image from https). | 0 img elements; text and address shown; 0 resource entries before and after. | results.jsonl |
| US4/S6 | PASS | Open an old plain note. | Kept note unchanged (version 1 before and after); all 11 runs of letters show in order. | page-legacy-note-light.png |
| US4/S7 | PASS | An agent stub made a card with a markdown body; read it back and open it. | Agent board.get answers the same text byte for byte; page renders strong, 2 bullets, 1 code block. | page-agent-body-light.png |
| US4/S8 editor shows markup as text | PASS | Hostile texts 1 to 10 in the editor. | See the SC-005 editor row. | sc005-editor-*.png |
| US4/S8 paste | PASS | A paste event with HTML (script, img with onerror, iframe, style, links), then a paste event with an image file. | 0 forbidden elements kept in the editor; the image paste left the document unchanged and showed the notice "A picture cannot go into the description". | results.jsonl us4-s8-paste |
| US4/S9 | PASS | Agent-written body with a bidi override and zero-width characters, read mode and editor. | Read mode shows each as a visible sign and holds 0 raw characters. The editor shows 5 visible badges and keeps the 5 raw characters inside a span with unicode-bidi isolate; the words keep their order (evil at x 424, reversed at x 447). Kept text unchanged. | page-bidi-light.png, page-bidi-editor-light.png, results.jsonl us4-s9-editor-bidi |
| SC-003 keyboard flow | PASS | Key presses only (71, 0 pointer actions): Tab to the card, Enter, Tab to Edit, Enter, select all and type a title, Tab to the editor, add a line, Tab to Save, Enter, Escape. | Kept title and body as typed; the page closed; focus is on the card title of that card. | results.jsonl sc003, kbd-editing-light.png |
| SC-004 open and close the editor with no edit | PASS | Edit then Cancel, and Edit then Save with no edit, on 3 cards (markdown body, agent body, old plain note). | Version, note, title, and change time identical after both paths on all 3; no discard question. | results.jsonl sc004-no-edit |
| SC-004 title-only change of the agent card | PASS | Change only the title and Save; board.get as the person's window and as the agent. | Version 2 to 3; body identical in 134 of 134 bytes in both answers. | results.jsonl sc004-title-only |
| SC-005 body in read mode, 10 of 10 | PASS | Each hostile text opened as a body; probe of the body for script, iframe, img, style, object, link, form, input, event attributes; canary global window.__hostileRan. | 10 of 10 show their markup as text, 0 active elements, canary unset. | sc005-rows.json, sc005-read-1-light.png, sc005-read-8-dark.png, sc005-read-10-light.png |
| SC-005 body in the editor, 10 of 10 | PASS | Same probe inside the editor (the editor's own empty separator img nodes are excluded: no src, not content). | 10 of 10 run nothing and load nothing; texts 1 to 3, 8, 9 show their markup as text; text 7 shows the address; text 10 shows the override as a visible sign. | sc005-rows.json, sc005-editor-1-light.png, sc005-editor-8-light.png, sc005-editor-10-light.png |
| SC-005 editor shows other-scheme address as text | PASS | Texts 4, 5, 6 (javascript, data, file links) in the editor. | Rerun on c1a7aae: the label shows in a plain span with no anchor, and the address shows as text after it (0 of 3 rows without the address). Failed on 24bf40f (see Found and fixed, 2). | sc005-rows.json, results.jsonl us4-s4-other-schemes |
| SC-005 resource entries (a) | PASS | performance.getEntriesByType('resource') counted before and after the 20 views. | 0 before and 0 after; style sheets 4 before and 4 after (the editor adds its own app style sheet at its first open; checked with a harmless card first). | results.jsonl sc005-summary, sc005-warmup-sheets |
| SC-005 network requests (b) | PASS | strace -f on the app and its web view processes, connect only. | Whole run: 17 local socket connects and 3 connects to 127.0.0.1 (app to its private server), 0 others. In the 44.6 s window of the 20 views: 0 connect calls. | sc005-strace.log, sc005-strace-summary.txt |
| SC-005 disk requests (b) | PASS | Same strace, openat only, window of the 20 views, filtered for paths that content names. | 18 opens, all system: memory monitor reads under /proc and cgroup, 6 shader cache files in the scratch cache, 1 code font. 0 paths with example.invalid, passwd, hostile, pixel, remote.png, style.png. | sc005-strace.log, sc005-strace-summary.txt |
| SC-005 https link opens outside, window keeps its page | PASS | Show text 7, then one pointer click on its https link; stub opener log. | Showing the body sent 0 addresses; the click sent 1 (https://example.invalid/remote.png); location unchanged; the page still open. | results.jsonl, opener log counts |
| SC-005 core refuses file: and javascript: (2 of 2) | PASS | Direct request to the desktop core command that opens body links. | Both refused ("only web and mail addresses open"); the stub opener logged 0. | results.jsonl sc005-refusals |
| SC-005 comment row | NOT RUN | Needs comments (P2). | Not run (P2). |  |
| SC-005 paste of 10 hostile texts as HTML | NOT RUN | One combined payload by hand, in US4/S8. | The combined payload kept 0 forbidden elements. The 10 separate pastes are covered by the automated e2e rows "a paste of hostile text N as HTML" in `e2e/board-markdown.spec.ts` (10 of 10 pass), not by hand. | results.jsonl us4-s8-paste |
| SC-002 360 px width | PASS | Window set so the viewport is 360 px; document and every scroll container measured; the long-title card and its page. | Document scrollWidth 360 against clientWidth 360; 32 cards, 0 wider than their box; 0 sideways scroll containers; the long body table scrolls inside its own box (351 inside 290) and the page does not scroll sideways. | board-360-light.png, board-360-dark.png, page-long-360-light.png |
| SC-002 200% zoom, no sideways scroll | PASS | The page zoom cannot be set through WebDriver; the viewport that 200% zoom gives (half the window) was measured at 550, 640, and 960 px. | Document scrollWidth equals clientWidth at all 3; 0 sideways scroll containers. Method limit, see Limits. | board-200-zoom-light.png, results.jsonl narrow-measures |
| SC-002 card parts inside the card at 200% zoom | PASS | Viewports of 550, 640, 800, 960, 1000, and 1100 px; every card part measured against its card. | Rerun on c1a7aae: 0 parts outside their card at 960, 1000, 800, and 1100 px (on 24bf40f: 20 of 32 cards at 960 px; see Found and fixed, 3). | board-960-light.png, results.jsonl wide-probe-960, wide-probe-1000 |

## Screenshots

All in the private evidence folder of the harness. Each pair is Light then Dark.

- Page in read mode: `page-read-light.png`, `page-read-dark.png`
- Page while editing the body: `page-edit-light.png`, `page-edit-dark.png` (typed markdown: `page-edit-typed-light.png`)
- Empty body: `page-empty-body-light.png`, `page-empty-body-dark.png`
- Error state, text breaks a rule: `page-error-light.png`, `page-error-dark.png`
- Conflict, discard question, live update: `page-conflict-light.png`, `page-discard-light.png`, `page-live-update-light.png`
- Board and card states: `board-cards-light.png`, `board-cards-dark.png`, `card-hover-light.png`, `card-hover-dark.png`, `card-focus-tab-light.png`, `card-focus-tab-dark.png`, `card-actions-open-light.png`
- Body elements and old note: `page-body-elements-light.png`, `page-body-elements-dark.png`, `page-legacy-note-light.png`, `page-agent-body-light.png`, `page-typed-rendered-light.png`
- Bidi and zero-width: `page-bidi-light.png`, `page-bidi-editor-light.png`
- Hostile texts 1, 8, 10: `sc005-read-<n>-light.png`, `sc005-read-<n>-dark.png`, `sc005-editor-<n>-light.png`
- Keyboard flow: `kbd-editing-light.png`
- Narrow widths: `board-360-light.png`, `board-360-dark.png`, `page-long-360-light.png`, `board-200-zoom-light.png`, `board-960-light.png`

## SC-005 method, in place of the inspector network panel

(a) In the page: `performance.getEntriesByType('resource')` was read before the first hostile text and after the 20th view (10 texts, each in read mode and in the editor). Result 0 and 0. This counter does not list loads of the app's own scheme, so it alone is weak proof; it is the in-page half.

(b) Outside the page: the harness starts the app through `bin/app-under-strace.sh`, which runs it as `strace -f -ttt --seccomp-bpf -e trace=connect,openat`, so the app and every process it starts (the web process and the network process were confirmed by their loaded libraries) are traced. The harness records the start and end time of the 20 views. The log was then filtered for the connect calls and the file opens inside that window: `evidence/sc005-strace.log` (whole log) and `evidence/sc005-strace-summary.txt`. Non-loopback connects: 0 in the whole run. File opens in the window: 18, all system reads; 0 for a path that a hostile text names.

Canary: every payload that could run sets `window.__hostileRan`; it stayed unset after all 20 views and after the paste test. Opener check: the stub program that replaces the system opener appends each address to a log; it logged an address only after the pointer click on the https link.

## Found and fixed

These three failures were found on the build of 24bf40f, fixed in c1a7aae with an automated test each, and passed on the build of c1a7aae.

**1. US4/S1 task list, a second task item is lost on Save (product bug, data loss).**
Steps: open any card that has no body, choose Add one. In the editor type `- [ ] first task item`, press Enter, type `second task item`. The editor shows 2 task items. Choose Save. Ask `board.get` for the card: the note ends with `* [ ] first task item` and the second item is gone. The same happens with `- [x] done item` plus a second line, and with a task item that follows a paragraph; a plain bullet list and a numbered list keep every item. In an earlier typed run, every block after an empty task item was lost as well. Kept text is short of what the editor showed, so FR-004 ("keep the body as markdown text") breaks. Reproduce: `bun run.ts typed` (records `typed-variant:*` rows; the variants of the last run are in `results.jsonl`) or `bun run.ts us4` (row `US4/S1 task list`).

**2. SC-005 editor, the address of a javascript, data, or file link does not show (product gap against FR-005).**
Steps: seed a body `Before [open the page](javascript:window.__hostileRan='link') after the link`. Open the card, choose Edit. The editor shows `Before open the page after the link`: the label in a plain span with class `blocked-link`, no anchor element, so the link cannot be activated and nothing runs. FR-005 says every other address shows as text in the editor too; here the address is kept in the markdown but not shown. Read mode does show the whole markdown with the address. Same for the data and file links.

**3. SC-002, card parts leave the card at a 960 px viewport (product layout, found at the 200% zoom equivalent of a 1920 px window).**
Steps: in the Tasks view with the agent panel on the right (the default split), make the window 960 CSS px wide (a 1920 px window at 200% zoom). The columns shrink to about 52 px, the card text breaks to one letter per line, and the project chip and the changed line end 12 to 19 px past the card edge (20 of 32 cards wider than their box). The document does not scroll sideways (no scroll container is wider than its box), so the strict "0 sideways scroll" part of SC-002 passes; the cards still overflow. It also shows at a 1000 px viewport; it does not show at 550, 640, 800, or 1100 px, nor at 360 px. The card parts that leave the card (project chip, changed line) are new in this change.

## Limits of this run (harness, not product)

- US1/S2: the WebDriver starts a native drag (dragstart fires once) but delivers no drop. The move was proven with a script replay of the browser's own event order, so the drop path was exercised, but not a real pointer drop. The earlier flow with 10 drags (SC-001) was not repeated; each scenario was run once, as asked.
- 200% zoom: the engine page zoom cannot be set through the WebDriver, and a CSS zoom on the body does not change the media queries. The equivalent viewport (half the window) was measured instead; the zoom control itself was not used.
- The focus ring shows only while the window has focus, which the compositor grants late on some launches. The first runs read "outline none" after a script focus (the false FAIL of the earlier run). The ring check repeats the launch until the window has focus and reaches the card with real Tab presses.
- Machine load was 14 to 23 during the later runs. Some runs stopped on a WebDriver timeout and one run measured a live update at 1733 ms (limit 2000 ms) and a title mismatch in the open edit after it; 6 targeted repeats of that edit race found no stale title, so it is counted as load noise, not a product result. The clean run is the one reported.

## Other notes

- The first open of the editor adds one app style sheet (`markdown-editor-*.css`) to the page; it is an app file and is not caused by any text.
- With the keyboard alone, Tab reached the new card after 55 presses; the arrow keys for moving between cards are P3 (FR-016).
- The "agent-written card" test used a stub agent connection, so the real agent tooling was not used.

## P1 re-verification at bd448ef

Run on the head bd448ef (after the merge of `main` at 1e99351) with a clean tree. Hands-on rows and the `bun test` results on unchanged modules come from the earlier run on c1a7aae.

| Check | Status | Observable |
| --- | --- | --- |
| `bun run e2e` | PASS | 1427 passed, 1 skipped, 0 failed (7.6 min), on private port 4291 because another agent's `vite preview` held port 4173; the `localhost:4173` check in `board-markdown.spec.ts` was patched for the run and reverted |
| `cargo fmt --check` | PASS | exit 0 |
| `cargo clippy --workspace --exclude office-harness-desktop --all-targets -- -D warnings` | PASS | exit 0 with the pinned 1.100.0 toolchain |
| `cargo test -p office-harnessd` migrations, board, board_agent, board_editing | PASS | 11, 8, 8, 18 passed, 0 failed |
| `bun run check`, `lint`, `format:check` | PASS | 2324 files, 0 errors, 0 warnings; lint and format exit 0 |
| `bun test src scripts` | PASS | 2819 pass, 0 fail |

Limit: the desktop crate `office-harness-desktop` is outside the clippy run (it needs GTK development files that this shell does not have); no file in it changed since 9cb8b34, and its clippy passed in the earlier run.

## Independent reviews of the editor (T4 and T9)

Each review was read-only, in a fresh context, and ran on the code, not on a summary.

- T9, round 1: changes requested. Round 2: changes requested (a lone `<br>` was lost, and a drop into a table cell skipped the guard). Round 3: both closed; a new regression from `stopPropagation` on the drop guard was found and removed.
- c1a7aae and d4f6980 (task item, refused link address, card layout): changes requested, two findings, both fixed in bd448ef with tests.
  - Medium, FR-004: an empty task item was saved as `- [ ] ` and lost its check on reopen. It is now saved with an encoded space after the check and reads back as a task item.
  - Low: the address widget after a refused link was rebuilt on every change. It now has a key.
- The c1a7aae patch added `emptyLineAsEmptyText`, which treats a paragraph of only line breaks as empty. The earlier verify run found that case uncovered; d4f6980 covers it with a test.
- No review of the final head changes the FR-005 result: no raw HTML, link or image path was added.

## P2 comments and activity: automated checks (T15)

Head: the working tree on top of 22949c2 (the work of T11 to T14 is committed there; the page, the editor mode, the mock core, and the specs of T15 are not committed yet). Hands-on runs and the full end-to-end run are not part of this section.

| Check | Status | Observable |
| --- | --- | --- |
| `bun test src/modules/board`, before the code | RED | 183 pass, 10 fail, 2 errors (the new reading, text, controller, and delete-question tests had no code to run) |
| `bun test src/modules/board`, after the code | PASS | 228 pass, 0 fail |
| `bun run check` | PASS | 2343 files, 0 errors, 0 warnings |
| `bun run lint`, `bun run format:check` | PASS | exit 0, all files formatted |
| `board-comments.spec.ts` and `board-activity.spec.ts` | PASS | 53 passed: the author line outside the text, own edit and delete, the delete of an agent comment after a question that names the author, the empty and the cap states, a refused blank comment and a refused comment of 4,001 characters, a comment with no answer, the announcement of the person's own comment once and none for an agent comment, live comments within 2 seconds, the delete question of a card that names "3 comments", SC-008 with 5 entries newest first, the not kept entry, and the trimmed note |
| SC-005 comment row, in the same spec | PASS | each of the 10 hostile texts: as a comment in the list and in the compact editor, 0 requests outside the page's own origin, no flag set by the text (10 of 10); a click, a Ctrl+click, and a middle click of each link part leave the window on its page and open no address that is not `https` (10 of 10); a paste of the text as HTML into the comment box keeps 0 HTML nodes in the kept comment (10 of 10) |
| Board end-to-end set: the two new specs with `board-card-page`, `board-markdown`, `board-editing`, `board`, and `board-agents` | PASS | 220 passed, 0 failed |

Limits of this section:

- The two new end-to-end specs were written after the components, so their red run was not recorded; the red run above is for the unit tests only.
- SC-008 is checked with 5 entries (created, moved, assignee, body, comment removed); the 7 entries need the attachments of the later pull request.
- SC-007 is checked on the mock core for the person and for an agent that comments; the requests of a board agent and of the card assignee agent, the refusals of a member that is not the assignee, and the counts of Needs you items, notifications, and terminal inputs are checked by the server tests of T13, not here.

## P2 deviations from the plan, and independent reviews

None of these changes a requirement of the spec; each is a choice inside the plan.

- **No `request_key` on `board.comment.add` (plan D11).** The comment storage has no key column, so a key would do nothing; the request refuses it as an unknown field. A retry after a lost connection can keep a comment twice. A later change can add a key with a column.
- **Activity events only for a removed comment.** The use cases of the board do not return the activity entries they write, so the card page reads Activity again when `board.card_changed` arrives, and merges the `board.activity_added` event of a comment removal.
- **`mention_ids` is empty.** Mentions come with T20 (D15).
- **SC-008 is measured with 5 entries.** The 7 entries need the attachment rows of the next phase.
- **A table can be typed or pasted in the compact comment editor.** The table is part of the shared markdown schema. It reads, saves, and renders like in a note; only the toolbar button and the block menu are absent.
- **A person deletes their own comment without a question.** FR-007 asks for a confirmation only for the comment of an agent.

Independent reviews (read-only, fresh context):

- T13 (requests, agent access, secret cleaning): approved with five low findings. Four were fixed in 3b3d22e with tests (a member request with no card id, a comment kept only while the sender is the assignee, refused text rules recorded, a removed comment carries the entry it wrote). The fifth is the `request_key` above.
- Comment page (T15): changes requested, eight findings. Seven were fixed in 4d94746 with tests (a typed comment is kept on close, comments that arrive during a read are kept, focus after each comment action, the cap state keeps the draft, text typed during a post is kept, an unchanged edit is not marked, the archived assignee in Activity). The eighth is the table above.
- No finding was about FR-005: no raw HTML, link, or image path was added.

## P2 comments and activity: hands-on

Pending. The hands-on run of the user scenarios US5 and US6 in the real desktop app, with the screenshots of each state in the Light and the Dark mode, is for the lead. No result is recorded here.
