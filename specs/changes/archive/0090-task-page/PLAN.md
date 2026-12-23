---
status: completed
spec: specs/changes/archive/0090-task-page/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya
approved_at: 2026-12-20
---

# Plan: The task as a page, with a markdown body, comments, activity, and attachments (0090)

## Summary

A card of the board opens from a click anywhere on it, shows an excerpt, its assignee with a picture, its counts, and its last change, and opens as a page: the title, the property rows, the rendered markdown body, and the sections Attachments, Comments, and Activity. The body is edited with a what-you-see markdown editor and rendered by a renderer of this change that runs nothing and loads nothing. The person and the agents comment on a card; the card keeps its activity; files are attached to it and kept in the data folder. Later, properties change in place, the editor gets a toolbar and a block list, the person mentions agents, and the board works from the arrow keys.

**What you get:**

- P1: two card times (created, last changed), the whole-card click, the card look, the card page in place of the details and the edit form, a safe markdown renderer, a markdown editor for the body, and a scheme-checked link opener in the desktop core.
- P2: comment and activity tables in the board module, person and agent requests for comments, the card assignee agent's access to its own cards, the Comments and Activity sections, board text added to the secret cleaning of 0026/FR-012, and the backup notice of 0061/FR-008.
- P2 (attachments): an attachment table and an attachment folder in the data folder, uploads and reads in parts, the type, content, and size checks, agent add and copy with the working folder rules, and the Attachments section with the image, text, PDF, and zip views.
- P3: in-place properties and title, the editor toolbar and block list, mentions, and arrow-key moves on the board and between cards in the page.

**Why this approach:** the board module already owns the card, its text rules, its version, its changer, and its lock, so the comments, the activity, and the attachments live in that module, next to the card, in the same transactions, and no new module or boundary rule is needed. The renderer turns markdown into a syntax tree and a Svelte component walks it with an allowlist, so the page never writes an HTML string from kept text; that holds FR-005 by construction and does not rest on the content security policy. The desktop core already opens addresses with the `open` crate behind a check (`repository_links.rs`), so the body link opener is one more check of the same shape and needs no new plugin.

**What it will not do:** the spec's Out of scope list. No images inside the body, no link from the body to an attachment, no backup of comments, activity, or attachments, no notification or Needs you item for a comment, no access from a mention.

**Shape of the work:** 21 tasks in four phases, four PRs in order, one per phase as the spec decides (P1: US1 to US4; P2: US5, US6; P2 attachments: US7; P3: US8 to US11). **Effort:** XL. T4, T9, T13, T16, and T17 get an independent review of their diff (renderer, editor, agent access, attachment storage, agent file paths).

**Start gates:**

- PR A (P1) starts on `main` now; it touches none of the entries that 0074 modifies.
- PR B (P2) and PR C (P2 attachments) start only after 0074 is merged to `main` (spec Context: 0074 ships first). Both write 0002/FR-008 and 0007/FR-007 on the text that 0074 left in the living files and add only the clauses of 0090; no clause of 0074 is dropped. T11 re-reads both entries in their living files at the start of PR B, and T19 again before PR C merges.
- PR D (P3) starts after PR C is merged.

**Open owner decisions:** none block the plan. The page place (A4) is picked from the mockup of T6; the plan builds the default (the page in the middle of the window) and a different pick is a layout change inside T7. The decisions that the plan takes for the owner are listed under Decisions.

## Goal

Every FR, SC, and PB of `specs/changes/archive/0090-task-page/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office, with CI green on Linux, macOS, and Windows, and the change merged into the new living spec `specs/living/task-page/SPEC.md` and the living files that hold its MODIFIED entries.

## Context

Abbreviations: `BD/` = `src/modules/board/domain/src`, `BA/` = `src/modules/board/application/src`, `BI/` = `src/modules/board/infrastructure/src`, `BP/` = `src/modules/board/presentation/src`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `DC/` = `src/apps/desktop/src-tauri/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-20 at the spec head `df06fa9` (base `a04d487`); `main` at `0b5c6ab` adds 5 commits; in these areas they touch only `DC/connection/data_folder.rs` and its tests.

- **Card today:** `Card` (`BD/card.rs:15-25`) holds `id`, `title`, `note`, `status`, `project_id`, `assignee_id`, `changer`, `seq`, `version`, `revision`; `CARD_CAP = 200`. Text rules in `BD/card_text.rs` (note at most 8,192 characters). No time is kept: the table `board_cards` (`BI/persistence/migrations/0001_board.sql`, `0002_board_links.sql`) has no time column, so FR-002 and FR-003 need one (D2).
- **Store and use cases:** port `BoardStore` (`BA/common/interfaces/board_store.rs`: `list` without the note, `get`, `find_by_key`, `insert`, `update`, `delete`, `clear_gone_links`, `count`); one use case per file in `BA/services/` (`create_card`, `update_card`, `move_card`, `delete_card`, `get_card`, `list_board`, `clear_gone_links`, `board_lock.rs`). Repository `BI/persistence/board_repository.rs` (384 lines), backup side `backup_store.rs`.
- **Requests and events:** `BP/contracts/board_requests.rs`, `fields.rs`, `BP/handlers/board_handlers.rs`, `BP/mappings/board_json.rs` (`board.card_changed` without the note, `board.card_deleted`). Host routing `H/server/board_requests.rs`; changer journal `H/bridges/board_journal.rs`; office directory `H/bridges/board_directory.rs`; wiring `H/bootstrap/board_services.rs`.
- **Agent access:** `H/server/agent_board.rs`: `READS` (`board.list`, `board.get`), `CHANGES` (create, update, move, delete), `role_refusal` (CEO and lead only, member and no-role refusals), `holds.reserve_board_change` at `:155` (holds and the limit of board changes). Agent request strings are cleaned by `redacted()` in `H/server/agent_call.rs`, but board text is not one of the places of 0026/FR-012 today (spec Context).
- **Frame limit:** `MAX_FRAME_BYTES = 1 MiB` (`src/shared/wire/src/protocol.rs:20`), on both ends (`DC/connection/socket.rs:41-42`). A 10 MB attachment cannot travel in one request, so uploads and reads go in parts (D12).
- **Registries:** every new column needs a class in `HT/agent_secrets_redaction.rs` (board rows at `:188-190`, `:354-355`) and a carried or not-carried row in `H/bridges/backup_rules/coverage.rs` (checked by `HT/office_backup_coverage.rs`); the carried list fixture is `src/modules/backup/domain/tests/fixtures/carried-v1.txt`.
- **Desktop board:** `D/modules/board/components/board-card.svelte` (237 lines; the title is a button and the only opener at `:133-143`, the Actions button at `:144-163`, `draggable="true"` at `:127`), `board-column.svelte`, `card-details.svelte` (78), `card-form.svelte` (282), `views/board-view.svelte` (411), `models/board.ts` (331), `models/card-focus.ts`, `services/board-service.ts`, `state/board-controller.ts` (833). Shared parts: `D/shared/ui/dialog.svelte`, `dialog-footer.svelte`, `text-field.svelte`, `select-field.svelte`, `announcer.svelte`. Mascot: `D/shell/assets/characters/character.svelte` (0076). Visible form: `visibleText` in `D/modules/agent/models/task-text.ts:56`.
- **Markdown today:** `marked` 18.3.0 is a dependency and serves only the isolated file preview of 0039 (`D/modules/files/models/file-preview.ts`); PB-7 keeps it there. The body does not use it (research: it passes raw HTML).
- **Opener:** `DC/repository_links.rs` checks an address and opens it with `open::that_detached` (`:64-68`); the command is `open_repository_link` (`DC/commands.rs:418`, registered in `DC/main.rs:55`). `open` is already a dependency of the desktop core, so research check 6 needs no new plugin (D7). The content security policy (`src/apps/desktop/src-tauri/tauri.conf.json:23`) has `img-src 'self' data:`, so an attachment picture shows as a `data:` address and nothing else loads.
- **e2e:** `E/board.spec.ts`, `board-editing.spec.ts`, `board-agents.spec.ts`, `board-last-view.spec.ts`, page object `E/support/board-page.ts`, mock core `E/support/mock-core.ts`. Host tests `HT/board.rs`, `board_editing.rs`, `board_agent.rs`.
- **Agent docs:** `docs/agent-api.md:144-148` lists the board helper calls; README carries the helper contract.
- **Gates:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --exclude office-harness-desktop -- -D warnings` plus clippy of `src/apps/desktop/src-tauri` where the system libraries exist, touched-crate tests and the full `cargo test --workspace` before each PR, `scripts/check-boundaries.sh`; in `src/apps/desktop`: `bun test src`, `bun run check`, `bun run lint`, `bun run format:check`, `bun run e2e`, `bun run build`. Heavy runs one at a time. QA uses a scratch data folder and a scratch `HOME`, never the owner's office database or CLI configuration.

- **Start re-read (T1, 2026-12-20):** base `main` at `11c44c6` with the spec branch at `e5c4fca` merged in. The next free board script number is still `0003`, so no script is renamed. 0076 (`character.svelte`) and 0083 (theme tokens, #342) are on `main`. The agent request allowlist `ALLOWED_REQUESTS` in `H/server/agent_call.rs` has 10 entries. Tauri is 2.12.5. On the base, the CI job `Check (macos-latest)` fails its Rust tests on the two commits before `11c44c6` (not caused by this plan); the run records it and compares the macOS result of PR A with it.

## Decisions

- **D1 Start.** PR A rebases on `main` at its start. T1 records the next free board script number (`0003` at the read) and renames the scripts of this plan if it moved.
- **D2 Card times (FR-002, FR-003, A11).** Script `0003_card_times.sql` adds `created_at INTEGER` and `changed_at INTEGER` (milliseconds since the epoch, nullable) to `board_cards`. `insert` sets both; every kept change that raises the revision (an update, a move, a clear of a gone link) sets `changed_at`. A card with no kept time (a card made before this change, or a card that came in through an import) keeps both null, and the page shows "Created: not known" and the card shows its changer without a time; the text is true for both kinds of card. Both fields are added to the answers of `board.list`, `board.get`, and `board.card_changed` (PB-5: fields are only added). Registry class `other`; in the backup the two columns are not carried, as the changer and the version are not carried today, so an imported card shows "Created: not known" (decided for the owner; it keeps the backup format version of A8).
- **D3 Renderer (FR-005, FR-006, A2).** `D/modules/board/models/markdown.ts` parses with `mdast-util-from-markdown` and the GFM extensions (`micromark-extension-gfm`, `mdast-util-gfm`), the parser family of the research recommendation, into a syntax tree, and never makes HTML from it. A pure function `toPageNodes(tree)` maps it to a closed union `PageNode` with an allowlist: paragraph, heading 1 to 6, emphasis, strong, strikethrough, inline code, code block, quote, list, list item with an optional checked flag, table with its alignment, thematic break, hard break, link, and text. Every other node kind (HTML, an image, a definition, a footnote, anything new in a later parser) becomes a `text` node of its source text; an image becomes the text `alt (address)` with the address a link only under the next rule. A link stays a link only when its address, after the decoding that the browser does (character references, percent escapes, leading and trailing control and space characters removed, scheme compared without case), has the scheme `http`, `https`, or `mailto`; every other address, a relative one included, becomes text. A single line break inside a paragraph becomes a hard break (A2). `markdown-view.svelte` renders `PageNode` with Svelte elements only; it holds no `{@html}`, and the lint rule `svelte/no-at-html-tags` (on through the recommended set of `eslint-plugin-svelte` in `src/apps/desktop/eslint.config.js`) keeps it so. Every text node goes through the visible form of D5 before it is shown. A long table scrolls inside its own box.
- **D4 Excerpt (FR-002).** `excerpt(body)` walks the same tree, joins its text with spaces, drops every mark, and the card clamps it to two lines with CSS; a body of only marks gives no excerpt.
- **D5 Visible form (FR-005, Terms).** `visibleBodyText(text)` in `D/modules/board/models/visible-body-text.ts` reuses the code points of `visibleText` (`task-text.ts`) and adds the zero-width characters U+200B to U+200D, U+2060, and U+FEFF, and keeps line feed and tab as they are. It applies to every text of a body and a comment, whoever wrote it (decided for the owner: one rule, and person text rarely holds these characters). Each text node sits in its own element with `unicode-bidi: isolate`, so no direction character of one text reorders another (0027/FR-003).
- **D6 Editor (FR-004, FR-005, A3).** Milkdown Crepe at the version that T2 pins, built with `CrepeBuilder` and only the features in use: no image block, no math, no code-block language packs, no remote anything. Mounted by a Svelte action in `D/modules/board/components/markdown-editor.svelte`, with `ariaLabelledBy` of the field label and `tabIndent: false`. Paste: an HTML clipboard is read as text through the editor's markdown parser with every HTML node dropped, and a file or image clipboard never reaches the document; in PR A it shows "A picture cannot go into the description", in PR C it starts the attachment flow (US7). Untouched body (FR-004): the component sets a `bodyChanged` flag only on a document change that the person made; Save leaves the `note` field out of the patch when it is false, so an untouched body is never sent and stays byte for byte. If T2 shows that `preserveSource` is not in the pinned version, an edit may rewrite the marks of lines that the person did not touch, and T2 records Deviation 1 (FR-004). Deviation 1 covers marks only: an edit must never lose text. T2 check 9 and a T9 test parse and serialize each body of the round-trip set with a one-word edit; if any run of letters outside the edit is lost (an HTML line, a definition, a footnote, or a node that the editor schema drops), that is a new deviation that goes to the gate before T9, not a part of Deviation 1. Bidi and zero-width characters show as widgets through a ProseMirror decoration, so the kept text does not change (research check 8).
  - Editor document (FR-005 "in the markdown editor"): the commonmark link mark and image node of the editor render `<a href>` and `<img src>` for any address, even with the image block feature off. The editor replaces both renderings through the schema extension of the commonmark preset (`linkSchema.extendSchema` and `imageSchema.extendSchema`, confirmed in T2 check 2): a link mark renders an `<a>` with an `href` only when its address passes the D3 scheme rule (`http`, `https`, `mailto`, after the same decoding), and otherwise a plain `<span>`; an image node renders as the text `alt (address)` and never as an `<img>`. The kept markdown text does not change. A click, a Ctrl+click, a middle click, and Enter on an editor link are handled by the editor (`preventDefault`) and go to the opener of D7 or do nothing; the window never navigates.
  - Fallback: if T2 finds that Crepe runs or loads anything from hostile input, or keeps HTML from a paste, and no setting closes it, the editor becomes Carta-md 4.11.5 (the runner-up), recorded as Deviation 2 (A3: the editor is a source editor, not what-you-see), and US9 is built on its toolbar. Carta-md is taken only when it passes the same T2 checks first (the 14-day age rule, checks 2, 4, 5, 8, and 9). Only its input mode is used: its own preview and its highlighter render HTML, so they stay off, and the page shows the body through the D3 renderer. Its input is a text area, so no link or image renders in it. Deviation 2 reverses the owner-proxy decision Q3, so when T2 writes it, it goes back to the gate before T9 starts.
- **D7 Link opener (FR-005 last sentence, research check 6).** `DC/body_links.rs` with `body_link(address) -> Option<Url>`: parse with `tauri::Url`, accept only the schemes `http`, `https`, and `mailto`, refuse every other address with the error "the address was not opened: only web and mail addresses open"; open with `open::that_detached`. Command `open_body_link` in `DC/commands.rs`, registered in `DC/main.rs`. The page handles a click on a rendered link itself (`preventDefault`) and calls `D/modules/board/services/link-opener.ts`; it never sets `window.location` and has no `target`. A rendered link has the label suffix "(opens outside the app)" for assistive technology and shows its address in a `title` and on focus.
  - Navigation guard (FR-005 "never navigate the app window"): the desktop core has no navigation guard today. `DC/navigation_guard.rs` adds one through `on_navigation` of a Tauri plugin builder, registered in `DC/main.rs`: it allows a navigation only to the origin of the app (the dev server origin in a dev build, the app origin of the platform in a release build) and refuses every other address, so a link that a renderer or the editor misses still cannot move the window. A refused address is not opened anywhere; only the D7 command opens addresses.
  - New windows (FR-005, gate note): `on_navigation` does not see a request for a new window. The page and the editor never call `window.open` and render no `target`; the desktop core also sets a new-window handler on the main window (`on_new_window` of the webview builder, where the pinned Tauri version has it) that refuses every new window and opens nothing, with a test of its pure check. If the pinned Tauri version has no such handler, the run records that `window.open` stays unused, with a test that the board module source holds no `window.open` and no `target=`.
- **D8 Card click (FR-001).** A pure function `isOpeningClick(press, release, selection)` in `D/modules/board/models/card-click.ts`: it opens only when the press and the release are on the card, the pointer moved at most 4 px, no drag started, the selection inside the card is empty after the release, and the target is not inside the Actions button or its list. The title button stays the one keyboard stop of the card (spec Accessibility); the card itself takes the pointer handler, not a tab stop.
- **D9 Card page (FR-003, A4).** `D/modules/board/components/card-page.svelte` replaces `card-details.svelte` and the edit mode of `card-form.svelte` for an existing card; `card-form.svelte` stays for New card. It is a `dialog.svelte` with the title as its name, focus on the title at open and back on the card at close. Property rows are a description list. The page reads the card with `board.get` at open and again when a `board.card_changed` event for it carries a higher revision; an open edit keeps its typed text and its expected version, so the save is refused under 0028/FR-001. A deleted card shows the deleted state with Copy text and Close. Sections show as their phases ship.
- **D10 Comments and activity storage (FR-007, FR-009).** Script `0004_card_comments_activity.sql`:
  - `board_comments(id TEXT PRIMARY KEY, card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE, text TEXT NOT NULL, author TEXT NOT NULL CHECK (author IN ('person','agent')), author_agent_id TEXT, author_name TEXT, created_at INTEGER NOT NULL, edited_at INTEGER, mention_ids TEXT NOT NULL DEFAULT '[]')`, index on `(card_id, created_at)`.
  - `board_activity(id INTEGER PRIMARY KEY, card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE, kind TEXT NOT NULL CHECK (kind IN ('history_not_kept','created','title','body','status','project','assignee','attachment_added','attachment_removed','attachment_copied','comment_removed')), old_value TEXT, new_value TEXT, actor TEXT NOT NULL CHECK (actor IN ('person','agent','office')), actor_name TEXT, at INTEGER NOT NULL)`, index on `(card_id, id)`.
  - The script inserts one `history_not_kept` row for each existing card (FR-009 last clause). The board connection turns on `PRAGMA foreign_keys` if T12 finds it off.
  - The repository writes the activity rows in the same transaction as the card change in `insert`, `update`, `move`, and `clear_gone_links` (actor `office`), one row per changed field; the body row holds no text. Each insert keeps at most the last 500 rows of the card and removes older rows in the same transaction (Deviation 3, FR-009: accepted by the gate as an owner-proxy decision, because storage stays bounded under the agent change rate and the page shows only 500). The first row of every card is `created` or `history_not_kept`, so when the oldest kept row is neither, older rows were removed: `board.get` answers `activity_trimmed: true` then, with no new column, and the Activity section ends with "Older entries were removed; the last 500 are shown."
  - Counts are computed in `list` with `COUNT` subqueries, not kept in a column. A comment does not raise the version or the revision of the card (FR-007).
- **D11 Comment requests (FR-007, FR-008, A5).**
  - Person: `board.comment.add {card_id, text, request_key}`, `board.comment.edit {comment_id, text}` (own only), `board.comment.delete {comment_id}` (any, after the confirmation in the page); `board.get` adds `comments` (oldest first, each with `mention_ids`) and `activity` (newest first, at most 500) to its answer. Events `board.comment_changed {card_id, comment}`, `board.comment_deleted {card_id, comment_id}`, `board.activity_added {card_id, entry}`.
  - Agent: `board.get` and `board.comment.add` for a board agent and for the card assignee agent; a new read `board.mine` answers the cards of which the caller is the assignee, without their bodies, in the shape of `board.list` (decided for the owner: `board.list` of a member stays refused as 0030 tests it, so no existing refusal changes). `board.comment.edit` and `board.comment.delete` from an agent are refused and recorded. Access is checked at each request from the tree and the card (0030/A1); an archived agent is refused first (0044/FR-004). Each kept comment calls `reserve_board_change`. The comment text, and the title and note of `board.create` and `board.update`, go through the secret cleaning before they are kept (0026/FR-012 (i)).
  - An agent comment types nothing, sets no task text, adds no Needs you item and no notification, and is not announced; the announcer of the window announces only the person's comment from that window.
- **D12 Attachment storage (FR-010, FR-011).** Script `0006_card_attachments.sql`: `board_attachments(id TEXT PRIMARY KEY, card_id TEXT NOT NULL REFERENCES board_cards(id) ON DELETE CASCADE, name TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, author TEXT NOT NULL, author_agent_id TEXT, author_name TEXT, created_at INTEGER NOT NULL)`. Files live at `<data folder>/attachments/<id>`, made through `src/shared/private-fs` (readable by the owner only); the name never enters the path. A file is written to `<id>.part`, flushed, synced, and renamed, and the row is kept only after the rename, in one board lock; a failure removes the part file. At server start a sweep removes every file and part file without a row; a card delete removes its own files by id (a sweep would remove other uploads' part files). `WriteUploadPart` and finish run under the board lock. A failure before the rename removes only the part file (`discard_part`); a row that fails after the rename removes the saved file. T17 must cap the open uploads per connection (review L1) and drop a stale upload (60 s) with `discard_part`. A row whose file is missing answers `missing: true`.
  - Allowed types (A6) by the lower-case extension: `png`, `jpg`, `jpeg`, `gif`, `webp`, `pdf`, `txt`, `md`, `log`, `csv`, `json`, `yaml`, `yml`, `toml`, `diff`, `patch`, `zip`. Images and PDF also by their first bytes, checked in `BD/attachment_kind.rs` with a small table of signatures (no new dependency); text and zip files are not read beyond their type (FR-010).
  - Limits: 10 MB per file (10,485,760 bytes), 20 per card, 1 GB per office (`SUM(size)` under the board lock).
  - Person upload in parts: `board.attachment.begin {card_id, name, size}` checks name, type, size, and the counts before any byte and answers an `upload_id`; `board.attachment.part {upload_id, index, data}` with base64 parts of at most 512 KiB; `board.attachment.finish {upload_id}` checks the content signature and keeps the file. An upload with no part for 60 seconds is dropped with its part file. Read in parts: `board.attachment.read {attachment_id, offset}`. Remove: `board.attachment.delete {attachment_id}`. The activity gets `attachment_added` and `attachment_removed`; an attachment does not change the version or the changer of the card.
- **D13 Agent attachments (FR-012, A13).** Requests `board.attachment.list`, `board.attachment.add {card_id, path}`, `board.attachment.get {attachment_id}`, under the access of D11, holds, and `reserve_board_change` (each kept attachment and each copy one change).
  - Add (Unix): the working folder is the one the agent row records; the path is joined to it, canonicalized, and must stay under the canonical working folder. `metadata` of the canonical path is taken first and must be a regular file; only then is the file opened with `O_RDONLY | O_NONBLOCK | O_NOFOLLOW | O_CLOEXEC`, so a named pipe or a device is refused before the open and a swap to a pipe after the check cannot block a thread. The opened handle's `fstat` must be a regular file with the same device and inode as the metadata taken before the open, so a swap between check and open is refused. The read then goes through the handle only.
  - Copy (Unix): the working folder is opened as a directory handle with `O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC`; the copy folder `.office-attachments` is made relative to that handle (`mkdirat`, an existing one kept) and opened relative to it with `O_DIRECTORY | O_NOFOLLOW`, so a link in its place is refused at the open; the copy is created relative to the copy folder handle with `openat(O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW)`. No step uses a path after the working folder handle, so a swap of a path part between check and create cannot move the write outside the working folder. The calls come from `nix` with its `fs` feature added in `src/apps/office-harnessd/Cargo.toml` (`nix` is already a direct dependency; a feature is not a new dependency). The working folder handle itself is opened from the canonical recorded path and its `fstat` must match the `metadata` of that path (device and inode).
  - Windows: std has no stable device and inode compare and no `openat`, so the method uses only the std `OpenOptionsExt` and `MetadataExt` of `std::os::windows::fs`: every open sets `FILE_FLAG_OPEN_REPARSE_POINT` (a link or junction opens as itself, never its target) and the handle's `file_attributes` must not hold `FILE_ATTRIBUTE_REPARSE_POINT`, so any reparse point on the path is refused; a folder opens with `FILE_FLAG_BACKUP_SEMANTICS`. Add opens the file with a share mode without `FILE_SHARE_DELETE` and `FILE_SHARE_WRITE` and checks that the handle is a regular file (not a folder, not a reparse point). Copy opens the working folder, then the copy folder, as handles with a share mode without `FILE_SHARE_DELETE` and keeps them open until the copy is closed, so no path part can be renamed, removed, or replaced while the copy is written, then creates the file with `create_new` and `FILE_FLAG_OPEN_REPARSE_POINT`. A named pipe path (`\\.\pipe\`) and a UNC path are outside every working folder and are refused by their text before `canonicalize`, which would open them: only a relative path or a path from the root of a drive passes, and the answer is the one of a path outside the folder. The same rule holds for every folder that an agent names in another request. The constants come from `windows-sys` (already a dependency of `src/shared/private-fs`; T17 adds it to `office-harnessd` for Windows only, the same version, or moves the opens into `private-fs`). The tests of T17 run on the Windows CI job with these cases.
  - Names: the copy is named `<attachment id>-<visible name>` with every `/`, `\`, and leading `.` replaced by `_`. A file of that name, a link anywhere on the path, or a part that is not a folder is refused, nothing is written, and the refusal is recorded. The activity gets `attachment_copied`. The office writes nothing else in the working folder.
  - Secret cleaning (0026/FR-012 (i)): the name of an attachment that an agent adds is taken from the last part of its path and goes through the same secret cleaning as the board text of D11 before it is kept, so the attachment row, every answer, the copy name, and the `attachment_added` and `attachment_copied` activity values hold only the cleaned name (`[secret NAME]` for a granted secret value).
- **D14 Attachment views (FR-010, A9).** Image: the bytes read in parts become a `data:` address of its checked kind in an `img` with no other source. Text and `md`: plain text in a `pre`, under the size and plain text rules of 0016/FR-009, never in the 0039 frame. PDF: "Open with the system program" writes a copy into a private temporary folder of the desktop core and opens it with `open::that_detached` (command `open_attachment_copy`, PDF only, checked again in the core by its first bytes), or "Save a copy" through the save dialog of `tauri-plugin-dialog` (already a dependency). Zip: "Save a copy" only. The system program may still read a copy after the page closes, so a copy is not removed at page close: the core removes every copy in its private temporary folder at app start and at app exit, and every copy older than 24 hours at each new open, so copies do not pile up.
- **D15 Mentions (FR-015, A10).** The comment text holds a mention as a markdown link `[@Name](mention:<agent id>)`, which an agent can also write. The renderer (D3) shows a `mention:` link as a mention chip with the agent's current name (or the kept name and "deleted") only when its id is in the comment's `mention_ids`; any other `mention:` link is text. The server parses the ids from the kept text, keeps those of existing agents in `mention_ids`, and sends nothing to anyone.
- **D16 Keys (FR-016, PB-6).** On a focused card: Up, Down, Home, End inside the column; Left, Right to the card of the nearest index in the previous or next column. `Alt+Arrow`, `F2`, `Delete`, `Enter`, and `Escape` stay. In the page, `Alt+PageDown` and `Alt+PageUp` show the next and the previous card of the column; they are added to the key list beside the card widget keys. Logic in `D/modules/board/models/card-focus.ts` (pure, unit tested).
- **D17 Backup notice (0061/FR-008).** The export and import results gain the not-carried lines for comments, activity, and attachments; the card times are not carried either (D2), and an imported card shows "Created: not known", which is true for it, so the result text of 0061/FR-008 needs no new line; the coverage table of `H/bridges/backup_rules/coverage.rs` lists the new tables and columns as not carried with the reason of the 0061 row; the attachment total of a restored office starts at 0 because the attachment folder is not carried.

### Decisions taken for the owner (the owner may overturn any)

- Old and imported cards show "Created: not known" and no time for the last change; the card times are not carried in a backup (D2).
- The visible form applies to every body and comment text, not only to agent text (D5).
- The activity keeps the last 500 entries per card and the page says when older entries were removed (D10; Deviation 3 of FR-009, accepted by the gate as an owner-proxy decision).
- The card assignee agent lists its cards with a new request `board.mine`; `board.list` stays for board agents (D11).
- A PDF opens from a private temporary copy (D14).
- Mentions are markdown links with the `mention:` scheme (D15).
- The page keys are `Alt+PageDown` and `Alt+PageUp` (D16).
- The page shows in the middle of the window until the owner picks another option from the T6 mockup (A4).

## Scope

In: the board module (domain, application, infrastructure, presentation), the host board and agent paths, the secret cleaning list, the backup coverage and result texts, the desktop board module and its e2e, the desktop core opener, `docs/agent-api.md`, README, the new living spec `specs/living/task-page/SPEC.md`, and the living files of the MODIFIED entries. Out: the spec's Out of scope list; the 0039 file preview; task sessions of 0052; the backup format version.

## Phases

### Phase P1: card, page, and markdown body (T1 to T10), PR A

US1 to US4, FR-001 to FR-006, SC-001 to SC-006. The MODIFIED entries of these stories: 0027/FR-003, 0027/FR-005, 0027/A5, 0027/A11, the 0027 edge cases on markup and on the 8,192-character page, and the 0027 and 0029 Out of scope lines on visual design.

### Phase P2: comments and activity (T11 to T15), PR B

US5, US6, FR-007 to FR-009, SC-007, SC-008, the comment half of SC-012. Starts after 0074 is on `main`.

### Phase P2: attachments (T16 to T19), PR C

US7, FR-010 to FR-012, SC-009, SC-010, SC-013. Starts after PR B is merged.

### Phase P3: page extras (T20 to T21), PR D

US8 to US11, FR-013 to FR-016, SC-011, SC-014. Starts after PR C is merged.

## Tasks

### T1 Baseline and start re-read (D1)

Files: this plan if a path or a script number changed.
Steps: rebase on `main`; record the next free board script number; confirm that 0076 (`character.svelte`) and 0083 (theme tokens) are on `main`; record the gates green on the base; record the current length of the agent request allowlist in `H/server/agent_call.rs`.
Depends on: none.
Done when: the gates are green on the rebased base.

### T2 Library checks (research checks 1 to 8, D6)

Files: `specs/changes/archive/0090-task-page/research.md` (new section "Plan checks"), `src/apps/desktop/package.json`, `bun.lock`.
Steps: a release counts only when its date is at least 14 days before the day of the install; record each version and its date from the npm registry `time` map.
1. Pin `@milkdown/crepe` (7.23.1, or 7.24.0 when it has passed the cutoff) and record whether `preserveSource` exists in it; without it, write Deviation 1 into the spec: "Deviation 1 (FR-004): an edit of the body may rewrite the marks of lines that the person did not touch; an untouched body is never sent and stays byte for byte."
2. Feed the editor the 10 hostile bodies of SC-005 in a scratch page under `bun run dev`; record that no script runs and the request list of the web view stays empty. Confirm that the pinned version can replace the rendering of the link mark and the image node through the schema extension of the commonmark preset (D6 editor document), and record that with the replacement the editor DOM holds no `<a href>` with a scheme other than `http`, `https`, or `mailto` and no `<img>`.
3. Pin `micromark-extension-gfm`, `mdast-util-from-markdown`, and `mdast-util-gfm` to releases on or before the cutoff and record each date.
4. Paste HTML (the 10 hostile texts as `text/html`) and an image; record that 0 HTML elements are kept and that the image does not reach the document.
5. Build with only the features of D6 and record the added size of the built app (gzip) and the time to open a page with an 8,192-character body (target: under 300 ms on the developer machine; a miss is recorded, not a blocker).
6. Record that the opener needs no new dependency (`open` is in the desktop core).
7. Is T4 (the renderer filter), run there.
8. Record whether the editor keeps bidirectional and zero-width characters as they are, and that the decoration of D6 shows them without a change of the kept text.
9. Round trip (FR-004): for each of the 20 plain notes of SC-006 and the 10 hostile texts of SC-005, parse the text into the editor, make a one-word edit (one word added at the end of the first paragraph), and serialize it; record that every run of letters of the text outside the edit is in the output, in order (30 of 30). A lost run is a new deviation: write it into the spec and send it to the gate before T9; it is not a part of Deviation 1.
If check 2 or 4 fails and no setting closes it, take the fallback of D6, run checks 2, 4, 5, 8, and 9 again on Carta-md, and write Deviation 2 into the spec; Deviation 2 goes back to the gate before T9 because it reverses Q3.
Depends on: T1.
Done when: `research.md` has a result for checks 1 to 6, 8, and 9, the dependencies are pinned exactly with `bun add --exact`, and the spec holds every deviation that a check found.

### T3 Card times (D2, FR-002, FR-003) [parallel with T4, T5, T6]

Files: `BI/persistence/migrations/0003_card_times.sql`, `migrations/mod.rs`, `BD/card.rs`, `BI/persistence/board_repository.rs` (+ tests), `backup_store.rs`, `BP/mappings/board_json.rs`, `H/bridges/backup_rules/coverage.rs`, `HT/agent_secrets_redaction.rs`, `HT/board.rs`.
Tests first: insert sets both times; an update, a move, and a clear of a gone link set `changed_at` and keep `created_at`; an old row reads both null; `board.list`, `board.get`, and `board.card_changed` carry both; the coverage and redaction registries pass with the two columns.
Depends on: T1.
Done when: `cargo test -p board-domain -p board-infrastructure -p board-presentation` and `cargo test -p office-harnessd --test board --test agent_secrets_redaction --test office_backup_coverage` pass.

### T4 Renderer, excerpt, visible form (D3, D4, D5, FR-005, FR-006, SC-004, SC-005, SC-006) [parallel with T3, T5, T6]

Files: `D/modules/board/models/markdown.ts` (+ `.spec.ts`), `visible-body-text.ts` (+ `.spec.ts`), `D/modules/board/components/markdown-view.svelte`.
Tests first: the 9 elements of US4/S2 map to their nodes (9 of 9); the 10 hostile texts of SC-005 give only text nodes or allowed links (10 of 10), with the scheme cases `JaVaScRiPt:`, `&#106;avascript:`, `%6Aavascript:`, a leading tab or NUL, `data:`, `file:`, a relative address, `irc:`, and `xmpp:` all text; an image is `alt (address)`; a single line break is a hard break; 20 plain notes of SC-006 keep every run of letters in order (20 of 20); an excerpt has no marks and is empty for `---` and `#`; each bidi and zero-width character has a visible sign and line feed and tab stay.
Depends on: T2 (pinned parser versions).
Done when: `bun test src/modules/board` passes and `markdown-view.svelte` has no `{@html}`. Independent review of the diff.

### T5 Link opener in the desktop core (D7, FR-005, SC-005) [parallel with T3, T4, T6]

Files: `DC/body_links.rs` (+ `body_links.tests.rs`), `DC/navigation_guard.rs` (+ `navigation_guard.tests.rs`), `DC/commands.rs`, `DC/main.rs`, `D/modules/board/services/link-opener.ts` (+ `.spec.ts`).
Tests first: `http`, `https`, `mailto` accepted, with upper case schemes; `file:`, `javascript:`, `data:`, `ftp:`, `about:`, an empty address, and an address with a leading space refused (SC-005, the 2 refusals of the last row among them); the navigation guard's pure check allows the app origin of each platform and the dev server origin and refuses `https://example.com`, `file:///etc/passwd`, `data:text/html,x`, and `javascript:x`; the new-window check refuses every request (or, without a handler, the source test finds no `window.open` and no `target=` in the board module).
Depends on: T1.
Done when: `cargo test` in `src/apps/desktop/src-tauri` passes (where the system libraries exist; CI otherwise) and `bun test src/modules/board/services` passes.

### T6 Page mockup (A4, User experience) [parallel with T3, T4, T5]

Files: `specs/changes/archive/0090-task-page/mockup/card-page.html` (one self-contained file, theme tokens of 0083 copied as variables, Light and Dark).
Steps: three options (page in the middle, page at the side, full view) with the card look of FR-002 and every state of the spec's User experience; send the owner the path. The build does not wait: T7 builds the middle option.
Depends on: T1.
Done when: the file opens offline and shows the three options in both themes.

### T7 Card look and whole-card click (D8, FR-001, FR-002, SC-001, SC-002)

Files: `D/modules/board/models/card-click.ts` (+ `.spec.ts`), `D/modules/board/models/board.ts` (times, counts defaulting to 0, excerpt), `board-card.svelte`, `board-column.svelte`, `services/board-service.ts`, `E/support/mock-core.ts` (times and counts on cards), `E/support/board-page.ts`, `E/board.spec.ts`.
Tests first: `isOpeningClick` for a click, a 5 px move, a drag, a selection, and a click inside Actions; e2e SC-001 (10 cards, 5 parts each, 50 of 50 opens; Actions 0 of 10; 10 drags move and open 0; 10 selections open 0); SC-002 (6 parts, the title-only card, axe contrast checks in Light and Dark for 8 of 8 measures, 0 sideways scroll at 360 px and at 200% zoom); assignee picture from `character.svelte` or initials; relative time with the full date for assistive technology and on hover.
Depends on: T3, T4.
Done when: `bun test src` and the board e2e specs pass.

### T8 Card page (D9, FR-003, SC-003)

Files: `D/modules/board/components/card-page.svelte`, `card-details.svelte` (removed), `card-form.svelte` (New card only), `views/board-view.svelte`, `state/board-controller.ts` (+ `.spec.ts`), `E/board-editing.spec.ts`, new `E/board-card-page.spec.ts`.
Tests first: the order of FR-003 (title, 5 rows, body; 1 of 1); edit of title, body, status, assignee, project with Save and Cancel; a refused text names the field and the rule and keeps the text; a conflict keeps the text; the discard question; Escape and Close return focus to the card; a change by another window and by an agent shows within 2 seconds (10 of 10 each, mock events, SC-013 first part); a deleted card shows the deleted state; keyboard only: open, edit title and body, save, close with 0 pointer actions (SC-003).
Depends on: T7.
Done when: `bun test src` and the board e2e specs pass.

### T9 Body editor (D6, FR-004, FR-005, SC-004, SC-005)

Files: `D/modules/board/components/markdown-editor.svelte`, `card-page.svelte`, `D/modules/board/models/markdown-paste.ts` (+ `.spec.ts`), `E/board-markdown.spec.ts`.
Tests first: typing markdown and using the editor's formatting keep markdown text; open and close with no edit sends 0 body changes, and a body of an agent stays byte for byte after a title-only edit (SC-004); the 10 hostile texts in the editor run nothing and the request record of the web view shows 0 network and 0 disk requests (SC-005 editor row); in the editor, a click, a Ctrl+click, and a middle click of each hostile link (`javascript:`, `data:`, `file:`, a relative address) leave the window on its page, open nothing, and the editor DOM holds no `<a href>` for them; a `data:` image in the body shows as the text `alt (address)` and the editor DOM holds 0 `<img>`; a one-word edit of each of the 20 SC-006 notes and the 10 hostile texts keeps every run of letters outside the edit (30 of 30, the T2 check 9 set); a paste of the 10 as HTML keeps 0 HTML elements (10 of 10); an image paste puts nothing in the document and shows the reason; Tab leaves the editor; the label names the field.
Depends on: T2, T4, T8.
Done when: the e2e spec passes with the full `bun run e2e`. Independent review of the diff.

### T10 P1 docs, living spec, QA, ship PR A

Files: `specs/living/task-page/SPEC.md` (new living capability: FR-001 to FR-006 of 0090 and their SC), `specs/living/task-board/SPEC.md` (0027/FR-003, 0027/FR-005, 0027/A5, 0027/A11, the two edge cases, the two Out of scope lines on visual design, each with "(modified by 0090)"), `docs/agent-api.md` (the note is markdown; the new answer fields), `specs/changes/archive/0090-task-page/qa-report.md` (P1 section).
Steps: hands-on run in a scratch office: each scenario of US1 to US4 once, the SC-005 rows by hand with the network panel of the web view, screenshots of each card and page state in both themes.
Depends on: T3 to T9.
Done when: Final verification of P1 passes and the P1 rows of Traceability have evidence.

### T11 P2 start re-read (start gate)

Files: this plan if a path changed.
Steps: confirm 0074 is on `main` and rebase; copy the living text of 0002/FR-008 and 0007/FR-007 as 0074 left it into the task notes; record the next free board script number.
Depends on: PR A merged, 0074 merged.
Done when: the gates are green on the rebased base.

### T12 Comment and activity storage (D10, FR-007, FR-009, SC-008)

Files: `BI/persistence/migrations/0004_card_comments_activity.sql`, `migrations/mod.rs`, `BD/comment.rs`, `BD/comment_text.rs`, `BD/activity.rs` (+ `.tests.rs` each), `BA/common/interfaces/board_store.rs` (comment and activity methods), `BA/services/add_comment.rs`, `edit_comment.rs`, `delete_comment.rs` (+ tests), `create_card.rs`, `update_card.rs`, `move_card.rs`, `clear_gone_links.rs`, `delete_card.rs`, `BI/persistence/board_repository.rs` (+ tests), `H/bridges/backup_rules/coverage.rs`, `HT/agent_secrets_redaction.rs` (comment `text` and activity `old_value`/`new_value` class `frame`, names `derived`, the rest `other`).
Tests first: 4,000 characters kept, 4,001 and blank refused with the rule named, the 501st refused; a comment leaves version and revision; one activity row per changed field of each use case, the body row without text, the office as actor of a cleared link; a pre-existing card has the `history_not_kept` row; after 501 changes 500 rows are kept, the `created` row is gone, and `activity_trimmed` is true (false at 500 rows and for a card with its first row kept); delete of a card removes its comments and activity; counts in `list`.
Depends on: T11.
Done when: `cargo test -p board-domain -p board-application -p board-infrastructure` and the two registry tests pass.

### T13 Comment requests, agent access, secret cleaning (D11, FR-007, FR-008, SC-007, SC-012) [parallel with T14 after T12]

Files: `BP/contracts/board_requests.rs`, `fields.rs`, `BP/handlers/board_handlers.rs` (+ tests), `BP/mappings/board_json.rs` (new events, `comments`, `activity`), `H/server/board_requests.rs`, `H/server/agent_board.rs` (assignee access, `board.mine`, comment requests, refusals), `H/server/agent_call.rs` (allowlist, secret cleaning of board text), `H/bridges/board_journal.rs`, new `HT/board_comments.rs`, `HT/board_agent_comments.rs`.
Tests first: SC-007 (person, board agent, and assignee comment, 3 of 3 in a second connection within 2 seconds; an open body edit still saves; the three refusals; 3 member requests refused and recorded; 0 Needs you items, 0 notifications, 0 terminal inputs, 0 announcements of agent comments); `board.mine` answers only the assignee's cards without bodies; an agent edit or delete of a comment refused and recorded; an archived assignee refused; the 21st of 21 comments in 60 seconds refused by the rate limit; an agent comment and an agent body holding a granted secret value kept and answered with `[secret NAME]` (2 of 2, SC-012).
Depends on: T12.
Done when: `cargo test -p board-presentation` and `cargo test -p office-harnessd --test board_comments --test board_agent_comments --test board_agent --test board` pass. Independent review of the diff.

### T14 Backup notice (D17, 0061/FR-008, SC-012) [parallel with T13 after T12]

Files: the export and import result builders of the backup module and the host bridge, the desktop office backup result view, `HT/office_backup.rs`, `E/office-backup.spec.ts`.
Tests first: the export result and the import result name comments, activity, and attachments as not carried (2 of 2); the coverage test passes.
Depends on: T12.
Done when: `cargo test -p office-harnessd --test office_backup --test office_backup_coverage` and the backup e2e spec pass.

### T15 Comments and Activity in the page, ship PR B (FR-007, FR-009, SC-007, SC-008)

Files: `D/modules/board/components/comment-list.svelte`, `comment-box.svelte` (the editor of T9 in a compact mode), `activity-list.svelte`, `card-page.svelte`, `board-card.svelte` (comment count), `models/board.ts`, `services/board-service.ts`, `state/board-controller.ts`, `E/support/mock-core.ts`, new `E/board-comments.spec.ts`, `E/board-activity.spec.ts`; living files: `specs/living/task-page/SPEC.md` (FR-007 to FR-009), `specs/living/task-board/SPEC.md` (0027/PB-4, 0028/PB-3, 0029/PB-3, 0030/FR-001, 0030/FR-002, 0030/PB-3 with their comment clauses only; 0029/FR-004 with the comment count; the 0027 and 0030 Out of scope lines, the 0029 Out of scope line "Labels, due dates, ..." ("comments come in 0090"), and the 0027 unauthorized edge case), the living files of 0002/FR-008 and 0007/FR-007 (comment clauses added to the 0074 text), 0026/FR-012 (i) (title, body, comment), the 0061 row and 0061/FR-008, `docs/agent-api.md`, README, `qa-report.md` (P2 section).
Tests first: the author line sits outside the rendered text, so a comment that starts "You, 5 minutes ago" shows under its author; own edit and delete; delete of an agent comment after a confirmation naming the author; the cap state; the empty states; the person's own comment announced once in its window; Activity of SC-008 shows 7 entries newest first in the page once PR C adds the attachment rows (here: the 5 entries of the card, move, assignee, body, and comment removed); a card with `activity_trimmed` shows "Older entries were removed; the last 500 are shown." at the end of Activity; SC-005 comment row: the 10 hostile texts as comments, rendered in the list and in the compact comment editor, run nothing, the request record of the web view shows 0 network and 0 disk requests, a click, a Ctrl+click, and a middle click of each hostile link leave the window on its page, and a paste of the 10 as HTML into the comment editor keeps 0 HTML elements (10 of 10 in each); the card delete confirmation names the comment count ("3 comments") as 0029/FR-004 as modified in PR B; the 0029 Out of scope line "Labels, due dates, ..." reads "comments come in 0090" in the living file.
Depends on: T13, T14.
Done when: Final verification of P2 passes; the MODIFIED entries of P2 hold only the clauses of their stories.

### T16 Attachment domain and storage (D12, FR-010, FR-011, SC-009, SC-013)

Files: `BD/attachment_kind.rs`, `BD/attachment_name.rs` (+ `.tests.rs`), `BI/persistence/migrations/0006_card_attachments.sql`, `migrations/mod.rs`, `BI/attachments/attachment_files.rs` (+ tests; part file, sync, rename, sweep, through `private-fs`), `BA/common/interfaces/board_store.rs`, `BA/common/interfaces/attachment_files.rs`, `BA/services/begin_upload.rs`, `finish_upload.rs`, `delete_attachment.rs` (+ tests), `delete_card.rs` (files after commit), `H/bootstrap/board_services.rs` (attachment folder, start sweep), the two registries.
Tests first: the 6 allowed files of SC-009 kept; 10 MB plus 1 byte, `.sh`, SVG, a `.png` with script content, the 21st file, and a file past the office total refused with the rule named, each leaving 0 files; `../../x.png` kept under its id; a write that fails half way (a fake that fails after the first part) leaves 0 bytes (SC-013); a removed file answers missing and its row can be removed; a card delete leaves 0 of its files; the start sweep removes an orphan and a part file; file modes are owner-only on Unix.
Depends on: PR B merged.
Done when: `cargo test -p board-domain -p board-application -p board-infrastructure` and the registry tests pass. Independent review of the diff.

### T17 Attachment requests and agent files (D12, D13, FR-012, SC-010) [parallel with T18 after T16]

Files: `BP/contracts/board_requests.rs`, `BP/handlers/board_handlers.rs` (+ tests), `BP/mappings/board_json.rs`, `H/server/board_requests.rs`, `H/server/agent_board.rs`, `H/server/agent_call.rs` (secret cleaning of the attachment name), new `H/bridges/agent_attachment_files.rs` (+ tests; working folder checks, copy folder, the Unix and Windows methods of D13), `src/apps/office-harnessd/Cargo.toml` (`nix` feature `fs`; `windows-sys` for Windows at the version of `private-fs`), `HT/board_attachments.rs`, `HT/board_agent_attachments.rs`.
Tests first: upload in parts for a 10 MB file; a stale upload dropped after 60 seconds; read in parts; SC-010 (add from the working folder kept; outside path, an outside link, and a named pipe refused and recorded, 3 of 3; a copy lands in the copy folder with its path in the answer and one activity entry; copies of `../x`, `.git/hooks/pre-commit`, and `.claude/settings.json` land with no separator and no leading dot, 3 of 3, and 0 files change outside the copy folder; an overwrite and a copy folder that is a link refused, 2 of 2; the 21st of comments, attachments, and copies in 60 seconds refused); the named pipe answers its refusal at once and no blocking thread waits on it (the test has a time limit of 2 seconds and opens no writer); a regular file swapped for a pipe or a link after the metadata check is refused by the handle compare (a test hook between check and open); a copy folder swapped for a link to an outside folder after the working folder handle is open writes 0 files outside the working folder; `/home/user/.ssh/id_rsa` refused; an archived assignee refused; a card deleted after a copy leaves the copy; an agent file whose name holds a granted secret value shows `[secret NAME]` in `board.attachment.list`, in the answer of the add, in the person's `board.get`, in the copy name, and in the `attachment_added` and `attachment_copied` activity values (5 of 5, 0026/FR-012 (i)); on Windows (CI job), a junction and a file link in the path refused and the copy folder held against rename while the copy is written.
Depends on: T16.
Done when: `cargo test -p office-harnessd --test board_attachments --test board_agent_attachments` pass. Independent review of the diff.

### T18 Attachments in the page and the desktop core (D14, FR-010, US7) [parallel with T17 after T16]

Files: `D/modules/board/components/attachment-list.svelte`, `attachment-preview.svelte`, `card-page.svelte`, `board-card.svelte` (attachment count), `markdown-editor.svelte` (image paste to the attachment flow), `services/board-service.ts` (parts), `state/board-controller.ts`, `DC/attachment_copies.rs` (+ tests; `open_attachment_copy` for PDF only, private temporary folder), `DC/commands.rs`, `DC/main.rs`, `E/support/mock-core.ts`, new `E/board-attachments.spec.ts`.
Tests first: picker, drop, and paste add files with name, type, size, author, and time; a refused file names the file and the rule; the image shows inside the page from a `data:` address and the request record shows 0 other loads; text and `md` show as plain text; a PDF offers Open and Save a copy; a zip offers only Save a copy; a missing file shows missing with Remove; remove after a confirmation; the card delete confirmation names "3 comments and 2 attachments"; the core refuses a non-PDF content for Open; the core removes its temporary copies at start, at exit, and those older than 24 hours at a new open.
Depends on: T16.
Done when: `bun test src`, the attachment e2e spec, and the desktop core tests pass.

### T19 P2 attachments close, ship PR C

Files: `specs/living/task-page/SPEC.md` (FR-010 to FR-012), `specs/living/task-board/SPEC.md` (the attachment clauses of 0027/PB-4, 0028/PB-3, 0029/PB-3, 0030/FR-001, 0030/FR-002, 0030/PB-3, and 0029/FR-004, now word for word as the spec), the living files of 0002/FR-008 and 0007/FR-007 (attachment clauses, re-read on `main` first), 0026/FR-012 (i) (attachment name, cleaned in T17), `docs/agent-api.md`, README, `qa-report.md` (P2 attachments section, SC-008 with all 7 entries).
Depends on: T17, T18.
Done when: Final verification of P2 attachments passes and every MODIFIED entry of P1 and P2 reads as the spec.

### T20 In-place properties, toolbar and block list, mentions, arrow keys (D15, D16, FR-013 to FR-016, SC-011, SC-014)

Files: `card-page.svelte` (in-place rows and title), `markdown-editor.svelte` (Crepe toolbar and block list features on, accessible names, an `aria-live` region for the active choice if the feature has none), `D/modules/board/components/mention-list.svelte`, `comment-box.svelte`, `models/markdown.ts` (mention nodes), `models/card-focus.ts` (+ `.spec.ts`), `board-card.svelte`, `board-column.svelte`, `BD/comment.rs` and `BA/services/add_comment.rs` (mention ids from the text), `HT/board_agent_comments.rs`, new `E/board-page-extras.spec.ts`.
Tests first: SC-011 with the keyboard alone (in-place Status, Assignee, Project; bold by toolbar and `Ctrl+B`, kept `**word**`; a `/` task list, kept line `- [ ] `; a mention; arrow keys, Home, End); a comment that mentions 2 agents sends 0 directives, 0 terminal inputs, 0 task text changes, and the agent read answers both ids (2 of 2); a mention of an agent that is not a board agent or the assignee gives no access; SC-014 (toolbar, block list, and active choice announced, 3 of 3; 6 of 6 keys on a 3 by 5 board; next and previous in the page, 2 of 2); Escape restores an in-place value.
Depends on: PR C merged.
Done when: `bun test src`, the new e2e spec, and `cargo test -p board-domain -p board-application -p office-harnessd --test board_agent_comments` pass.

### T21 P3 close, living specs, ship PR D

Files: `specs/living/task-page/SPEC.md` (FR-013 to FR-016, every SC), `qa-report.md` (P3 section, owner-facing summary of the decisions taken for the owner), the change folder moved to `specs/changes/archive/0090-task-page`, the spec status `shipped`.
Steps: the full hands-on run of every US scenario in a scratch office; the follow-up item of A8 (carry comments, activity, and attachments in the next backup format) written into the spec's follow-ups.
Depends on: T20.
Done when: Final verification passes and the Traceability table has evidence in every row.

## Commit strategy

`commits: per-task`: one commit per task, staged by name, Conventional Commits. A task that a review sends back gets a new commit, not an amend of a pushed one.

| Task | Message |
| --- | --- |
| T1 | `docs(plan): record the start re-read of the task page (0090)` (only if the plan changed) |
| T2 | `build(desktop): pin the markdown editor and parser for the task page` |
| T3 | `feat(board): keep when a card was made and last changed` |
| T4 | `feat(desktop): render a card body as safe markdown` |
| T5 | `feat(desktop): open web and mail links of a card body in the system program` |
| T6 | `docs(spec): add the card page mockup (0090)` |
| T7 | `feat(desktop): open a card from anywhere on it and show more at a glance` |
| T8 | `feat(desktop): show a card as a page` |
| T9 | `feat(desktop): edit the card body with a markdown editor` |
| T10 | `docs(spec): ship the card page into the living specs (0090)` |
| T11 | `docs(plan): record the start re-read of the comments phase (0090)` (only if the plan changed) |
| T12 | `feat(board): keep comments and the activity of each card` |
| T13 | `feat(board): let people and agents comment on a card` |
| T14 | `feat(backup): say that card comments, activity, and attachments are not carried` |
| T15 | `feat(desktop): show comments and activity on the card page` |
| T16 | `feat(board): keep files attached to a card` |
| T17 | `feat(board): let agents attach files and get copies` |
| T18 | `feat(desktop): attach, show, and save card files` |
| T19 | `docs(spec): ship card attachments into the living specs (0090)` |
| T20 | `feat(desktop): change card fields in place, format with a toolbar, mention agents, and walk the board with arrow keys` |
| T21 | `docs(spec): ship the task page (0090)` |

## Dependencies

- P1: T1, then T2, T3, T5, T6 in parallel; T4 after T2; T7 after T3 and T4; T8 after T7; T9 after T2, T4, T8; T10 after T3 to T9.
- P2: PR A merged and 0074 merged, then T11; T12 after T11; T13 and T14 in parallel after T12; T15 after T13 and T14.
- P2 attachments: PR B merged, then T16; T17 and T18 in parallel after T16; T19 after both.
- P3: PR C merged, then T20, then T21.
- External: 0074 before PR B (spec Context). 0076 and 0083 on `main` for T7 (T1 confirms).

## QA and evidence

- Scratch data folder, scratch `HOME`, a scratch office with a CEO, a lead, a member that is the assignee of one card, and a member that is not; stub agent programs for the agent requests. Never the owner's office database, `.env`, or CLI configuration.
- Each SC gets a host test or an e2e test (Traceability), and the hands-on runs of T10, T15, T19, and T21 record each US scenario once, with screenshots of every state of the spec's User experience in Light and Dark.
- SC-005 by hand as well: the network panel of the web view in a dev build shows 0 requests for the 10 hostile texts in the body, a comment, and the editor.

## Final verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --exclude office-harness-desktop -- -D warnings`, clippy of the desktop core where the system libraries exist, `cargo test --workspace`, `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`, `bun run build` (the bundle size of T2 recorded again for PR A).
- CI green on Linux, macOS, and Windows for each PR.
- The Traceability rows of the phase have evidence; the independent reviews of T4, T9, T13, T16, and T17 are recorded.

## Rollback

Each PR reverts on its own, the last first. Scripts 0003 to 0005 only add nullable columns and new tables; an older build refuses a newer database (`DatabaseTooNew`), so a rollback restores a copy of the data folder made before the upgrade. The attachment folder is in the data folder and goes with that copy. Copies that agents got are their files and stay. The opener and the attachment commands of the desktop core go with the revert of their PR.

## Traceability

| Item | Tasks | Evidence |
| --- | --- | --- |
| FR-001 | T7 | `card-click.spec.ts`, e2e SC-001 |
| FR-002 | T3, T7, T15, T18 | e2e SC-002, counts |
| FR-003 | T8 | `board-card-page.spec.ts` |
| FR-004 | T2, T9 | `board-markdown.spec.ts`, research check 1 |
| FR-005 | T4, T5, T9, T15 | `markdown.spec.ts`, `body_links.tests.rs`, `navigation_guard.tests.rs`, e2e SC-005 (body, comment, editor), hands-on |
| FR-006 | T4 | SC-006 table |
| FR-007 | T12, T13, T15 | `board_comments`, e2e comments |
| FR-008 | T13 | `board_agent_comments` |
| FR-009 | T12, T15, T19 | repository tests, e2e activity |
| FR-010 | T16, T18 | domain tests, e2e attachments |
| FR-011 | T16 | storage tests |
| FR-012 | T17 | `board_agent_attachments` (Unix and Windows CI), secret name test |
| FR-013 | T20 | e2e page extras |
| FR-014 | T20 | e2e page extras, screen reader names |
| FR-015 | T20 | e2e, `board_agent_comments` mentions |
| FR-016 | T20 | `card-focus.spec.ts`, e2e |
| SC-001 | T7 | e2e |
| SC-002 | T7 | e2e with axe in both themes |
| SC-003 | T8 | e2e keyboard |
| SC-004 | T9 | e2e |
| SC-005 | T4, T5, T9, T10, T15 | unit, e2e body and editor rows (T9), e2e comment row (T15), hands-on |
| SC-006 | T4 | unit |
| SC-007 | T13, T15 | host, e2e |
| SC-008 | T12, T15, T19 | repository tests, e2e |
| SC-009 | T16, T18 | domain and storage tests, e2e |
| SC-010 | T17 | host |
| SC-011 | T20 | e2e, host |
| SC-012 | T10, T13, T14, T15, T19 | existing suites green, secret test, backup tests |
| SC-013 | T8, T16 | e2e live update, storage failure tests |
| SC-014 | T20 | e2e |
| PB-1 | T3, T8, T12 | existing board suites unchanged |
| PB-2 | T13 | 0 Needs you items and notifications |
| PB-3 | T13, T20 | 0 terminal inputs, task text, directives |
| PB-4 | T4, T9, T18 | request record 0 network loads |
| PB-5 | T3, T13, T17 | existing agent board tests unchanged, fields only added |
| PB-6 | T8, T20 | keyboard e2e, widget keys unchanged |
| PB-7 | T4 | file preview untouched, `marked` not used by the board |

## Deviations

- Deviation 1 (FR-004) only if T2 finds no `preserveSource`; it covers rewritten marks only, never lost text (T2 check 9).
- Deviation 2 (A3) only if T2 takes the editor fallback; it goes back to the gate before T9 because it reverses Q3.
- Deviation 3 (FR-009), recorded now, in the spec as well: the activity of a card keeps only its last 500 entries, and older entries, its creation entry included, are removed; the page says "Older entries were removed; the last 500 are shown." when that happened. Accepted by the plan gate as an owner-proxy decision: storage stays bounded under the agent change rate, and the page shows only 500 entries anyway.
- Found in PR C (T16 to T18):
  - `request_key` was added to `board.comment.add` (migration 0005), as a condition of the owner, so a retried comment is kept once.
  - A `WriteUploadPart` service was added for the upload in parts (D12).
  - A request of the person for attachments follows D12.
  - The copy reopens the file through `/proc/self/fd`: the `nix` call `openat` returns a `RawFd`, and `unsafe_code` is forbidden.
  - A short copy file that a crash left is not swept (L3).
  - "Save a copy" is a second desktop command, `save_attachment_copy`.
  - Pasting an image into the description or a comment now uploads it as an attachment; two board-markdown e2e tests changed for it.
- Found in PR D (T20):
  - Deviation 5 (FR-015), recorded in the spec as well: an edited comment keeps the mention of an agent that was deleted since. D15 kept only existing agents, which would turn such a mention into plain text at the next edit.
  - The toolbar is our own component. The toolbar of the library acts on a pointer press only, so Enter or Space on its buttons does nothing (SC-011). The block list is the one of the library, with roles, names, and a spoken active choice added.
  - The toolbar replaces the floating one, so it is always shown above the editor. A link has its own address field, which refuses what the renderer would not open.
  - A comment has the toolbar and no list on `/`, as the comment box of PR B.
  - The editor writes `-` for a list, as SC-011 asks; the library writes `*`.
  - The frame of the window (`src/apps/desktop/src/shell/window.svelte`, outside the files of T20) can no longer scroll, because focus on a low card shifted the whole window. Found by the hands-on run of T21.
  - The title changes through a "Change title" button beside it, because the heading itself takes the first focus of the page.
- The run adds any other here and in the spec.

## Risks

- **Editor on hostile input:** a ProseMirror schema may still keep an HTML node from a paste or a parse. T2 checks it before any product code, and the fallback of D6 keeps FR-005 whole at the cost of the what-you-see feel.
- **Editor rewrites:** without `preserveSource`, an edit may change the marks of untouched lines (Deviation 1). An untouched body is never sent, so agent text is safe unless the person edits it.
- **Bundle size:** the editor adds the most code of this change; T2 records it, and `CrepeBuilder` keeps only the features in use.
- **0074 order:** PR B and PR C wait for 0074. If 0074 slips far, P1 still ships alone, as the spec allows.
- **Editor links:** the editor's own link and image rendering could put a hostile address in the DOM. D6 replaces both renderings, and the core navigation guard of D7 refuses any navigation away from the app origin.
- **Attachment paths:** a check-then-open race, a named pipe, or a link in the copy path. D13 checks the file type before a non-blocking, no-follow open, compares the opened handle with the checked metadata, and creates the copy relative to directory handles on Unix and through held, reparse-point-refusing handles on Windows; T17 runs on the Windows CI job and gets an independent review.
- **Windows links to a network path:** a network, device, or pipe path is refused by its text, but a link on a drive can still point to a network path, and `canonicalize` follows it before the working-folder check. Making such a link needs developer mode or a privilege. A drive letter that is mapped to a network share also passes. A follow-up can resolve the path on Windows without following links.
- **Windows tests not run here:** the Windows tests of T17 (junction, file link, held copy folder) and the walk through held handles were written but not run on Linux. The Windows CI job checks them.
- **Disk use:** 1 GB of attachments per office in the data folder; the sweep at start removes what a crash left.
