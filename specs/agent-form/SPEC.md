# New agent form

## Intent

The person creates an agent in one form: picks a CLI as a command preset, chooses a project or adds one on the spot, and sees whether Git worktree isolation is possible. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0047-new-agent-form-choices](../changes/archive/0047-new-agent-form-choices/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Requirements of other capabilities that a change here modified:

| Requirement | Modified by | Final text is under                                                                      |
| ----------- | ----------- | ---------------------------------------------------------------------------------------- |
| 0010/FR-001 | 0047        | [Agent worktrees and dependencies](../agent-worktree/SPEC.md), Change 0010, Requirements |

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0010: [Agent worktrees and dependencies](../agent-worktree/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)

## Change 0047: Command presets, a project combobox, and Git worktree isolation in the new agent form

### Intent

The new agent form asks for a command as free text, a project from a plain list, and offers an "Own worktree" box only when the folder is a git repository. Three problems follow. The person must know and type the program name of each CLI, and an edit can break it. The person cannot add a project from the form, so an office without projects offers only "No project". And the person does not see the worktree choice: in the reported case the office had no project, and the working folder was not inside a git repository, so the form had nothing to offer and said nothing about why.

This change adds command presets for the main AI coding CLIs, makes the project field a combobox with a search box and an "Add project" action, and renames the worktree choice to "Git worktree isolation", shows it directly below the project field, and says why it is missing when the folder is not inside a git repository.

### Terms

| Term                    | Meaning                                                                                                             |
| ----------------------- | ------------------------------------------------------------------------------------------------------------------- |
| New agent form          | The form that the New agent button opens. 0010 calls its worktree choice "own worktree".                            |
| Preset                  | One choice of the Command preset field: a named CLI with a fixed program, or Custom.                                |
| Program                 | The first word of a command: the executable that the server starts.                                                 |
| Arguments               | The text of a command after its program.                                                                            |
| Custom                  | The preset that has no fixed program: the person edits the whole command.                                           |
| Project combobox        | The Project field of the new agent form: a button that shows the chosen project and opens a list with a search box. |
| New project form        | The existing form that creates a project from a name and a folder.                                                  |
| Git worktree isolation  | The new name, in the new agent form, of the own worktree choice of 0010.                                            |
| Outside-repository note | The text that says Git worktree isolation needs a folder or a project inside a git repository.                      |

### User stories

#### US1: Pick a CLI and add only its arguments (Priority: P1)

The person creates an agent for one of the main AI coding CLIs. The person picks the CLI, and the form fixes its program. The person types only the arguments and flags.

**Why this priority:** Every agent needs a command. A wrong program name gives an agent that does not start.

**Independent test:** Open the new agent form, pick Codex, type `--model m1`, create the agent, and see that the server gets the command `codex --model m1`.

**Scenarios:**

1. Given the new agent form, when it opens, then the Command preset field shows Claude Code, and the Command field shows the program `claude` as fixed text with an empty arguments box.
2. Given a preset other than Custom, when the person presses Backspace or Delete in the arguments box until it is empty, then the program stays, and a create sends the program alone.
3. Given the arguments `--model m1` with Claude Code, when the person picks Codex, then the arguments stay and a create sends `codex --model m1`.
4. Given a preset other than Custom, when the person pastes a full command that starts with the program of that preset, then a create sends the program once.
5. Given the arguments `--resume` with Claude Code, when the person picks Custom, then the Command field holds `claude --resume` as one editable text, and the person can change the program.
6. Given Custom with the command `my-cli --model m1`, when the person picks Codex, then the arguments box holds `--model m1` and a create sends `codex --model m1`.

#### US2: Choose or add a project from the form (Priority: P1)

The person finds a project by typing part of its name, or adds a new project without leaving the form, and the form chooses it.

**Why this priority:** An office with no project offers no project to choose, and the worktree choice depends on a project or a folder.

**Independent test:** In an office with no project, open the new agent form, open the Project combobox, activate Add project, create a project with a name and a folder, and see the Project combobox show the new project.

**Scenarios:**

1. Given projects Site and Docs, when the person opens the Project combobox, then the list shows No project, Site, Docs, and Add project.
2. Given the open list, when the person types `doc`, then the list shows Docs and Add project only.
3. Given the open list, when the person chooses a project, then the list closes, the combobox shows the project name, and keyboard focus is on the combobox.
4. Given the open list, when the person presses Escape, then the list closes and the new agent form stays open with its values.
5. Given the open list, when the person activates Add project, then the new project form opens above the new agent form; when the project is created, the new project form closes, the Project combobox shows the new project, and the other fields of the new agent form keep their values.
6. Given the new project form opened from the combobox, when the server refuses the project, then the new project form says why and stays open; when the person cancels it, the Project combobox keeps its earlier choice.

#### US3: See Git worktree isolation when the project is a git repository (Priority: P1)

The person chooses a project or a folder inside a git repository and sees the Git worktree isolation choice right below the project field, with its base and branch name. When the folder is not inside a git repository, the form says why the choice is missing.

**Why this priority:** The owner did not see the worktree choice and could not tell why.

**Independent test:** Choose a project whose folder is inside a git repository, and within 1 second see the Git worktree isolation checkbox, its hint, the Base field, and the branch name below the Project combobox. Choose a project outside a repository and see the outside-repository note.

**Scenarios:**

1. Given an empty working folder, the temporary agent choice off, and a project whose folder is inside a git repository, when the person chooses it, then the Git worktree isolation checkbox shows, off, directly below the Project combobox, with the hint "Works on its own worktree of the project.", the Base field, and the branch name to create.
2. Given Git worktree isolation on, when the person creates the agent, then the form sends the own worktree choice with the base and the branch name, as 0010 says.
3. Given a project or a folder outside a git repository, when the server answers, then the form shows the outside-repository note and no Git worktree isolation checkbox.
4. Given no project and an empty working folder, then the form shows neither the checkbox nor the note.

### Requirements

- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Gemini CLI (`gemini`), OpenCode (`opencode`), and Custom, in this order. (modified by the removal of the Aider preset, owner decision: Aider removed, no release since 2025)
- **0047/FR-002** (US1): WHILE a preset other than Custom is chosen, THE SYSTEM SHALL show the program of that preset as fixed text at the start of the Command field, SHALL let the person edit only the arguments after it, and SHALL send the program, a space, and the trimmed arguments as the command, or the program alone when the arguments are empty.
- **0047/FR-003** (US1): IF the first word of the arguments, up to the first space, is equal to the program of the chosen preset, THEN THE SYSTEM SHALL send the command without that word, so the program is sent once, and SHALL leave the text of the arguments box as the person typed it.
- **0047/FR-004** (US1): WHEN the person picks a preset other than Custom, THE SYSTEM SHALL put the program of that preset before the current arguments, where, coming from Custom, the arguments are the command without its first word; WHEN the person picks Custom, THE SYSTEM SHALL show the current full command as one editable text.
- **0047/FR-005** (US1): WHEN the new agent form opens, THE SYSTEM SHALL choose the Claude Code preset with empty arguments.
- **0047/FR-006** (US1): WHEN the Command field opens with a command already in it, THE SYSTEM SHALL choose Claude Code with empty arguments if the command is empty or only spaces, else the preset whose program is equal to the first word of the command with the rest as its arguments, else Custom with the whole command.
- **0047/FR-007** (US2): THE SYSTEM SHALL show the Project field of the new agent form as a combobox whose list holds a search box, No project, every project labeled with its name in the order of the Projects list, and an Add project action that the search never hides; WHILE the search box holds text other than spaces, THE SYSTEM SHALL show only the projects whose name contains that text, ignoring letter case, SHALL hide No project, and SHALL show "No project matches." when no project is left.
- **0047/FR-008** (US2): WHEN the person activates Add project, THE SYSTEM SHALL close the list and open the new project form, with the checks and the refusal messages it has today, above the new agent form.
- **0047/FR-009** (US2): WHEN the server creates the project, THE SYSTEM SHALL close the new project form, choose the project that this new project form created in the Project combobox, put keyboard focus on the combobox, and keep every other value of the new agent form; IF the person cancels the new project form, THEN THE SYSTEM SHALL keep the earlier project choice and put keyboard focus on the Project combobox.
- **0047/FR-010** (US2): THE SYSTEM SHALL let the person open the Project combobox, search, choose, and close it with the keyboard alone, SHALL close only the list on Escape, and SHALL give the combobox the accessible name "Project".
- **0047/FR-011** (US3): THE SYSTEM SHALL show the Git worktree isolation choice, when it shows, directly below the Project combobox and before the temporary agent choice, with the hint "Works on its own worktree of the project." read by assistive technology as its description, and with the Base field and the branch name below it.
- **0047/FR-012** (US3): WHEN the server answers that the folder it checks for Git worktree isolation (0010/FR-001) is outside a git repository, THE SYSTEM SHALL show the outside-repository note "Git worktree isolation needs a git repository: the working folder, or the project folder when the working folder is empty." in place of the Git worktree isolation choice.

### Preserved behaviors

- **0047/PB-1:** The server takes the command as one text and checks it as today; the presets add no server request and no new field to the create request.
- **0047/PB-2:** The new project form keeps its fields, checks, and messages, and the Projects list of the Agents view keeps its own New project action.
- **0047/PB-3:** Git worktree isolation creates the branch and the worktree as 0010/FR-002 says, and a temporary agent still turns it on by default (0020/FR-002).
- **0047/PB-4:** Every control of the form is reachable with the keyboard and shows the focus mark (0001/FR-028, 0033/FR-008), and the choose-folder button of the Working folder field stays (0041).

### User experience

**Flow:**

1. The person opens the new agent form and types a name.
2. The Command field shows `claude` as fixed text. The person types arguments, or picks another preset, or picks Custom and types the whole command (FR-001 to FR-005).
3. The person types or picks a working folder, or leaves it empty (0041).
4. The person opens the Project combobox, searches, and chooses a project, or activates Add project and creates one (FR-007 to FR-010).
5. Below the Project combobox, Git worktree isolation shows for a git repository, or the outside-repository note shows (FR-011, FR-012).
6. The person creates the agent.

**States:**

| State                | What the person sees                                                                       | Covered by     |
| -------------------- | ------------------------------------------------------------------------------------------ | -------------- |
| Preset               | The program as fixed text and a box for the arguments, with a hint that names the program. | FR-002         |
| Custom               | One editable command box.                                                                  | FR-004         |
| List open            | The search box, No project, the projects, a line, and Add project.                         | FR-007         |
| No match             | "No project matches." and Add project; No project is hidden while searching.               | FR-007         |
| Adding a project     | The new project form above the new agent form.                                             | FR-008         |
| Project refused      | The reason in the new project form; the new agent form waits below it.                     | FR-009, PB-2   |
| In a repository      | Git worktree isolation, its hint, Base, and the branch name, below the Project combobox.   | FR-011         |
| Outside a repository | The outside-repository note below the Project combobox.                                    | FR-012         |
| Nothing chosen       | No Git worktree isolation and no note.                                                     | US3 scenario 4 |

**Accessibility:** The Command field keeps the label "Command"; in a preset its description names the fixed program. The Project combobox has the role combobox and the name "Project", its list items have the role option, and the search box has the name "Search projects". Git worktree isolation has its hint as its description.

### Success criteria

- **0047/SC-001:** For each of the 5 presets with a program, a create with the arguments `--x` sends `<program> --x`, and a create with empty arguments sends the program alone, 10 of 10.
- **0047/SC-002:** In a preset, 12 Backspace presses and 1 Delete press in the arguments box leave the program on screen, and the create sends the program, 1 of 1.
- **0047/SC-003:** The stored-command rule of FR-006 maps `codex --model m1` to Codex with `--model m1`, `claude-dev` and `/usr/bin/claude` to Custom, and an empty command to Claude Code, 4 of 4 unit cases.
- **0047/SC-004:** With projects Site and Docs, the search text `doc` leaves exactly Docs and Add project in the list, 1 of 1.
- **0047/SC-005:** Add project with a name and a folder creates the project, closes the new project form, and the next create sends the new project id, with the name typed before still in the form, 1 of 1.
- **0047/SC-006:** With an empty working folder, after a project inside a git repository is chosen, the Git worktree isolation checkbox is visible within 1 second, and one Tab from the Project combobox reaches it, 1 of 1.
- **0047/SC-007:** An automated accessibility check of the new agent form, with the project list open and with Git worktree isolation showing, finds 0 serious and 0 critical violations, 2 of 2.

### Edge cases

| Case                                                                         | Kind       | Required behavior                                                                                                                                      |
| ---------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The arguments are only spaces.                                               | Empty      | The command is the program alone (FR-002).                                                                                                             |
| The arguments start with the program of another preset.                      | Boundary   | That word stays an argument (FR-003 names only the preset's own program).                                                                              |
| A stored command starts with a path to a program, such as `/usr/bin/claude`. | Boundary   | Custom with the whole command (FR-006).                                                                                                                |
| A project name holds the search text in the middle.                          | Boundary   | The project stays in the list (FR-007).                                                                                                                |
| The server refuses the new project.                                          | Failure    | The new project form says why and stays open (FR-009, PB-2).                                                                                           |
| The worktree lookup fails, for example the server stops.                     | Failure    | Neither Git worktree isolation nor the note shows; a create reports any refusal as today (0010).                                                       |
| A working folder outside a git repository, and a project inside one.         | Boundary   | The working folder decides (0010/FR-001): the outside-repository note shows; Git worktree isolation shows after the person empties the working folder. |
| The arguments start with `claude-dev` in Claude Code.                        | Boundary   | `claude-dev` stays an argument; the command is `claude claude-dev` (FR-003).                                                                           |
| Another window adds a project while the new project form is open.            | Concurrent | The Project combobox chooses the project that this new project form created; the list shows both projects (FR-009).                                    |
| The person changes the project while a lookup is pending.                    | Concurrent | Only the answer for the last choice shows (0010).                                                                                                      |

### Assumptions

- **0047/A1:** The program names come from each CLI's own install guide: `claude`, `codex`, `gemini`, and `opencode`. A program under another name, a wrapper, or a full path uses Custom.
- **0047/A2:** Claude Code is the first preset and the default, because it is the CLI most used in this office and the old hint named it.
- **0047/A3:** The new agent form opens with an empty command today, so FR-006 gives Claude Code there; the full rule holds for any later form that opens with a stored command, and SC-003 checks it at the unit level.
- **0047/A4:** The reported case had no project and a working folder outside a git repository, so the server answered "outside a repository" and the form correctly offered nothing. The fix is the outside-repository note, the place of the choice, and Add project; the server lookup does not change.
- **0047/A5:** The hierarchy agent form uses the same Git worktree isolation field, so it gets the new label, hint, and note. There the field stays below the Working folder field, and with an empty working folder that form shows neither the choice nor the note, as today.

### Out of scope

- Presets in the template forms, the schedule form, and the hierarchy agent form.
- A check that the program of a preset is installed.
- The name "Own worktree" in the agent details, the Settings tab, templates, and schedules.
- A change of the server requests or of the stored agent data.
- A split into three specs (one per form change). The change has 12 added requirements, above the limit of 10; the split is declined because the owner asked for one spec that covers the three changes of one form.

### Notes from Deviations

- **Preset counts (0047/SC-001).** 0047/SC-001 counts 5 presets with a program, as written when Aider was one of them. The Aider preset was removed after this change was approved (owner decision, see 0047/FR-001), so the list has 4 presets with a program and Custom. The criterion holds for each of them.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0047-new-agent-form-choices - 2026-12-16 - new capability; 0047 named `agent-panel`, which would pass its size limit; split approved on the owner's behalf, he may overturn it
