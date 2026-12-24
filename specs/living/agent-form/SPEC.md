# New agent form

## Intent

The person creates an agent in one form: picks a CLI as a command preset, picks its model and thinking level, chooses a project or adds one on the spot, and sees whether Git worktree isolation is possible. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0047-new-agent-form-choices](../../changes/archive/0047-new-agent-form-choices/SPEC.md)
- [0066-antigravity-preset](../../changes/archive/0066-antigravity-preset/SPEC.md)
- [0103-model-and-level](../../changes/archive/0103-model-and-level/SPEC.md)
- [0108-shell-command-hint](../../changes/archive/0108-shell-command-hint/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under       |
| ----------- | ----------- | ------------------------- |
| 0047/FR-001 | 0066        | Change 0047, Requirements |
| 0047/FR-004 | 0103        | Change 0047, Requirements |
| 0047/US1    | 0103        | Change 0047, User stories |
| 0047/A1     | 0066        | Change 0047, Assumptions  |

Requirements of other capabilities that a change here modified:

| Requirement | Modified by | Final text is under                                                                      |
| ----------- | ----------- | ---------------------------------------------------------------------------------------- |
| 0001/FR-020 | 0103        | [Server and terminal](../server-and-terminal/SPEC.md), Change 0001, Requirements         |
| 0019/FR-010, 0019/SC-009 | 0103 | [CLI sign-in check](../cli-sign-in-check/SPEC.md), Change 0019                           |
| 0078/FR-004 | 0103        | [Settings and About](../settings-and-about/SPEC.md), Change 0078, Requirements           |
| 0010/FR-001 | 0047        | [Agent worktrees and dependencies](../agent-worktree/SPEC.md), Change 0010, Requirements |

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0010: [Agent worktrees and dependencies](../agent-worktree/SPEC.md)
- 0019: [CLI sign-in check](../cli-sign-in-check/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0032: [Office scene](../office-scene/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0002, 0052, 0074: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0009: [Agent and team templates](../agent-templates/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0034: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0037: [Agent definition](../agent-definition/SPEC.md)
- 0078: [Settings and About](../settings-and-about/SPEC.md)
- 0080: [Private files out of the agents' reach](../agent-confinement/SPEC.md)
- 0098: [Organization view](../organization-view/SPEC.md)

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
3. Given the arguments `--x --model m1` with Claude Code, when the person picks Codex, then `--x` stays, the model option leaves, and a create sends `codex --x`. (modified by 0103)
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

- **0047/FR-001** (US1): THE SYSTEM SHALL show a Command preset field directly below the Command field of the new agent form, with the presets Claude Code (program `claude`), Codex (`codex`), Antigravity CLI (`agy`), OpenCode (`opencode`), and Custom, in this order. (modified by the removal of the Aider preset, owner decision: Aider removed, no release since 2025; modified by 0066: Gemini CLI (`gemini`) was in the place of Antigravity CLI)
- **0047/FR-002** (US1): WHILE a preset other than Custom is chosen, THE SYSTEM SHALL show the program of that preset as fixed text at the start of the Command field, SHALL let the person edit only the arguments after it, and SHALL send the program, a space, and the trimmed arguments as the command, or the program alone when the arguments are empty.
- **0047/FR-003** (US1): IF the first word of the arguments, up to the first space, is equal to the program of the chosen preset, THEN THE SYSTEM SHALL send the command without that word, so the program is sent once, and SHALL leave the text of the arguments box as the person typed it.
- **0047/FR-004** (US1): WHEN the person picks a preset other than Custom, THE SYSTEM SHALL put the program of that preset before the current arguments, where, coming from Custom, the arguments are the command without its first word, and, coming from another preset, the arguments are the current ones without the model options and the level options that the option table of 0103 reads for the preset that the person leaves, and SHALL say that both fields are back to Program default WHEN it removed one; WHEN the person picks Custom, THE SYSTEM SHALL show the current full command as one editable text. (modified by 0103)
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

- **0047/A1:** The program names come from each CLI's own install guide: `claude`, `codex`, `agy`, and `opencode`. A program under another name, a wrapper, or a full path uses Custom. (modified by 0066: `agy` of Antigravity CLI was `gemini` of Gemini CLI)
- **0047/A2:** Claude Code is the first preset and the default, because it is the CLI most used in this office and the old hint named it.
- **0047/A3:** The new agent form opens with an empty command today, so FR-006 gives Claude Code there; the full rule holds for any later form that opens with a stored command, and SC-003 checks it at the unit level.
- **0047/A4:** The reported case had no project and a working folder outside a git repository, so the server answered "outside a repository" and the form correctly offered nothing. The fix is the outside-repository note, the place of the choice, and Add project; the server lookup does not change.
- **0047/A5:** The hierarchy agent form uses the same Git worktree isolation field, so it gets the new label, hint, and note. There the field stays below the Working folder field, and with an empty working folder that form shows neither the choice nor the note, as today.

### Out of scope

- Presets in the schedule form. (modified by 0103: the template forms and the Settings tab have them now)
- A check that the program of a preset is installed.
- The name "Own worktree" in the agent details, the Settings tab, templates, and schedules.
- A change of the server requests or of the stored agent data.
- A split into three specs (one per form change). The change has 12 added requirements, above the limit of 10; the split is declined because the owner asked for one spec that covers the three changes of one form.

### Notes from Deviations

- **Preset counts (0047/SC-001).** 0047/SC-001 counts 5 presets with a program, as written when Aider was one of them. The Aider preset was removed after this change was approved (owner decision, see 0047/FR-001), so the list has 4 presets with a program and Custom (0066 later replaced Gemini CLI by Antigravity CLI). The criterion holds for each of them.

## Change 0066: Antigravity CLI preset

### Intent

The owner wants the app to name the agent kind that follows Gemini CLI as Antigravity. Antigravity CLI follows Gemini CLI, and it is a separate program, `agy`; `gemini` still runs Gemini CLI. A preset that says Antigravity CLI must therefore start `agy`, and an agent that runs `agy` shows the same character as an agent that runs `gemini`. Agents that already run `gemini` keep working as before.

### Requirements

- **0066/FR-001**: THE SYSTEM SHALL show an agent whose command runs the program `agy` with the character kind of `gemini` (0032/FR-001), in every place that shows a character.
- **0066/FR-002**: WHEN a session of an agent that runs `agy` makes its conversation, THE SYSTEM SHALL record the id of that conversation as the session's CLI session id, so that the session can be continued.
- **0066/FR-003**: WHEN a person continues a session of an agent that runs `agy` that has a recorded conversation id, THE SYSTEM SHALL start `agy` on that same conversation, also after the server or the app was restarted.
- **0066/FR-004**: IF two agents that run `agy` start in the same folder at the same time, or no new conversation of the agent's folder appears in time, THEN THE SYSTEM SHALL record no conversation id and SHALL show the session as one that cannot be continued, with the reason; it never records the conversation of another agent.
- **0066/FR-005**: WHEN `agy` shows its sign-in screen in the first seconds of a session, THE SYSTEM SHALL end the session as not signed in with the line of the screen as the reason, as it does for the other CLIs (0019).
- **0066/FR-006**: IF the recorded conversation of an `agy` session no longer exists in the CLI's own data, THEN THE SYSTEM SHALL show that the session cannot be continued, with the reason (0052).

### Preserved behaviors

- **0066/PB-1:** An agent whose command runs `gemini` keeps its command, starts, continues its sessions, and is checked for the sign-in screen as before, and shows the character kind of `gemini`.
- **0066/PB-2:** The command of an existing agent is never changed by this change; the form only shows it under the preset that 0047/FR-006 picks.
- **0066/PB-3:** The kind of every other program, and the general kind for unknown programs, stays as before (0032/FR-001).

### Success criteria

- **0066/SC-001:** In the new agent form, the preset list shows the 6 presets of 0047/FR-001 in its order, and choosing Antigravity CLI with no arguments gives the command `agy` (1 of 1).
- **0066/SC-002:** Agents with the commands `agy`, `agy --flag`, `/home/user/.local/bin/agy`, `AGY`, and `gemini` show the character kind of `gemini` (5 of 5).
- **0066/SC-003:** The Command field of an agent with the command `gemini --model m1` shows the Custom preset with the whole command `gemini --model m1` (1 of 1).
- **0066/SC-004:** An `agy` agent whose session made a conversation shows that conversation's id on the session, and a continue of the session starts `agy` on the same id (1 of 1, with a stand-in `agy` that keeps its data as `agy` 1.4.8 does).
- **0066/SC-005:** An `agy` agent that shows the sign-in screen of `agy` 1.4.8 ("You are currently not signed in. Select login method:") ends as not signed in (1 of 1).

### Edge cases

- A command with arguments: the kind follows the program, which is the first word of the command, without its folder (this change reads 0032/FR-001 so; `agy --flag` is the kind of `gemini`; `codex --model m1` is the kind of `codex`).
- A folder named `agy` in the path of another program (`/opt/agy/run`) does not count; the program is `run`, so the kind is general.
- An existing agent with the command `gemini`: the form shows Custom, because no preset has the program `gemini` (0047/FR-006); the agent keeps working (PB-1, PB-2).
- `agy` makes a conversation only at the first submitted input. A session that is ended before its first input has no conversation, so it cannot be continued (FR-004). The office looks for the conversation from the first line sent into the session, so a conversation of the same folder made before that line is never taken.
- `agy --add-dir <folder>`: `agy` 1.4.8 stores the folder it started in and the added folders as one sorted list, so the index does not say which folder it started in. The conversation counts for a start in any folder of that list. An added folder that sorts before the start folder therefore does not stop the office from recording the id (checked with the real `agy` 1.4.8 on 2026-12-20). An office start in an added folder that overlaps a run that `agy` started elsewhere can take that run's id; a start in the same folder at the same time gives no id (FR-004).
- A person continues the conversation in `agy` itself with `/resume`, or in another `agy` outside the office: the session keeps its recorded id; the office reads only what `agy` stored.

### Assumptions

- **0066/A1:** _Superseded by FR-002 to FR-006 on 2026-12-16._ Was: the server has no adapter of its own for `agy`, so an agent that runs `agy` starts as a generic command.
- **0066/A2:** The program name `agy` comes from the install guide of Antigravity CLI, as 0047 A1 takes the other program names from each CLI's own install guide.
- **0066/A3:** The stored kind key stays `gemini`; only the program `agy` maps to it. Decided on the owner's behalf on 2026-12-13; he may overturn it.
- **0066/A4:** What `agy` 1.4.8 stores, read from its help, its release notes, and its data folder layout (no credential file was opened): each conversation is a file named by its UUID in `~/.gemini/antigravity-cli/conversations`, made at the first submitted input (its log writes "Created conversation <id>" right before the first user message); the CLI's index `conversation_summaries.db` holds each conversation's folders as `file://` addresses; `--conversation <id>` resumes a conversation by its id. `agy` has no option to choose the id of a new conversation, and no sign-in status command.
- **0066/A5:** The sign-in screen words come from a run of `agy` 1.4.8 with an empty home folder (checked by hand on 2026-12-16).
- **0066/A6:** Unverified with the real `agy`, because its quota was used up when this change was made: a continue with `--conversation <id>` of a conversation that the office recorded; the time between the conversation file and its row in the index (the office looks for 15 seconds); the order of the folders in the index when `--add-dir` is used; the form of a Windows folder in the index. The tests use a stand-in `agy` that keeps its data in the layout of A4.
- **0066/A7:** `agy` has hooks, but it reads them only from its own settings files, which the office never writes (0001/FR-021), and it has no option that names a hooks file for one session. So the status of an `agy` agent still comes from its terminal.

### Out of scope

- Status hooks for `agy` (A7).
- A session name shown in `agy`: the office keeps the name of a task session in the office only.
- A Gemini CLI preset next to Antigravity CLI; an agent that runs `gemini` is edited under Custom.
- A change of the character art of the `gemini` kind.

### Clarifications

- Q: Is the change only the label, with the preset still starting `gemini`? → A: No. Antigravity CLI is the program `agy`, so a label alone would start the wrong program. The preset starts `agy`, `agy` shows the kind of `gemini`, and agents that run `gemini` stay as they are. Decided on the owner's behalf, 2026-12-13.
- Q: Does an `agy` agent get the session handling of the other CLIs? → A: Yes, as far as `agy` 1.4.8 shows it: the conversation id is recorded and continued, the sign-in screen ends the session as not signed in, and a missing conversation shows the session as one that cannot be continued (FR-002 to FR-006). Status hooks stay out (A7). Added on 2026-12-16.

### Notes from Deviations

- **Preset count (0066/SC-001).** 0066/SC-001 counts 6 presets, as written when Aider was one of them. The list has 5: Claude Code, Codex, Antigravity CLI, OpenCode, and Custom.
- **Session requirements (0066/FR-002 to 0066/FR-006).** The change grew after its approval: on 2026-12-16 an adapter for `agy` replaced the generic start that 0066/A1 assumed. These requirements describe session handling that the server does. They stay here with the rest of 0066, which is one change; the rules they extend are in [Server and terminal](../server-and-terminal/SPEC.md) (0001), [CLI sign-in check](../cli-sign-in-check/SPEC.md) (0019), and [Agent hierarchy and directives](../agent-hierarchy/SPEC.md) (0052).

## Change 0103: Choose the model and the thinking level of an agent

The person picks the program of an agent from a list, but must know and type the option and the exact name for its model and its thinking level. A wrong name shows only when the agent starts. The person wants to pick both from lists that show what the installed program offers, and to type a name when the list does not have it. The command stays the one place that says how an agent starts, so what the fields show is what the office passes to the program at each start. The user stories, the programs checked, and the rest of the edge cases and assumptions are in the archived spec.

### Terms

| Term | Meaning |
|---|---|
| Program default | The first choice of both fields: the command holds no option for it, so the program decides. |
| Model option, level option | An option in the arguments that sets the model or the thinking level, in one of the spellings of the option table. |
| List command | The fixed command of a preset that prints its models: `codex debug models`, `agy models`, `opencode models --standalone`, or `pi --list-models`. |
| Inline configuration | The environment variable `OPENCODE_CONFIG_CONTENT`: a configuration object that OpenCode merges with the person's own configuration for one run, without a change of any file. |
| Built-in list | The models of Claude Code that the app itself knows: `fable`, `opus`, `sonnet`, `haiku`, with the date 2026-12-23. |
| Names used before | The model names in the model options of the stored commands of the agents (archived ones included) and the templates of this office whose program is `claude`. |
| Last known list | The newest list that a list command gave since the server started, for the same program and environment. |

| Own model name | A name of the program's own service. It holds only letters, digits, `-`, and `.`; for `claude`, `[1m]` may follow at the end. For `claude` it is `default`, `best`, `fable`, `opus`, `sonnet`, `haiku`, or `opusplan`, or starts with `claude-`. For `codex` it starts with `gpt-` or `codex-`. |
| Neutral option | A model option of `claude` or `codex` whose value is an own model name, or a level option of them whose value is one word of letters. |

Option table. `<m>` is a model name and `<l>` a level:

| Preset | Model options that are read | Model option that is written | Level options that are read | Level option that is written |
|---|---|---|---|---|
| Claude Code | `--model <m>`, `--model=<m>` | `--model <m>` | `--effort <l>`, `--effort=<l>` | `--effort <l>` |
| Codex | `-m <m>`, `-m<m>`, `-m=<m>`, `--model <m>`, `--model=<m>`, and the key `model=<m>` as a configuration value | `-m <m>` | the key `model_reasoning_effort=<l>` as a configuration value | `-c model_reasoning_effort=<l>` |
| Antigravity CLI | `--model <m>`, `--model=<m>` | `--model <m>` | `--effort <l>`, `--effort=<l>` | `--effort <l>` |
| Pi | `--model <m>`, `--model=<m>`, each also as `<m>:<l>` | `--model <m>` | `--thinking <l>`, `--thinking=<l>`, and the part `:<l>` of the model option | `--thinking <l>` |
| OpenCode | `--model <m>`, `--model=<m>`, each also as `<m>#<l>` | `--model <m>` | the part `#<l>` of the model option | the part `#<l>` after the model name |

A configuration value of Codex is written after `-c`, `-c=`, `-c` without a space, `--config`, or `--config=`, with or without quotation marks around the value and with or without spaces around its `=`. In a model name of Pi, the part after the last `:` is a level only when it is one of the levels of Pi in Context; else it belongs to the name.

The **option that counts** is the one whose value the program uses: for Codex, an `-m` or `--model` before a key `model`; for Pi, a `--thinking` before a level in the model name; and among options of the same rank, the last one.

The model option of OpenCode is a form of the office: the interactive program has no such option, so the office takes it out at the start and passes it in another way (FR-009).

### Requirements

- **0103/FR-001** (US1, US5): WHILE the preset is Claude Code, Codex, Antigravity CLI, OpenCode, or Pi, THE SYSTEM SHALL show below the Command preset field a Model field and a Thinking level field, each with "Program default" as its first choice; WHILE the preset is Custom, SHALL show neither; and SHALL show the command with its presets (0047/FR-001 to 0047/FR-006) and these fields in the same way in New agent, Add lead, Add member, and Create CEO (0098/FR-002), in the Settings tab of an agent, in the agent template form, and in each entry of the team template form, and the two fields in the CEO step of the setup wizard (0078/FR-004).
- **0103/FR-002** (US1, US3): WHEN the person picks or types a value in the Model or the Thinking level field, THE SYSTEM SHALL write it into the arguments at once: into the option of that kind that counts (Terms), with its place and its spelling kept, and with every other option of that kind removed; or, WHILE the arguments hold none, as a new option of the option table directly after the program, the model before the level; WHEN the person picks Program default, SHALL remove every option of that kind; WHERE the level is a part of the model name (OpenCode, and Pi with `:<l>`), SHALL keep that part when the person picks another model, and SHALL remove it together with the model; SHALL keep every other word of the arguments as it is typed and leave one space between the words that stay on both sides of a removed option; and SHALL keep the model and the level nowhere else than in the command, so that every start, every new task, every wake, and every continue of a session passes them to the program again, for each of the five programs.
- **0103/FR-003** (US3): WHEN the arguments change by any way, or a form opens with a command, THE SYSTEM SHALL show in the two fields the values that the arguments hold in any spelling of the option table, before a `--` that ends the options, or Program default when they hold none, and SHALL change no argument by this; IF an option is there more than once, THEN SHALL show the one that counts (Terms) and say how many times it is there; IF an option has no value, THEN SHALL say so in the field in place of a value; IF the arguments cannot be read as a command, THEN SHALL say so and turn both fields off until they can; and WHERE the flags of the office additions hold a model or a level option too, SHALL say so at the field and leave the flags as they are.
- **0103/FR-004** (US2, US3): THE SYSTEM SHALL show the Model field as a combobox like the Project field (0047/FR-007, 0047/FR-010) whose list holds a search box, Program default, each offered model with its name and its label where the program gives one, the source and the age or date of the list, and, WHERE the preset has a list command, Refresh and the text "Models that only a project folder sets up are not in this list. Type their names."; WHILE the search box holds text other than spaces, SHALL show only the models whose name or label contains it, ignoring letter case, hide Program default, and offer 'Use "<text>"' unless the text is exactly an offered name; for Claude Code, SHALL offer the built-in list and, under "Used in this office", the names used before that the built-in list does not have, each one once, SHALL store no new record for them, and SHALL read no sign-in data of the program and ask no service for them; SHALL offer no model that the program marks as hidden; SHALL say "not in the list" at the field for a value that a list of the program does not hold, but not for Claude Code, whose list is never complete; and SHALL refuse a typed name, and leave out a listed name, that starts with `-` or holds a space, a quotation mark, a backslash, or a control character, or, WHERE the server runs on Windows, one of the characters `% ! & | < > ^ ( )`, which a start there refuses, with the reason for the typed one.
- **0103/FR-005** (US1, US2): THE SYSTEM SHALL offer in the Thinking level field Program default and, in the order of Context, the levels of the program for Claude Code, Antigravity CLI, and Pi, with the text "Not every model has each level."; for Codex, SHALL offer the levels that the list gives for the chosen model, with the default level of the model marked, or, WHILE the model is Program default or not in the list, each level that at least one listed model has, with the same text; for OpenCode, SHALL offer only Program default, show a level that the model option holds without calling it not in the list, and say "OpenCode does not list its levels. Type one after the model name, as in provider/model#high."; IF the chosen Codex model has no level, or no list of Codex is known, THEN SHALL say so and offer only Program default; and IF the arguments of another program than OpenCode hold a level that is not offered, also after a change of the model, THEN SHALL keep it, show it, and say that it is not in the list.
- **0103/FR-006** (US2): WHEN the person opens the Model list for a preset with a list command, or the Thinking level list for Codex, and the server holds no list for the same program and environment that is at most 5 minutes old, or WHEN the person presses Refresh, THE SYSTEM SHALL run the list command once on the computer of the server, show that it asks, and keep every other part of the form in use meanwhile: a typed name, every other field, the create or the save, and the close of the form; SHALL give one run to every window that asks for the same list at the same time; SHALL run no list command at any other time, also not when a form opens; and SHALL keep a list only in memory and only until the server ends.
- **0103/FR-007** (US2): THE SYSTEM SHALL choose the list command only from the fixed list commands of Terms by the preset, never from text that a person, an agent, or a file gives; SHALL find its program as the start of an agent finds it, but never in the working folder; SHALL run it without input and without a terminal, always in the person's home folder and never in the folder of a project or an agent, so that it reads and runs no file of such a folder because the person opened a list, with the login environment (0001/FR-020) and, only in the Settings tab of an agent, the saved environment variables of its office additions; SHALL give it no argument or flag of the agent, no startup prompt, no value of the secret store (0026), no office token, and no agent-call credential (0002), and hide the private folder from it as from a session (0080/FR-002), and, where that fails for the run or cannot be checked now, SHALL NOT run it; SHALL end, after the list command ended, what is left of its process group or, on Windows, of its process tree, with the known limit of A17; SHALL read at most 4 MiB of its output; SHALL show, store, record, or log nothing of the output but the names, labels, levels, and marks of its models; and SHALL accept the request for a list only from a window of the person.
- **0103/FR-008** (US4): IF the list command gives no list, THEN THE SYSTEM SHALL say in the list which one of these it is: the program was not found, it is not signed in, it could not reach its service, it took longer than 10 seconds, it ended with an error, it lists no model, its answer could not be read, or the office could not hide its private folder from it and so did not run it; SHALL say for a missing sign-in, and for Pi also when it lists no model, in one line why the list is empty and to sign in to the program in the person's own terminal and then press Refresh; SHALL end a command that takes longer than 10 seconds together with its process group or, on Windows, its process tree, with the known limit of A17; SHALL show the last known list with its time WHERE there is one; SHALL keep Program default, a typed name, and Refresh; SHALL NOT keep the failure, so that the next opening asks again; and SHALL NOT let the failure, or a model or a level that is in no list, stop a create, a save, or a start.
- **0103/FR-009** (US1): WHEN an agent whose command has the program `opencode` as its first word and a model option in its arguments starts the interactive program, for a new or a continued session, THE SYSTEM SHALL take every model option out of the arguments of that run, pass the value of the last one, with its level, as the model of the inline configuration, and add `--standalone`; SHALL treat that run as one with its own server for the name of a task session (0052/FR-007), so that the office does not wait for a title; SHALL change nothing in the stored command; SHALL say at the Model field that it sets the model of a new session, that a continued session keeps the model and the level that it began with, and that an agent of OpenCode's own configuration with a model of its own keeps that model; WHERE the environment of the agent (its office additions or the login environment) already holds an inline configuration, SHALL set only its model for that run, keep every other part of it and the saved value as they are, and, WHERE the office additions hold it with a model, say at the Model field that the model of the command is used in place of that one; and IF that inline configuration cannot be read as OpenCode reads it (a JSON object, in which comments and trailing commas are allowed), THEN SHALL start nothing and give a reason that names the variable and never its value.

This change modified: 0047/FR-004 (final text under Change 0047), 0078/FR-004 (see [Settings and About](../settings-and-about/SPEC.md)), 0001/FR-020 (see [Server and terminal](../server-and-terminal/SPEC.md)), and 0019/FR-010 and 0019/SC-009 (see [CLI sign-in check](../cli-sign-in-check/SPEC.md)).

### User experience

| State | What the person sees | Covered by |
|---|---|---|
| Preset changed | "Model and thinking level are back to Program default.", only when an option was removed. | US1/S6, 0047/FR-004 |
| OpenCode | Both fields. Thinking level offers Program default and the text on how to type a level. The hint of the Model field: "Sets the model of a new session. A continued session keeps the model it began with. An agent with its own model in OpenCode's settings keeps that one." | FR-005, FR-009 |
| Stopped agent | The hint "Used from the next start, also for a continued session."; for OpenCode, "Used from the next new session." and the hint above. | US5/S1 |

**Accessibility:** the fields have the names "Model" and "Thinking level", the search box of the Model list has the name "Search models", and each text at a field is read as its description. The list opens, searches, chooses, refreshes, and closes with the keyboard alone; Escape closes only the list, and the focus returns to the field. After Refresh the focus stays on Refresh while the program is asked and when the answer shows. The end of an ask, a failure, and the reset by a preset change are announced without moving the focus. No state is shown by color alone.

### Success criteria

- **0103/SC-001:** For Claude Code, Codex, Antigravity CLI, and Pi, picking a model and a level gives exactly the two written options of the option table (4 of 4); for OpenCode, typing `p/m#high` as the model gives `--model p/m#high` and shows p/m and high (1 of 1); and picking Program default in both fields gives back the arguments from before (5 of 5).
- **0103/SC-002:** For each preset and each read spelling of the option table, the field shows the value, and picking another value changes only that value in the arguments, with a second, unknown option left as typed (100% of the spellings). For `-c model=a -m b`, `-m b -c model=a`, and `--thinking low --model p/m:high`, the fields show b, b, and low, and a pick leaves one option of that kind (3 of 3).
- **0103/SC-003:** With stand-in programs, the start and the continue of a session get the same model and level for each of the 5 presets (10 of 10): as options, and for OpenCode in the inline configuration.
- **0103/SC-004:** Opening each form of FR-001 without opening a list runs 0 list commands; 2 openings within 5 minutes run 1; 2 windows that open the list at the same moment run 1; Refresh runs 1 more.
- **0103/SC-005:** For each of the 8 failures of FR-008, the list shows the right reason within 11 seconds, and an agent with a typed model name is created (8 of 8); while a stand-in program gives no answer, the person types a name and creates the agent before the 10 seconds end (1 of 1); 1 second after a time limit, and 1 second after a list command that gave a list and left a background process in its group, 0 processes of the list command run (2 of 2; on Windows, the time limit alone, 1 of 1).
- **0103/SC-006:** A stand-in program that writes down what it gets sees 0 values of the secret store, 0 office tokens, 0 agent-call credentials, and 0 arguments of the agent; a program with the same name in the chosen folder, and a plugin file of that folder that the stand-in would run from its current folder, are run 0 times, for a new agent and for an existing one; and a request that names another program, one that names a path, one that names arguments, and one of an agent are refused (4 of 4).
- **0103/SC-007:** The two fields show and work in New agent, Add lead, Add member, Create CEO, the CEO step, the Settings tab, the agent template form, and an entry of the team template form (8 of 8), and for Custom they show in 0 of 8.
- **0103/SC-008:** A model with two levels in a stand-in Codex list offers exactly Program default and these two, and a model of a person's own provider in a stand-in list is offered (2 of 2). For Claude Code, a name from a stored command of an agent, one of an archived agent, and one of a template are each offered once, and are gone after the agents and the template are deleted (3 of 3).
- **0103/SC-009:** An automated accessibility scan finds 0 serious or critical violations with the list open, asking, failed, and locked (4 of 4), and a person picks a model and a level with the keyboard alone (1 of 1).
- **0103/SC-010:** With a stand-in `opencode` and the command `opencode --model p/m#high --x`, a start and a continue each get `--x` and `--standalone` once, no `--model`, and an inline configuration with the model `p/m#high` (2 of 2); with an inline configuration of the person that holds another model and one more key, the run gets the model of the command and the other key as it was, and the saved value stays (1 of 1); with one that is not a configuration object, nothing starts and the reason names the variable and not its value (1 of 1); with one that holds a comment and a trailing comma, the start works (1 of 1); a task session of such a run is recorded as "name not in the CLI" without a title process (1 of 1); and 0 files of the OpenCode configuration change.
- **0103/SC-011:** With a stand-in status command that says not signed in, a start with only neutral options is refused for Claude Code and Codex, in each spelling of the option table (100%), with the reason of 0019/FR-007 and the addition of 0019/FR-010; and the status command gets exactly the arguments that it has for a command without arguments.
- **0103/SC-012:** With a stand-in status command that would say not signed in, 0 status commands run and the program starts for each of these: `codex` with `-c model_provider=gw`, `-m gpt-5.5 -c model_provider=gw`, `-m gpt-5.5 -p work`, `-m gpt-5.5 --oss`, and `-m gw/model`; `claude` with `--model opus --settings file`, `--model us.anthropic.claude-opus-4-8`, and `--model my-gateway-model` (8 of 8). In the CLI step of the setup wizard, `claude --model opus` is checked, and `claude --model my-gateway-model` shows "Found, sign-in cannot be checked" (2 of 2).

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A quotation mark in the arguments is not closed. | Invalid | Both fields are off with the reason (FR-003). The save is refused as today (0037/FR-004). |
| An agent of Claude Code, Codex, or OpenCode starts with a model that does not exist. | Invalid | The start works, and what the program shows in the terminal is its own; OpenCode may show no error and give no answer. The office adds no message at the start; "not in the list" at the field is the warning. |
| An agent of Antigravity CLI or Pi starts with a model that does not exist. | Invalid | The program may end at once with an error. The terminal keeps its message, and the agent shows the status that any program that ends with an error gives today. |
| The arguments of OpenCode name a server with `--server`. | Boundary | A run cannot have a server of its own and use that one. The office adds no `--standalone`, passes the inline configuration, and says at the field that the named server may ignore the model. |
| `codex` has a provider of its own in its configuration, or `claude` a gateway in the settings of a trusted project, and the command has only neutral options. | Failure | The status command can say "not signed in" although the program works. The start is refused, as the same command without options is today, and the reason names the way out: another argument, or a sign-in key variable. |

### Assumptions

- **0103/A2:** 10 seconds, 5 minutes, and 4 MiB are fixed values without a setting.
- **0103/A4:** The list command gets the environment variables of the office additions only for an existing agent, because the person gave them to that agent and its start uses them (as the status command of 0019/FR-006 does). A list got with them is not shown for another environment.
- **0103/A5:** A list command is a question to a program on the person's computer. It gets no action record entry. The program itself may ask its service, as it does in the person's own terminal, and what it writes into its own folders is its own work.
- **0103/A9:** A model of the program's own service and a level do not change the sign-in, so the sign-in check runs for such a command (0019/FR-010). Another model name can belong to a gateway, and then the status command can say "not signed in" although the program works, so the check stays off for it, as today. The list of own model names changes only with a new version of the app; a new name that it does not cover only turns the check off. The flags of the office additions still leave the check out, also when they hold only a model. The check of the CLI step of the wizard follows the same rule (0078/FR-003).
- **0103/A10:** The built-in list and the levels of Claude Code, Antigravity CLI, and Pi change only with a new version of the app. A newer model name can be typed at once, and a newer level can be typed in the arguments.
- **0103/A14:** Checked on 2026-12-23 with OpenCode 2.5.1, its interactive program, a stand-in model service, and no network: a session begun with one model and level and continued with another inline configuration asked for the first model and level; a session begun through the background service was continued by a run with `--standalone` and kept its model; a new session took the model and the level of the inline configuration, also over a model in a project file, but not over a model that a project file gave to the agent `build`.
- **0103/A17:** Known limit: where the office cannot hide the private folder from a session (0080/FR-002), a process that left the group of the list command can survive its end. On Windows, a process whose parent already ended can survive too. On Linux, where the hiding works, nothing survives. The status command of 0019 has the same limit.

### Out of scope

- A request with which a CEO or a lead reads the list. An agent can run the list command of the program in its own session.
- Any write to a configuration file of OpenCode (0001/FR-021), and a change of the model that OpenCode stored in an earlier session.
- A list of the levels of an OpenCode model, until the program lists them.
- Fields for Custom, also for a known program such as `gemini` or a program with a path. The person types the command as today.
- The command of a new-temp schedule, which keeps its plain text field (0034/FR-008).

## Change 0108: A hint for an agent that runs a plain shell

### Intent

An agent can run any program, so also a plain shell. The office types each directive into the terminal, and a shell runs it as a command, also when the sender meant it as a sentence. The guide of the supported programs says so, but the person who fills in the form does not see it. This change shows it at the Command field.

### Terms

| Term | Meaning |
|---|---|
| Plain shell | A command whose program is `sh`, `bash`, `zsh`, `fish`, `dash`, `ash`, `ksh`, `csh`, `tcsh`, `nu`, `pwsh`, `powershell`, or `cmd`, compared without its folder, its letter case, and the ending `.exe`, and whose arguments, if any, all start with `-`. With any other argument the shell runs that script or command and does not read what the office types. |

### Requirements

- **0108/FR-001:** WHILE the command of a form is a plain shell, THE SYSTEM SHALL show after the hint of the Command field: "This program is a shell. It runs each message from the office as a command, even a plain sentence." It SHALL show this in every form that has the Command field (0103/FR-001), and a screen reader SHALL read it with the field.

### Preserved behaviors

- **0108/PB-1:** The hint refuses nothing: an agent with a plain shell is created, saved, and started as before.
- **0108/PB-2:** For every other command, and for each preset with a program, the hint of the Command field is as before (0047/FR-002).

### Success criteria

- **0108/SC-001:** The hint shows for `bash`, `/bin/zsh -l`, `PowerShell.exe -NoLogo`, and `fish` (4 of 4), and does not show for `claude`, `my-cli`, `bash run-agent.sh`, `bash -c claude`, and an empty command (0 of 5).
- **0108/SC-002:** In the new agent form the hint appears when the person types `bash`, is part of the description of the field, and leaves when the person types `my-cli`; the agent with `bash` is created with the command `bash` (1 of 1).

### Edge cases

- A shell under another name, or a program that itself reads commands, such as `python`: no hint. The office knows only the names above.
- `cmd` with an option that starts with `/`, such as `cmd /K`: no hint, although it reads the terminal.
- A shell whose path holds a space: no hint, because the form reads the first word as the program (0047/FR-006).

### Out of scope

- A refusal, a question, or another way to deliver a directive to a shell.
- The same hint in the list of agents or before a directive is sent.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0047-new-agent-form-choices - 2026-12-16 - new capability; 0047 named `agent-panel`, which would pass its size limit; split approved on the owner's behalf, he may overturn it
- 0066-antigravity-preset - 2026-12-16
- 0103-model-and-level - 2026-12-23 - modified 0047/FR-004 and 0047/US1; modified 0001/FR-020, 0019/FR-010, 0019/SC-009, and 0078/FR-004 in other capabilities
- 0108-shell-command-hint - 2026-12-24
