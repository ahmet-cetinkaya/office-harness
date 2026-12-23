---
status: completed
spec: specs/changes/active/0091-workspace-references/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (on the owner's behalf; the plan passed an independent review at 505af8f on 2026-12-20, which accepted OD-1 to OD-7 as owner-proxy decisions; the owner may overturn it)
approved_at: 2026-12-20
---

# Plan: Files and a live diff beside the agent terminal, and line references sent in one go (0091)

## Summary

The file view of an agent (Files, Changes, History) moves from an agent tab into a workspace tab of the middle region, so the agent's terminal stays attached in the agent region while the person reads. The Changes part loads again by itself while it shows. The person selects lines in a file tab or a diff, collects them as references in a tray of that agent, and sends the tray as one message that the office types and submits through the directive queue of 0012.

**What you get:**

- A workspace tab per agent in the file tab group of 0082, opened by a "Files" action in the agent region header; the Files agent tab goes (A2).
- A file view state that lives as long as its workspace tab, so its part, folders, open file or diff, and Changes choice stay while the tab does not show.
- Live loads of the Changes part with a back-off of twice the last load, a pause while lines are selected, and a kept top line.
- A line cursor and a line selection in a plain text file tab, in the Source choice of a markdown or html file tab, and in a diff, with "Add reference", "Add hunk", and Ctrl+Shift+R.
- A tray per agent per window, shown as a tray bar between the agent region header and the agent tabs, with notes, order, a message field, and Send.
- One new request `agent.references.send`, one new queue entry kind `references`, one new event `agent.references.settled`, one new action kind, and one additive field `head` on the `agent.files.changes` answer.
- A stale check of each reference every 5 seconds while the tray list shows and at Send.

**Why this approach:** the file view, the file tabs, and the queue already exist and already hold every rule that PB-1 to PB-3 keep. The plan moves the view, keeps its state in the window as the file tab previews already are kept (`D/shell/window.svelte:244-265`), and adds the references message as one more person entry of the queue, next to the answer of 0055, so the delivery conditions, the Enter rule, the wake, the waiting list, and the withdraw come with it. The server builds the message, because it knows the CLI of the agent, checks the paths against the root (0016/FR-003), and owns the text rule of a directive.

**What it will not do:** the spec's Out of scope list. No new table, no stored tray, no stored workspace tab, no setting, no new dependency, no change to the agent connection.

**Shape of the work:** 16 tasks in two phases, two PRs in order. Phase 1 is US1 and US2 (the proposed 0091a); phase 2 is US3 to US5 (0091b), as the spec's Out of scope says. **Effort:** L for phase 1, XL for phase 2. T9 and T10 (the queue kind and the send path) get an independent review of their diff.

**Open owner decisions:** none block the plan. The decisions that the plan takes for the owner are listed under Decisions; the owner may overturn any.

## Goal

Every FR, SC, and PB of `specs/changes/active/0091-workspace-references/SPEC.md`, proven by unit, host, and e2e tests and by a hands-on run in a scratch office with stub CLIs, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `AD/` = `src/modules/agent/domain/src`, `AA/` = `src/modules/agent/application/src`, `AI/` = `src/modules/agent/infrastructure/src`, `AP/` = `src/modules/agent/presentation/src`, `HA/` = `src/modules/hierarchy/application/src`, `HI/` = `src/modules/hierarchy/infrastructure/src`, `AU/` = `src/modules/audit/domain/src`, `H/` = `src/apps/office-harnessd/src`, `HT/` = `src/apps/office-harnessd/tests`, `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-20 at the spec head `9d47730`, whose base is `main` `9000f77`.

- **Agent tabs:** `AGENT_TABS = ["terminal", "details", "settings", "files"]` (`D/modules/notification/models/last-view.ts:3`); an unknown stored `agent_tab` already falls back to the terminal (`last-view.ts:82-83`). `TAB_LABELS` and `ARCHIVED_AGENT_TABS` in `D/shell/agent-region/agent-region-model.ts:19-27`. The Files branch mounts `FileBrowser` in `D/shell/agent-region/selected-agent.svelte:271-281` with `onopenfile`, `projectFolder`, `launchEditor={openInEditor}`, and `worktree`; `onopenfile` comes from `agent-region.svelte:171`. The header is `D/shell/agent-region/agent-header.svelte` (134 lines). Tests that name the Files agent tab: `D/shell/agent-actions.spec.ts:52,123,129`, `D/shell/window-state.spec.ts:106,181,195`, `D/shell/agent-region/agent-region-model.spec.ts:106-118`, `D/shell/last-view-writer.spec.ts:26,53,55`, `D/modules/notification/models/last-view.spec.ts:88`, and the e2e specs `agent-region`, `file-view`, `branch-compare`, `code-editor`, `view-tab-reorder`, `agent-definition`.
- **Terminal:** leaving the Terminal tab unmounts `TerminalView`, which detaches and disposes (`D/modules/terminal/views/terminal-view.svelte:423-435`). Nothing changes there: the workspace tab never takes the agent region.
- **File tabs:** `FileTab {agentId, path}`, `fileTabKey`, `openFileTab`, `closeFileTab`, `moveFileTab`, and `forgetMissingAgent` (which closes the file tabs of a deleted or archived agent) in `D/shell/window-state.ts:52-56,159-219,318-340`; the store `D/shell/window-store.svelte.ts:58-71`; the tab strip `D/shell/view-tabs.svelte` (`FileTabItem`, the file group at `:450`); the render in `D/shell/window.svelte:232-280,461-468` with one `FilePreviewState` per open file tab in a plain map. Workspace tabs and file tabs are not stored (`toLastView`, `window-state.ts:382-395`).
- **File view state:** `createFileViewState(service, agentId, openFile, hasOwnWorktree)` (`D/modules/files/state/file-view.svelte.ts:181`), created inside `FileBrowser` at mount (`D/modules/files/components/file-browser.svelte:51-57`), so it resets on each visit. `showTab` (`:346-353`) clears what was shown and resets the choice when the part changes (0062/FR-001); `refresh` (`:355-377`) drops all parts; `loadChanges` (`:234-252`) and `loadComparison` (`:255`) replace the whole part, which redraws it; `requestDiff` (`:413-455`) carries `reveal`.
- **Views:** `D/modules/files/components/diff-view.svelte` draws lines keyed by index (`:110`) with old and new numbers; `D/modules/files/components/file-preview.svelte:118-152` draws markdown and html in a sandboxed frame and plain text in a numbered table; `D/modules/files/state/file-preview.svelte.ts` reads every 2 seconds. Line models are `DiffLine` and `parseDiff` in `D/modules/files/models/file-view.ts`, preview kinds in `models/file-preview.ts`.
- **Changes answer:** `ChangeSet {repository, files, more, read_at}` (`D/modules/files/models/file-view.ts:82-87`), mapped by `AP/mappings/file_view.rs`, read by `GitReader::changes` (`AI/services/git_reader.rs`). It has no commit id of the last commit; History is filtered by the root (`git log ... -- .`), so its first commit is not always the last commit. The compare answer has `merge_base` (`D/modules/files/models/branch-compare.ts:42`).
- **Paths:** `RelativePath::parse` and the root of `FileViewHandler` (`AA/queries/file_view/file_view_handler.rs:57-72`); containment through links is in `read_file` of `AI/services/local_file_view.rs`.
- **Queue:** `Sender::Person` and `Origin` (`HA/commands/send_directive/directive_queue.rs:36-74`), `QUEUE_LIMIT = 20` (`:14`), `is_editable` (`:242-244`), `wants_wake` and `is_person_entry` (`directive_queue_wake.rs:27-50`), `EntryKind` and its word (`waiting_list.rs:17-60`), `queue_answer` (`send_directive_handler.rs:817-844`), `settle_typed_answer` (`:2093-2105`), the answer outcome port `AnswerOutcomes` (`HA/common/ports/answer_ports.rs:12-25`), the kept body (`HI/persistence/repositories/kept_entry_repository.rs:185,226,280-290,341`), labels in `H/bridges/directive_bridges.rs:851,938`. `DIRECTIVE_MAX_CHARS = 8192` (`src/modules/hierarchy/domain/src/services/call_rules.rs:9`). The waiting list event `directive.waiting.changed` (`H/bridges/waiting_list_watch.rs:22`).
- **Person answer path (0055), the model for Send:** `needs_you.answer` routed ahead of its gateway (`H/server/answer_requests.rs`, `H/server/server_state.rs:80`, `H/server/running_server.rs:427`), `AnswerBridge::answer` (`H/bridges/answer_bridge.rs:143-180`: text check, status lock, queue, wake when asleep or going to sleep), `AnswerOutcomesBridge` (`H/bridges/answer_outcomes.rs`, record with the person as actor). `ActionKind` and `ALL` in `AU/action_kind.rs`.
- **CLI form (A5):** `program_stem` (`AD/services/command_line.rs:97`) gives `claude` for Claude Code. `visible_text` (`src/kernel/src/visible_text.rs:28`).
- **Shortcuts:** `pressedAppShortcut` and `isBoundShortcut` (`D/core/shortcuts/app-shortcuts.ts:24,35`).
- **Desktop waiting list:** `D/modules/waiting/models/waiting-entry.ts` (`kindLabel`, `waitReasonText`), `D/modules/waiting/state/waiting-controller.ts`.
- **e2e mock:** `E/support/mock-core.ts` (`agent.files.*` near `:2556-2625`, the files delay at `:307`, `directive.waiting.list` at `:4091`, `directive.waiting.changed` at `:3038`).
- **Docs:** `docs/using-the-app.md:159-170`, "Browse an agent's files", which says to open the Files tab of the agent region.
- **Living specs:** 0031/FR-005 lives in `specs/living/agent-panel/SPEC.md:215` with its row in the modification table at `:37`. The file view lives in `specs/living/file-browser/SPEC.md`, which is over 400 lines, so 0091 gets its own capability `workspace-references` (spec front matter).
- **Gates:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test` on touched crates, `scripts/check-boundaries.sh`; in `src/apps/desktop`: `bun test src`, `bun run check` (svelte-check), `bun run lint`, `bun run format:check`, `bun run e2e`. Heavy runs one at a time through the floor's lock. New files start with the SPDX line. Public text carries no internal names and no em dash.

## Decisions

- **D1 Start.** Phase 1 starts from `main` with the spec commits on top. T1 re-reads the files of Context and records the line numbers that moved. No migration in either phase.
- **D2 Workspace tab model (FR-001, FR-002, PB-4).** `FileTab` becomes a tagged union in `D/shell/window-state.ts`: `{kind: "file", agentId, path}` or `{kind: "workspace", agentId}`. `fileTabKey` gives `file\n<agent>\n<path>` and `workspace\n<agent>`; a line feed cannot appear in an agent id. A new `openWorkspaceTab(state, agentId)` shows the existing tab of that agent or inserts a new one at index 0 of `fileTabs` (before the open file tabs, FR-001); `moveFileTab`, `closeFileTab`, and `forgetMissingAgent` work unchanged on the union, so the workspace tab moves only inside the file group and closes with its agent (PB-4, FR-002). `toLastView` stores neither (FR-002 last clause). The tab label is `<agent name> files`; its accessible name is `<agent name> files, <project name>`, or `<agent name> files, no project`.
- **D3 State that lives with the tab (FR-002).** `window.svelte` keeps one `FileViewState` per open workspace tab in a plain map, next to `filePreviews`, created on first show and dropped when the tab closes. `FileBrowser` takes the state as a prop instead of creating it, and its mount starts the Files part only when no part has started. Hiding the tab unmounts the browser only; the state stays. Inside the tab, a move between parts keeps the rules of 0016 and 0062 (a part change clears the shown file and opens Changes on "Since last commit", 0062/FR-001), because PB-1 keeps them; FR-002 is about the tab that does not show. Decided for the owner.
- **D4 Files action and the Files agent tab (A2, 0031/FR-005).** `"files"` leaves `AGENT_TABS` and `TAB_LABELS`; a stored `agent_tab` of `"files"` reads as the terminal through the existing fallback (`last-view.ts:82-83`), which covers the edge case of an earlier version. `agent-header.svelte` gets a "Files" button for an agent that is not archived, after the hold and stop actions; it calls `windowStore.openWorkspaceTab(agent.id)` and leaves `agentTab` and the selection alone (FR-001). In the one-region layout the window shows the middle region, as `openFileTab` does today (`shownRegion: "middle"`), which is the 0039/A5 behavior that the edge case asks for.
- **D5 Live loads (FR-003, A9, SC-002, SC-003).** A pure scheduler in `D/modules/files/models/live-load.ts`: `nextDelay(lastDurationMs) = max(2000, 2 * lastDurationMs)` and `intervalText(delayMs)` ("Updates every <n> seconds", rounded up, shown only above 2 seconds). The file view state gets `startLive()` and `stopLive()`: one timer, one load at a time, the next start counted from the end of the last load. `FileBrowser` starts it in an `$effect` while the Changes part shows and stops it on part change and on unmount, so a hidden tab or another part loads nothing. A live load calls a new `reloadChanges()` that reads the list and, when a file is open, its diff with the current `revealed` flag, and replaces only what differs (a list entry by path and kind, the diff when its bytes differ), without `clearViewed`. While a line selection exists in the open diff (T11), the state skips the load and shows "Updates pause while lines are selected"; the end of the selection runs one load at once. A stopped comparison of `base_missing` stops the timer until Refresh (edge case). The status line shows "Updated <time>" from `readAt` with `formatLoadedAt`. A live load moves no focus and announces nothing.
- **D6 Kept top line (FR-003, US2/S2).** `diff-view.svelte` keys rows by a line key (hunk index, old number, new number, kind) instead of the index, so an unchanged line keeps its row. Before a live diff replaces the shown one, the view records the key of the first visible row and its offset; after the update it scrolls that row back to the offset, or, when the key is gone, to the nearest line with a lower new number.
- **D7 Line selection (FR-004, FR-005).** A pure model `D/modules/files/models/line-selection.ts`: `LineSelection {anchor, focus}` over row indexes of one table, with `extend`, `moveCursor`, `clampToHunk` (a diff selection never leaves the hunk of its anchor), and `referencesOf(lines, selection, source)` that returns one reference per side that the selection holds (new side for added and context lines, old side for removed lines, US3/S2), with the first and last number of that side. Rows without a number on the side (hunk header, no-newline note) are skipped. `addHunk(hunk)` gives the new side of the hunk, or the old side when the hunk has no new line (US3/S3). Pointer: press on a number cell and drag, or Shift and click. Keyboard: the table region is one focus stop with `aria-activedescendant` on the cursor row; Up and Down move, Shift with Up or Down extends; Escape clears. Ctrl+Shift+R (Cmd+Shift+R on macOS) adds while a selection exists and the table has focus, unless `isBoundShortcut` says an app shortcut owns it. A selected row has a background and a mark `▍` in the number column, and a polite live line says "Lines <a> to <b> selected". No selection exists for the too-large, binary, secret before a reveal, empty, and error states (FR-004 last sentence).
- **D8 Source choice (FR-005, PB-2).** `file-preview.svelte` gets a two-value radio group "Rendered", "Source" for a markdown or html file, in the roving pattern of the 0062 choice (`change-choice.svelte`); "Rendered" each time the tab mounts. "Source" shows the plain table of `:136-152` with the selection of D7. The 2-second read of 0039/FR-007 is unchanged.
- **D9 Reference and tray (FR-006, A8, A10).** A new desktop module `D/modules/references` (`models/reference.ts`, `models/tray.ts`, `state/trays.svelte.ts`, `services/references-service.ts`, `components/tray-bar.svelte`, `components/tray-list.svelte`, `index.ts`). `Reference {id, agentId, path, side, source, first, last, note, text, commit}`; `text` is the line texts at the time taken, kept for FR-009 and for the first-line preview, never sent (A11). `trays.svelte.ts` is created once in `window.svelte` and passed down, so a tray survives a change of the selected agent and dies with the window (A8); `forgetMissingAgent`'s agent lists also drop the trays of a deleted or archived agent, with one announcement. Pure rules in `tray.ts`: at most 50 (`The tray holds 50 references`), a note of at most 300 characters on one line with no control character (the directive text rule of 0055/FR-002), a path with a control character refused (`The path holds a control character`), move up and down, remove, remove all. The preview of the first line goes through `visibleLine`; a secret-looking path shows no text. The tray bar is a row between the header and the agent tabs in `selected-agent.svelte`, in the focus order before the tabs; the list opens below it. Alt+Up and Alt+Down move the focused reference.
- **D10 Request and answer (FR-007, PB-5).** `agent.references.send {agent_id, message: string | null, references: [{path, side: "new" | "old", source: "file" | "since_last_commit" | "against_base", first, last, note: string | null, commit: string | null}]}` on the user connection only. Success: `{entry_id, position, reason}` with the place and the wait reason of 0058/FR-002, as `needs_you.answer` answers. Refusals (`Refused` or `Invalid`, each with the text the tray shows): the agent does not run; a path is outside the root or holds a control character; an old-side reference without a full commit id (`is_commit_id`); a note that breaks the text rule; `The message is <n> characters too long.`; the queue is full (0012/FR-004); the server stops. The request never enters `ALLOWED_REQUESTS` of `H/server/agent_call.rs` (PB-5). Contract in `contracts/references-request.md` beside this plan.
- **D11 Message builder (FR-007, A5, A11).** A pure function in `AD/services/references/message.rs`: `references_message(form, message, references, base) -> Result<String, MessageRefusal>`. `form` is `At` when `program_stem(program)` is `claude`, else `Colon`. Each reference: `@<path>#L<a>-<b>` or `@<path>#L<a>` (At, new side or file), `<path>:<a>-<b>` or `<path>:<a>` (Colon), and for the old side `<path>:<a>-<b> (old side, last commit <7 chars>)` or `(old side, merge base of <base> <7 chars>)` for every form; a path with a character outside `[A-Za-z0-9._/-]` is written in double quotes without `@`, with `"` and `\` escaped. Then ` note: <note>` when there is a note. The line is `[<message> ]References: <r1>; <r2>; ...`. Every bidi format character of a path, note, or message goes through `visible_text`. The length rule is `chars().count()` against `DIRECTIVE_MAX_CHARS`, and a refusal names the characters over or the index of the reference that breaks the rule.
- **D12 Queue entry (FR-007, FR-008, PB-3, A7).** `Origin::References` and `EntryKind::References` (wire word `references`), sender `Sender::Person`. Not editable (`is_editable`), withdrawable (0058/FR-003), `wants_wake` true and `is_person_entry` true, so a hold does not stop it (A7) and an asleep or going-to-sleep agent wakes as for an answer (0055/FR-003). It counts in `QUEUE_LIMIT` (a full queue refuses it, SC-007) and in no rate window. It is kept across a server restart like every entry of 0063 (a body variant `references` in the kept store, and the row check that today pairs `Sender::Person` with `Origin::Answer` only, `kept_entry_repository.rs:339-343`, also takes `Origin::References`); decided for the owner, because a dropped entry would break 0063 for one kind. `SendDirectiveHandler::queue_references(target, text)` pushes it at the end. The outcome goes through a new port `ReferenceOutcomes` (`HA/common/ports/reference_ports.rs`) with `submitted`, `unsubmitted(reason)`, `withdrawn(reason)`, `cut_off`, called where `settle_typed_answer` and the withdraw paths call `AnswerOutcomes`, matched by origin. Every exhaustive `Origin` and `EntryKind` match gains the arm (Context list); the directive journal does not record it (the action kind of D13 does).
- **D13 Host bridge and event (FR-007, FR-008).** `H/bridges/references_bridge.rs`: under the status order lock, read the agent (status, program, worktree base), refuse a status outside running, asleep, and going to sleep, check each path with a new `FileViewHandler::check_reference_path(agent_id, path)` (`RelativePath::parse`, then for a path that exists, the containment rule of `read_file`; an old-side path that the working tree no longer holds passes on the syntax rule), build the text (D11), queue it (D12), start the wake when the agent sleeps, and answer the place. `H/bridges/reference_outcomes.rs` implements the port: it records each event in the target's action record with the person as actor (`ActionKind::References`, word `references`, detail `accepted`, `submitted`, `not_submitted`, `withdrawn`, `refused`, with the reason), and publishes `agent.references.settled {agent_id, entry_id, outcome, reason}` on the event hub. `H/server/references_requests.rs` routes the request ahead of the agent gateway, as `answer_requests.rs` does.
- **D14 Tray and the queue (FR-007, FR-008, SC-006, SC-007).** At Send the tray locks the references it sends and keeps `entryId`. While the entry is in the waiting list (`directive.waiting.changed`, read through the existing waiting service), the tray shows "Waiting, place <n>, <reason>" with `waitReasonText`. `agent.references.settled` with `submitted` removes exactly the locked references and announces "References sent to <agent name>"; any other outcome unlocks them in place and shows the reason, for `not_submitted` with "The text is in the terminal input line and was not sent." A refusal of the request leaves the tray unlocked with its reason. Send shows only while the agent's status is running, asleep, or going to sleep and no message of this tray waits; otherwise the tray says "The agent does not run" or "A references message waits". New references go after the locked ones and are not part of the waiting message. A missed event (decided at the plan gate): on `client.resync`, the tray reads the waiting list again and, when the locked entry is no longer in it, unlocks the references in place with "The outcome is not known"; when the locked entry leaves the waiting list without an event, the tray waits `SETTLE_GRACE_MS` (5,000 ms) for `agent.references.settled` and then unlocks the same way. The tray keeps `entryId` after that unlock, so a late `agent.references.settled` for it still applies: `submitted` removes those of the locked references that are still in the tray. No new request is needed; a locked reference never stays locked for good.
- **D15 Stale check (FR-009, SC-008).** `D/modules/references/models/stale.ts` (pure) and a 5-second check in `trays.svelte.ts` while the tray list shows, and once at Send. New-side and file references are read through `agent.files.read` (one read per path per pass) and are stale when the file is gone, too large, binary, has fewer lines than `last`, or the lines differ from `text`; the agent reads the file on disk, so the disk is the truth for every new-side source (decided for the owner). Old-side references are stale when their commit is no longer the `head` of `agent.files.changes` (Since last commit) or the `merge_base` of `agent.files.compare` (Against base). A secret-looking file is read without a reveal and is stale only by its state change. At Send with a stale reference the window asks "<n> references changed since you took them. Send anyway?" (singular "1 reference changed since you took it. Send anyway?") and sends with the lines as taken only after Confirm.
- **D16 Changes answer field.** `agent.files.changes` gains `head: string | null`, the full id of the last commit (`rev-parse --verify --quiet HEAD^{commit}` through the existing runner and `SAFE_OPTIONS`), null in a repository without a commit or outside a repository. Additive: the existing fields and their order stay, so 0062/PB-6 holds. The desktop keeps it with the diff, so an old-side reference of Since last commit carries it.
- **D17 Boundaries.** New Rust sits in the agent crates (builder, path check, `head`), the hierarchy application (origin, port), the hierarchy infrastructure (kept body), the audit domain (one kind), and the host (bridge, gateway, outcomes). No rule of `scripts/check-boundaries.sh` changes; T10 runs it.
- **D18 Delivery and commits.** Two PRs into `main` in order, one signed local commit per verified task. Approval of this plan authorizes those local commits only; push and PR need their own go-ahead.

### Decisions taken for the owner (the owner may overturn any)

The plan gate of 2026-12-20 accepted OD-1 to OD-7 as owner-proxy decisions.

| Id | Decision | Why |
|---|---|---|
| OD-1 | Inside a workspace tab, a move between parts still clears the shown file and opens Changes on "Since last commit" (D3). | PB-1 keeps 0062/FR-001; FR-002 keeps the state of a tab that does not show. |
| OD-2 | The server builds the references message (D11). | It knows the CLI, the root, the base, and the text rule; one place for the form. |
| OD-3 | A references entry is kept across a server restart like every other entry (D12). | 0063 applies to every kind; a closed window loses its tray, but the person's message still reaches the agent. |
| OD-4 | No limit of one references entry per agent in the queue; the tray enforces one per tray (D14). | Two windows have their own trays (spec edge case). |
| OD-5 | A new-side reference is checked against the file on disk for every source (D15). | The message points the agent at the file on disk. |
| OD-6 | `agent.files.changes` gains the additive field `head` (D16). | The old side of Since last commit needs the commit id for A5 and FR-009; History is filtered by the root and cannot give it. |
| OD-7 | One action kind `references` with the event in the detail (D13), as 0055 records an answer. | One kind per flow, as `answer`. |

## Scope

In: the desktop shell (window state, tab strip, agent region), the files module, a new desktop references module, the waiting list kind label, the agent crates (builder, path check, `head`), the hierarchy queue and kept store, the audit kinds, the host bridges and server routing, e2e, `docs/using-the-app.md`, the living specs. Out: the spec's Out of scope list; the terminal module; the agent connection; the Files tree and History live loads (A4).

## Phases

### Phase 1 Workspace tab and live diff (T1 to T6), PR A

US1 and US2: the workspace tab, the Files action, the removal of the Files agent tab, the kept state, the live Changes part, and the guide text for the new place. Desktop only.

### Phase 2 References, tray, and Send (T7 to T16), PR B

US3 to US5: line selection, Source, the tray, the request and the queue kind, the stale check, and the ship of the spec into the living specs. Two lanes run in parallel: the server lane (T7, T8, T9, then T10) and the desktop lane (T11, then T12); they join at T13 and T14.

## Tasks

### T1 Baseline and start re-read (D1)

Files: this plan if a path moved.
Steps: rebase the spec commits on the current `main`; re-read the Context files and fix any line number that moved; run the gates on the clean base and record them green; record whether 0082 is on `main` with the file tab group (the workspace tab needs it).
Depends on: plan approval.
Done when: the gates are green on the base and Context matches the code.

### T2 Workspace tab in the window state (D2, FR-001, FR-002, PB-4) [parallel with T4 and T5]

Files: `D/shell/window-state.ts` (+ `window-state.spec.ts`), `D/shell/window-store.svelte.ts`, `D/shell/view-tabs.svelte` (label and accessible name of a workspace item).
Tests first: open gives one tab at index 0 of `fileTabs` and shows it; a second open of the same agent shows it and adds none (FR-001, US1/S4); a second agent's tab goes before the open file tabs; `moveFileTab` keeps it inside the file group (PB-4); `closeFileTab` of the shown one shows the middle view; `forgetMissingAgent` closes it for a deleted and for an archived agent (FR-002); `toLastView` holds no tab; `selectAgent` leaves it bound to its agent (US1/S3).
Depends on: T1.
Done when: `bun test src/shell` passes and `bun run check` is clean.

### T3 Workspace tab in the middle region (D3, FR-001, FR-002, PB-6, US1/S1, S3, S5)

Files: `D/shell/window.svelte` (state map, render of the shown workspace tab, item of D2), `D/modules/files/components/file-browser.svelte` (`fileView` prop, start rule), `D/modules/files/index.ts`.
Tests first: unit test of the start rule in `file-view.spec.ts` (a state that has started a part does not start Files again); e2e in T6.
Steps: the browser in a workspace tab gets `onopenfile` that opens a file tab of the tab's agent (US1/S5), `projectFolder` and `worktree` from the office, and `launchEditor={openInEditor}` (PB-6).
Depends on: T2.
Done when: `bun test src` and `bun run check` pass; a hands-on run shows the tab with the agent terminal still live.

### T4 Files action and the Files agent tab removed (D4, A2, 0031/FR-005) [parallel with T2 and T5]

Files: `D/modules/notification/models/last-view.ts` (+ spec: stored `files` reads as `terminal`), `D/shell/agent-region/agent-region-model.ts` (+ spec), `D/shell/agent-region/selected-agent.svelte` (Files branch gone), `D/shell/agent-region/agent-header.svelte` (Files button), `D/shell/agent-region/agent-region.svelte` (callback), `D/shell/agent-actions.spec.ts`, `D/shell/window-state.spec.ts`, `D/shell/last-view-writer.spec.ts`.
Tests first: the tab list is Terminal, Details, Settings, and the arrow keys wrap over three; an archived agent has no Files action; a stored `files` restores the terminal.
Depends on: T1. The header button calls the store method of T2, so the commit lands after T2.
Done when: `bun test src` passes and no source names the `files` agent tab.

### T5 Live loads of the Changes part (D5, D6, FR-003, A9, SC-003) [model parallel with T2 and T4]

Files: `D/modules/files/models/live-load.ts` (+ `.spec.ts`), `D/modules/files/state/file-view.svelte.ts` (`startLive`, `stopLive`, `reloadChanges`, pause flag), `D/modules/files/components/file-browser.svelte` (effect, status line), `D/modules/files/components/diff-view.svelte` (line keys, kept top line), `D/modules/files/models/file-view.spec.ts`.
Tests first, with a fake clock: delays 2 s, 2 s, then 16 s after an 8-second load (US2/S4, SC-003: at most one load in any 16 s after the first); 0 loads while the part does not show; one load at a time; a revealed diff stays revealed (A9); a changed list entry replaces only that entry; the pause holds while a selection flag is set and one load runs at its end; `base_missing` stops the timer until Refresh; the top line key maps to the nearest kept line (US2/S2).
Depends on: T1 for the model; T3 for the `file-browser.svelte` part.
Done when: `bun test src/modules/files` passes.

### T6 Phase 1 e2e, accessibility, and guide (FR-001 to FR-003, SC-001 to SC-003, SC-010 part)

Files: `E/workspace-tab.spec.ts` (new), `E/support/mock-core.ts` (a counter of terminal attach requests, a changes answer that a test can change, the files delay), the touched e2e specs that opened the Files agent tab (`agent-region`, `file-view`, `branch-compare`, `code-editor`, `view-tab-reorder`, `agent-definition`) moved to the Files action, `docs/using-the-app.md` ("Browse an agent's files": choose "Files" in the agent region header; the view opens as a tab in the middle region while the terminal stays; the Changes tab updates by itself and says how often).
Tests: SC-001 (type 20 characters with the workspace tab shown; 20 reach the mock CLI; one attach the whole time; the tab unchanged); SC-002 (10 of 10 changes show within 4 s); SC-003 with a delay of 8 s; US1/S1 to S5; US2/S1 to S4; the one-region layout shows the tab and the terminal one at a time; an axe scan with a workspace tab finds no new violation.
Depends on: T3, T4, T5.
Done when: the new and touched Playwright specs pass with the rest of `bun run e2e`; a hands-on run in a scratch office with a real server and a scratch git repository shows a live diff. PR A is ready.

### T7 Last commit id in the changes answer (D16, OD-6) [server lane, parallel with T8, T9, T11]

Files: `AI/services/git_reader.rs` (+ tests), `AA/common/models/file_view.rs` (`ChangeList.head`), `AP/mappings/file_view.rs` (+ tests), `D/modules/files/models/file-view.ts` (`ChangeSet.head`), `E/support/mock-core.ts`.
Tests first: `head` is the full id after a commit, null in an empty repository and outside a repository; the other fields are byte for byte as before (0062/PB-6); the marker repository test of 0016/SC-004 still writes 0 markers.
Depends on: PR A merged.
Done when: `cargo test -p agent-infrastructure -p agent-presentation` passes.

### T8 References message builder (D11, A5, A11, FR-007, SC-009) [server lane, parallel with T7, T9, T11]

Files: `AD/services/references/mod.rs`, `message.rs`, `message.tests.rs`, `AD/services/mod.rs`, `specs/changes/active/0091-workspace-references/research.md` (new: for each supported CLI, program, version, the form, and how it was checked).
Tests first: each form of A5 for one line and a range, file, new side, old side with last commit and with merge base; a path with a space, a quote, and a non-ASCII letter is quoted without `@`; a bidi character in a path, a note, and the message shows in visible form; no line text in the output (A11); 8,192 characters pass and 8,193 are refused with "1 character too long"; a note with a line feed is refused with its index.
Steps: check each form offline on the installed version of each CLI (help text and its documentation); the signed-in check of the `@path#L` form is an owner step of T16. A form that a CLI does not read changes here and in A5 by a Deviation line.
Depends on: PR A merged.
Done when: `cargo test -p agent-domain` passes and `research.md` has a row for each CLI.

### T9 Queue entry kind `references` and its outcome port (D12, PB-3, A7) [server lane, parallel with T7, T8, T11]

Files: `HA/commands/send_directive/directive_queue.rs`, `directive_queue_wake.rs`, `waiting_list.rs`, `send_directive_handler.rs` (`queue_references`, outcome calls), `mod.rs`, `HA/common/ports/reference_ports.rs` (+ `ports/mod.rs`), `HI/persistence/repositories/kept_entry_repository.rs` (body variant, person row check, and the comment above the check: it says that the person sends an answer and nothing else and cites the 0055 data model; it now says that the person sends an answer or a references message and cites the 0055 and 0091 data models), `H/bridges/directive_bridges.rs` (label), `send_directive_references.tests.rs` (new).
Tests first: pushed at the end with the person as sender; typed only under 0012/FR-002 and submitted only under 0012/FR-003 (PB-3); not editable, withdrawable, and the withdraw calls `withdrawn`; a hold does not stop it (A7); it wakes an asleep agent; the 21st entry is refused (SC-007); `unsubmitted` follows a typed text that did not show; a kept entry round-trips through the store, and a person row of any other origin is still dropped; the directive journal gets nothing.
Depends on: PR A merged.
Done when: `cargo test -p hierarchy-application -p hierarchy-infrastructure` passes. Independent review of the diff.

### T10 Send request, bridge, outcomes, and event (D10, D13, FR-007, FR-008, PB-5)

Files: `AA/queries/file_view/file_view_handler.rs` (`check_reference_path`), `H/bridges/references_bridge.rs`, `H/bridges/reference_outcomes.rs`, `H/bridges/mod.rs`, `H/bootstrap/hierarchy_services.rs`, `H/server/references_requests.rs`, `H/server/server_state.rs`, `H/server/running_server.rs`, `AU/action_kind.rs` (`References`), `H/bridges/action_recorder.rs`, `specs/changes/active/0091-workspace-references/contracts/references-request.md` (new), `HT/references_send.rs` (new).
Tests first (host, stub CLIs that write their typed input and wait for input): SC-005 for a `claude` stub and a generic stub: a tray of 3 (one note, one old side) gives exactly one typed and submitted line in the A5 form, only while the stub waits; SC-006: Send while working, while a yes-or-no question shows, and while asleep types nothing before 0012/FR-002 holds; SC-007: unsubmitted, withdrawn, and queue full each publish an outcome with its reason; SC-009: a path with a line feed and a message of 8,193 characters are refused and 0 bytes reach the stub; a path outside the root and a link out of it are refused; the action record holds accept and outcome with the person as actor; `agent.references.send` on the agent connection is refused and `ALLOWED_REQUESTS` is unchanged (PB-5); a server restart while a references entry waits restores the entry with the same entry id, and its outcome after the restart still publishes `agent.references.settled` for that id (0063).
Depends on: T8, T9.
Done when: `cargo test -p office-harnessd --test references_send`, the touched crates' tests, clippy, and `scripts/check-boundaries.sh` pass. Independent review of the diff.

### T11 Line selection and Source (D7, D8, FR-004, FR-005, SC-004 part) [desktop lane, parallel with T7 to T9]

Files: `D/modules/files/models/line-selection.ts` (+ `.spec.ts`), `D/modules/files/components/line-table.svelte` (new: the numbered table with cursor, selection, and pointer and key handling, used by both views), `D/modules/files/components/file-preview.svelte` (Rendered or Source, line table), `D/modules/files/components/diff-view.svelte` (line table, "Add hunk" on each header, pause flag to the state of T5), `D/modules/files/models/file-preview.ts`.
Tests first: a range in a file gives one new-side reference; a mixed hunk selection gives two references (US3/S2); "Add hunk" on an add-only, a remove-only, and a mixed hunk (US3/S3); a selection stops at the hunk edge; the no-newline row and hunk header carry no number; no selection in the states that FR-004 names; Source shows numbered lines and Rendered returns at each mount (US3/S5, PB-2); Ctrl+Shift+R does nothing while an app shortcut owns it.
Depends on: PR A merged. The add action calls the tray of T12 through a callback prop, so T11 ships with a stub callback and T12 wires it.
Done when: `bun test src/modules/files` and `bun run check` pass.

### T12 Tray model, state, and components (D9, FR-006, US3/S1, S4)

Files: `D/modules/references/` (models `reference.ts`, `tray.ts` with specs; state `trays.svelte.ts`; components `tray-bar.svelte`, `tray-list.svelte`; `index.ts`), `D/shell/window.svelte` (one tray store, passed down), `D/shell/agent-region/selected-agent.svelte` and `agent-region.svelte` (tray bar between header and tabs), `D/shell/window-state.ts` caller of `forgetMissingAgent` (trays of a deleted or archived agent go).
Tests first: add, move up and down, remove, Remove all with its question; the 51st refused with "The tray holds 50 references"; a note of 301 characters and a note with a line feed refused; a path with a control character refused; the first line in visible form, none for a secret-looking file; the tray of A stays while B is selected and shows again with A; "Reference added, <n> in the tray of <agent>" names the tab's agent, not the selected one (edge case).
Depends on: T11.
Done when: `bun test src` and `bun run check` pass.

### T13 Send and its outcomes in the tray (D14, FR-007, FR-008, US4)

Files: `D/modules/references/services/references-service.ts`, `D/modules/references/state/trays.svelte.ts` (send, lock, outcome), `D/modules/references/components/tray-list.svelte` and `tray-bar.svelte` (message field, Send, Waiting line, outcome line), `D/modules/waiting/models/waiting-entry.ts` (+ spec: kind `references`, label "References"), `D/core/api` event type for `agent.references.settled` if events are typed there.
Tests first: Send availability for each status (US4/S5); lock and new references after the locked ones (edge case); Waiting place and reason from the waiting list (US4/S2); `submitted` removes exactly the locked references and announces; `not_submitted`, `withdrawn`, and `refused` unlock in order with their reason (US4/S3, SC-007); a refused request keeps the tray with its reason; a missed event: after `client.resync` with the entry gone from the waiting list, and `SETTLE_GRACE_MS` after the entry leaves the waiting list with no event, the locked references unlock in place with "The outcome is not known" and can be edited and removed again, and a late `submitted` for the kept `entryId` removes only the locked references still in the tray.
Depends on: T10, T12.
Done when: `bun test src` passes.

### T14 Stale check (D15, FR-009, US5, SC-008)

Files: `D/modules/references/models/stale.ts` (+ `.spec.ts`), `D/modules/references/state/trays.svelte.ts` (5-second check while the list shows, check at Send, confirm), `D/modules/references/components/tray-list.svelte` (mark "changed since taken" as text), the confirm dialog through the shared `ConfirmDialog`.
Tests first: changed line, deleted file, shortened file, now binary, now too large, a moved last commit, and a moved merge base each mark stale; an unchanged file does not; one read per path per pass; no check while the list is hidden; the question at Send in the singular and plural forms; Cancel sends nothing; Confirm sends with the lines as taken.
Depends on: T7, T12.
Done when: `bun test src/modules/references` passes.

### T15 Phase 2 e2e and accessibility (SC-004 to SC-010)

Files: `E/references.spec.ts` (new), `E/support/mock-core.ts` (`agent.references.send`, the event, a `references` waiting entry, `head`), `E/window-accessibility.spec.ts` (scan with a workspace tab, a line selection, and an open tray).
Tests: SC-004 by pointer and by keyboard alone (file, Source markdown, added, removed, mixed, hunk header); SC-006 and SC-007 on the tray side; SC-008 within 5 s; SC-009 refusals shown; SC-010 axe scan finds no new violation; F6 reaches the tray bar before the agent tabs; every outcome is announced.
Depends on: T13, T14.
Done when: the new Playwright spec passes with the rest of `bun run e2e`.

### T16 Guide, living specs, owner checks, and ship

Files: `docs/using-the-app.md` (a new part "Point an agent at lines": select lines, "Add reference" or Ctrl+Shift+R, the tray, Send through the queue, the stale mark), `specs/workspace-references/SPEC.md` (new living capability with FR-001 to FR-009, the PBs, and the SCs), `specs/living/agent-panel/SPEC.md` (0031/FR-005 restated with "(modified by 0091)", and a row in the modification table at `:37`), `specs/changes/active/0091-workspace-references/` (PLAN status `completed`, moved to `specs/changes/archive/`), `qa-report.md`.
Steps: a hands-on run in a scratch office with stub CLIs and a scratch git repository (each US scenario once, screenshots of each visible state); owner step with the signed-in `claude` in a scratch project: send a tray of 2 references and check that the CLI attaches the lines (A5); record the result in `research.md`.
Depends on: T15.
Done when: Final verification passes and every Traceability row has evidence. PR B is ready.

## Dependencies

Phase 1: T1, then T2, T4, and the model of T5 in parallel; T3 after T2; the `file-browser.svelte` part of T5 after T3; T6 after T3, T4, T5. PR A merges before phase 2.
Phase 2: T7, T8, T9, and T11 in parallel; T10 after T8 and T9; T12 after T11; T13 after T10 and T12; T14 after T7 and T12; T15 after T13 and T14; T16 after T15.
Files that two tasks touch, so their commits go in order: `file-browser.svelte` (T3, T5), `diff-view.svelte` (T5, T11), `mock-core.ts` (T6, T7, T15), `selected-agent.svelte` (T4, T12), `window.svelte` (T3, T12), `window-state.spec.ts` (T2, T4), `file-view.spec.ts` (T3, T5), `trays.svelte.ts` and `tray-list.svelte` (T13, T14, which can run in parallel).

## Commit strategy

`commits: per-task`: one signed commit per task, staged by name. A task that a review sends back gets a new commit.

| Task | Message |
|---|---|
| T1 | `docs(plan): re-read the code for the workspace references (0091)` (only if a path moved) |
| T2 | `feat(desktop): keep a workspace tab per agent in the file tab group` |
| T3 | `feat(desktop): show the file view of an agent in its workspace tab` |
| T4 | `feat(desktop): open the workspace tab from the agent header and drop the Files agent tab` |
| T5 | `feat(files): load the changes again while they show` |
| T6 | `test(desktop): prove the workspace tab and the live diff end to end` |
| T7 | `feat(agent): name the last commit in the changes answer` |
| T8 | `feat(agent): build the references message for the agent's CLI` |
| T9 | `feat(directive): queue a references message of the person` |
| T10 | `feat(server): send the references of a tray through the queue` |
| T11 | `feat(files): select lines in a file tab and a diff` |
| T12 | `feat(desktop): collect references in a tray per agent` |
| T13 | `feat(desktop): send the tray and show its outcome` |
| T14 | `feat(desktop): mark a reference that changed since it was taken` |
| T15 | `test(desktop): prove the references flow end to end` |
| T16 | `docs(spec): ship the workspace references into the living specs (0091)` |

## QA and evidence

- Scratch data folder, scratch `HOME`, a scratch git repository, and stub CLIs named `claude` and a generic one, each writing its typed input to a file and waiting for input on a marker. Never the owner's office database, `.env`, or CLI configuration.
- Each SC gets a unit, host, or e2e test (Traceability), plus the owner step of T16 for the real `claude` form.
- Screenshots of each visible state of the spec's User experience table in `qa-report.md`.

## Final verification

- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test` on every touched crate (`agent-*`, `hierarchy-*`, `audit-domain`, `office-harnessd`), `scripts/check-boundaries.sh` (heavy runs one at a time).
- In `src/apps/desktop`: `bun run check`, `bun run lint`, `bun run format:check`, `bun test src`, `bun run e2e`.
- CI green on Linux, macOS, and Windows for both PRs.
- The Traceability table has evidence in every row; the owner step of T16 is recorded.
- An independent review of the T9 and T10 diffs before PR B.

## Rollback

Each PR reverts on its own, PR B first. Nothing is stored that an older build does not read, except a kept queue entry of kind `references`: an older build skips a kept row whose body it cannot read (`kept_entry_repository.rs:332-343`), so such a message would be lost without an outcome. Before a revert of PR B, the waiting `references` entries are withdrawn from the waiting list. `head` is an additive answer field. PR A's revert brings the Files agent tab back; a stored `agent_tab` of `terminal` reads the same in both builds.

## Traceability

| Item | Tasks | Evidence |
|---|---|---|
| FR-001 | T2, T3, T4, T6 | window-state tests, `workspace-tab.spec.ts` |
| FR-002 | T2, T3, T6 | window-state tests, e2e kept state and close on delete and archive |
| FR-003 | T5, T6 | `live-load` and file-view tests, e2e |
| FR-004 | T11, T15 | `line-selection` tests, `references.spec.ts` |
| FR-005 | T11, T15 | file-preview tests, e2e Source |
| FR-006 | T12, T15 | tray tests, e2e |
| FR-007 | T8, T9, T10, T13 | builder tests, `references_send`, tray tests |
| FR-008 | T10, T13, T15 | `references_send` (restart test included), tray outcome and missed event tests, e2e |
| FR-009 | T7, T14, T15 | stale tests, e2e |
| 0031/FR-005 | T4, T12, T16 | agent region tests, `specs/living/agent-panel/SPEC.md` |
| SC-001 | T6 | e2e attach counter |
| SC-002 | T6 | e2e 10 of 10, hands-on run |
| SC-003 | T5, T6 | fake clock test, e2e with 8 s delay |
| SC-004 | T11, T15 | selection tests, e2e pointer and keyboard |
| SC-005 | T10, T16 | host stubs, owner step |
| SC-006 | T10, T15 | host stubs, e2e |
| SC-007 | T9, T10, T13 | queue, host, tray tests |
| SC-008 | T14, T15 | stale tests, e2e |
| SC-009 | T8, T10, T15 | builder, host, e2e |
| SC-010 | T6, T15 | axe scans |
| PB-1 | T3, T5, T7 | existing file view tests unchanged and green |
| PB-2 | T11 | file-preview tests, 0039 e2e unchanged |
| PB-3 | T9, T10 | delivery tests for the new kind |
| PB-4 | T2, T6 | move tests, `view-tab-reorder.spec.ts` |
| PB-5 | T10 | agent connection refusal test |
| PB-6 | T3, T6 | `code-editor.spec.ts` from a workspace tab |

## Deviations

None at plan time. A form of A5 that a CLI does not read (T8, T16) is recorded here and in the spec.

## Risks

- **A5 forms:** the `@path#L` form is checked offline only until the owner step of T16; if `claude` does not attach the lines, the form falls back to `<path>:<a>-<b>` by a Deviation, a one-line change in the builder.
- **Live load cost:** one list and one diff every 2 seconds per shown Changes part, on the runner with its 10-second timeout; the back-off of FR-003 bounds a slow repository, and a hidden tab loads nothing.
- **Scroll keeping:** a row key of hunk index and line numbers can move when a hunk above grows; the fallback is the nearest kept line, which US2/S2 allows ("as far as the new diff holds it").
- **Shared files between lanes:** `diff-view.svelte` and `mock-core.ts` are touched by several tasks; the Dependencies list orders those commits.
- **Kept entry on revert:** an older build skips an unknown kept body; the Rollback step withdraws the `references` entries first.
