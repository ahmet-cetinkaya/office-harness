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

Change 0090, phase P2 (US5, US6, FR-007 to FR-009, SC-007, SC-008, SC-005 comment row). Hands-on in the real desktop app, a development build of commit 3a20345 with the web inspector on, started through WebDriver with scratch home and data folders, a private server, stub agent programs, and a stub program in place of the system opener. No product code was changed and no git write was made. No real agent ran: an agent comment was sent through the agent connection protocol by a stub agent (`board.comment.add`, as in docs/agent-api.md). The harness is private and not committed; its evidence (51 screenshots, a result log, the system call trace) stays outside the repository, as in P1.

**Result: 36 PASS, 1 FAIL, 1 NOT RUN** (of 38 rows) on the build of 4d94746. The FAIL was fixed afterwards with an e2e test (keyboard and mouse post leave the focus in the comment editor; board-comments and board-card-page 70 of 70); the row was not run again by hand. The one FAIL is a product bug (focus is lost after a comment is posted with the keyboard, see Found). The NOT RUN row is the 7-entry form of SC-008, which needs the attachments of the next phase.

| Row | Result | Method | Observable |
| --- | --- | --- | --- |
| US5 empty state | PASS | Open a card with no comments. | Section reads "Comments", "No comments yet", then the box "Add a comment" with "Post comment". Same words as the mockup. |
| US5/S1 post shows author and time | PASS | Type with real key presses, press Post comment with the pointer. | Comment is last in the list with author "You" and the time "just now" (the time element carries the full date as its title); the box empties. |
| US5/S1 count on the card rises by one | PASS | Read the card on the board behind the page. | Count part "1 comment". |
| US5 second window within 2 s | PASS | A second connection reads the card by polling every 40 ms from the Post click. | Comment seen 294 ms after the click. The app has one window, so a second connection stands in for a second window (see Limits). |
| US5 own post announced once | PASS | A watcher on every status region of the page. | One text: "Comment added to" and the card title. |
| US5/S2 agent comment, live, author shown | PASS | The stub board agent adds a comment while the page is open. | Page shows it 3 ms after the agent's answer, with the agent's name as author, after the person's comment (oldest first). |
| US5 agent comment not announced | PASS | Same watcher. | 0 texts. |
| US5/S5 edit own comment | PASS | Edit, type at the end, Save. | Page and server hold the new text; "(edited)" shows; focus returns to the Edit button of that comment. |
| US5/S5 delete of an agent comment asks and names the author | PASS | Delete on the agent's comment. | Question "Delete the comment by" and the agent's name, "It cannot be undone.", with Delete and Keep; focus moves to Keep. |
| US5/S5 Keep | PASS | Press Keep. | Comment stays; focus returns to its Delete button. |
| US5/S5 confirmed delete of an agent comment | PASS | Delete, then Delete in the question. | Gone from the page and from the server; focus moves to the Edit button of the neighbour comment. |
| US5/S5 delete own comment | PASS | Delete on the person's comment. | Gone after one click with no question (the plan's deviation: FR-007 asks only for an agent comment); focus moves to the comment box when no comment is left. |
| US5/S5 Activity records both deletes | PASS | Read Activity. | "You removed your comment" and "You removed the comment by" the agent's name, each with a time. |
| US5 blank comment refused | PASS | Post with an empty box, then with 3 spaces. | "The comment was not posted. text must not be blank" both times; nothing kept; the 3 typed spaces are still in the box. |
| US5 4,001 characters refused | PASS | Paste 4,001 characters, Post. | "The comment was not posted. text must have at most 4000 characters"; the box holds 4,001 characters before and after; nothing kept. |
| US5 4,000 characters kept | PASS | Delete one character, Post. | Kept comment is 4,000 characters. |
| US5 cap state | PASS | 500 comments made on a card; the 501st sent from a second connection; page opened; text typed. | Second connection refused with "the card already has 500 comments, the comment cap". Page lists 500 comments, shows "This task holds 500 comments, the most that it can hold. Posting is off.", Post comment is disabled, and the typed text stays in the box. |
| US5 typed comment kept at Close, discard question | PASS | Type a comment, press Close; Keep editing; Close; Discard. | "Discard your changes?" with the page still open; Keep editing kept the typed text; Discard closed the page. |
| Keyboard: focus after Post | FAIL | Type, Tab to Post comment, Enter. | Comment posted, but the focus is on the document body outside the open dialog. See Found, 1. |
| Keyboard: focus after Delete | PASS | Focus the Delete of a comment, Enter. | Comment gone; focus in the comment box inside the dialog. |
| US6/S1 Activity newest first | PASS | Card made by the person, moved by the board agent, assignee changed by the board agent, body edited by the person, a comment added and removed. | 5 entries, each with a time, in this order: "You removed your comment", "You changed the description", "(agent) changed the assignee from No assignee to (agent)", "(agent) moved the card from To do to Doing", "You made the card". |
| US6/S2 body entry holds no body text | PASS | Both bodies held a marker word. | The body entry reads "You changed the description"; the marker shows nowhere in Activity. |
| US6 trimmed notice | PASS | 520 title changes on one card (521 entries). | The list shows 500 entries, newest "title 519 to 520", oldest listed "title 20 to 21", and the notice "Older entries were removed; the last 500 are shown." |
| US6/S3 old card, "not kept" entry | PASS | The scratch data of the P1 build (a card made before comments and activity) opened in this build. | Activity lists one entry, "Earlier history was not kept". After a later title change the new entry stands above it. |
| SC-008, 5 entries | PASS | See US6/S1. | 5 of 5 entries, newest first, each with change, actor, and time, no body text. |
| SC-008, 7 entries (attachments) | NOT RUN | Needs attachments (next phase). | Not run. |
| SC-007 three sources shown | PASS | A comment by the person, by the board agent, and by the assignee agent. | Each shown in the open page and read by a second connection within 4 ms of the answer; the page shows author and time for all 3. |
| SC-007 open body edit still saves | PASS | Body edit open (typed text), 3 more comments arrive, Save. | No conflict and no message; body kept with the typed text; card version 1 to 2 by that Save only (the comments did not change it); after Save the page lists all 6 comments. In edit mode the page does not list comments, so they show after Save. |
| SC-007 no Needs you item, notification, or announcement | PASS | Read the Needs you list and the notification list before and after; watched the push events and the status regions. | Both answers unchanged in size; the only push events of the run were `board.comment_changed` and `board.card_changed`; 0 announcements for the 6 comments (the one status text was the person's own body save). |
| SC-007 member that is not the assignee refused | PASS | The stub member asked 3 times (`board.get`, then 2 comments). | 3 of 3 answered "refused" with the reason "the board is for CEO and team lead agents; this agent is a member"; no comment added. Whether the refusal was recorded was not read by hand (server tests cover it). |
| SC-005 comment row, list, 10 of 10 | PASS | Each hostile text as a comment, read in the list. | 10 of 10 show their markup as text; 0 script, iframe, img, style, object, link elements; canary `window.__hostileRan` unset. |
| SC-005 comment row, compact editor, 10 of 10 | PASS | Edit on each, read the editor. | 10 of 10 run nothing, 0 forbidden elements; the address of the javascript, data, and file links shows as text in the editor (3 of 3). The only element the probe skipped is the editor's own cursor. |
| SC-005 comment row, resource list (a) | PASS | `performance.getEntriesByType('resource')` before and after the 20 views. | 0 before and 0 after; style sheets 4 and 4. |
| SC-005 comment row, system calls (b) | PASS | `strace -f` of the app and its web processes, connect and openat. | Whole run: 22 connects (19 local socket, 3 to 127.0.0.1), 0 non-loopback. In the 15 s window of the 20 views: 0 connects and 12 file opens, all system (memory monitor reads, one code font); 0 name a hostile address or file. |
| SC-005 comment row, link leaves the window | PASS | Pointer click, then middle click, on an https link in a comment. | Showing the 11 comments sent 0 addresses to the stub opener; the click sent 1 (the https address); the middle click added none; the app location did not change; the card page stayed open; the link title shows its address. |
| SC-005 comment row, paste as HTML | PASS | One combined HTML payload (script, img with onerror, iframe, style, javascript link, https link) pasted into the comment box, then Post. | 0 forbidden elements in the box and 0 in the kept comment; the text kept as plain words. The 10 separate pastes are covered by the automated spec, not by hand. |
| Layout at 960, 800, 640, 550, 360 px | PASS | Page opened at each width, with long code, a table, and an unbroken identifier in the comments. | No sideways scroll of the document or of the page at any width; 0 comment parts outside the page; the code block wraps; Light and Dark looked at 960 and 360. 960 px stands for 200 percent zoom of a 1920 px window (see Limits). |
| Screenshots in Light and Dark | PASS | One pair for each state of the page. | Taken: empty, list, editing a comment, delete question, blank refusal, 4,001 refusal, discard question, cap, three sources, Activity, trimmed, not kept. Words and order match the mockup (heading, rows, comment box, Activity); all colors follow the theme; text is readable in both themes. |

## P2 hands-on: found

1. **Focus is lost after a comment is posted with the keyboard (product bug, the FAIL of "Keyboard: focus after Post").** Steps: open a card page, click in "Add a comment", type a text, press Tab (focus is on "Post comment"), press Enter. The comment is kept and the box empties, but `document.activeElement` is the document body and not inside the open dialog (the dialog stays open). A keyboard or screen reader user loses their place and must Tab through the page again. The probable cause is that the Post button is disabled while the request is in flight (`disabled={isSending || isPostingOff}` in `comment-box.svelte`), which drops focus, and nothing puts it back. Delete, Edit, and the question for an agent comment all keep focus correctly.
2. **Note, not a failure: the compact comment box grows with its text.** A comment of 4,001 characters makes the box several screens tall, so the refusal message and the Post button are far below the caret and the person must scroll to see why the post failed. The message shows and the text is kept, so FR-007 is met.

## P2 hands-on: limits

- One window only: the harness has one app window, so "a second window" was a second connection to the same server that reads the card (and the live page for the open window). The timing runs from the server answer to the first poll that sees the comment (40 ms polling); it shows the comment is there and pushed quickly, and is not a measure of the redraw of two real windows.
- No real agent ran: agent comments came from a stub agent that uses the agent connection (`board.comment.add`). The agent rules were tested there (member refused, 4,000 and 500 limits), not with a real agent program.
- The real display was asleep in the first runs (the web view reported hidden and drew no frames, so the WebDriver timed out). The run that counts used a private virtual X display with software drawing, not the compositor of the person. The pixel scale there is 1.04, so coordinate clicks were scaled by it. A few screenshots show a thin vertical grey bar that no element explains; it looks like a software drawing artifact of that display, not a product element.
- 200 percent zoom was not set with the zoom control; the viewport of that zoom (960 px for a 1920 px window, 800 px for 1600) was used, as in P1. The inner width reads 958 px at the "960" step because of the window frame; the others read 798, 639, 549, and 359.
- The Needs you and notification check compared the size of the two answers and the push events; the bell and the panel were not looked at by eye.
- The 500 comments and the 520 title changes were made by direct requests to the private server, not by hand in the page; the page was then opened and read.
- SC-008 has 5 entries here; the 7-entry form waits for attachments.

## P2 attachments: automated checks (T16 to T19)

Head: c432d5e, the attachment work merged with `main` at d13680b. All Rust runs exclude the desktop crate unless the row names it.

| Check | Status | Observable |
| --- | --- | --- |
| `cargo fmt --all --check` | PASS | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` (1.100), and the same for the desktop crate | PASS | exit 0. The merge first failed it: the upload settings and the keep-awake settings of 0088 together made `ServerOptions` 280 bytes (limit 256); c432d5e makes them smaller |
| `cargo test --workspace` on 8d9f732 | FAIL, not from this change | 5640 passed, 2 failed, both in `agent_subtree` ("the server answers in time"). See the note below |
| `agent_subtree` on `main` and on this branch, in turn, 6 runs each, machine load 22 to 66 | FAIL on both | 6 of 6 runs fail on `main` and 6 of 6 on this branch, the same tests with the same timeout. At a lower load one of three runs on this branch passed 14 of 14 |
| `keep_awake` on c432d5e (the tests that c432d5e touches) | PASS | 29 passed |
| Desktop crate tests | PASS | 163 passed |
| `bun run check`, `bun run lint`, `bun run format:check` | PASS | 2361 files, 0 errors, 0 warnings; exit 0; all files formatted |
| `bun test src` | PASS | 2950 pass, 0 fail |
| Full desktop end-to-end run | FAIL in the full run; every failed test passed later | One full run on c432d5e, machine load 94 to 124: 1521 passed, 18 failed, 1 skipped. All 18 are outside the board specs, mostly 30 s timeouts or missed time limits. Run again with 2 workers: 6 passed, 12 failed. Those 12 with 1 worker, load 42 to 76: 12 of 12 passed on the code of `main`, then 12 of 12 on this branch. This points to machine load, but there is no single full run without a failure |

Not run here: every Windows part of T17. The `cfg(windows)` code and its tests were never compiled or run on this machine; only the Windows CI job can check them.

Independent reviews (read-only, fresh context):

- T16 (storage): changes requested. A failed or repeated finish, or a late part, could delete a file that was already saved. Fixed in 6fc8a0b with tests, with six smaller findings. The fixes were not reviewed again.
- T17 (agent files): changes requested. A folder swapped for a link after the path check let the office read a file outside the working folder. Fixed in 5b83d07 with a test that swaps the folder at that moment. A second review approved the fix and left two low findings, both for Windows only: they were in the Risks of the plan. The first one, a network path opened once, is now fixed as the next line says.
- Network paths on Windows, after the reviews: a path of an agent that is not relative or on a drive is refused by its text before any open, in `board.attachment.add` and for the folder in every other agent request. The rule itself is tested on Linux (`agent_named_path`, 5 tests; with `agent_attachment_files` 25 passed; clippy for the server crate passes). The refusal by a running server happens only on Windows: one new Windows test covers the attachment path, and no test covers the other requests end to end. A link on a drive that points to a network path is still followed once (Risks of the plan). This change was part of the gate review below.
- Gate review of 518723d: two blocking and two smaller findings, all fixed, each with a test that failed before the fix unless the line says otherwise:
  - The presentation tests of the board used the infrastructure layer. They now keep the files in memory; `scripts/check-boundaries.sh` failed before and passes now.
  - The cleanup of the PDF copies, at every start and exit of the app, followed a link in the place of its folder in the temporary folder and removed the files of the target. It now refuses a link, and on Linux and macOS also a folder of another user.
  - A row was committed before it was read back, so a failed read removed the file and left the row. The row and its entry are now read inside the transaction, for an add, a copy, and a removal (the copy has no test of its own).
  - A failed folder sync after the rename left a file with no row until the next start. The file is now removed at once.
  - Run after the fixes: 63 tests of `board-infrastructure`, 57 of `board-presentation`, 19 of the attachment copies of the desktop app, and clippy for the three. The hands-on run was not repeated.
- T18 (page) had no independent review; the plan does not ask for one.

## P2 attachments: hands-on

Hands-on in the real desktop app, a development build of 8d9f732 with the web inspector on, started through WebDriver on a private virtual display, with scratch home and data folders, a private server, stub agent programs, and a stub program in place of the system opener. c432d5e came after this build and changes only how a server setting is stored. No real agent ran. The harness is private and not committed.

**Result: 27 PASS, 0 FAIL, 2 NOT RUN.**

| Row | Result | Observable |
| --- | --- | --- |
| US7 add with the picker | PASS | Row "note.txt, Text file, 29 B, You, just now" |
| US7 add with a drop | PASS | "pic.png, PNG image, 17.9 KiB, You, just now" (a drop event made by the test) |
| US7 add with an image paste in the comment box | PASS | "pasted.png, PNG image, 2.7 KiB, You, just now" (a paste event made by the test) |
| SC-009 types that are not allowed | PASS | `.sh`, `.svg`, and `.bin`: each message names the file and "the type of the file is not allowed"; nothing kept |
| SC-009 size limit | PASS | A 10 MiB file is kept; an 11 MiB `.txt` is refused, "the file is larger than 10485760 bytes" |
| SC-009 count limit | PASS | 20 files kept; the 21st refused, "the card already has 20 attachments" |
| Image view | PASS | Shows in the page from a `data:` address, natural width 96 |
| Text and `md` view | PASS | Plain text; the markdown marks stay as typed |
| PDF actions | PASS | "Open with the system program" and "Save a copy" |
| PDF open | PASS | The opener got a private copy with the same bytes; file mode 0600, folder mode 0700 |
| Zip actions | PASS | Only "Save a copy" |
| Missing file | PASS | The stored file was deleted on disk: the row says "missing" and offers only Remove |
| Remove asks first | PASS | "Remove gone.txt? The file leaves the office. It cannot be undone."; Keep keeps it, Remove removes it |
| Delete of a card names its files | PASS | "The card with its 3 comments and 2 attachments leaves the board in every window."; stored files 2 to 0 |
| SC-008, all 7 entries | PASS | Newest first: comment removed, attachment removed, attachment added, description changed, assignee changed (by the agent), moved, made; each with actor and time |
| SC-008 body entry | PASS | "You changed the description", no body text |
| US6/S3 old card | PASS | A card of the P1 build starts with "Earlier history was not kept" |
| US6/S3 later change | PASS | The new entry stands above it |
| SC-010 agent add | PASS | A file in the working folder is kept with the agent as author |
| SC-010 agent refusals | PASS | A relative outside path, an absolute outside path, a link that leads out, and a named pipe: 4 of 4 refused in under 3 seconds, 4 of 4 recorded |
| SC-010 agent copy | PASS | One file in `.office-attachments`, named with the id and the name; no other file of the working folder changed |
| Agent work in the page | PASS | The row shows the agent as author; Activity shows the add and the copy |
| FR-011 file modes | PASS | Folder 0700; 28 of 28 stored files 0600 |
| FR-011 stored names | PASS | Every stored name is the id; no path holds a visible file name |
| Restart | PASS | 5 of 5 files listed, the image shows |
| PDF copies at start | PASS | A copy left by a killed app is gone after the next start |
| PDF copies at exit | PASS | A normal close of the window removes the copy |
| "Save a copy" through the save dialog | NOT RUN | The system dialog cannot be driven by the harness. The buttons show; the core code has unit tests |
| A real mouse drag from a file manager | NOT RUN | WebDriver cannot start one |

Notes:

- The first run showed the PDF copy still there after the app ended. The harness had killed the app. A normal close of the window removes the copy, so this was a harness fault; a killed app leaves the copy until the next start.
- The Activity entry of an agent copy shows the name of the copy, which starts with the long id. It is correct but hard to read.
- Only the Light theme was looked at.

## P3 page extras: automated checks (T20)

Run on the tree of the commit that adds this section, unless the row names another state. The Rust code did not change after 6ba722d.

| Check | Status | Observable |
| --- | --- | --- |
| `cargo fmt --all --check` | PASS | exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` (1.100) | PASS | exit 0 |
| `scripts/check-boundaries.sh` | PASS | exit 0 |
| Tests of the four board crates on 6ba722d | PASS | 94, 51, 63, and 57 passed |
| `board_agent_comments` on 6ba722d | PASS | 12 passed; holds the mention that is kept, the one that is dropped, and the one that gives no access |
| `bun run check`, `bun run lint`, `bun run format:check` | PASS | 0 errors, 0 warnings |
| `bun test src` | PASS | 0 fail |
| Board end-to-end specs, before the last fix | PASS but one | 273 passed, 1 failed: the new test of the window that shifts, whose first fix did not work |
| End-to-end specs of the page extras, the markdown, the comments, and the window, after the last fix | PASS | 257 passed |

Not run here: `cargo test --workspace` and one full desktop end-to-end run on this state. CI runs both.

## P3 page extras: hands-on (T21)

Hands-on in the real desktop app, a development build of this state, started through WebDriver on a private virtual display, with scratch home and data folders, a private server, and stub agent programs. No real agent ran. The stories US1 to US7 were run by hand in the phases above and not again here. The harness is private and not committed.

**Result: 14 PASS, 0 FAIL.**

| Row | Result | Observable |
| --- | --- | --- |
| US11/S1 Down, Up, Right, Left, Home, End | PASS | 6 of 6 keys focus the expected card |
| US11/S2 next and previous card in the page | PASS | `Alt+PageDown` and `Alt+PageUp` change the card; after Close the shown card has the focus |
| End on a long column | PASS | The board scrolls, the window stays in place |
| Unsaved comment, title, and body | PASS | The page asks before it steps to another card or closes; Escape keeps the text; Discard goes on |
| US8/S1 Status, Assignee, Project in their rows | PASS | Three changes, version 1 to 4, body unchanged, one activity entry each |
| US8 Escape on the list of a row | PASS | The value and the page stay |
| US8/S2 title | PASS | Enter keeps it, Escape restores it |
| US9/S1 bold | PASS | By the toolbar and by `Ctrl+B`, keyboard alone; kept `**word** plain **key**` |
| US9/S2 block list | PASS | Active choice spoken; Escape keeps `/` and the page; `/task` keeps `- [ ] buy milk` |
| US10/S1 list on `@` | PASS | 4 of 4 agents offered; "oth" leaves "Other Member" |
| US10/S2 posted mention | PASS | Names shown; the assignee reads 2 ids; 0 changed task texts, Needs you items, notifications, and agent actions |
| US10/S3 no access | PASS | The mentioned member is refused on the board as before |
| Renamed agent | PASS | The kept mentions show the name of now |
| Edit form at 365 px, Dark | PASS | No sideways scroll |

Found by this run and fixed:

- A list line was kept as `* [ ] buy milk`; SC-011 asks for `- [ ] `. The end-to-end test accepted both marks. The editor now writes `-`, and the test asks for it.
- Focus on a card below the window scrolled the whole window and hid its top. Hidden labels stretched the frame of the window, which script and focus could still scroll. The fault is older than this phase, but the new keys make it easy to reach. The frame can no longer scroll; the new test failed on the old code.

Found and left:

- The scroll bar of the board is drawn over the open card page in the Linux web view. It was there before this phase (it shows in the pictures of P2), and only the drawing is affected. It was seen with software rendering on a virtual display; a real display was not checked.

One run in between failed in 7 rows because the driver clicked the wrong card: it does not count the zoom of the page. That was a fault of the harness; the run above clicks at the drawn place.

## P3 gate review: found and fixed

The review of 57d8eaf found places where typed text was lost or stuck. Each has a test that failed on the old code, unless the line says otherwise.

- Delete in the page dropped a typed title or comment with no question. It asks first now.
- A card deleted elsewhere: "Copy text" gave the old title and no typed comment, and Escape and the X seemed to do nothing. The copy now holds the typed title and comments, and the page shows the question until the text is copied.
- A row that was changed while the title was open made the title a conflict. The title now follows the person's own change; a change of another window is still refused (its test passed before as well).
- A title typed while the Edit action waited for the card was dropped. It stays.
- At the end of a column the page keys asked to discard and then stayed. They ask nothing there.
- Found on the way: Edit on a second comment dropped the text typed in the first. Both boxes stay open now.

Run after the fixes: all board end-to-end specs, 283 passed; `bun run check`, lint, and format pass.

After the merge of main (08b1366), a short hands-on run of the delete and close paths in the real app (Linux, WebKitGTK), rebuilt with the last fix: Delete asks over a typed title and a typed comment; Edit on a second comment keeps the first text; Close asks over a typed comment edit; a card deleted elsewhere shows the question on Escape and on the X, copies the typed title and comment, and then closes. The run found one more defect: a second Escape closed the page over the typed text, because the browser closes a dialog on a repeated Escape without asking the page. The page now takes the key first. The new test failed on the old code; all board end-to-end specs pass after it (284).

Left at that time, and fixed after it: when another window deletes a comment that the person is editing here, the typed text stays and can be posted as a new comment. Two end-to-end tests cover it.

## Decisions taken for the owner

Each was decided on the owner's behalf; the owner may overturn any of them.

| Decision | What it means |
| --- | --- |
| Who may post (Q1) | CEO and team lead agents on every card; another agent only on the card that is assigned to it |
| Files (Q2) | Images, PDF, text files, and zip; 10 MiB each, 20 for a card, 1 GiB for the office; a zip can only be saved |
| Editor (Q3) | The person sees the formatted text; the office keeps markdown |
| Agent comments (Q4) | They never reach Needs you |
| Old notes (Q5) | Read as markdown, not rewritten |
| Backup (A8) | Comments, activity, and attachments are not in the backup, and the export and the import say so; carrying them is a follow-up |
| Marks of untouched lines (Deviation 1) | An edit of the body may change list marks and blank lines of other lines; no text is lost |
| Activity (Deviation 3) | The last 500 entries of a card are kept |
| Excerpt (Deviation 4) | The board list carries the first 300 characters of a body, for the person only |
| Title in its place (Deviation 6) | It changes through a "Change title" button beside it, not by a press on the title |
| Mention of a deleted agent (Deviation 5) | It stays when the comment is edited, with a note that the agent was deleted |
