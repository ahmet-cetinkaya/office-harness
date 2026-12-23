---
status: shipped
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: full
capability: file-browser
supersedes: 0016/FR-002, 0016/FR-004, 0016/FR-009
---

# 0039: File preview in a tab

## Intent

The owner reads the agents' files in the Files agent tab, where the content shares a narrow area with the tree, every file shows 0 KB, and content does not open. This change opens a file in its own view tab above the middle region, where there is room to read it. A markdown file and an html file show rendered, inside an isolated frame that runs nothing and loads nothing, and the tab follows the file as the agent writes it. Each row of the tree shows an icon of its type and the real size, so the owner finds the right file at a glance.

## Context

- This change alters the file view of 0016 (living spec: `specs/living/file-browser/SPEC.md`) and places file tabs among the view tabs of 0031 (`specs/living/agent-panel/SPEC.md`, 0031/FR-003) with the keyboard rules of 0033 (0033/FR-003).
- Today the file view is the Files agent tab of the agent region (0031/FR-005). The tree, the Changes part, and the History part stay there; only the content of a file moves to a file tab.
- 0016/A3 (no live view) and the 0016 out-of-scope line "rendered Markdown or other rendered previews" stop applying to a file tab. They still apply to the tree, the Changes part, and the History part.
- Every file a tab shows was written by an agent, so it is untrusted data, as in 0016.
- The owner reported that every file shows 0 KB and that content does not open. Finding the cause belongs to the plan; FR-002 and SC-002 hold the observable result.

## Terms

| Term | Meaning |
|---|---|
| Root, inside the root, file view, size limit, secret-looking file, reveal, binary file | As defined in 0016. |
| Middle region, view tab, agent region, agent tab | As defined in 0031. |
| File tab | A view tab that shows one file of one agent's root. |
| Readable file | A regular file inside the root whose name is valid UTF-8, or a link inside the root whose target is such a file. |
| Shown | A file tab is shown while it is the selected view tab of its window. |
| Extension | The part of the name after its last `.`, compared without regard to case. A name with no `.`, or whose only `.` is its first character, has no extension. |
| Markdown file | A readable file with the extension `md` or `markdown`. |
| Html file | A readable file with the extension `html` or `htm`. |
| File type | The type that picks a row's icon: folder, markdown, html, code, image, text, or unknown (FR-001). |
| Isolated frame | An area of the window that shows rendered content and has no rights: no script runs in it, it has no access to the app or its data, it cannot submit a form, open a window, or navigate the window, and nothing loads into it from the network or the file system. |

## Data flow and trust boundary

- **Into a file tab:** the answer to the existing file read request of 0016 for one agent and path, with the reveal choice. The tab asks again every 2 seconds while it is shown (FR-007). No new office request and no new path rule exist.
- **Threats and controls:**

  | Threat | Control |
  |---|---|
  | A markdown or html file runs a script that reads the office token, calls the office, or changes the app. | The content renders only in the isolated frame; 0 scripts run (FR-006, SC-005). |
  | A rendered file loads a remote image, style, or font that reports to an outside host that the owner opened it. | Nothing loads from the network; only inline styles and images embedded in the file as data show (FR-006, SC-005). |
  | A rendered file navigates the window away, opens a window, or submits a form to an outside host. | The frame cannot navigate the window, open a window, or submit a form; a link does nothing (FR-006, SC-005). |
  | A rendered file loads a local file, such as a key beside it, through a relative path. | Nothing loads from the file system (FR-006). |
  | The 2-second asks send a secret-looking file before a reveal. | The asks use the same read with the same reveal rule (0016/FR-004 as modified, SC-007). |

- **Residual risk:** rendered text can hide or reorder characters, for example with a bidirectional format character or a style that hides text, so a rendered preview can differ from the bytes. The Changes and History parts still show every change as plain text with visible symbols (0016/FR-009), and they are the place to review what an agent wrote.

## User stories

### US1: Read a file in a roomy tab (Priority: P1)

The owner activates a file in the tree, and it opens in a view tab above the middle region, where it has the width of the window.

**Why this priority:** today content does not open and shares a narrow area with the tree, so the owner cannot read the agents' files at all; this slice alone fixes that.

**Independent test:** in an agent root with `notes.txt` (3 lines), `.env`, a 1 MiB file, and a binary file, activate each one in the tree. Each opens in its own file tab with the right state; activating `notes.txt` again shows its existing tab.

**Scenarios:**

1. Given the tree shows a readable text file, When the owner activates it by click, Enter, or Space, Then a file tab named by the file name shows its content as read-only text with line numbers.
2. Given a file tab of an agent and path is open, When the owner activates the same file of the same agent again, Then the existing tab shows and no second tab is added.
3. Given a file tab, When the owner closes it, Then it is gone, and when it was the tab that showed, the middle view that showed before it shows again.
4. Given a secret-looking file, When the owner activates it, Then its tab says that the file may hold a secret and offers a reveal; When he reveals it, Then the content shows while that tab stays open; When he closes the tab and opens the file again, Then the content is hidden again.
5. Given a link outside the root, a broken link, a special file, or a name that is not valid UTF-8, When the owner activates it, Then the Files agent tab shows its notice as today and no file tab opens.
6. Given file tabs are open, When the app restarts, Then no file tab is open.

### US2: See a rendered preview that stays current (Priority: P1)

A markdown file or an html file shows rendered, safely, and every file tab follows the file on disk while the owner looks at it.

**Why this priority:** agents write reports and pages in markdown and html, and the owner reviews them while the agents still write; raw markup and a stale view slow that review.

**Independent test:** open `report.md` and `page.html`, each with a heading, a list, a script, an inline event handler, a remote image, a form, and a link to another site. Both show formatted, 0 scripts run, 0 network requests leave the app, and the window stays where it is. Append a line to `report.md` on disk; the tab shows it within 4 seconds.

**Scenarios:**

1. Given a markdown file, When the owner opens it, Then its tab shows it rendered: headings, lists, tables, code blocks, emphasis, and links as formatted text.
2. Given an html file, When the owner opens it, Then its tab shows it rendered with its inline styles and its images embedded as data.
3. Given a rendered file holds a script, an inline event handler, a remote image, a remote style, a form, or raw html inside markdown, When it shows, Then no script runs, nothing loads from the network or the file system, and the form cannot submit.
4. Given a rendered file holds a link, When the owner activates it, Then nothing happens: the window does not navigate and no window opens.
5. Given a file tab is shown, When the file changes on disk, Then the tab shows the new content within 4 seconds and keeps the reading position as far as the new content allows.
6. Given a file tab is shown, When the file is deleted, Then the tab shows that the file no longer exists; When the file comes back, Then the tab shows it again within 4 seconds.
7. Given a file tab is not shown, When 60 seconds pass, Then that tab asks the office for nothing.

### US3: Recognize file types at a glance (Priority: P2)

Each row of the tree shows an icon of its type and its size in readable units.

**Why this priority:** it speeds up finding a file but adds no new way to read one, so it comes after US1 and US2.

**Independent test:** in a folder with one entry of each file type, every row shows the icon of its type, and every file row shows its size in readable units, never 0 for a non-empty file.

**Scenarios:**

1. Given a folder with a folder, a link to a folder inside the root, and files of each type, When the owner opens it, Then each row shows the icon of its file type.
2. Given a file of 1,536 bytes, When its row shows, Then its size reads `1.5 KiB`.
3. Given a screen reader, When focus is on a row, Then it reads the name and the kind as text and does not read the icon.

## Requirements

### ADDED

- **FR-001** (US3): THE SYSTEM SHALL show in each row of the Files tree a decorative icon of its file type: folder for a folder and for a link to a folder inside the root; markdown, html, code, image, or text for a file, or a link that is not to such a folder, whose extension is in the list of that type in the Assumptions (A2); and unknown for every other entry, a special file included; and SHALL keep the entry's kind as text for assistive technology and hide the icon from it.
- **FR-002** (US1, US3): THE SYSTEM SHALL show the real size of each file row in readable units: below 1,024 bytes as whole bytes (`512 B`), below 1,048,576 bytes as KiB, else as MiB, each with one decimal rounded down (`1.5 KiB`, `1023.9 KiB`, `5.0 MiB`), so that a non-empty file never shows 0, and an empty file shows `0 B`.
- **FR-003** (US1): WHEN the owner activates a readable file in the Files tree by click, Enter, or Space, THE SYSTEM SHALL show a file tab for that agent and path, after the other view tabs in the order opened, with the file name as its label and an accessible name that holds the path from the root and the agent's name; and IF a file tab of that agent and path is already open in the window THEN THE SYSTEM SHALL show that tab and add no other.
- **FR-004** (US1): THE SYSTEM SHALL give every file tab a close control like the other closable view tabs (0031/FR-003, 0033/FR-003), SHALL end the tab's reveal and its asks when it closes, and SHALL open no file tab when the app starts.
- **FR-005** (US1, US2): THE SYSTEM SHALL show in a file tab a markdown file and an html file rendered in the isolated frame, and every other text file as read-only plain text with line numbers under the rules of 0016/FR-009; and SHALL show the loading, secret-looking, too-large, binary, empty-file, and error states of 0016 in the tab, with the time of the last load.
- **FR-006** (US2): THE SYSTEM SHALL render markdown and html, raw html inside markdown included, only in the isolated frame, SHALL show there only inline styles and images embedded in the file as data, and WHEN the owner activates a link or a form control in the frame, SHALL NOT navigate the window, open a window, submit the form, or send any request.
- **FR-007** (US2): WHILE a file tab is shown, THE SYSTEM SHALL ask the office for its file again through the existing file read request every 2 seconds, with at most one ask of a tab waiting at a time, SHALL redraw the tab only when the state, the size, or the content changed, and SHALL keep the reading position of plain text as far as the new content allows, while a rendered frame shows its new content from the top; WHILE a file tab is not shown, THE SYSTEM SHALL NOT ask; and WHEN a tab becomes shown, THE SYSTEM SHALL ask at once.

### MODIFIED

- **0016/FR-002** (US1): WHEN the owner activates a readable file inside the root in the Files part, THE SYSTEM SHALL show its content in the file tab of that agent and path (0039/FR-003) as 0039/FR-005 defines, IF the file is larger than the size limit THEN THE SYSTEM SHALL show its size instead, IF the file is a binary file THEN THE SYSTEM SHALL say so instead, and IF the entry is a link whose target is outside the root, missing, or a loop, a special file, or a name that is not valid UTF-8 THEN THE SYSTEM SHALL show its notice in the Files agent tab and open no file tab. (modified by 0039)
- **0016/FR-004** (US1, US2): THE SYSTEM SHALL NOT send the content or the diff of a secret-looking file, or the diff of a rename whose old or new name is secret-looking, until the owner reveals that file; SHALL hide a revealed diff again when the owner opens another file, another part, or refreshes; and SHALL keep a revealed file shown in its file tab, through the asks of 0039/FR-007, until that tab closes, and hide it again when it closes. (modified by 0039)
- **0016/FR-009** (US1, US2): THE SYSTEM SHALL show every file name, diff, and commit text in the file view, and the content of every file that is not a markdown file or an html file, as plain text, SHALL NOT render markup, run scripts, load images, or follow links found in them, and SHALL show each control character and bidirectional format character as a visible symbol; a markdown file and an html file SHALL render only in the isolated frame of 0039/FR-006. (modified by 0039)

### PRESERVED

- **PB-1:** Every path rule of 0016/FR-003: a file tab shows nothing that is not inside the root, links resolved, and its asks are refused like any other read.
- **PB-2:** The send rule of 0016/FR-004: no byte of a secret-looking file reaches the desktop app before a reveal, also through the 2-second asks.
- **PB-3:** The read-only rules of 0016/FR-007: a file tab and its asks create, change, or delete nothing in the root or its git data and run no program that the repository names.
- **PB-4:** Agents still cannot use the file view, file tabs included (0016/PB-1); the desktop app still needs the office token and a connection from the same machine (0016/PB-3); the office gets no new request.
- **PB-5:** The tree, the Changes part, the History part, their diffs, their reveals, the size limit, and the 0016 limits stay in the Files agent tab as before; the other view tabs keep their order, and the Office tab has no close control (0031/FR-003).

## User experience

**Flow:**

1. The owner opens an agent's Files agent tab. Each row shows its icon, its name, and, for a file, its size.
2. He activates a file. A file tab with the file name shows after the other view tabs, and the middle region shows the file. Keyboard focus stays on the tree row, so he can open the next file; the opening is announced to assistive technology.
3. A markdown or html file shows rendered; any other text file shows as plain text with line numbers.
4. While the tab shows, it follows the file on disk.
5. He closes the tab with its close control; when it was the tab that showed, the middle view that showed before it shows again.

**Visible states of a file tab:**

| State | What the owner sees | Covered by |
|---|---|---|
| Loading | The loading indicator of 0016, with text for assistive technology. | FR-005 |
| Plain text | Read-only text with line numbers and visible symbols. | FR-005, US1 scenario 1 |
| Rendered | The formatted markdown or html in the isolated frame. | FR-005, FR-006, US2 scenarios 1 and 2 |
| Empty file | "This file is empty." | FR-005 |
| Secret-looking | "This file may hold a secret" and a Reveal action; no content until then. | 0016/FR-004 as modified, US1 scenario 4 |
| Too large | Its size and the 512 KiB limit; no content. | FR-005, 0016/FR-002 as modified |
| Binary | "Binary file, not shown"; no content. | FR-005, 0016/FR-002 as modified |
| Error | The reason, for example that the file no longer exists or that the office is not reachable; the tab recovers by itself when the file can be read again. | FR-005, FR-007, US2 scenario 6 |

The tree rows add the icon (FR-001) and the readable size (FR-002); the notices of the Files agent tab stay as in 0016.

**Design:** no fixed design exists. File tabs look like the other closable view tabs, and the icons follow the existing icon style of the app; no new visual style.

**Accessibility:**

- A file tab is a view tab: Left and Right move between tabs, its close control has its own place in the focus order (0033/FR-003), and F6 reaches the middle region (0033/FR-001).
- The tab's accessible name holds the file's path from the root and the agent's name; the visible label is the file name.
- The icon is hidden from assistive technology; the kind is text.
- The rendered frame is reachable and scrolls by keyboard; a redraw by FR-007 moves no keyboard focus and makes no announcement.
- Text outside the frame meets WCAG 2.2 AA contrast, and the tab reflows at 200% zoom without hiding text.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| File tab | One open file of one agent in one window. | agent, path from the root, label, reveal (on or off), last answer (state, size, content), time of the last load | One per agent and path in a window. Not stored: it ends when it closes or the app quits. |

## Success criteria

- **SC-001:** In a folder with a folder, a link to a folder inside the root, `a.md`, `b.HTML`, `c.ts`, `d.png`, `README`, and `f.zip`, 8 of 8 rows show the icon of their file type (folder, folder, markdown, html, code, image, text, unknown), and 8 of 8 accessible names hold the kind as text and no icon name.
- **SC-002:** Files of 1, 1,023, 1,024, 1,536, 1,048,575, 1,048,576, and 5,242,880 bytes show `1 B`, `1023 B`, `1.0 KiB`, `1.5 KiB`, `1023.9 KiB`, `1.0 MiB`, and `5.0 MiB`; in a real agent root of at least 20 non-empty files, 0 rows show a size of 0, and 10 of 10 non-empty text files within the size limit open in a tab that shows their first line.
- **SC-003:** Activating a file opens 1 file tab with the file name as label; activating it again by click, Enter, and Space leaves exactly 1 tab for it, and that tab shows; the same path of 2 agents gives 2 tabs; after an app restart, 0 file tabs are open.
- **SC-004:** With a file tab shown, in 10 of 10 trials a change of the file on disk shows in the tab within 4 seconds; a delete shows the error state within 4 seconds and a recreate shows the file again within 4 seconds; a file that does not change for 60 seconds causes 0 redraws, and a tab that is not shown sends 0 asks in 60 seconds.
- **SC-005:** An html file and a markdown file, each holding a script element, an inline event handler, a remote image, a remote style, a form with a submit button, a link to another site, and a self-refresh to another site, are opened and every link and button in them is activated: 0 scripts run, 0 network requests leave the app, 0 windows open, 0 forms submit, and the app window does not navigate; an image embedded as data and an inline style in the same files show.
- **SC-006:** A markdown file with 2 headings, a list, a table, and a code block shows each as a formatted element, with 0 of the markup characters (`#`, `|`, `` ``` ``) of those elements visible as text.
- **SC-007:** A secret-looking file in a tab sends 0 bytes of content before a reveal, during 60 seconds of asks included; after a reveal its content stays for 60 seconds of asks; after the tab closes and the file opens again, 0 bytes arrive until a new reveal. The tests of 0016/SC-001, SC-004, and SC-008 pass unchanged for the tree, the Changes part, the History part, and plain text tabs.
- **SC-008:** The tree with icons and a file tab in each state have 0 serious or critical accessibility violations, and every action of the flow completes with the keyboard alone.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| An empty file. | Empty | Its row shows `0 B`; its tab shows "This file is empty." |
| A name with no extension, a name such as `.gitignore`, or an extension in no list. | Empty | The unknown icon; a text file opens as plain text (FR-001, FR-005). |
| A name such as `notes.md.txt`, or `NOTES.MD`. | Boundary | The last extension decides, without regard to case: text, then markdown (Terms). |
| A markdown, html, or text file of exactly the size limit, or one byte over. | Boundary | Exactly the limit shows; one byte over shows the too-large state (0016/FR-002). |
| A markdown or html file that is not valid UTF-8. | Boundary | It renders with each invalid byte sequence replaced by a visible replacement mark (0016 Edge cases). |
| An image file or an `svg` file. | Boundary | The image icon; the tab shows the binary state, or for text such as `svg`, plain text; no image renders (A3). |
| A file name with a control character or a bidirectional format character. | Boundary | The tab label and its accessible name show it as a visible symbol (0016/FR-009). |
| A long file name. | Boundary | The label is shortened with an ellipsis; the accessible name holds the full path. |
| 30 file tabs are open. | Boundary | Every tab stays reachable by pointer and by Left and Right; the window does not scroll sideways. |
| The same file through a link and through its own path. | Boundary | Two tabs, one per path (Key entities). |
| A link to a file inside the root. | Boundary | The icon of the link's own name; the tab shows the target (0016 Edge cases). |
| The file grows over the size limit, becomes binary, or becomes secret-looking by a rename while its tab shows. | Concurrent | The tab follows the path: the next ask shows the new state; a rename shows that the file no longer exists. |
| The agent writes the file many times within 2 seconds. | Concurrent | The tab shows the state of the last ask; each ask shows a whole answer, never part of one. |
| Two windows show the same file. | Concurrent | Each window has its own tab and its own asks (0031). |
| The agent is deleted while its file tab is open. | Failure | The next ask fails; the tab shows the error state until the owner closes it. |
| The office is not reachable or rejects the token. | Unauthorized | The tab shows the error state and the app's existing not-reachable or not-authorized state; the asks go on and the tab recovers when the office answers. |
| An agent asks for a file from its session. | Unauthorized | The agent connection does not offer it (PB-4). |
| A rendered file tries to read the app's stored data or the office token. | Unauthorized | It gets nothing; the isolated frame has no access to the app or its data (FR-006). |

## Assumptions

- **A1:** The direction listed 0016/FR-004 as preserved, and also asked for a reveal that lasts while its tab stays open. These conflict with the 0016 text "hide it again when the user opens another file, another part, or refreshes", so 0016/FR-004 is modified for file tabs only, and its send rule is preserved (PB-2).
- **A2:** Extension lists, compared without regard to case. Markdown: `md`, `markdown`. Html: `html`, `htm`. Code: `c`, `h`, `cc`, `cpp`, `hpp`, `cs`, `go`, `rs`, `java`, `kt`, `swift`, `dart`, `py`, `rb`, `php`, `lua`, `js`, `jsx`, `mjs`, `cjs`, `ts`, `tsx`, `css`, `scss`, `sh`, `bash`, `zsh`, `ps1`, `sql`, `json`, `yaml`, `yml`, `toml`, `xml`, `ini`. Image: `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `ico`, `svg`. Text: `txt`, `log`, `csv`, `tsv`, and a name without an extension, such as `README` or `Makefile`. Every other name is unknown. The plan may add extensions to a list; it does not move one between types.
- **A3:** An image file shows no picture: it shows as binary, or as plain text when it is text. Rendering image files is out of scope.
- **A4:** A link in a rendered file does nothing, also a link to a place in the same file. Following links is out of scope.
- **A5:** Keyboard focus stays on the tree row after a file opens, so the owner can open the next file; the opening is announced to assistive technology. In the one-region layout the agent region hides when the file tab shows, so focus goes to the heading of the file tab.
- **A6:** A file tab is shown only while it is the selected view tab of its window; a minimized window with a shown file tab still asks. This keeps the rule simple, and the cost is one small read every 2 seconds per window.
- **A7:** Closing the file tab that shows shows the middle view that showed before it, because a file tab never replaces that view.
- **A8:** Size units use a period as the decimal mark and the binary units KiB and MiB; a file of 1 GiB or more shows in MiB. Local number formats are out of scope.
- **A9:** The reading position of plain text is kept by its distance from the top of the content; when the new content is shorter, the tab shows its end. The app has no access to the isolated frame, so a redraw of a rendered file starts at its top.
- **A10:** The 2-second interval and the 4-second criterion are fixed, not settings.

## Out of scope

- A switch to see the source of a rendered markdown or html file; the Changes and History parts show its text.
- Rendering image files, pdf files, or any other format than markdown and html.
- Following links from a rendered file, and a find or search in a file tab.
- Diffs or commits in a view tab; they stay in the Files agent tab.
- A live tree, a live Changes part, or a live History part (0016/A3 stays for them).
- A push from the office when a file changes, and any new office request.
- Restoring file tabs after a restart, and reordering view tabs.
- Editing a file.
- Finding the cause of the 0 KB sizes and the content that does not open; that is the plan's work.

## Clarifications

### Session 2026-12-11 (drafted from the owner's decisions)

- Q: Where does a file's content show? → A: In a file tab among the view tabs, one per agent and path (FR-003).
- Q: Which files render? → A: Markdown and html, only in the isolated frame; every other text file stays plain (FR-005, FR-006).
- Q: Does a file tab follow the file? → A: Yes, an ask every 2 seconds while it is shown (FR-007).

## Deviations
