---
status: shipped
approved_by: Ahmet Çetinkaya (by delegated review)
approved_at: 2026-12-23
shape: full
capability: agent-hierarchy
supersedes: 0002/FR-008, 0007/FR-007, 0012/FR-005, 0024/FR-005, 0052/FR-003, 0074/FR-006, 0074/FR-007, 0074/FR-009, 0073/FR-001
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
| Name command | The one line that gives the current session a name inside a running CLI: `/rename <name>` in `codex`, `/name <name>` in `pi`. |
| Name of the person | A session name that the person gave with a rename and has not cleared. |

## User stories

### US1: A lead names what its agent does now (Priority: P1)

Why this priority: it is the request of the owner.

Independent test: a CEO renames the running session of a member and reads `session.list`.

1. Given a member that works on a turn, When its CEO renames its session, Then `session.list` answers the new name at once, the turn goes on, and the session and its history stay.
2. Given a member that waits for input in `codex`, `opencode`, or `pi`, When its lead renames its session, Then the CLI's own list shows the new name too, and the model gets no request.
3. Given an agent outside the caller's subtree, When the caller asks for a rename, Then the office refuses it and records the refusal.
4. Given a name that breaks a rule, When the rename is asked, Then the office refuses it and the old name stays.
5. Given a member in `claude`, When its lead renames its session, Then the CLI's own list shows the new name after the next message to the member or its next start, and the model reads no text about the name.
6. Given a session that the person named, When a lead renames it, Then the office refuses it and the name of the person stays.

### US2: I name a session myself (Priority: P2)

Why this priority: the person reads the list most, and the place for it exists.

Independent test: rename the current session in the session list with the keyboard alone.

1. Given an agent with a session, When the person renames the current session in the list, Then its line shows the new name with no reload.
2. Given a name that only the office has, When the list shows, Then the line says "name not in the CLI".
3. Given a session that the person named, When the person clears the name, Then agents can name it again.

## Requirements

### ADDED

- **0102/FR-001** (US1, US2): WHEN a CEO or a team lead asks to rename the current session of a descendant, or the person asks it for any agent that is not archived, THE SYSTEM SHALL replace the session name in the office at once, whatever the agent does, and SHALL start, stop, or continue nothing for it. The name follows the rules of a task name (0052/FR-001: 1 to 80 printable characters on one line, no control or format character, no leading or trailing space). THE SYSTEM SHALL replace each stored secret value in it by `[secret NAME]` (0026/FR-012) before it keeps, records, or sends the name, and SHALL check the length again after that. IF the name breaks a rule, or the agent has no session yet, THEN THE SYSTEM SHALL refuse the request, name the rule but not the value, and keep the old name. The task name and the task id of a task session stay as they are.
- **0102/FR-002** (US1): THE SYSTEM SHALL let an agent rename only WHILE the structure switch is on (0074/FR-006), only with the role CEO or team lead, only for an agent of its own subtree and not for itself, under the hold rules of 0007 and the limit "structure changes by one agent" (0074/FR-007), and SHALL refuse every other request and record the refusal. THE SYSTEM SHALL record each rename in the action record of the target with the old name, the new name, and the actor, and SHALL send no notification and no Needs you item for it.
- **0102/FR-003** (US1, US2): WHEN a session is renamed WHILE its agent runs, THE SYSTEM SHALL also give the name to the CLI: for `opencode`, by the CLI's own title command as a process of its own (as 0052 does), at once; for `claude`, by FR-007; for `codex` and `pi`, by the name command as one paste, under the conditions of 0012/FR-002, only WHILE the CLI has its paste mode on, and with the Enter rule of 0012/FR-003. THE SYSTEM SHALL build the command from the stored name at the moment it types, and SHALL look at the input line again in the same step as the paste: IF the person types there or has unsent text, THEN THE SYSTEM SHALL type nothing and let the command wait, which counts as no try. IF the input line does not show the command in time and the person typed nothing after it, THEN THE SYSTEM SHALL press no Enter, remove its own text, try once more when the conditions hold again, and after a second failure remove its text again and keep the name in the office only. IF the person typed or clicked after the paste, or the input line still shows the command after its removal, THEN THE SYSTEM SHALL leave the line alone, keep the name in the office only, and count the command as pending office text (0012/FR-002), so that no directive is typed behind it; THE SYSTEM SHALL say so in the reason and in the waiting list (0058/FR-002), and SHALL let the directives go on when the line is clear. A name command that the office removed SHALL NOT hold a directive. A name command that has to wait keeps one place in the queue of the agent, has no 10-minute limit (0012/FR-005), and is replaced by a newer rename. THE SYSTEM SHALL drop it when the session ends, when another session becomes the current one, when a hold would refuse it, when the asking agent is no longer above the target or no longer a CEO or team lead, when the structure switch is off and an agent asked, when the person withdraws it, or when the background server ends. THE SYSTEM SHALL offer no edit for it in the waiting list (0058/FR-004) and record each drop and each withdrawal, with its reason, in the action record of the target and of the asking agent. For `agy`, `gemini`, and any other command, for an agent that does not run, and for a full queue, THE SYSTEM SHALL keep the name in the office only.
- **0102/FR-004** (US1, US2): THE SYSTEM SHALL read the name back from the session data of the CLI after it sent the name, for at most 10 seconds, and SHALL say that the CLI shows the name only when it read exactly that name. The answer to a rename SHALL hold the session name in the office and one of three states: `shown` (the CLI has the name), `waiting` (the CLI gets it when the agent is free), or `office_only`, with the reason. `session.list` SHALL answer, for each session, its name and whether the CLI shows it, for the person and for an agent.
- **0102/FR-005** (US1): THE SYSTEM SHALL NOT treat a name command as work: it SHALL leave the task text of the agent as it is, cause no "finished" notification, no Needs you item, and no wake, and count as no input of the person.
- **0102/FR-006** (US2): THE SYSTEM SHALL show the session name on the line of each session that has one, and SHALL offer "Rename" on the line of the current session only, with a text field that holds the current name, Save, and Cancel. WHEN the person saves an empty field, THE SYSTEM SHALL clear the name of the person: a task session gets the name of 0052/FR-003 again, and any other session has none; a name that the CLI has already stays there, and a name that waits for the CLI is dropped. The list of an archived agent offers no rename. THE SYSTEM SHALL show a rename by an agent in an open list within 2 seconds, without a reload.
- **0102/FR-007** (US1, US2): THE SYSTEM SHALL type nothing into `claude` for a rename. WHILE the session runs with the office settings file (0024/FR-001), THE SYSTEM SHALL give the name in the answer to the next prompt report of the main conversation, and in no other answer. WHEN the office continues a session of `claude` or `pi` whose name the CLI does not show, THE SYSTEM SHALL give the name with the name option of the start, where the installed version has it. Until one of the two happened, the state is `waiting`; for a `claude` session without the office settings file the state is `office_only` until its next start.
- **0102/FR-008** (US1, US2): WHEN a secret is saved, replaced, or deleted, or the store is reset, THE SYSTEM SHALL replace its values in the stored session names in the same step as in the briefing texts (0096/FR-002), and in each name that waits for a CLI. It does not change a name that a CLI has already. An open session list SHALL show the changed name without a reload.
- **0102/FR-009** (US1, US2): WHILE a session has a name of the person, THE SYSTEM SHALL refuse a rename by an agent with the reason that the person named the session, record the refusal, and keep the name.

### MODIFIED

- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../../../living/ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, rename the current session of an agent of its own subtree (0102/FR-001, 0102/FR-002), ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0102)
- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, the row added by 0035, and the row added by 0074, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept comment, each kept attachment, and each copy of an attachment that an agent gets from a card (0090), each kept schedule change by an agent, each kept definition change of an agent by an agent (0037), and each kept structure change by an agent, each kept rename of a session by an agent (0102), each kept change of CLI settings by an agent, and each request for a confirmed action (0074) as one action, and a read of the board, of a card, of schedules, or of the structure as none. (modified by 0026, 0030, 0035, 0037, 0074, 0090, 0102)
- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, counted as 0063/FR-002 says, its target stopped running, the target is no longer the sender's descendant, or a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; a target that shows `interrupted` because the background server ended, and a target whose continue of a resume in bulk ended within its check period until the new session of 0013/FR-004 runs, keep its waiting directives under 0063/FR-002 (this exception narrows only the condition "its target stopped running" and pauses the 10-minute count; the other conditions apply), a target that goes to sleep follows 0018/FR-005, and a normal stop of the background server keeps the waiting directives under 0063/FR-001; a name command (0102/FR-003) is no directive: it has no 10-minute limit and ends as 0102/FR-003 says; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025, 0063, 0102)
- **0074/FR-006** (US1): THE SYSTEM SHALL offer the office setting "Agents may change the office structure" in the Safety group of Settings, directly after the switch "Agents may edit agent definitions", on by default, and WHILE it is off THE SYSTEM SHALL refuse every request of FR-001 to FR-005 and FR-009, and every rename of a session (0102/FR-002), from agents, except the changes of 0037/FR-008 that FR-004 keeps, with the reason that the person switched it off, and record each refusal. (modified by 0102)
- **0074/FR-007** (US1, US2, US3): THE SYSTEM SHALL apply to each structure change, each change of CLI settings, and each request for a confirmed action by an agent the hold rules of 0007, a new limit "structure changes by one agent" (default 20 per 60 seconds), the action record with the agent as actor, and one notification for the person that names the agent and the change, with no command value; with a Needs you item only for a confirmed action (FR-005); SHALL show each structure change and each change of CLI settings that an agent made in the Organization view and the Office view within 2 seconds, without a reload, as it shows a change of the person; SHALL apply the hold rules, the same limit, and the action record to a rename of a session by an agent, with no notification (0102/FR-002); and SHALL refuse and record a request that names an actor field. (modified by 0102)
- **0052/FR-003** (US1, US3): THE SYSTEM SHALL form the session name from the target's project name, the task name, and the task id, separated by one space each, each character of the project name that FR-001 forbids in a task name replaced by a space and the spaces at its ends removed, the project left out when the agent has no project or the project name is then empty, and the task name shortened, never the project or the id, to the name limit of the target's CLI or to 100 characters, whichever is shorter, and SHALL keep this name until a rename replaces it (0102/FR-001); WHERE the target's CLI, at its installed version, is known to name a session, THE SYSTEM SHALL give the task session this name in the CLI, and SHALL never type a name command without the name; WHERE it is not, THE SYSTEM SHALL type no name command for the new task session and keep the name in the office only. (modified by 0102)
- **0024/FR-005** (US3): THE SYSTEM SHALL make the status hooks report only: they SHALL NOT allow, deny, block, or change any action, prompt, tool, or permission decision of the CLI, and SHALL NOT add text to what the CLI shows or reads, except that the answer to a prompt report of a `claude` session can hold the new name of that session (0102/FR-007) and nothing else. (modified by 0102)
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
| Hint under the field | "Leave it empty to let agents name the session." |
| Saving | Save is off. |
| CLI does not show the name | "name not in the CLI", as today. |
| Refused | The rule as text under the field; the typed text stays. |

Every state is text and not color alone. The result reaches a screen reader (0001/FR-028). At 360 px width the field takes a line of its own.

## Key entities

- **Session:** gets a name (none until a rename), whether the CLI shows it, and whether the person gave it. All runs of one continued session have the same three.
- **Task session:** keeps its name field; a rename replaces the text in it. It also gets whether the person gave the name.

## Success criteria

- **0102/SC-001:** Of 10 renames of an agent that works on a turn, 10 of 10 show in `session.list` in the answer after the rename, and 0 turns are interrupted.
- **0102/SC-002:** With the installed `codex`, `opencode`, and `pi` in a closed box with a stub model, a rename of an idle session shows in the CLI's own data in 3 of 3, and causes 0 model requests. In `claude` it shows there after the next message, and after a continue (2 of 2).
- **0102/SC-003:** 5 of 5 names with `@`, `/`, `$HOME`, quotes, or `#` arrive in each of the four CLIs unchanged.
- **0102/SC-004:** 7 of 7 bad requests are refused, recorded, and change nothing: an agent outside the subtree, the caller itself, a member as caller, the switch off, a hold, the limit, and a session that the person named. After the person clears the name, the last one is taken.
- **0102/SC-005:** 6 of 6 bad names are refused and the old name stays: empty (from an agent), 81 characters, a line break, a format character, a leading space, and a trailing space.
- **0102/SC-006:** A name that holds a stored secret value shows the placeholder in the list, the record, the events, the typed line, and the answer to a prompt report (5 of 5); the value is in none of them.
- **0102/SC-007:** After a continue and after a server restart the session keeps its name (2 of 2).
- **0102/SC-008:** In the built app, the person renames the current session with the keyboard alone (1 of 1).
- **0102/SC-009:** In `claude` with the stub model, no request after a rename holds a text about the name, by an agent and by the person (2 of 2), and 0 bytes are typed.
- **0102/SC-010:** With a CLI that never turns its paste mode on, 0 bytes are typed and the state is `office_only` (1 of 1). With one that never shows the command, the office tries twice, no Enter is pressed, the input line is empty after it, the state is `office_only`, and the next directive is delivered (1 of 1). When the person clicks, or types a letter and deletes it, in that time, no key of the office removes a character of the person, the next directive waits, and it is delivered after the line is clear (2 of 2).
- **0102/SC-011:** A waiting name command is dropped and recorded for the switch off, a lost role, a hold, and a lost place above the target (4 of 4), and a secret saved while it waits is in the typed line 0 times (1 of 1).
- **0102/SC-012:** With a name that waits for `claude`, a clear by the person and a secret saved after the rename each change the next answer: no name, and the placeholder (2 of 2).

## Edge cases

| Input | Kind | Required behavior |
|---|---|---|
| Two renames before the agent is free. | Concurrent | The office has the last name; one name command waits, with the last name. |
| A new task session starts while a name command waits. | Concurrent | The command is dropped; the renamed session keeps its name in the office, with "name not in the CLI". |
| The agent is renamed while the check of 0052/FR-007 for its first name is open. | Concurrent | That check ends; it does not mark the new name. |
| The person has unsent text at the input line. | Boundary | The command waits; nothing is typed into that text. |
| The CLI does not know the name command or the name in the answer (an old version). | Failure | `codex` answers "unknown command" with no model turn; `claude` keeps its old name. The name is not read back, so the state is `office_only`. `pi` has the command in every version that the office takes as Pi (0053). |
| The input line does not show the command in time. | Failure | The office removes its own text, tries once more, and then answers `office_only` (FR-003). |
| The person types right before the paste, after the office found the agent free. | Concurrent | Nothing is typed; the command waits until the line is free (FR-003). |
| The person types or clicks after the paste and before the Enter. | Concurrent | No Enter and no removal, because a removal could take the text of the person. The command counts as pending office text, and directives wait until the line is clear. The state is `office_only`, with this reason. |
| A member in `claude` gets no message after the rename. | Boundary | The state stays `waiting` until the next message or the next start. |
| The CLI has its paste mode off. | Failure | Nothing is typed, because an `@` typed as a key can open a file list. The state is `office_only` with the reason. |
| An own command of the project has the same name as the name command. | Boundary | Not checked by the office; the read back decides the state. |
| `opencode` runs with `--standalone`, also when the office adds it for a chosen model (0103). | Boundary | `office_only`: no other process reaches its session (as 0052). |
| The person renames the session inside the CLI. | Boundary | The office does not follow it. |
| The same name again. | Boundary | Accepted; the office tries the CLI again when the CLI does not show it. |

## Assumptions

- **A1:** `claude` tells its model "The user named this session ..." after its own `/rename`, so a name that an agent chose would read as words of the user. Therefore the office does not use `/rename` there. With the answer to the prompt report and with the start option, no such text was in the requests of the check. If a later version adds it there too, this stays a limit, on these grounds: the request of the owner asks for the name in the list of the CLI; only a CEO or a team lead above the agent can set it, and it can send that agent any directive; and the name is one line of at most 80 characters. The release notes say so.
- **A2:** Renaming when the agent works was safe in `codex` and `pi` in the box. The office still waits, because the rules of 0012/FR-002 protect an open question and the text of the person.
- **A3:** A rename is small, so it sends no notification. The action record keeps the old name and the actor.
- **A4:** The backup keeps the names of task sessions, as today, and carries no other session.
- **A5:** The line of the default CEO guide and of the default team lead text gets the name of the new request, so that an agent knows it. This is approved (2026-12-23); the words are in the plan (D8). Deviation, accepted on the same day: the team lead text leaves out the words "(name its current session)", because with them it has 4,008 characters and a person can save at most 4,000 (0079/FR-006).
- **A6:** 0096 merges first, because FR-008 uses its step. 0097, 0098, and 0100 also change 0002/FR-008; each change that merges later adds its clause to the text that is on the main line then.
- **A7:** The title command of `opencode`, the answer to a prompt report, and the start option take the stored name right before they give it, without holding the change of a secret. A secret that is saved in these milliseconds can still reach the CLI in the name; the stored name is replaced as always (FR-008). For the typed command this cannot happen.

## Out of scope

- A name for an earlier session, and a rename by an agent of its own session.
- Following a name that the CLI or the person gave inside the CLI.
- Giving a new `codex` task session its first name in the CLI. This change makes it possible; it is a change of its own.
- `agy`: its documentation lists `/rename`, but it was not run, so it stays with the office name.
