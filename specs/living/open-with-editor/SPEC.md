# Open with editor

## Intent

The person opens the project folder of an agent in the code editor of their choice from the file view, and chooses that editor in Settings. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0043-open-with-editor](../../changes/archive/0043-open-with-editor/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0043/FR-005 and 0043/FR-007, by 0097 ([Organization view](../organization-view/SPEC.md)); each shows its final text.

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0016: [Read-only file browser of an agent](../file-browser/SPEC.md)

## Change 0043: Open with editor

### Intent

The file view of 0016 lets the person read an agent's files, but to change them the person must find the folder and open it in a code editor by hand. This change adds an "Open with editor" button to the file view that opens the agent's project folder in the code editor the person chose in Settings. Only the person chooses the program, because the button starts it on the person's computer. The file view itself stays read-only.

### Context

- The file view, its root, and its Files, Changes, and History parts come from 0016 (capability `file-browser`).
- This change also adds one office setting, `code_editor`, next to the other office settings. The rule that agents may not change settings (0002/FR-008, 0002/FR-009) already covers it.
- 0016/FR-007 forbids the file view to run a program that the repository names. The program of this change comes from the person's setting, never from the repository, and starts only on the person's press.

### Terms

| Term | Meaning |
| --- | --- |
| Code editor setting | The office setting `code_editor`: the program that "Open with editor" starts, as a program name on the PATH or a full path. An empty value means no editor is set. |
| Preset | One of five common code editor programs that Settings offers by name. |
| Another program | The Settings choice for a program that is not a preset, with a Program text field. |
| Editor folder | The folder that the button opens: the folder of the agent's project, or the agent's root (0016) when the agent has no project. |

### User stories

#### US1: Open the agent's project in my code editor (Priority: P1)

The person reviews an agent's work in the file view, presses "Open with editor", and the agent's project opens in the person's code editor.

**Why this priority:** it is the value of the change; the other stories only support it.

**Independent test:** with a code editor setting already stored, open the file view of an agent with a project and press the button; the program starts once with the project folder as its one argument, and the view says the folder opened.

**Scenarios:**

1. Given a code editor setting and an agent with a project, When the person presses "Open with editor", Then the program starts with the project folder as its only argument and the view shows "The folder opened in the code editor."
2. Given a code editor setting and an agent without a project, When the person presses the button, Then the program starts with the agent's root as its only argument.
3. Given the editor started, When the person closes the app, Then the editor keeps running.

#### US2: Choose my code editor in Settings (Priority: P1)

The person picks a preset or types another program in Settings, saves it, and finds the same choice after a restart. Agents cannot change it.

**Why this priority:** without it the button has no program to start, so US1 has no value in normal use.

**Independent test:** in Settings, choose a preset and save, then choose another program, type a full path, and save; restart the office; Settings shows the full path under "Another program".

**Scenarios:**

1. Given the Code editor section, When the person chooses a preset and presses Save, Then the office stores that program and the section shows "Code editor was saved."
2. Given the Code editor section, When the person chooses "Another program", types a program, and presses Save, Then the office stores the typed program.
3. Given a stored program that is not a preset, When Settings opens, Then the section shows "Another program" with the stored program in the Program field.
4. Given a value that breaks a value rule, When the person presses Save, Then the office keeps the old value and the section says why.
5. Given an agent, When it asks the office to change the code editor setting, Then the office refuses the request, tells the agent why, records the refusal, and keeps the old value.

#### US3: Know why the folder did not open (Priority: P2)

When no editor is set or the program cannot start, the person sees what is wrong and where to fix it.

**Why this priority:** it saves time when US1 fails, but US1 and US2 deliver value without it.

**Independent test:** open the file view with no editor set, then with a program that does not exist, and read the hint and the alert.

**Scenarios:**

1. Given no editor is set, When the file view opens, Then the button is disabled and the hint "Choose a code editor in Settings to open this folder." shows and is the button's description.
2. Given a program that does not exist, When the person presses the button, Then an alert says "The folder did not open." with "the code editor program was not found; check the Code editor setting".
3. Given a program that exists but cannot start, When the person presses the button, Then an alert says "The folder did not open." with the reason.

### Requirements

- **0043/FR-001** (US2): THE SYSTEM SHALL show a Code editor section in Settings with the choices None, the five presets, and Another program, which shows a Program text field, and WHEN the person presses Save, THE SYSTEM SHALL store the choice as the code editor setting so that it stays after a restart of the office.
- **0043/FR-002** (US2): WHEN the Code editor section opens, THE SYSTEM SHALL show the stored program as its preset, as None when the value is empty, or else as Another program with the stored value in the Program field, SHALL show a loading note until the stored value arrives, and IF the stored value does not load, THEN THE SYSTEM SHALL show the reason instead of the choices.
- **0043/FR-003** (US2): IF a new code editor setting is longer than 1,024 bytes, starts or ends with a space, or holds a control character, THEN THE SYSTEM SHALL refuse it, keep the old value, and show the reason in the section.
- **0043/FR-004** (US2): IF an agent asks to change any office setting, the code editor setting included, THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, record the refusal, and keep the old value.
- **0043/FR-005** (US1): THE SYSTEM SHALL show an "Open with editor" button in the header of the file view, and WHEN the person presses it, THE SYSTEM SHALL open the editor folder: the folder that the file view shows for a folder agent (0097 Terms), which is the folder of its running session, else the folder of its project; for every other agent the folder of its project, or the agent's root when it has no project; and SHALL keep the button disabled while the editor folder or the code editor setting is not known yet. (modified by 0097)
- **0043/FR-006** (US1): WHEN the person presses "Open with editor", THE SYSTEM SHALL read the program from the stored code editor setting at that moment, never from the page that asks, and SHALL start it as a separate process that keeps running after the app closes, with the editor folder as its one and only argument, through no shell and with no text joined to or put into the program or the folder, and SHALL NOT read the program's output; from the AppImage, SHALL start it without the variables that the AppImage sets for its own libraries.
- **0043/FR-007** (US1, US3): IF the editor folder is a network path (`\\host\share`), is not a project folder, an agent's working or worktree folder, or the folder of a running session that the office records, or is not an absolute path to an existing folder, THEN THE SYSTEM SHALL start no program and show "The folder did not open." with the reason. (modified by 0097)
- **0043/FR-008** (US3): WHILE no code editor is set, THE SYSTEM SHALL disable the button and show the hint "Choose a code editor in Settings to open this folder." as the button's description; and IF a press finds no editor set, THEN THE SYSTEM SHALL start no program and show "no code editor is set; choose one in Settings".
- **0043/FR-009** (US1, US3): WHEN the program starts, THE SYSTEM SHALL show the status "The folder opened in the code editor."; IF the program is not found, THEN THE SYSTEM SHALL show an alert "The folder did not open." with "the code editor program was not found; check the Code editor setting"; IF the program fails to start for another reason, THEN THE SYSTEM SHALL show an alert "The folder did not open." with that reason.
- **0043/FR-010** (US1, US2): THE SYSTEM SHALL NOT write the code editor program or its arguments into any log line.

### Preserved behaviors

- **0043/PB-1:** Every path rule of 0016 holds: the file view lists, reads, and diffs only inside the root (0016/FR-003), and the button reads no file and adds no way to read a path outside the folders that the file view already allows.
- **0043/PB-2:** The Files, Changes, and History parts and the refresh action work as before (0016/FR-001, 0016/FR-005, 0016/FR-006, 0016/FR-008).
- **0043/PB-3:** The file view itself writes nothing and runs no program that the repository names (0016/FR-007); the only program it starts is the one the person set, and only on the person's press.
- **0043/PB-4:** Every other Settings section looks and works as before, and the allowed agent requests stay as they are (0016/PB-1).

### User experience

**Settings flow:** the person opens Settings, finds the Code editor section with a short help text, picks a choice, types a program for Another program, and presses Save.

States of the Code editor section:

- Loading: "Loading the code editor setting." as a status (FR-002).
- Load failed: "The code editor setting did not load." with the reason (FR-002).
- Ready: the choice list, and the Program field for Another program (FR-001, FR-002).
- Saved: "Code editor was saved." as a status (FR-001).
- Refused: "Code editor was not saved." with the reason, linked to the fields it concerns (FR-003).

**File view flow:** the person opens the file view of an agent and presses "Open with editor" in its header.

States of the button:

- Loading: disabled, no hint, while the setting or the editor folder is not known yet (FR-005).
- Not set: disabled, with the hint as its description (FR-008).
- Ready: enabled (FR-005).
- Opened: "The folder opened in the code editor." as a status (FR-009).
- Failed: "The folder did not open." with the reason, as an alert (FR-007, FR-008, FR-009).

**Accessibility:** every control works with the keyboard alone; the hint is the accessible description of the disabled button; a success note is a polite status and a failure is an alert; the section and the file view header have no serious or critical accessibility violation.

No design file exists; the section follows the existing Settings cards and the button follows the existing header buttons.

### Key entities

- **Code editor setting:** one office setting with the key `code_editor`. Its value is text: a program name or a full path, or empty for no editor. Only the person changes it. It belongs to the office, not to an agent or a project.

### Success criteria

- **0043/SC-001:** Of the values longer than 1,024 bytes, with a leading space, with a trailing space, and with each kind of control character tried (tab, line feed, escape), 100% are refused with a reason and the old value stays; a value of exactly 1,024 bytes and the empty value are both stored.
- **0043/SC-002:** A program stored in Settings is still the stored value after 1 restart of the office.
- **0043/SC-003:** An agent's request to set the code editor setting is refused 1 of 1 times, appears in the action record with the reason, and the stored value is the same as before.
- **0043/SC-004:** With an empty program, a network folder, a folder that the office does not record, a relative folder, or a missing folder, 0 programs start and each answer names the reason; a program that does not exist answers "not found"; a program whose name holds spaces and shell signs starts as one program with the folder as its 1 argument.
- **0043/SC-005:** In Settings, a preset and another program are each stored with 1 Save, and a stored program that is not a preset shows as Another program with its text when Settings opens.
- **0043/SC-006:** With no editor set, the button is disabled, the hint is visible and is the button's accessible description, and a press starts 0 programs.
- **0043/SC-007:** With an editor set, 1 press starts the program 1 time with the project folder for an agent with a project, and with the agent's root for an agent without one, and the success status shows.
- **0043/SC-008:** With a program that does not exist, 1 press shows 1 alert with "The folder did not open." and the not found reason.
- **0043/SC-009:** The Code editor section and the file view header show 0 serious or critical accessibility violations.
- **0043/SC-010:** After 1 successful launch and 1 failed launch with a marker program name, the app and office logs hold 0 lines with the marker or the folder argument.

### Edge cases

- **Empty:** Another program with an empty or space-only Program field saves as no editor, so the button becomes disabled with the hint.
- **Removed meanwhile:** the person sets None in another window after the file view opened; a press then starts nothing and shows "no code editor is set; choose one in Settings".
- **Changed meanwhile:** the person changes the program in another window; the next press starts the new program, because the press reads the stored value.
- **Boundary:** a value of 1,024 bytes is stored; 1,025 bytes is refused.
- **Invalid program text:** a program with spaces, quotes, or shell signs is one program name or path; nothing splits it into arguments or runs it through a shell.
- **Folder gone:** the project folder was moved or deleted; the press starts nothing and says the folder is not a folder on this computer.
- **Program cannot start:** the file exists but cannot run; the alert gives the reason.
- **Setting cannot be read:** when the setting does not load as the file view opens, the button stays enabled and a press reports the reason from the office.
- **Unauthorized:** an agent cannot change the setting (FR-004), and the page that asks for a launch cannot name the program (FR-006).
- **Editor exits or crashes later:** the app shows nothing more; it does not wait for the program.
- **Repeated presses:** each press starts the program once more; the editor decides what a second open of the same folder does.

### Assumptions

- The five presets are common code editors that put a program of their own name on the PATH; the plan keeps the list the implementation has.
- On Windows, a program name without an extension is looked up on the PATH as `.exe`, then `.cmd`, then `.bat`, because some presets put a `.cmd` program on the PATH.
- The Custom choice of the request shows as "Another program", the label the implementation uses.
- The project folder is the folder the office records for the project; for an agent with its own worktree, the button opens the project folder, not the worktree.
- The button reads the setting once when the file view opens; a change in another window shows in its enabled state only after the view opens again, while a press always uses the stored value.
- The app trims spaces around a typed Program value before it saves; the office still refuses leading or trailing spaces from any other client.
- The page names the editor folder, and the app opens it only when the office records it for a project or an agent; the program comes only from the person's setting.
- The setting holds one program and no arguments; extra arguments are out of scope.

### Out of scope

- A different editor for each project or agent.
- Finding the installed editors on the computer.
- Opening a single file or a line in the editor.
- Extra arguments for the program.
- A terminal editor, which needs a terminal to run in.

### Clarifications

#### Session 2026-12-11

- Q: Who may set the code editor? → A: Only the person; agents are refused every settings change, this one included.
- Q: Which folder does the button open? → A: The agent's project folder, or the agent's root when it has no project.
- Q: What happens while no editor is set? → A: The button is disabled with a hint that names Settings.

### Notes from Deviations

None.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0043-open-with-editor - 2026-12-17 - new capability; 0043 named `file-browser`, which was at its size limit
- 0097-project-folder - 2026-12-23 - modified 0043/FR-005 and 0043/FR-007; its own requirements are in [Organization view](../organization-view/SPEC.md)
