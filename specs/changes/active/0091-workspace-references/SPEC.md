---
status: approved
shape: full
capability: workspace-references
supersedes:
approved_by: owner (owner-proxy decisions of the independent gate, 2026-12-20, with its findings fixed)
approved_at: 2026-12-20
---

# 0091: Files and a live diff beside the agent terminal, and line references sent in one go

## Intent

Today the file view of an agent (Files, Changes, History) is an agent tab, so it takes the place of the agent's terminal: the person cannot watch the agent work and read its files or its diff at the same time. This change opens the file view of one agent as a tab of the middle region, while that agent's terminal stays in the agent region. The Changes part follows the agent's writes by itself, so the person watches the diff grow. The person selects lines in a file or in a diff and adds them as references to a tray of that agent, with an optional note each, and sends the whole tray to the agent in one message that its CLI understands, through the same safe delivery that directives use. The person points the agent at exact lines without copying paths and numbers by hand.

## Context

Today's behavior, read from the code on main (not run):

- The agent region has four agent tabs: Terminal, Details, Settings, and Files (`src/apps/desktop/src/modules/notification/models/last-view.ts:3`). Changes is not an agent tab: it is a part of the Files agent tab, beside Files and History (`src/apps/desktop/src/modules/files/components/file-browser.svelte:36-40`).
- One agent tab shows at a time (`src/apps/desktop/src/shell/agent-region/selected-agent.svelte:241-282`). When the Files agent tab shows, the terminal view is removed: it detaches from the terminal and is disposed (`src/apps/desktop/src/modules/terminal/views/terminal-view.svelte:423-435`), and it attaches again with a new screen copy on return (`terminal-view.svelte:372-399`). The state of the file view resets on each visit (`file-browser.svelte:54`).
- A file opens in a file tab of the middle region (0039), keyed by agent and path (`src/apps/desktop/src/shell/window-state.ts:53-56`, `160-178`), and shown in place of the middle view (`src/apps/desktop/src/shell/window.svelte:461-468`). File tabs are not stored (`window-state.ts:382-395`) and close when their agent is deleted (`window-state.ts:337-339`).
- A file tab shows plain text in a table of numbered lines, or markdown and html rendered in an isolated frame (`src/apps/desktop/src/modules/files/components/file-preview.svelte:118-152`), and reads the file again every 2 seconds while it shows (`file-preview.svelte:66-71`). No line can be selected as a unit; only the text selection of the page exists.
- The Changes part loads once when it opens and again only on the Refresh action (`src/apps/desktop/src/modules/files/state/file-view.svelte.ts:355-377`). "Since last commit" is the working tree against the last commit, staged and unstaged together, untracked files included (`src/modules/agent/infrastructure/src/services/git_reader.rs:67-114`, `272-282`). "Against base" compares the merge base with the tip for an agent with an own worktree (0062). A diff shows each hunk with a header row, old and new line numbers, and a sign per line (`src/apps/desktop/src/modules/files/components/diff-view.svelte:110-130`). The limits of 0016 apply: 1,000 files, 512 KiB, binary by the first 8,000 bytes.
- The office types a directive only under the conditions of 0012/FR-002 and presses Enter only after the text shows at the input line (0012/FR-003; `src/apps/office-harnessd/src/bridges/directive_bridges.rs:369-413`, `492-515`). A person's answer from Needs you already uses this queue with the person as sender (0055).
- No reference, mention, or "send selection to the agent" feature exists in the desktop app or the office.
- The user guide tells the person to open the Files tab of the agent region (`docs/using-the-app.md:161`). This change makes that text wrong; the plan updates it.
- The file view works for an agent in any status, asleep and stopped included (`selected-agent.svelte:271-281`). An archived agent has only the Terminal and Details agent tabs (`src/apps/desktop/src/shell/agent-region/agent-region-model.ts:27`).

The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
| --- | --- |
| Root, inside the root, file view, Files part, Changes part, History part, size limit, secret-looking file, reveal, binary file | As defined in 0016. |
| Since last commit, Against base, base, merge base, tip | As defined in 0062. |
| Middle region, view tab, agent region, agent tab, selected agent | As defined in 0031. |
| File tab | As defined in 0039. |
| Workspace tab | A tab of the middle region, in the file tab group of 0082, that shows the file view of one agent: its Files, Changes, and History parts. The agent of the tab is fixed when the tab opens. |
| Line cursor | The one line of a file tab or a diff that has the keyboard focus. |
| Line selection | One line, or a run of lines next to each other, that the person marked in a file tab or in one hunk of a diff. |
| Side | For a line of a diff: new for an added line or a line that did not change, old for a removed line. A line of a file tab has the new side. |
| Reference | One entry of a tray: the agent, the path from the root, the side, the source (file, Since last commit, or Against base), the first and last line number on that side, an optional note, and the text of those lines when the person took it. An old-side reference also holds the id of the commit that its lines come from (the last commit, or the merge base). |
| Tray | The ordered list of references of one agent in the window. |
| Stale reference | A reference whose lines no longer hold the text they held when the person took it (FR-009). |
| References message | The one line of text that Send asks the office to type into the agent's terminal (FR-007). |

## User stories

### US1: Files and changes beside the terminal (Priority: P1)

Why this priority: it removes the problem the owner names first. The person reads files and diffs while the agent's terminal stays live, with no other part of this change.

Independent test: open the workspace tab of agent A, type in A's terminal, and read A's files and changes in the middle region at the same time.

- **S1** Given agent A is selected and its terminal shows, When the person picks "Files" in the agent region header, Then a workspace tab of A shows in the middle region on its Files part, and the agent region still shows A's terminal with its screen unchanged.
- **S2** Given the workspace tab of A shows, When the person types in A's terminal, Then the keys reach A's CLI and the workspace tab stays as it is.
- **S3** Given the workspace tab of A is open, When the person selects agent B, Then the workspace tab still shows A's files and its label still names A.
- **S4** Given the workspace tab of A is open, When the person picks "Files" for A again, Then that tab shows and no second tab of A opens.
- **S5** Given the workspace tab of A shows, When the person activates a file in its Files part, Then a file tab of A and that path opens, as 0039 does today.

### US2: Watch the diff while the agent writes (Priority: P2)

Why this priority: the owner asked to watch the diff live; without it the person presses Refresh after each write. It needs US1, because only a diff that shows beside the terminal is worth watching.

Independent test: show the Changes part of a workspace tab, let the agent change, add, and delete files, and see each change without a refresh.

- **S1** Given the Changes part of A's workspace tab shows "Since last commit", When A writes a new line in a tracked file, Then within 4 seconds the file shows in the list and its open diff shows the new line.
- **S2** Given the diff of a file is open and scrolled to its middle, When an update changes a hunk above, Then the view keeps the line it showed at its top as far as the new diff holds it.
- **S3** Given the person has a line selection in the open diff, When the agent writes the file, Then the diff does not redraw and says that updates pause while lines are selected, and it updates when the selection ends.
- **S4** Given one load of the changes took 8 seconds, When the next automatic load is due, Then it starts no sooner than 16 seconds after the last one ended, and the part says how often it updates.

### US3: Take line references (Priority: P2)

Why this priority: it is the new way to point the agent at exact lines; it has value only with US4, but the tray can be shown and tested alone.

Independent test: select lines in a file tab and in a diff, add them, and read the tray.

- **S1** Given a file tab of A shows `src/app.ts` as plain text, When the person selects lines 10 to 20 and picks "Add reference", Then A's tray holds a reference to `src/app.ts`, lines 10 to 20, and the window announces "Reference added, 1 in the tray of A".
- **S2** Given a diff hunk with removed lines 8 to 9 and added lines 8 to 12, When the person selects all of them and adds a reference, Then the tray gets two references: old side lines 8 to 9 and new side lines 8 to 12.
- **S3** Given a hunk header has focus, When the person picks "Add hunk", Then the tray gets the new-side lines of the hunk, or its old-side lines when the hunk only removes lines.
- **S4** Given A's tray holds three references, When the person moves the third to the top, edits its note, and removes the second, Then the tray shows the new order, the note, and two references.
- **S5** Given a markdown file shows rendered in a file tab, When the person picks "Source", Then it shows as plain text with line numbers and lines can be selected.

### US4: Send the tray in one go (Priority: P2)

Why this priority: it completes the owner's flow; one message with all references replaces many pastes.

Independent test: fill a tray, press Send while the agent works on a turn, and see the message typed and submitted once the agent waits for input.

- **S1** Given A runs Claude Code and its tray holds `src/app.ts` lines 10 to 20 with the note "why is this async", When the person presses Send and A waits for input, Then A's input line gets `References: @src/app.ts#L10-20 note: why is this async`, Enter follows, and the tray becomes empty.
- **S2** Given A works on a turn, When the person presses Send, Then the tray shows that the message waits, with its place in A's queue and the wait reason of 0058/FR-002, and the references stay until the message is submitted.
- **S3** Given A's message was typed but the office pressed no Enter (0012/FR-003), When the outcome arrives, Then the references stay in the tray and the tray says the text is in the terminal input line and was not sent.
- **S4** Given A is asleep, When the person presses Send, Then A wakes as for a person's answer (0055/FR-003) and the message is typed when the conditions of 0012/FR-002 hold.
- **S5** Given A is stopped, When the person looks at A's tray, Then Send is not offered, the tray says that A does not run, and the references stay.

### US5: Know when a reference no longer matches (Priority: P3)

Why this priority: agents rewrite files while the person collects references; a reference to moved lines misleads the agent. The feature works without it, with that risk.

Independent test: take a reference, change those lines in the file, and see the mark and the question at Send.

- **S1** Given a reference to lines 10 to 20 of `src/app.ts`, When the agent changes line 15, Then the reference shows "changed since taken".
- **S2** Given the tray holds a stale reference, When the person presses Send, Then the window asks "1 reference changed since you took it. Send anyway?" and sends nothing until the person confirms.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person picks "Files" in the agent region header of an agent that is not archived, THE SYSTEM SHALL show the workspace tab of that agent in the middle region on its Files part, in the file tab group of 0082 before the file tabs that are open, with the label "<agent name> files" and an accessible name with the agent's name and project; SHALL keep the agent region, its agent tab, and its terminal as they were; and IF the window already has the workspace tab of that agent, THEN THE SYSTEM SHALL show that tab and open no other.
- **FR-002** (US1): THE SYSTEM SHALL show in a workspace tab the file view of its agent with every rule of 0016, 0039, and 0062 for the Files, Changes, and History parts, SHALL keep its part, its open folders, its open file or diff, and its Changes choice while the tab stays open, also when it does not show, SHALL keep the tab bound to its agent when the selected agent changes, SHALL give it a close control like a file tab, SHALL close it WHEN its agent is deleted or archived, and SHALL open no workspace tab when the app starts.
- **FR-003** (US2): WHILE the Changes part of a workspace tab shows, THE SYSTEM SHALL load the list and the open diff again by itself, with at most one load of the tab at a time, starting each load no sooner than 2 seconds, or twice the duration of the last load when that is longer, after the last load ended; SHALL redraw only what changed and keep the line at the top of the open diff as far as the new diff holds it; SHALL keep a revealed diff revealed through these loads; SHALL show the time of the last load and, WHEN the interval is above 2 seconds, how often the part updates; WHILE the person has a line selection in the open diff, SHALL load nothing and say that updates pause while lines are selected; and WHILE the Changes part does not show, SHALL load nothing by itself.
- **FR-004** (US3): THE SYSTEM SHALL let the person make a line selection by pointer (press on a line number and drag, or Shift and click) and by keyboard (Up and Down move the line cursor, Shift with Up or Down extends the selection) in a file tab that shows plain text and in the open diff of the Changes part of a workspace tab, a diff selection staying inside one hunk; SHALL offer "Add reference" for a line selection and "Add hunk" on each hunk header, also by the keys Ctrl+Shift+R (Cmd+Shift+R on macOS) while a line selection exists; and WHEN the person adds, THE SYSTEM SHALL append to the tray of the tab's agent one reference per side that the selection holds, with the first and last line number of that side, and announce "Reference added, <n> in the tray of <agent name>". THE SYSTEM SHALL offer no line selection for a file or a diff that shows a too-large, binary, secret-looking (before a reveal), empty, or error state, or for the part of a diff with no line number on the side (the no-newline marker).
- **FR-005** (US3): WHILE a file tab shows a markdown file or an html file, THE SYSTEM SHALL offer a choice between "Rendered" and "Source", select "Rendered" each time the tab opens, and WHILE "Source" is selected, SHALL show the file as read-only plain text with line numbers under 0016/FR-009, with the line selection of FR-004.
- **FR-006** (US3): WHILE the tray of the selected agent holds at least one reference, THE SYSTEM SHALL show in the agent region, between the header and the agent tabs, a one-row tray bar with the number of references, a Show and Hide action, and Send, and WHEN the person shows the tray, a list in tray order, each reference with its path from the root, its lines, its side and source when it is not a file reference, its first line of text in visible form (not for a secret-looking file), its note, a stale mark (FR-009), and actions to edit the note, move it up or down (also by Alt+Up and Alt+Down), and remove it, and a "Remove all" action that asks first. THE SYSTEM SHALL keep a tray in the window until its references are sent (FR-008) or removed, its agent is deleted or archived, or the window closes; SHALL hold at most 50 references in a tray and refuse the 51st with a reason; SHALL take a note of at most 300 characters in a one-line field under the text rule of a directive (0055/FR-002); and SHALL refuse a reference whose path holds a control character.
- **FR-007** (US4): WHEN the person presses Send, THE SYSTEM SHALL build the references message as one line: the person's optional message text from the tray, then `References:`, then the references in tray order joined by `; `, each as the form of its CLI (Assumptions, A5) followed by ` note: <note>` when it has a note, with each bidirectional format character in visible form; IF the message breaks the text rule of a directive (0055/FR-002: 1 to 8,192 characters, no control character), THEN THE SYSTEM SHALL refuse it, say by how many characters it is too long or which reference breaks the rule, and keep the tray; and otherwise THE SYSTEM SHALL check every path again under 0016/FR-003, put the message at the end of the agent's queue as one entry of kind `references` with the person as sender, type and submit it only under 0012/FR-002 and 0012/FR-003, wake an asleep or going-to-sleep agent as 0055/FR-003 wakes it for an answer, show the entry in the agent's waiting list (0058/FR-001) where the person can withdraw it (0058/FR-003) but not edit it, and record it in the agent's action record with the person as actor. WHILE the agent does not run and is neither asleep nor going to sleep, or WHILE a references message of that tray waits, THE SYSTEM SHALL NOT offer Send and SHALL say why.
- **FR-008** (US4): WHILE a references message waits, THE SYSTEM SHALL show in the tray "Waiting" with its place in the queue and its wait reason (0058/FR-002) and lock the references it holds against edit, move, and removal, while the person can add new references after them; WHEN the message is submitted (0012/FR-003), THE SYSTEM SHALL remove exactly those references from the tray and announce "References sent to <agent name>"; and IF the message is left unsubmitted, withdrawn (0012/FR-005, 0058/FR-003), or refused (0012/FR-004), THEN THE SYSTEM SHALL unlock those references, keep them in their order, and show the outcome with its reason, for an unsubmitted message that its text is in the terminal input line and was not sent.
- **FR-009** (US5): THE SYSTEM SHALL check each reference of a tray WHILE the tray list shows, at most every 5 seconds, and WHEN the person presses Send, and SHALL mark it stale with the text "changed since taken" IF its file is gone, has fewer lines than its last line, is too large or binary now, or its lines hold another text than when it was taken, or, for an old-side reference, the commit that its lines come from is no longer the last commit or the merge base of its source; WHEN the person presses Send while a reference is stale, THE SYSTEM SHALL ask "<n> references changed since you took them. Send anyway?" and send only after the person confirms; a stale reference SHALL be sent with its path and lines as taken.

### MODIFIED

- **0031/FR-005** (US1, US3): WHILE an agent is selected, THE SYSTEM SHALL show in the agent region a header on one row with the agent's name, its status as text, the hold and stop actions that the agent has today (0007, 0001), and, for an agent that is not archived, the "Files" action that shows its workspace tab (0091/FR-001); WHILE the agent has a Needs you item, a banner on one row with the wait time, the latest event, and a Dismiss action (0008/FR-004); WHILE its tray holds a reference, the tray bar of 0091/FR-006; and the agent tabs Terminal (the live terminal of 0001, with a line that names the agent that receives the typing and the current focus shortcut), Details (a line with the program of its command, its project, its role and parent, and its working folder, then the details of 0003 and 0011), and Settings (the agent definition of 0001); and WHILE no agent is selected, THE SYSTEM SHALL ask the user there to select an agent and, WHILE Needs you has items, offer "Next that needs you". (modified after 0031 shipped, #206: the line with the program, project, role and parent, and working folder moved from the header into the Details tab, so that the Terminal tab grows from 572 to 692 CSS px at 1440x900) (modified by 0091)

### PRESERVED

- **PB-1** Every rule of the file view stays: the path rules, the read-only rules, the secret-looking reveal, the limits, the plain-text rules, and the Against base rules (0016/FR-001 to FR-009, 0039/FR-001 to FR-007, 0062/FR-001 to FR-008). The workspace tab is a new place for the same view.
- **PB-2** A file tab opens, refreshes every 2 seconds while it shows, and closes as 0039 says; a markdown or html file shows rendered when its tab opens (0039/FR-005).
- **PB-3** Person input reaches the terminal at once and unchanged, and the queue never holds it back (0012/PB-5); the conditions of 0012/FR-002 and the Enter rule of 0012/FR-003 stay as they are, for every kind of entry.
- **PB-4** The view tabs and the file tabs keep their order rules and their keyboard moves (0082/FR-006, FR-007); a workspace tab moves only inside the file tab group, and the workspace tabs, like the file tabs, are not stored.
- **PB-5** Agents cannot use the file view or a tray (0016/PB-1): no agent request reads a tray or sends a references message.
- **PB-6** "Open in editor" of 0043 stays in the file view and works the same from a workspace tab.

## User experience

Flow:

1. The person selects an agent; its terminal shows in the agent region. They pick "Files" in the header. The workspace tab "<agent> files" opens in the middle region with the tree.
2. They open the Changes part. The list and the open diff follow the agent's writes; the part shows "Updated 14:02:31".
3. They select lines in a diff or in a file tab and press "Add reference" (or Ctrl+Shift+R). The tray bar shows in the agent region above the terminal: "3 references, Show, Send".
4. They show the tray, reorder, write notes, and type an optional message. They press Send.
5. The tray shows "Waiting, place 1, the agent works on a turn". When the agent waits for input, the office types the message and presses Enter; the tray empties and the window announces it.

Visible states:

| State | What shows | Covered by |
| --- | --- | --- |
| Workspace tab, Files part | The tree of 0016 and 0039 in the middle region. | FR-001, FR-002 |
| Changes, live | The list and diff; "Updated <time>". | FR-003, US2/S1 |
| Changes, slowed | As live, plus "Updates every <n> seconds". | FR-003, US2/S4 |
| Changes, paused | As live, plus "Updates pause while lines are selected". | FR-003, US2/S3 |
| Changes loading, empty, error | The states of 0016/FR-008 and 0062/FR-006. | PB-1 |
| File tab, Source | Plain text with line numbers of a markdown or html file. | FR-005 |
| Line selection | The selected lines marked by a background and a mark in the line number column; "Add reference". | FR-004 |
| Tray hidden | No tray bar while the tray is empty. | FR-006 |
| Tray bar | "<n> references", Show or Hide, Send. | FR-006 |
| Tray list | The references with their actions, the message field, Remove all. | FR-006 |
| Tray full | "The tray holds 50 references" when the person adds one more. | FR-006 |
| Send not offered | "The agent does not run" or "A references message waits". | FR-007 |
| Too long | "The message is <n> characters too long." | FR-007 |
| Waiting | "Waiting, place <n>, <reason>"; the sent references locked. | FR-008, US4/S2 |
| Sent | The sent references gone; "References sent to <agent>". | FR-008, US4/S1 |
| Not sent | The references back, unlocked, with the reason. | FR-008, US4/S3 |
| Stale | "changed since taken" on a reference; the question at Send. | FR-009, US5 |

There is no unauthorized state: the window already needs the office token (0016/PB-3).

Design: no fixed design exists. The workspace tab looks like a file tab, and the tray uses the existing tokens of the app; no new visual style.

Accessibility:

- Every action has a keyboard path: the "Files" action, the line cursor and its selection (FR-004), "Add reference" and "Add hunk", the tray actions, Alt+Up and Alt+Down to move a reference, and Send. F6 reaches the middle region and the agent region (0033/FR-001), and the tray bar is in the focus order of the agent region before the agent tabs.
- A line selection is marked by more than color: a mark in the line number column, and assistive technology hears the range ("Lines 10 to 20 selected").
- Adding, removing, moving, sending, and each outcome are announced in the window's live region; an automatic load of the Changes part moves no focus and makes no announcement.
- The tray, its references, and the stale mark show as text; the stale mark does not rely on color alone.
- Ctrl+Shift+R works only while a file tab or a diff has focus, so it takes nothing from a terminal or a text field.

## Data flow and trust boundary

- **Out of the window:** the references message, typed into the agent's terminal by the office. The text holds file names that the agent chose and notes that the person wrote.
- **Threats and controls:**

  | Threat | Control |
  | --- | --- |
  | A file name with a line break or a control character submits early or sends keys to the CLI. | Such a path cannot be referenced (FR-006); the message follows the directive text rule (FR-007). |
  | A file name or note with a bidirectional format character shows one text to the person and another to the agent. | Each such character is typed in visible form (FR-007), as an answer does (0055/FR-004). |
  | Send types into the agent's input while it shows a question, so the text answers it. | The message waits under 0012/FR-002 and Enter follows only under 0012/FR-003 (PB-3). |
  | A reference names a path outside the root. | The office checks every path again at Send under 0016/FR-003 (FR-007). |
  | The tray shows the text of a secret-looking file to someone at the screen. | The tray shows no text of a secret-looking file (FR-006); a reference to it needs a reveal first (FR-004). |

- **Residual risk:** a file name can hold words that read as an instruction to the agent. The message says which text is a reference by its fixed form, but the agent's CLI decides how to read it.

## Key entities

| Entity | Represents | Key attributes | Identity and relations |
| --- | --- | --- | --- |
| Reference | Lines that the person pointed at. | Path from the root, side, source, first and last line, note, text at the time taken, commit id for the old side, stale or not, locked or not. | Belongs to one tray; its place in the tray is its order. Kept in the window only. |
| Tray | The references of one agent in one window. | Ordered references, the optional message text. | One per agent per window; ends with the window or the agent. |
| Workspace tab | The file view of one agent in the middle region. | Agent, part, open folders, open file or diff, Changes choice. | One per agent per window; not stored. |
| Queue entry of kind `references` (extends 0012) | A references message that waits. | Text, the person as sender, accepted time, place. | One at a time per tray; in the agent's queue with the other entries. |

## Success criteria

- **SC-001** With the workspace tab of an agent shown, a test types 20 characters into that agent's terminal and finds all 20 at the CLI, the terminal attached the whole time, and the workspace tab unchanged.
- **SC-002** A test writes a line into a tracked file of an agent whose Changes part shows; the list and the open diff show it within 4 seconds in 10 of 10 writes.
- **SC-003** In a repository whose change list takes 8 seconds to load, a test counts at most one automatic load in any 16 seconds after the first, and 0 loads while the Changes part does not show.
- **SC-004** A test takes references from a plain text file, from a rendered markdown file in Source, from an added, a removed, and a mixed selection of a diff, and from a hunk header, and finds in the tray the path, side, and line numbers it expects for each, by pointer and by keyboard alone.
- **SC-005** For each supported CLI, a test sends a tray of 3 references, one with a note and one old-side, and finds exactly one message typed and submitted, in the form of A5, while the agent waited for input, and an empty tray after.
- **SC-006** A test presses Send while the agent works on a turn, while it shows a yes-or-no question, and while it is asleep; in each case nothing is typed before the conditions of 0012/FR-002 hold, and the tray keeps its references until the message is submitted.
- **SC-007** A test makes the office leave a message unsubmitted, withdraws one from the waiting list, and lets the queue be full; in each case the tray holds the same references in the same order, unlocked, with the reason.
- **SC-008** A test changes, deletes, and shortens the file of three references and finds each marked stale within 5 seconds while the tray shows, and finds the question at Send.
- **SC-009** A test tries to reference a file whose name holds a line feed, and to send a message of 8,193 characters; both are refused and 0 bytes are typed into the terminal.
- **SC-010** An accessibility scan of the window with a workspace tab, a line selection, and an open tray finds no new violation.

## Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| The tray is empty. | Empty | No tray bar shows (FR-006); Send does not exist. |
| The agent's root is not inside a git repository. | Empty | The Changes part shows its state of 0016; file tab references still work. |
| The file is binary, too large, empty, or secret-looking before a reveal. | Invalid | No line selection (FR-004). |
| A diff selection crosses a hunk boundary. | Invalid | It stops at the hunk edge (FR-004). |
| One line is selected. | Boundary | The reference holds one line; the form is `path:10` or `@path#L10` (A5). |
| 50 references are in the tray. | Boundary | The 51st is refused with "The tray holds 50 references" (FR-006). |
| The message passes 8,192 characters. | Boundary | Send is refused with the number of characters over; the tray stays (FR-007). |
| The person switches the selected agent while the workspace tab of A shows. | Concurrent | The tab stays bound to A; a reference goes to A's tray, and the announcement names A (FR-002, FR-004). The tray bar of A shows when A is selected again. |
| The person adds a reference while a message of the same tray waits. | Concurrent | The new reference goes after the locked ones and is not part of the waiting message (FR-008). |
| The agent writes the file while the person selects lines in its file tab. | Concurrent | The file tab follows 0039/FR-007; the reference holds the text that showed when the person added it, and FR-009 marks it stale if that text is gone. |
| Two windows are open. | Concurrent | Each window has its own trays and workspace tabs; a send from one does not change the other's tray. |
| The agent is asleep or going to sleep at Send. | Failure | It wakes as for an answer (0055/FR-003); the tray waits. |
| The agent is stopped, exited, failed, or never started. | Failure | Send is not offered; the tray keeps its references (FR-007). |
| The agent stops while its message waits. | Failure | The office withdraws the message (0012/FR-005); the references come back unlocked with the reason (FR-008). |
| The agent is deleted or archived. | Failure | Its workspace tab closes and its tray is gone; the window announces it (FR-002, FR-006). |
| The base is missing for Against base. | Failure | The state of 0062/FR-005; no live load starts until the person refreshes. |
| A stored last view names the Files agent tab from an earlier version. | Invalid | The agent shows on the Terminal tab. |
| The person has bound Ctrl+Shift+R to an app shortcut (0036). | Concurrent | The app shortcut runs, as every app shortcut does anywhere in the window; "Add reference" stays reachable by its control. |
| The window is so narrow that one region shows at a time (0033/FR-004). | Boundary | The workspace tab and the terminal show one at a time, as a file tab does today (0039/A5); the tray bar shows with the agent region. |

## Assumptions

- **A1** One workspace tab per agent holds Files, Changes, and History, because the file view already switches between these parts; two tabs per agent would double the tabs for each agent the person watches.
- **A2** The Files agent tab is removed: the workspace tab is the one place of the file view, and the agent region keeps Terminal, Details, and Settings. The "Files" action in the header replaces it.
- **A3** "Since last commit" stays staged and unstaged together (0016/FR-005). Agents seldom stage, and a split adds a choice that few would use.
- **A4** The Files part does not reload its tree by itself; the Changes part shows new and deleted files live, and the refresh action stays. A live tree costs a listing of every open folder.
- **A5** The form of a reference, by the agent's CLI. For Claude Code, a new-side or file reference is `@<path>#L<first>-<last>`, or `@<path>#L<line>` for one line, so the CLI attaches the lines. For every other CLI, it is `<path>:<first>-<last>`, or `<path>:<line>`. An old-side reference is `<path>:<first>-<last> (old side, <source> <short commit id>)` for every CLI, with the source "last commit" or "merge base of <base>", because the lines are not in the file on disk. A path with a space or a character outside letters, digits, `.`, `_`, `-`, and `/` is written in double quotes, without `@`. The plan checks each form on the current version of each CLI and may change a form when a CLI does not read it; the forms are not a setting.
- **A6** A references message is typed and submitted. The person who wants to type more writes it in the tray's message field, which goes before the references. Typing without Enter would leave pending office text that blocks every later directive (0012/FR-002).
- **A7** A hold (0007) does not refuse a references message, as it does not hold back the person's own typing (0012/PB-5); the delivery conditions of 0012/FR-002 still apply.
- **A8** A tray lives in the window and is not stored: it holds text of the agent's files, and a reference that waits through a restart would likely be stale.
- **A9** The automatic loads of the Changes part keep a revealed diff revealed; the reveal ends as 0016/FR-004 says when the person opens another file, part, or choice, or presses Refresh.
- **A10** The intervals (2 seconds, twice the last load, 5 seconds for the stale check) and the limits (50 references, 300 characters per note) are fixed, not settings.
- **A11** The message text sent holds paths, line numbers, and notes, never the text of the lines: the agent reads the files itself, and the text would make the message long and could carry a secret.

## Out of scope

- Editing a file, or applying or reverting a hunk, from the workspace tab.
- A separate staged and unstaged view, and live updates of the History part and the Files tree.
- Following a reference to its new lines after the file changed (the stale mark only says that it changed).
- Storing trays or workspace tabs across a restart, and sharing a tray between windows.
- Sending references to more than one agent at a time, or from an agent to another agent.
- References into a rendered markdown or html view (the Source choice covers them), into an image, or into a commit of the History part.
- Split: proposed 0091a "Files and a live diff beside the terminal" (US1, US2) and 0091b "Line references sent in one go" (US3 to US5); kept as one because the owner asked for one spec with phased stories, and it holds exactly ten requirements. The plan delivers it in that order.

## Clarifications

### Session 2026-12-20

- Q: Where do Files and Changes open? → A: In the middle region, as a tab bound to one agent, while that agent's terminal stays in the agent region (owner's request).
- Q: How do references reach the agent? → A: All together in one message, through the safe delivery of directives (owner's request).
- Q: One tab or two per agent? → A: One workspace tab with Files, Changes, and History parts (A1). Owner-proxy decision, 2026-12-20.
- Q: The Files agent tab after this change? → A: Removed; the header gets a "Files" action (A2). Owner-proxy decision, 2026-12-20.
- Q: What does Send do? → A: Queue, type, and press Enter under 0012, with an optional message before the references (A6). Owner-proxy decision, 2026-12-20.
- Q: Is the tray kept across a restart? → A: No, it lives in the window (A8). Owner-proxy decision, 2026-12-20.
- Q: Are the line texts sent with the references? → A: No, paths, lines, and notes only (A11). Owner-proxy decision, 2026-12-20.
- Q: Where does the person open the workspace tab? → A: From the "Files" action of the agent region header only; the agent menu (0040/FR-007) gets no new action. Gate decision, 2026-12-20.

## Open questions

None. The five owner questions are resolved under Clarifications.

## Deviations

- **D11 refusal of a message that starts with `!`, `/` or `#` (2026-12-21).** The form of the line in D11 is unchanged. One refusal is added to the builder: a message whose first character that is not blank (after the visible form) is `!`, `/` or `#` gets "The message cannot start with !, / or #.", because the typed line begins with the message and Claude Code or Gemini CLI would read it as a shell command, a slash command, or a memory note. Decided by the owner proxy at the plan gate, 2026-12-21. Contract: `contracts/references-request.md` section 3.
