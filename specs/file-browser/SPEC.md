# Read-only file browser of an agent

## Intent

The person looks at the files of an agent in a read-only view, and reads one file in its own tab, with markdown and html shown rendered in an isolated frame. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0016-agent-file-browser](../changes/archive/0016-agent-file-browser/SPEC.md)
- [0039-file-preview-tab](../changes/archive/0039-file-preview-tab/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement                           | Modified by | Final text is under       |
| ------------------------------------- | ----------- | ------------------------- |
| 0016/FR-002, 0016/FR-004, 0016/FR-009 | 0039        | Change 0016, Requirements |

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0010: [Agent worktrees and dependencies](../agent-worktree/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0031: [Agent panel](../agent-panel/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)

## Change 0016: Read-only file browser of an agent

### Intent

Reviewing what the agents did is the owner's main job, and the desktop app showed only the terminals. This change adds a read-only file view of one agent's root, the folder its CLI starts in (its working folder, or its project's folder). The view has three parts: Files (a tree and the content of a file), Changes (the files that differ from the last commit, with their diffs), and History (the commits that change files inside the root, with each commit's files and diffs). It writes nothing, stays inside the root, shows a file of a secret-looking name only after the user reveals it, and shows content and diffs up to 512 KiB. Agents cannot use it.

### Requirements

- **0016/FR-001** (US1): WHEN the user opens the file view of an agent, THE SYSTEM SHALL list the entries of the root, and WHEN the user opens a folder, THE SYSTEM SHALL list that folder's entries, folders first and then the other entries, each group in name order, each entry with its name, its kind (folder, file, link, or other), and, for a file, its size, and SHALL list at most 1,000 entries of one folder and say how many more exist.
- **0016/FR-002** (US1): WHEN the owner activates a readable file inside the root in the Files part, THE SYSTEM SHALL show its content in the file tab of that agent and path (0039/FR-003) as 0039/FR-005 defines, IF the file is larger than the size limit THEN THE SYSTEM SHALL show its size instead, IF the file is a binary file THEN THE SYSTEM SHALL say so instead, and IF the entry is a link whose target is outside the root, missing, or a loop, a special file, or a name that is not valid UTF-8 THEN THE SYSTEM SHALL show its notice in the Files agent tab and open no file tab. (modified by 0039)
- **0016/FR-003** (US1, US2, US3): THE SYSTEM SHALL resolve every path that the file view asks for, symbolic links included, before it reads, SHALL refuse a path that is absolute, holds a `..` part, or is not inside the root, and SHALL NOT send any part of a file or a folder listing that is not inside the root.
- **0016/FR-004** (US1, US2): THE SYSTEM SHALL NOT send the content or the diff of a secret-looking file, or the diff of a rename whose old or new name is secret-looking, until the owner reveals that file; SHALL hide a revealed diff again when the owner opens another file, another part, or refreshes; and SHALL keep a revealed file shown in its file tab, through the asks of 0039/FR-007, until that tab closes, and hide it again when it closes. (modified by 0039)
- **0016/FR-005** (US2): WHERE the root is inside a git repository, WHEN the user opens the Changes part, THE SYSTEM SHALL list the changed files inside the root, at most 1,000 with the count of the others, and WHEN the user opens one, SHALL show its diff against the last commit, staged and unstaged changes together, or its size and that it is too large when the diff is over the size limit.
- **0016/FR-006** (US3): WHERE the root is inside a git repository, WHEN the user opens the History part, THE SYSTEM SHALL list the commit history in pages of 50 commits, and WHEN the user opens a commit, SHALL show its details, the files inside the root that it changed, and each file's diff against the commit's first parent.
- **0016/FR-007** (US1, US2, US3): THE SYSTEM SHALL NOT create, change, or delete any file in the root or in its git data, SHALL NOT change any agent, and SHALL NOT run any program that the repository's configuration or folder names, such as a hook, a diff driver, a text conversion, a content filter, a signature check, or a file system monitor, while it serves the file view.
- **0016/FR-008** (US1, US2, US3): THE SYSTEM SHALL show a loading state while a part of the file view waits for the office, an empty state when a folder, the changes, or the history has nothing to show, and an error state with the reason when the office cannot read what was asked, and SHALL show the time of the last load with a refresh action.
- **0016/FR-009** (US1, US2): THE SYSTEM SHALL show every file name, diff, and commit text in the file view, and the content of every file that is not a markdown file or an html file, as plain text, SHALL NOT render markup, run scripts, load images, or follow links found in them, and SHALL show each control character and bidirectional format character as a visible symbol; a markdown file and an html file SHALL render only in the isolated frame of 0039/FR-006. (modified by 0039)

### Preserved behaviors

- **0016/PB-1:** The agent's connection to the office (0002) gets no file view request: the allowed agent requests stay as they are.
- **0016/PB-2:** The office creates, changes, or deletes nothing in a CLI's configuration (0001/FR-021), in the agent's working folder, or in the repository's git data (0010/PB-2) because of the file view.
- **0016/PB-3:** The desktop app still needs the office token and a connection from the same machine for every request (0001/FR-007, FR-008).
- **0016/PB-4:** The file view changes no agent's status, session, terminal, task text, or Needs you item, and adds nothing to the action record.
- **0016/PB-5:** The panel, the terminals, and every existing dialog work as before; the file view adds one way in from an agent and nothing else changes.

### Key entities

None stored. Every answer is read from the root and its git data at the moment of the request; the office keeps no copy.

### Success criteria

- **0016/SC-001:** Of 20 requests for paths outside the root (parent parts, absolute paths, a link to a file outside, a link to a folder outside, a link inside a linked folder, and a link chain that leaves the root), 100% are refused, and 0 bytes of the outside files reach the desktop app.
- **0016/SC-002:** A file of exactly 512 KiB shows in full; a file of 512 KiB plus 1 byte shows its size and 0 bytes of content; a diff over 512 KiB shows its size and 0 lines.
- **0016/SC-003:** In a folder with 10 secret-looking files that are also changed files, opening the tree, each file, the Changes part, and each diff sends 0 bytes of their content to the desktop app until a reveal; after one reveal, exactly that one file's content arrives; after opening another file, it is hidden again. A `.env` renamed to `notes.txt`, in the Changes part and in a commit, sends 0 bytes of its diff until a reveal.
- **0016/SC-004:** After a session that lists every folder, opens every file, the changes, every diff, the history, and every commit of a test repository, the root and its git data are byte for byte the same as before, with the same modification times, no lock file was created, and a hook, a diff driver, a text conversion, a content filter, a signature check program, and a file system monitor that the repository names each wrote 0 marker files.
- **0016/SC-005:** In a repository with one modified, one staged new, one deleted, one renamed, and one untracked file inside the root and one modified file outside it, the Changes part lists exactly the 5 files inside the root, each with its kind, and each diff holds the removed and added lines of that file.
- **0016/SC-006:** With 120 commits that change the root and 10 that change only another folder of the repository, the History part shows 50, then 100, then 120 commits, newest first, none of the 10 others.
- **0016/SC-007:** Each visible state appears in a test with its text, and every action of the flow completes with the keyboard alone.
- **0016/SC-008:** A file and a commit message that hold `<script>`, an image tag, a terminal escape code (U+001B), and a right-to-left override (U+202E) show as text, with U+001B and U+202E as visible symbols, and 0 scripts run and 0 images load.
- **0016/SC-009:** In a working folder of 50,000 files, a folder of 1,000 entries lists within 2 seconds, a 512 KiB file shows within 2 seconds, and the Changes part of 1,000 changed files lists within 5 seconds.

### Notes from Deviations

- **One server commit for the folder reader and the git reader.** They share the port types of the application layer, so they do not build apart.
- **Filter switches reused.** The 0010 function that empties filter drivers lists the configuration with `config --list --name-only -z`, and it now also empties `smudge`. The 0010 worktree status and remove runs get the same switch, which changes nothing for them.
- **Submodules.** Every status and diff passes `--ignore-submodules=dirty`, so git never runs inside a submodule. A submodule shows as changed only when its recorded commit changed.
- **Root commit.** A commit without a parent is compared with the empty tree, in both the file list and the diff.
- **Renames across the root.** git pairs renames only inside the pathspec of the root, so in a subfolder root a file moved across the root's edge shows as added or deleted, never as a rename with an outside old path.
- **Pure rename.** A rename or a mode change without content change has no hunk, so its diff answers `none`, also after a reveal.
- **Read time.** The History part shows the desktop's load time, because the history answer has no read time.
- **Large commit message.** A message over the git runner's 1 MiB output limit answers `internal` instead of a shortened message.
- **Race and hard links.** An agent that swaps a folder for a link between the check and the read, or that adds a hard link to an outside file, can still make the view show that file.
- **Unix only.** The link, named pipe, and hook marker tests run on Linux and macOS, not on Windows. The `.git` refusal compares ASCII case only on Windows.
- **No hands-on run of the packaged app.** The desktop flow ran against the mock core and the server against real repositories, not together on a real agent.

## Change 0039: File preview in a tab

### Intent

The owner reads the agents' files in the Files agent tab, where the content shares a narrow area with the tree, every file shows 0 KB, and content does not open. This change opens a file in its own view tab above the middle region, where there is room to read it. A markdown file and an html file show rendered, inside an isolated frame that runs nothing and loads nothing, and the tab follows the file as the agent writes it. Each row of the tree shows an icon of its type and the real size, so the owner finds the right file at a glance.

### Terms

| Term                                                                                   | Meaning                                                                                                                                                                                                                                                            |
| -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Root, inside the root, file view, size limit, secret-looking file, reveal, binary file | As defined in 0016.                                                                                                                                                                                                                                                |
| Middle region, view tab, agent region, agent tab                                       | As defined in 0031.                                                                                                                                                                                                                                                |
| File tab                                                                               | A view tab that shows one file of one agent's root.                                                                                                                                                                                                                |
| Readable file                                                                          | A regular file inside the root whose name is valid UTF-8, or a link inside the root whose target is such a file.                                                                                                                                                   |
| Shown                                                                                  | A file tab is shown while it is the selected view tab of its window.                                                                                                                                                                                               |
| Extension                                                                              | The part of the name after its last `.`, compared without regard to case. A name with no `.`, or whose only `.` is its first character, has no extension.                                                                                                          |
| Markdown file                                                                          | A readable file with the extension `md` or `markdown`.                                                                                                                                                                                                             |
| Html file                                                                              | A readable file with the extension `html` or `htm`.                                                                                                                                                                                                                |
| File type                                                                              | The type that picks a row's icon: folder, markdown, html, code, image, text, or unknown (FR-001).                                                                                                                                                                  |
| Isolated frame                                                                         | An area of the window that shows rendered content and has no rights: no script runs in it, it has no access to the app or its data, it cannot submit a form, open a window, or navigate the window, and nothing loads into it from the network or the file system. |

### Data flow and trust boundary

- **Into a file tab:** the answer to the existing file read request of 0016 for one agent and path, with the reveal choice. The tab asks again every 2 seconds while it is shown (FR-007). No new office request and no new path rule exist.
- **Threats and controls:**

  | Threat                                                                                                         | Control                                                                                                           |
  | -------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
  | A markdown or html file runs a script that reads the office token, calls the office, or changes the app.       | The content renders only in the isolated frame; 0 scripts run (FR-006, SC-005).                                   |
  | A rendered file loads a remote image, style, or font that reports to an outside host that the owner opened it. | Nothing loads from the network; only inline styles and images embedded in the file as data show (FR-006, SC-005). |
  | A rendered file navigates the window away, opens a window, or submits a form to an outside host.               | The frame cannot navigate the window, open a window, or submit a form; a link does nothing (FR-006, SC-005).      |
  | A rendered file loads a local file, such as a key beside it, through a relative path.                          | Nothing loads from the file system (FR-006).                                                                      |
  | The 2-second asks send a secret-looking file before a reveal.                                                  | The asks use the same read with the same reveal rule (0016/FR-004 as modified, SC-007).                           |

- **Residual risk:** rendered text can hide or reorder characters, for example with a bidirectional format character or a style that hides text, so a rendered preview can differ from the bytes. The Changes and History parts still show every change as plain text with visible symbols (0016/FR-009), and they are the place to review what an agent wrote.

### Requirements

- **0039/FR-001** (US3): THE SYSTEM SHALL show in each row of the Files tree a decorative icon of its file type: folder for a folder and for a link to a folder inside the root; markdown, html, code, image, or text for a file, or a link that is not to such a folder, whose extension is in the list of that type in the Assumptions (A2); and unknown for every other entry, a special file included; and SHALL keep the entry's kind as text for assistive technology and hide the icon from it.
- **0039/FR-002** (US1, US3): THE SYSTEM SHALL show the real size of each file row in readable units: below 1,024 bytes as whole bytes (`512 B`), below 1,048,576 bytes as KiB, else as MiB, each with one decimal rounded down (`1.5 KiB`, `1023.9 KiB`, `5.0 MiB`), so that a non-empty file never shows 0, and an empty file shows `0 B`.
- **0039/FR-003** (US1): WHEN the owner activates a readable file in the Files tree by click, Enter, or Space, THE SYSTEM SHALL show a file tab for that agent and path, after the other view tabs in the order opened, with the file name as its label and an accessible name that holds the path from the root and the agent's name; and IF a file tab of that agent and path is already open in the window THEN THE SYSTEM SHALL show that tab and add no other.
- **0039/FR-004** (US1): THE SYSTEM SHALL give every file tab a close control like the other closable view tabs (0031/FR-003, 0033/FR-003), SHALL end the tab's reveal and its asks when it closes, and SHALL open no file tab when the app starts.
- **0039/FR-005** (US1, US2): THE SYSTEM SHALL show in a file tab a markdown file and an html file rendered in the isolated frame, and every other text file as read-only plain text with line numbers under the rules of 0016/FR-009; and SHALL show the loading, secret-looking, too-large, binary, empty-file, and error states of 0016 in the tab, with the time of the last load.
- **0039/FR-006** (US2): THE SYSTEM SHALL render markdown and html, raw html inside markdown included, only in the isolated frame, SHALL show there only inline styles and images embedded in the file as data, and WHEN the owner activates a link or a form control in the frame, SHALL NOT navigate the window, open a window, submit the form, or send any request.
- **0039/FR-007** (US2): WHILE a file tab is shown, THE SYSTEM SHALL ask the office for its file again through the existing file read request every 2 seconds, with at most one ask of a tab waiting at a time, SHALL redraw the tab only when the state, the size, or the content changed, and SHALL keep the reading position of plain text as far as the new content allows, while a rendered frame shows its new content from the top; WHILE a file tab is not shown, THE SYSTEM SHALL NOT ask; and WHEN a tab becomes shown, THE SYSTEM SHALL ask at once.

### User experience

**Flow:**

1. The owner opens an agent's Files agent tab. Each row shows its icon, its name, and, for a file, its size.
2. He activates a file. A file tab with the file name shows after the other view tabs, and the middle region shows the file. Keyboard focus stays on the tree row, so he can open the next file; the opening is announced to assistive technology.
3. A markdown or html file shows rendered; any other text file shows as plain text with line numbers.
4. While the tab shows, it follows the file on disk.
5. He closes the tab with its close control; when it was the tab that showed, the middle view that showed before it shows again.

**Visible states of a file tab:**

| State          | What the owner sees                                                                                                                                     | Covered by                              |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------- |
| Loading        | The loading indicator of 0016, with text for assistive technology.                                                                                      | FR-005                                  |
| Plain text     | Read-only text with line numbers and visible symbols.                                                                                                   | FR-005, US1 scenario 1                  |
| Rendered       | The formatted markdown or html in the isolated frame.                                                                                                   | FR-005, FR-006, US2 scenarios 1 and 2   |
| Empty file     | "This file is empty."                                                                                                                                   | FR-005                                  |
| Secret-looking | "This file may hold a secret" and a Reveal action; no content until then.                                                                               | 0016/FR-004 as modified, US1 scenario 4 |
| Too large      | Its size and the 512 KiB limit; no content.                                                                                                             | FR-005, 0016/FR-002 as modified         |
| Binary         | "Binary file, not shown"; no content.                                                                                                                   | FR-005, 0016/FR-002 as modified         |
| Error          | The reason, for example that the file no longer exists or that the office is not reachable; the tab recovers by itself when the file can be read again. | FR-005, FR-007, US2 scenario 6          |

The tree rows add the icon (FR-001) and the readable size (FR-002); the notices of the Files agent tab stay as in 0016.

**Design:** no fixed design exists. File tabs look like the other closable view tabs, and the icons follow the existing icon style of the app; no new visual style.

**Accessibility:**

- A file tab is a view tab: Left and Right move between tabs, its close control has its own place in the focus order (0033/FR-003), and F6 reaches the middle region (0033/FR-001).
- The tab's accessible name holds the file's path from the root and the agent's name; the visible label is the file name.
- The icon is hidden from assistive technology; the kind is text.
- The rendered frame is reachable and scrolls by keyboard; a redraw by FR-007 moves no keyboard focus and makes no announcement.
- Text outside the frame meets WCAG 2.2 AA contrast, and the tab reflows at 200% zoom without hiding text.

### Key entities

| Entity   | Represents                                | Key attributes                                                                                                  | Identity and relationships                                                               |
| -------- | ----------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| File tab | One open file of one agent in one window. | agent, path from the root, label, reveal (on or off), last answer (state, size, content), time of the last load | One per agent and path in a window. Not stored: it ends when it closes or the app quits. |

### Success criteria

- **0039/SC-001:** In a folder with a folder, a link to a folder inside the root, `a.md`, `b.HTML`, `c.ts`, `d.png`, `README`, and `f.zip`, 8 of 8 rows show the icon of their file type (folder, folder, markdown, html, code, image, text, unknown), and 8 of 8 accessible names hold the kind as text and no icon name.
- **0039/SC-002:** Files of 1, 1,023, 1,024, 1,536, 1,048,575, 1,048,576, and 5,242,880 bytes show `1 B`, `1023 B`, `1.0 KiB`, `1.5 KiB`, `1023.9 KiB`, `1.0 MiB`, and `5.0 MiB`; in a real agent root of at least 20 non-empty files, 0 rows show a size of 0, and 10 of 10 non-empty text files within the size limit open in a tab that shows their first line.
- **0039/SC-003:** Activating a file opens 1 file tab with the file name as label; activating it again by click, Enter, and Space leaves exactly 1 tab for it, and that tab shows; the same path of 2 agents gives 2 tabs; after an app restart, 0 file tabs are open.
- **0039/SC-004:** With a file tab shown, in 10 of 10 trials a change of the file on disk shows in the tab within 4 seconds; a delete shows the error state within 4 seconds and a recreate shows the file again within 4 seconds; a file that does not change for 60 seconds causes 0 redraws, and a tab that is not shown sends 0 asks in 60 seconds.
- **0039/SC-005:** An html file and a markdown file, each holding a script element, an inline event handler, a remote image, a remote style, a form with a submit button, a link to another site, and a self-refresh to another site, are opened and every link and button in them is activated: 0 scripts run, 0 network requests leave the app, 0 windows open, 0 forms submit, and the app window does not navigate; an image embedded as data and an inline style in the same files show.
- **0039/SC-006:** A markdown file with 2 headings, a list, a table, and a code block shows each as a formatted element, with 0 of the markup characters (`#`, `|`, ` ``` `) of those elements visible as text.
- **0039/SC-007:** A secret-looking file in a tab sends 0 bytes of content before a reveal, during 60 seconds of asks included; after a reveal its content stays for 60 seconds of asks; after the tab closes and the file opens again, 0 bytes arrive until a new reveal. The tests of 0016/SC-001, SC-004, and SC-008 pass unchanged for the tree, the Changes part, the History part, and plain text tabs.
- **0039/SC-008:** The tree with icons and a file tab in each state have 0 serious or critical accessibility violations, and every action of the flow completes with the keyboard alone.

### Edge cases

| Case                                                                                                           | Kind         | Required behavior                                                                                                                                        |
| -------------------------------------------------------------------------------------------------------------- | ------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| An empty file.                                                                                                 | Empty        | Its row shows `0 B`; its tab shows "This file is empty."                                                                                                 |
| A name with no extension, a name such as `.gitignore`, or an extension in no list.                             | Empty        | The unknown icon; a text file opens as plain text (FR-001, FR-005).                                                                                      |
| A name such as `notes.md.txt`, or `NOTES.MD`.                                                                  | Boundary     | The last extension decides, without regard to case: text, then markdown (Terms).                                                                         |
| A markdown, html, or text file of exactly the size limit, or one byte over.                                    | Boundary     | Exactly the limit shows; one byte over shows the too-large state (0016/FR-002).                                                                          |
| A markdown or html file that is not valid UTF-8.                                                               | Boundary     | It renders with each invalid byte sequence replaced by a visible replacement mark (0016 Edge cases).                                                     |
| An image file or an `svg` file.                                                                                | Boundary     | The image icon; the tab shows the binary state, or for text such as `svg`, plain text; no image renders (A3).                                            |
| A file name with a control character or a bidirectional format character.                                      | Boundary     | The tab label and its accessible name show it as a visible symbol (0016/FR-009).                                                                         |
| A long file name.                                                                                              | Boundary     | The label is shortened with an ellipsis; the accessible name holds the full path.                                                                        |
| 30 file tabs are open.                                                                                         | Boundary     | Every tab stays reachable by pointer and by Left and Right; the window does not scroll sideways.                                                         |
| The same file through a link and through its own path.                                                         | Boundary     | Two tabs, one per path (Key entities).                                                                                                                   |
| A link to a file inside the root.                                                                              | Boundary     | The icon of the link's own name; the tab shows the target (0016 Edge cases).                                                                             |
| The file grows over the size limit, becomes binary, or becomes secret-looking by a rename while its tab shows. | Concurrent   | The tab follows the path: the next ask shows the new state; a rename shows that the file no longer exists.                                               |
| The agent writes the file many times within 2 seconds.                                                         | Concurrent   | The tab shows the state of the last ask; each ask shows a whole answer, never part of one.                                                               |
| Two windows show the same file.                                                                                | Concurrent   | Each window has its own tab and its own asks (0031).                                                                                                     |
| The agent is deleted while its file tab is open.                                                               | Failure      | The next ask fails; the tab shows the error state until the owner closes it.                                                                             |
| The office is not reachable or rejects the token.                                                              | Unauthorized | The tab shows the error state and the app's existing not-reachable or not-authorized state; the asks go on and the tab recovers when the office answers. |
| An agent asks for a file from its session.                                                                     | Unauthorized | The agent connection does not offer it (PB-4).                                                                                                           |
| A rendered file tries to read the app's stored data or the office token.                                       | Unauthorized | It gets nothing; the isolated frame has no access to the app or its data (FR-006).                                                                       |

### Assumptions

- **0039/A1:** The direction listed 0016/FR-004 as preserved, and also asked for a reveal that lasts while its tab stays open. These conflict with the 0016 text "hide it again when the user opens another file, another part, or refreshes", so 0016/FR-004 is modified for file tabs only, and its send rule is preserved (PB-2).
- **0039/A2:** Extension lists, compared without regard to case. Markdown: `md`, `markdown`. Html: `html`, `htm`. Code: `c`, `h`, `cc`, `cpp`, `hpp`, `cs`, `go`, `rs`, `java`, `kt`, `swift`, `dart`, `py`, `rb`, `php`, `lua`, `js`, `jsx`, `mjs`, `cjs`, `ts`, `tsx`, `css`, `scss`, `sh`, `bash`, `zsh`, `ps1`, `sql`, `json`, `yaml`, `yml`, `toml`, `xml`, `ini`. Image: `png`, `jpg`, `jpeg`, `gif`, `webp`, `bmp`, `ico`, `svg`. Text: `txt`, `log`, `csv`, `tsv`, and a name without an extension, such as `README` or `Makefile`. Every other name is unknown. The plan may add extensions to a list; it does not move one between types.
- **0039/A3:** An image file shows no picture: it shows as binary, or as plain text when it is text. Rendering image files is out of scope.
- **0039/A4:** A link in a rendered file does nothing, also a link to a place in the same file. Following links is out of scope.
- **0039/A5:** Keyboard focus stays on the tree row after a file opens, so the owner can open the next file; the opening is announced to assistive technology. In the one-region layout the agent region hides when the file tab shows, so focus goes to the heading of the file tab.
- **0039/A6:** A file tab is shown only while it is the selected view tab of its window; a minimized window with a shown file tab still asks. This keeps the rule simple, and the cost is one small read every 2 seconds per window.
- **0039/A7:** Closing the file tab that shows shows the middle view that showed before it, because a file tab never replaces that view.
- **0039/A8:** Size units use a period as the decimal mark and the binary units KiB and MiB; a file of 1 GiB or more shows in MiB. Local number formats are out of scope.
- **0039/A9:** The reading position of plain text is kept by its distance from the top of the content; when the new content is shorter, the tab shows its end. The app has no access to the isolated frame, so a redraw of a rendered file starts at its top.
- **0039/A10:** The 2-second interval and the 4-second criterion are fixed, not settings.

### Out of scope

- A switch to see the source of a rendered markdown or html file; the Changes and History parts show its text.
- Rendering image files, pdf files, or any other format than markdown and html.
- Following links from a rendered file, and a find or search in a file tab.
- Diffs or commits in a view tab; they stay in the Files agent tab.
- A live tree, a live Changes part, or a live History part (0016/A3 stays for them).
- A push from the office when a file changes, and any new office request.
- Restoring file tabs after a restart, and reordering view tabs.
- Editing a file.
- Finding the cause of the 0 KB sizes and the content that does not open; that is the plan's work.

### Notes from Deviations

None.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The split line records the split of the office spec.

- 0016-agent-file-browser - 2026-11-23
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
- 0039-file-preview-tab - 2026-12-13
