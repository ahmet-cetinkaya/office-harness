---
status: draft
shape: full
capability: agent-hierarchy
supersedes: 0052/FR-003, 0074/FR-009, 0073/FR-001
---

# 0102: Rename the current session of an agent

## Intent

A person who runs an office wants each session to carry a name that says what was done in it. Today a session gets a name only when a task directive opens it. A CEO or a team lead cannot name the session that a descendant is in now, and the person cannot either. After this change both can, at any time, without a new session, without an interruption, and without a turn of the model.

## Terms

| Term | Meaning |
|---|---|
| Current session | The session of the agent's latest run, whether the agent runs now or not. A session that was continued is one session, however many runs it has. |
| Session name | The name of a session in the office. A task session starts with the name of 0052/FR-003; any other session starts with none. |
| Name in the CLI | The name of the same session in the CLI's own session list. |
| Name command | The one line that gives the current session a name inside a running CLI: `/rename <name>` in `claude` and `codex`, `/name <name>` in `pi`. |

## User stories

### US1: A lead names what its agent does now (Priority: P1)

Why this priority: it is the request of the owner.

Independent test: a CEO renames the running session of a member and reads `session.list`.

1. Given a member that works on a turn, When its CEO renames its session, Then `session.list` answers the new name at once, the turn goes on, and the session and its history stay.
2. Given a member that waits for input in `claude`, `codex`, `opencode`, or `pi`, When its lead renames its session, Then the CLI's own list shows the new name too, and the model gets no request.
3. Given an agent outside the caller's subtree, When the caller asks for a rename, Then the office refuses it and records the refusal.
4. Given a name that breaks a rule, When the rename is asked, Then the office refuses it and the old name stays.

### US2: I name a session myself (Priority: P2)

Why this priority: the person reads the list most, and the place for it exists.

Independent test: rename the current session in the session list with the keyboard alone.

1. Given an agent with a session, When the person renames the current session in the list, Then its line shows the new name with no reload.
2. Given a name that only the office has, When the list shows, Then the line says "name not in the CLI".

## Requirements

### ADDED

- **0102/FR-001** (US1, US2): WHEN a CEO or a team lead asks to rename the current session of a descendant, or the person asks it for any agent that is not archived, THE SYSTEM SHALL replace the session name in the office at once, whatever the agent does, and SHALL start, stop, or continue nothing for it. The name follows the rules of a task name (0052/FR-001: 1 to 80 printable characters on one line, no control or format character, no leading or trailing space). THE SYSTEM SHALL replace each stored secret value in it by `[secret NAME]` (0026/FR-012) before it keeps, records, or sends the name, and SHALL check the length again after that. IF the name breaks a rule, or the agent has no session yet, THEN THE SYSTEM SHALL refuse the request, name the rule but not the value, and keep the old name. The task name and the task id of a task session stay as they are.
- **0102/FR-002** (US1): THE SYSTEM SHALL let an agent rename only WHILE the structure switch is on (0074/FR-006), only with the role CEO or team lead, only for an agent of its own subtree and not for itself, under the hold rules of 0007 and the limit "structure changes by one agent" (0074/FR-007), and SHALL refuse every other request and record the refusal. THE SYSTEM SHALL record each rename in the action record of the target with the old name, the new name, and the actor, and SHALL send no notification and no Needs you item for it.
- **0102/FR-003** (US1, US2): WHEN a session is renamed WHILE its agent runs, THE SYSTEM SHALL also give the name to the CLI: for `opencode`, by the CLI's own title command as a process of its own (as 0052 does), at once; for `claude`, `codex`, and `pi`, by the name command as one paste, under the conditions of 0012/FR-002 and with the Enter rule of 0012/FR-003. A name command that has to wait keeps one place in the queue of the agent, has no 10-minute limit (0012/FR-005), and is replaced by a newer rename. THE SYSTEM SHALL drop it when the session ends, when another session becomes the current one, when a hold would refuse it, when the asking agent is no longer above the target, when the person withdraws it, or when the background server ends. THE SYSTEM SHALL offer no edit for it in the waiting list (0058/FR-004) and record a withdrawal in the target's action record. For `agy`, `gemini`, and any other command, for an agent that does not run, and for a full queue, THE SYSTEM SHALL keep the name in the office only.
- **0102/FR-004** (US1, US2): THE SYSTEM SHALL read the name back from the session data of the CLI after it sent the name, for at most 10 seconds, and SHALL say that the CLI shows the name only when it read exactly that name. The answer to a rename SHALL hold the session name in the office and one of three states: `shown` (the CLI has the name), `waiting` (the CLI gets it when the agent is free), or `office_only`, with the reason. `session.list` SHALL answer, for each session, its name and whether the CLI shows it, for the person and for an agent.
- **0102/FR-005** (US1): THE SYSTEM SHALL NOT treat a name command as work: it SHALL leave the task text of the agent as it is, cause no "finished" notification, no Needs you item, and no wake, and count as no input of the person.
- **0102/FR-006** (US2): THE SYSTEM SHALL show the session name on the line of each session that has one, and SHALL offer "Rename" on the line of the current session only, with a text field that holds the current name, Save, and Cancel. The list of an archived agent offers no rename. THE SYSTEM SHALL show a rename by an agent in an open list within 2 seconds, without a reload.

### MODIFIED

- **0052/FR-003** (US1, US3): THE SYSTEM SHALL form the session name from the target's project name, the task name, and the task id, separated by one space each, each character of the project name that FR-001 forbids in a task name replaced by a space and the spaces at its ends removed, the project left out when the agent has no project or the project name is then empty, and the task name shortened, never the project or the id, to the name limit of the target's CLI or to 100 characters, whichever is shorter, and SHALL keep this name until a rename replaces it (0102/FR-001); WHERE the target's CLI, at its installed version, is known to name a session, THE SYSTEM SHALL give the task session this name in the CLI, and SHALL never type a name command without the name; WHERE it is not, THE SYSTEM SHALL type no name command for the new task session and keep the name in the office only.
- **0074/FR-009** (US4): WHILE the structure switch is on, WHEN a CEO or a team lead asks to continue the last session of an interrupted descendant, THE SYSTEM SHALL continue it under the rules of 0013/FR-003 and 0018/FR-007, under the holds and limits of lifecycle requests, and WHEN it asks for the earlier sessions of a descendant, THE SYSTEM SHALL answer with the session times, the session name and whether the CLI shows it (0102/FR-004), task names, and whether each can be reopened, never with terminal text.
- **0073/FR-001** (US1): WHEN the office builds the briefing of an agent with the role CEO, THE SYSTEM SHALL use the CEO guide as the default text of its system prompt (0079/FR-001), in the first place of the briefing before the facts of 0068/FR-001, and, WHERE a request depends on an office switch (0035, 0037, 0074), the default guide SHALL say that the office may refuse it while the switch is off, and SHALL name the structure switch "Agents may change the office structure" (0074/FR-006) for the requests of 0074; the default guide SHALL name: what the office is and how its parts relate (project, team, role, agent, temp, directive, report, board, schedule); the requests that a CEO may send, each with one example, and only those that the running office answers, which for the whole organization are: to read the structure; to create and rename projects and teams; to create team leads and members; to move teams, change a team's lead, and move agents between teams; to change the name, command, working folder, and project of any agent of its subtree, except that the command, working folder, and project of an agent that holds a secret grant stay with the person (0037/FR-008); to start, stop, continue, put to sleep, and wake agents, read their earlier sessions, rename their current session, and give them tasks and directives; to read, change, and comment on the board; and to read and change the schedules; what the CEO does on its own (all of these) and what it asks the person to confirm (a delete or an archive of a project, a team, or an agent, a restore or a permanent delete of an archived agent, a grant of a secret, and a change of its own command or working folder, each as a request that waits for the person in Needs you), and what only the person does (settings, creating a CEO, holds, accepting an item); how a hold, a limit, and a refusal show; and how a CEO asks the person for a decision. (modified by 0079: the guide is the default system prompt and comes first in the briefing, not after the facts)

### PRESERVED

- **0102/PB-1:** A session is continued or reopened by its CLI session id, never by its name (0052/FR-008), so a rename cannot break a continue, a resume, or a wake.
- **0102/PB-2:** A later task directive with the same task id goes into the same session and changes no name (0052/FR-005).
- **0102/PB-3:** The conditions for typing into a terminal stay the ones of 0012/FR-002; this change adds none and weakens none.
- **0102/PB-4:** The office writes no file of a CLI (0001/FR-021).
- **0102/PB-5:** `agent.update` renames the agent and never its session.

## User experience

The person opens an agent, Details, Sessions. The first line has "Rename" next to the times.

| State | What shows |
|---|---|
| Session with a name | The name in bold, then ", task <id>" for a task session, then the times. |
| Session with no name | The times, as today. |
| Editing | A field with the label "Session name", Save, and Cancel. Enter saves and Escape cancels. The focus goes into the field, and back to "Rename" after it. |
| Saving | Save is off. |
| CLI not named yet | "name not in the CLI", as today. |
| Refused | The rule as text under the field; the typed text stays. |

Every state is text and not color alone. The result reaches a screen reader (0001/FR-028). At 360 px width the field takes a line of its own.

## Key entities

- **Session:** gets a name (none until a rename) and whether the CLI shows it. All runs of one continued session have the same name.
- **Task session:** keeps its name field; a rename replaces the text in it.

## Success criteria

- **0102/SC-001:** Of 10 renames of an agent that works on a turn, 10 of 10 show in `session.list` in the answer after the rename, and 0 turns are interrupted.
- **0102/SC-002:** With the installed `claude`, `codex`, `opencode`, and `pi` in a closed box with a stub model, a rename of an idle session shows in the CLI's own data in 4 of 4, and causes 0 model requests.
- **0102/SC-003:** 5 of 5 names with `@`, `/`, `$HOME`, quotes, or `#` arrive in each of the four CLIs unchanged.
- **0102/SC-004:** 6 of 6 bad requests are refused, recorded, and change nothing: an agent outside the subtree, the caller itself, a member as caller, the switch off, a hold, and the limit.
- **0102/SC-005:** 6 of 6 bad names are refused and the old name stays: empty, 81 characters, a line break, a format character, a leading space, and a trailing space.
- **0102/SC-006:** A name that holds a stored secret value shows the placeholder in the list, the record, the events, and the typed line (4 of 4); the value is in none of them.
- **0102/SC-007:** After a continue and after a server restart the session keeps its name (2 of 2).
- **0102/SC-008:** In the built app, the person renames the current session with the keyboard alone (1 of 1).

## Edge cases

| Input | Kind | Required behavior |
|---|---|---|
| Two renames before the agent is free. | Concurrent | The office has the last name; one name command waits, with the last name. |
| A new task session starts while a name command waits. | Concurrent | The command is dropped; the renamed session keeps its name in the office, with "name not in the CLI". |
| The agent is renamed while the check of 0052/FR-007 for its first name is open. | Concurrent | That check ends; it does not mark the new name. |
| The person has unsent text at the input line. | Boundary | The command waits; nothing is typed into that text. |
| The CLI does not know the name command (an old version). | Failure | `claude` and `codex` answer "unknown command" with no model turn. The name is not read back, so the state is `office_only`. `pi` has the command in every version that the office takes as Pi (0053). |
| The text shows, but not at the input line within 2 seconds. | Failure | No Enter (0012/FR-003); the state is `office_only` with the reason. |
| An own command of the project has the same name as the name command. | Boundary | Not checked by the office; the read back decides the state. |
| `opencode` runs with `--standalone`. | Boundary | `office_only`: no other process reaches its session (as 0052). |
| The person renames the session inside the CLI. | Boundary | The office does not follow it. |
| The same name again. | Boundary | Accepted; the office tries the CLI again when the CLI does not show it. |

## Assumptions

- **A1:** In `claude` the new name reaches the model with the next message: the CLI adds "The user named this session ..." on its own. A rename costs no turn, but it is not hidden from the agent.
- **A2:** Renaming when the agent works was safe in `claude`, `codex`, and `pi` in the box. The office still waits, because the rules of 0012/FR-002 protect an open question and the text of the person.
- **A3:** A rename is small, so it sends no notification. The action record keeps it.
- **A4:** The backup keeps the names of task sessions, as today, and carries no other session.
- **A5:** The line of the default CEO guide and of the default team lead text gets the name of the new request, so that an agent knows it. The owner approves these texts; the words are in the plan (D8).

## Out of scope

- A name for an earlier session, and a rename by an agent of its own session.
- Following a name that the CLI or the person gave inside the CLI.
- Giving a new `codex` task session its first name in the CLI. This change makes it possible; it is a change of its own.
- `agy`: its documentation lists `/rename`, but it was not run, so it stays with the office name.
