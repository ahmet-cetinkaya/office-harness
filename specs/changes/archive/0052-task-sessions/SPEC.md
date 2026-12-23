---
status: shipped
shape: full
capability: agent-hierarchy
supersedes: 0012/FR-002, 0019/PB-3, 0011/PB-2
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
---

# 0052: A new, named CLI session for each delegated task

## Intent

Today a lead's directive goes into the session that its member's CLI already shows, so one CLI conversation mixes the history of many tasks. Later, nobody can go back to the history of one task, and the CLI's own session list shows no task names. This change gives each delegated task its own new CLI session: before the office types the task, the member's CLI starts a new, empty session, and the session gets the name `<project> <task name> <task id>`. The office keeps which session belongs to which task, so the lead and the person can later reopen the task in that same session, with its history.

## Context

- This change extends the capability `agent-hierarchy` ([living spec](../../../living/agent-hierarchy/SPEC.md)): directives (0002/FR-008, 0002/FR-010) and their safe delivery (0012). It modifies 0012/FR-002 so that the startup prompt of a new task session does not stop its own task, 0019/PB-3 so that this startup prompt is submitted, and 0011/PB-2 so that a reopened task session gets the text of its own task (MODIFIED below).
- At the start of a run, the office types the startup prompt and never submits it (0019/PB-3). Under 0012/FR-002 that text is pending office text, so today no directive reaches a new run with a startup prompt until a person acts. A task session needs its task to arrive without a person, so FR-002 submits the startup prompt together with the task text, startup prompt first (Q2). This is the only case in which the office submits a startup prompt (MODIFIED 0019/PB-3, PB-6).
- Today a lead can already start a new task on a member (0001/FR-024) and then send a directive. These are two separate actions, the new run has no name, and nothing links the run to a task. A directive alone never starts a new session.
- One run (a session as 0001 defines it) can hold more than one task session when the CLI starts the new session inside the running CLI. The Terms give "previous session" and "last session" of earlier changes a meaning for that case (FR-008). With that meaning, these entries keep their text: 0001/FR-025, 0013/FR-003, 0018/FR-003, and 0018/FR-007. 0011/PB-2 (a continue keeps the task text) no longer holds for a reopened task session: FR-009 sets the text of that task (MODIFIED 0011/PB-2).
- Each CLI has its own commands for a new session, a name, and a reopen. The table is the state of the public documentation on 2026-12-12. It is input to the plan, not a requirement; the plan checks each row against the installed version before it relies on it. When the office starts a run, it already knows the CLI session id: it chooses the id for `claude`, `gemini`, and `opencode`, and finds it in the session files of `codex` (0001, Deviations).

| CLI | New session while it runs | Name a session | Reopen one given session | Sources |
|---|---|---|---|---|
| `claude` | `/clear` (also `/new`, `/reset`). The earlier session stays and can be resumed. A name after `/clear` names the earlier session, not the new one. | `/rename <name>`, typed as text; with no name, the CLI makes a name from the conversation. At start: `--name <name>`. At most 200 characters, control and invisible characters become spaces, and a name that is empty without its invisible characters is refused; these limits need version 2.1.221 or later. | By id or name: `--resume <id or name>`, `/resume <id or name>`. The session id is in the data that the CLI gives to its hooks. | [commands](https://code.claude.com/docs/en/commands), [sessions](https://code.claude.com/docs/en/sessions), [CLI reference](https://code.claude.com/docs/en/cli-reference), [hooks](https://code.claude.com/docs/en/hooks) |
| `codex` | `/new [name]` starts a new chat; `/clear [name]` also clears the terminal. The `/clear` entry says that the CLI disables it while a task runs; the `/new` entry does not say. | `/rename <name>`; with no name, it asks for one. A name with `/new <name>` or `/clear <name>`. No start option found. No documented limits. | By id or name: `codex resume <id or name>`. The documentation gives the rule that an id wins over a name for `codex archive` and `codex delete`, not for `codex resume`. | [slash commands](https://learn.chatgpt.com/docs/cli/slash-commands), [CLI commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli) |
| `gemini` | `/clear` clears the conversation and starts a new session. | None documented. `/resume save <tag>` (also `/chat save <tag>`) saves a copy of the conversation as a tagged checkpoint; it does not name the session. | By id or list index: `--resume <id or index>`. Inside the CLI, `/resume` (alias `/chat`) opens a session browser. Every hook gets the `session_id` of the current session, and the `SessionStart` hook runs at start, at a resume, and after `/clear` (`source` is `startup`, `resume`, or `clear`). Hooks are set in a settings file; the `GEMINI_CLI_SYSTEM_SETTINGS_PATH` environment variable sets the path of the system settings file. | [commands](https://geminicli.com/docs/reference/commands/), [hooks](https://geminicli.com/docs/hooks/reference/), [configuration](https://geminicli.com/docs/reference/configuration/), [session management](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/session-management.md) |
| `opencode` | `/new`. Earlier sessions stay. | Not in the TUI documentation. A feature request for the desktop app and a bot reply on it say that the TUI has `/rename <title>`; with no title, it opens a dialog or asks the model for a title (the two accounts differ). | By id only: `--session <id>`. A plugin gets the `session.created` event with the session id for a new session, and no event for a session resumed with `--session` (issue 39711, not the documentation). Plugins load from the CLI's configuration files and plugin folders; no documented start option names a plugin. The server lists sessions (`GET /api/session`), and the TUI can connect to a given server (`--server <url>`). | [TUI](https://opencode.ai/docs/tui/), [CLI](https://opencode.ai/docs/cli/), [plugins](https://opencode.ai/docs/plugins/), [server](https://opencode.ai/docs/server/), [issue 39711](https://github.com/anomalyco/opencode/issues/39711), [issue 63793](https://github.com/anomalyco/opencode/issues/63793) |
| Any other CLI | None known. | None known. | None (0001/FR-025). | |

- The requirements describe behavior only. Whether a new task session starts inside the running CLI or by a new run (0001/FR-024) is a plan decision for each CLI, inside the limits of FR-002, FR-004, FR-006, and PB-3.
- `gemini` and `opencode` give the id of a session that starts inside the CLI only to a hook (`gemini`) or to a plugin or a client of a server (`opencode`). The office may not add a hook or a plugin to the CLI's own configuration (PB-3). So, for these two CLIs, a new run with an id that the office chooses is the main path, not the fallback (Q3), unless the plan finds a way inside PB-3: for `gemini`, a settings file of the office given at start, as 0024 does for `claude`; for `opencode`, the session list of a server that the office starts. The plan checks such a way with the installed version, and checks that the person's own hooks, plugins, and settings stay in effect (as 0024/FR-003).

## Terms

| Term | Meaning |
|---|---|
| Agent, project, CLI, office additions, startup prompt | As defined in 0001. |
| Run | A session as 0001 defines it: one run of an agent CLI, from its start to its end. |
| Parent agent, team lead, member, directive | As defined in 0002. |
| Delivery conditions | The conditions of 0012/FR-002 (as modified here) under which the office may type into a target's terminal. |
| Office input | Any text that the office types into a terminal: a directive, a report (0015), an end notice (0020/FR-007), a scheduled directive (0025), a startup prompt, and the inputs of this change. |
| Task text, task line | As defined in 0011. |
| Task directive | A directive that a parent agent sends as a task: it carries a task name, a task id, or both, with its text. |
| Plain directive | A directive that is not a task directive. |
| Task | The work that task directives name. It has one task id and one task name. |
| Task id | The text that names one task in the office. The sender gives it, or the office gives the next free id of the form `T-<number>`. |
| Task session | The CLI's own session (its conversation and history) that the office opened for one task on one agent. |
| Session name | The text `<project> <task name> <task id>`, formed by FR-003. |
| Name in the CLI | The session name as the CLI's own session list shows it. |
| CLI session id | The id that the CLI itself gives a session, and with which the CLI can reopen it. |
| Current task session | The task session that the agent's CLI shows now, if any. |
| Reopen | Bring a task session back into the agent's CLI, with its history, by its CLI session id. |
| New session shown | The office learns a CLI session id for the target other than the one before, or, for a new run, the run has started. |
| Previous session, last session | Where 0001/FR-025, 0013, and 0018 say "previous session" or "last session", they mean a task session of the agent when the run holds task sessions: the one that the person picks, or the current task session (FR-008). |

## User stories

### US1: Each delegated task starts in a new, named session (Priority: P1)

A lead delegates a task to a member. The member's CLI starts a new, empty session, the session gets the task's name, and only then the task arrives.

**Why this priority:** this is the owner's request. Without it, task histories stay mixed and nothing else of this change has value.

**Independent test:** a lead sends task directive "fix login" to a `claude` member of project "web" that waits for input after an earlier task. The member's CLI shows a new conversation with no earlier messages, its own session list shows "web fix login T-1", and the first submitted input of the new conversation is the startup prompt followed by the task text.

**Scenarios:**

1. Given a member that waits for input after an earlier task, When its lead sends a task directive with the name "fix login" and no id, Then the office gives the id `T-<next number>`, answers the lead with that id, opens a new task session on the member, names it, and then submits the task.
2. Given the new task session is open, When the member's CLI shows it, Then the session holds none of the earlier conversation, and its first submitted input is the agent's startup prompt followed by the task text.
3. Given a member of no project, When it receives a task directive "fix login" with id "issue-318", Then the session name is "fix login issue-318".
4. Given a member that works on a turn, When its lead sends a task directive, Then the office types nothing into the member's terminal until the delivery conditions hold, and the lead's answer says that the task waits, with its place in the queue.
5. Given a member whose CLI cannot name a session, When it receives a task directive, Then the task session is new, the office types no name command, keeps the session name in the office, and the session list says "name not in the CLI".
6. Given a temp that has just started and has had no input but its unsubmitted startup prompt, When its parent sends a task directive, Then the office uses that run's session as the task session, names it, and submits the startup prompt followed by the task text; it opens no second session. This holds only when the run continues no earlier session, holds no task session, and its CLI session id is known; for any other run, the office starts a new task run.

### US2: Go back to a task in its own session (Priority: P1)

The person, or the lead, returns to an earlier task. The office reopens that task's session, with its history, by the CLI session id that it kept.

**Why this priority:** the owner's goal is that a task can be resumed later in the same session. A new session per task without a way back loses the history from view.

**Independent test:** a member did task "T-1" and then task "T-2". The person picks "web fix login T-1" in the member's session list. The member's CLI shows the conversation of T-1 with its messages, and the next input goes into it.

**Scenarios:**

1. Given a member with the task sessions of T-1 and T-2, When the person picks the session of T-1 in the member's session list, Then the office reopens it at once by its CLI session id, as 0001/FR-025 continues a session, the member's current task session is T-1, and its task text is the last submitted text of T-1.
2. Given the current task session of a member is T-2, When its lead sends a task directive with id T-1 and no task name, Then the office uses the task name of T-1, reopens the task session of T-1 under the delivery conditions, opens no new session, renames nothing, and types the text there.
3. Given the current task session of a member is T-1, When its lead sends another task directive with id T-1, or a plain directive, Then the office types the text into the current session as today, with no new session and no rename.
4. Given two `claude` agents in the same folder each have a task session with the same session name, When the person reopens one of them, Then the office reopens the session of that agent, by its CLI session id, never by the name.
5. Given the background server restarts, When the person opens the member's session list, Then every task session shows with its session name and task id, and each one that the CLI can reopen can be reopened.
6. Given an interrupted member whose current task session is T-2, When the person resumes it in bulk (0013) or wakes it (0018), Then the office reopens the task session of T-2, not the first conversation of the run.

### US3: See which session belongs to which task (Priority: P2)

The person sees, for each agent, the current task with its id and name, and, for each earlier session, the task that it belongs to.

**Why this priority:** US1 and US2 work without it through the CLI's own lists, but with many agents the person needs the office to show the link.

**Independent test:** with 3 members that each did 2 tasks, the person reads the current task of each member and the task of each earlier session, with the keyboard alone, from the agent rows and the session lists.

**Scenarios:**

1. Given a member whose current task session is T-2 "add search", When the person reads the member's row, Then the task line shows "T-2 add search" before the task text.
2. Given a member's session list, When the person reads it, Then each task session shows its session name, its task id, its start time, its last use, whether the CLI shows the name, and whether the CLI can reopen it.
3. Given a screen reader, When focus is on a session in the list, Then it reads the session name and both states of scenario 2.

### US4: A task that cannot start cleanly is not lost or mixed (Priority: P2)

When the CLI refuses the new session or the name, or the person types in between, the office does not submit the task into the wrong session, and the lead and the person learn what happened.

**Why this priority:** a task typed into the wrong session mixes histories again, which is the problem this change removes. The main flow (US1) has value before every failure is handled.

**Independent test:** with a CLI that ignores the new session command, a lead sends a task directive. The task text never reaches the old session; the office starts a new run (FR-006), and the lead's answer and the action record say so.

**Scenarios:**

1. Given the office asked the CLI for a new session, When no new session shows within 10 seconds, Then the office types no name and no task text, waits for the delivery conditions, and starts a new run for the task (0001/FR-024) once.
2. Given the new run also fails, When it ends, Then the office withdraws the task directive, and records the withdrawal with the reason in the lead's and the member's action records.
3. Given no new session showed after the new session command, When the office records it, Then both action records say whether the command reached the earlier session as input to the model, as yes, no, or unknown when the office cannot tell, with the task id.
4. Given the CLI refuses the name, When the office sees the refusal or no name within 10 seconds, Then the office submits the task into the new session, keeps the session name in the office only, and records that the CLI does not show it.
5. Given the person types into the member's terminal after the new session opened and before the task, When the person stops, Then the office goes on with the next step only when the delivery conditions hold again, and never types the task text into another session.
6. Given the member stops or ends while the steps run, or the steps do not end within 10 minutes, When that happens, Then the office withdraws the task directive as 0012/FR-005 says, and keeps any task session that the CLI already opened.
7. Given the background server ends without a normal stop after a task session opened and before its task was submitted, When it starts again, Then the session list shows that task session, and both action records name the cut-off task directive with its task id.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL let a parent agent, within the rights of 0002/FR-008, send a directive as a task directive with a task name, a task id, or both, where a task name has 1 to 80 printable characters on one line, with no control or format characters (Unicode Cc and Cf) and no leading or trailing space, and a task id has 1 to 32 ASCII letters, digits, `.`, `_`, or `-`; WHEN the sender gives no task id, THE SYSTEM SHALL give the next free id of the form `T-<number>`; WHEN the sender gives the task id of an existing task and no task name, THE SYSTEM SHALL use that task's name; IF the sender gives no task name and a task id that names no task, THEN THE SYSTEM SHALL refuse the task directive, say that a new task needs a task name, and record the refusal; IF the task id exists with another task name, THEN THE SYSTEM SHALL refuse the task directive, say that the id names another task without naming it, and record the refusal; and THE SYSTEM SHALL answer the sender with the task id, as well as the delivery answer of 0012/FR-004.
- **FR-002** (US1, US4): WHEN the system delivers a task directive whose task has no task session on the target, THE SYSTEM SHALL, in this order and each step only while the delivery conditions hold: open a new task session in the target's CLI that holds none of the target's earlier conversation, keep the task session (FR-004), name it (FR-003), and submit the agent's startup prompt followed by the task text as one input; THE SYSTEM SHALL type no other office input into the target between these steps, and SHALL count the 10 minutes of 0012/FR-005 until the task is submitted; and WHEN the target's run has had no input other than its unsubmitted startup prompt, continues no earlier session, holds no task session, and has a known CLI session id, THE SYSTEM SHALL use that run's session as the new task session, and, for any other run, SHALL start a new task run.
- **FR-003** (US1, US3): THE SYSTEM SHALL form the session name from the target's project name, the task name, and the task id, separated by one space each, each character of the project name that FR-001 forbids in a task name replaced by a space and the spaces at its ends removed, the project left out when the agent has no project or the project name is then empty, and the task name shortened, never the project or the id, to the name limit of the target's CLI or to 100 characters, whichever is shorter; WHERE the target's CLI, at its installed version, is known to name a session, THE SYSTEM SHALL give the task session this name in the CLI, and SHALL never type a name command without the name; WHERE it is not, THE SYSTEM SHALL type no name command and keep the name in the office only.
- **FR-004** (US2): THE SYSTEM SHALL keep, for each task session, the agent, the task id, the task name, the session name, whether the CLI shows the name, the CLI session id, whether the CLI can reopen it, the start time, the time of last use, and the last submitted text of the task, across restarts of the background server and of the machine; WHERE the target's CLI can reopen a session by id, THE SYSTEM SHALL know the CLI session id of each task session before it submits the task.
- **FR-005** (US2): WHEN the system delivers a task directive whose task already has a task session on the target, THE SYSTEM SHALL type the text into that session: under the delivery conditions when it is the current task session, and otherwise after it reopens that session by its CLI session id under the delivery conditions; THE SYSTEM SHALL open no new session and change no name for it; IF the CLI cannot reopen it, THEN THE SYSTEM SHALL open a new task session for the task by FR-002, keep the earlier one listed as "cannot be reopened", and answer the sender that the earlier history could not be reopened.
- **FR-006** (US4): IF no new session shows within 10 seconds after the system asked the target's CLI for one, THEN THE SYSTEM SHALL type neither the name nor the task text, SHALL record in the sender's and the target's action records whether the command reached the earlier session as input, as yes, no, or unknown when the office cannot tell, SHALL start a new run for the task once by 0001/FR-024 when the delivery conditions hold, and, IF that run fails to start, SHALL withdraw the task directive and record the withdrawal with the reason in both action records.
- **FR-007** (US4): IF the target's CLI refuses the name, or does not show it within 10 seconds, THEN THE SYSTEM SHALL submit the task into the new task session, keep the session name in the office only, and record that the CLI does not show the name in the target's action record.
- **FR-008** (US2): WHEN the person picks a task session in an agent's session list, THE SYSTEM SHALL reopen it at once by its CLI session id, as 0001/FR-025 continues a session; WHEN the system continues an agent's last session (0013/FR-003, 0018/FR-007), THE SYSTEM SHALL reopen the agent's current task session when it has one; and THE SYSTEM SHALL never reopen a session by its name.
- **FR-009** (US2, US3): THE SYSTEM SHALL show, as text, the task id and the task name before the task line of an agent whose current task session belongs to a task; WHEN a task session is reopened, THE SYSTEM SHALL set the agent's task text to the last submitted text of that task; and THE SYSTEM SHALL show each task session in the agent's session list with its session name, task id, start time, time of last use, whether the CLI shows the name, and whether the CLI can reopen it.
- **FR-010** (US1, US4): THE SYSTEM SHALL record in the target's action record, with the sender as the actor (the person for a reopen that the person picks), each new task session, each name given, each reopen, each new run of FR-006, each name kept in the office only, each withdrawal, and, at the first start after a server end without a normal stop, each task directive that the end cut off, with the task id; for a withdrawal and a cut-off task directive, THE SYSTEM SHALL also record it in the sender's action record.

### MODIFIED

- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052)
- **0019/PB-3:** The startup prompt is typed in after the first output and is not submitted (0001, D5), except in a new task session, where 0052/FR-002 submits it together with the task text; the check does not change this. (modified by 0052)
- **0011/PB-2:** A new task starts a new CLI session as before (0001/FR-024), and continuing a previous session (0001/FR-025) keeps the task text, except when the session that is reopened is a task session: then the task text becomes the last submitted text of that task (0052/FR-009). (modified by 0052)

### PRESERVED

- **PB-1:** A plain directive goes into the session that the target's CLI shows, as before (0002/FR-010, 0012). It opens no new session and changes no name.
- **PB-2:** Every input that the office types for this change, the new session command and the name included, follows the delivery conditions and the queue of 0012: one queue per target, in order, never while a question shows or a person types, and with the withdrawal after 10 minutes (0012/FR-001, 0012/FR-005).
- **PB-3:** The office creates, changes, or deletes no file of a CLI's configuration (0001/FR-021). It names and opens sessions only with the CLI's own commands or start options.
- **PB-4:** The person's new task start and continue of a previous session work as before (0001/FR-024, 0001/FR-025, with the meaning of the Terms), and a new or reopened task session ends no temp (0020/FR-005, 0020/SC-012).
- **PB-5:** Holds, rate limits, and the queue cap apply to task directives as to every directive (0007, 0012/FR-004); a task directive counts as one directive.
- **PB-6:** Outside FR-002, the office still types a startup prompt without submitting it (0019/PB-3, as modified here).

## User experience

- **Flow:** the lead sends a task directive. The lead's answer gives the task id and says submitted, waits (with the place in the queue), or left unsubmitted (0012/FR-004). A later withdrawal, new run, or cut-off shows in the lead's and the member's action records. The member's terminal shows the new session, then the name, then the startup prompt and the task. The member's row shows the task id and name before the task text.
- **Session list:** the agent's session list shows one line per task session: the session name, the task id, the start time, the time of last use, "name not in the CLI" when FR-003 or FR-007 kept the name in the office only, and "cannot be reopened" when the CLI cannot reopen it. The reopen action is not offered on a line that cannot be reopened.
- **States:** a task that waits (US1 scenario 4); a new task session (US1); a reopened session (US2); a name kept in the office only (US1 scenario 5, FR-007); a new run after a failed new session (FR-006); a withdrawal (FR-006, US4 scenario 6); a cut-off task directive after a crash (US4 scenario 7); a refused task directive (FR-001, Edge cases); an empty session list says that the agent has no sessions yet, as today.
- **No design link:** the change adds text to existing places (the task line, the session list, the action record). The plan adds a fixed design only if it adds a new control.
- **Accessibility:** every new text shows as text, never only as color or an icon (0001/FR-028). The session list and its reopen action work with the keyboard alone, and a screen reader reads the session name and the two states of FR-009.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Task | The work that task directives name. | task id, task name, time first sent | The task id is unique in the office. A task can have task sessions on more than one agent. |
| Task session | The CLI session that the office opened for one task on one agent. | session name, name in the CLI (yes or no), CLI session id, can be reopened (yes or no), start time, time of last use, last submitted text | Belongs to one agent and one task, and to one run. An agent has at most one task session for each task that can be reopened; earlier ones stay listed as "cannot be reopened" (FR-005). |
| Directive (extends 0002) | Text that a parent agent sends to a descendant. | adds: task (optional) | A task directive refers to one task. |
| Action record entry (extends 0002) | One recorded action. | adds the actions: task session opened, named, name kept in the office, reopened, new run, withdrawn, cut off; each with the task id | Shows in the target agent's details; a withdrawal and a cut-off also show in the sender's details. |

## Success criteria

- **SC-001:** Of 20 task directives sent to 4 members, one of each of `claude`, `codex`, `gemini`, and `opencode`, each after an earlier task, 20 of 20 tasks arrive as the first submitted input of a new session, after the startup prompt, with 0 person actions, and 0 arrive in the session of an earlier task.
- **SC-002:** For each CLI that is known to name a session, 10 of 10 task sessions show their session name in the CLI's own session list; for each other CLI, 10 of 10 show it in the office's session list with "name not in the CLI".
- **SC-003:** After a server restart, the person reopens 10 of 10 earlier task sessions of CLIs that can reopen a session, and each shows the history of its own task.
- **SC-004:** Of 10 task directives with a task id that already has a task session on the target, 10 of 10 go into that session, and 0 new sessions open.
- **SC-005:** Of 20 task directives sent while the target works, shows a question, or a person types, 0 characters of the new session command, the name, or the task text are typed before the delivery conditions hold.
- **SC-006:** Of 10 task directives to a CLI that ignores the new session command, 10 of 10 tasks arrive in a new run; of 10 to a CLI that refuses the name, 10 of 10 arrive in a new task session marked "name not in the CLI"; each has an action record entry with the task id and the reason, and 0 task texts arrive in an earlier session.
- **SC-007:** Of 20 task directives with task names that hold `/`, quotes, or text that looks like a CLI command, to each of the four CLIs, 0 session names reach the model as a prompt, and 0 commands other than the name command run.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| Task name is empty, longer than 80 characters, has a line break, a control or format character, or a leading or trailing space. | Invalid | The office refuses the task directive, names the rule, and records the refusal (0002/FR-009). Nothing is typed. |
| Task id has a space, a `/`, a non-ASCII letter, or more than 32 characters. | Invalid | Refused as above. |
| The sender gives no task name and a task id that names no task. | Invalid | Refused; the answer says that a new task needs a task name (FR-001). |
| The sender gives a task id of an existing task and no task name. | Boundary | The office uses that task's name (FR-001, US2 scenario 2). |
| The sender gives a task id that exists with another task name. | Concurrent | Refused; the answer says that the id names another task and does not name that task (FR-001). |
| The project name holds a character that the task name rules forbid. | Invalid | That character becomes a space in the session name (FR-003). |
| The session name is longer than the CLI's limit or 100 characters. | Boundary | The task name is shortened; the project and the task id stay whole (FR-003). |
| The task name starts with `/` or holds text that looks like a CLI command. | Unauthorized | The name is only the argument of the name command, on one line, and the office types a name command only to a CLI that is known to run it (FR-003, SC-007). |
| Two agents in the same folder and CLI have task sessions with the same name. | Concurrent | Each reopen uses the CLI session id of its own agent (FR-008). |
| The target works on a turn of another task when the task directive arrives. | Concurrent | The directive waits in the queue (0012); the new session opens only when the delivery conditions hold. The office never interrupts a turn. |
| A plain directive waits behind a task directive in the same queue. | Concurrent | It goes, in order, into the session that the CLI shows after the task directive: the new task session. |
| A report or an end notice comes for the target while the steps of FR-002 run. | Concurrent | It waits until the task is submitted (FR-002). |
| The target is a temp, or an agent that has just started, and its run has had no input but the startup prompt. | Boundary | The office uses that run's session for the task only when the run continues no earlier session, holds no task session, and its CLI session id is known; it opens no second session then (FR-002). Otherwise a new task run starts. The task session ends no temp (PB-4). |
| A member sends a task directive, or a lead sends one outside its subtree. | Unauthorized | Refused with the reason and recorded, as any directive (0002/FR-009). |
| The target's CLI is not `claude`, `codex`, `gemini`, or `opencode`. | Boundary | Each task gets a new run (0001/FR-024); the name is kept in the office only; the session cannot be reopened (FR-005, FR-009). |
| The CLI opens a new session inside the run but the office cannot learn its CLI session id. | Failure | No new session shows; the office types no task into it and starts a new run, in which it knows the id (FR-006). |
| A task session was deleted outside the office, so the CLI cannot reopen it. | Failure | The reopen fails with the CLI's reason; the office opens a new task session, lists the earlier one as "cannot be reopened", and tells the sender (FR-005). |
| The server ends without a normal stop during the steps. | Failure | The task session stays listed; the cut-off task directive is recorded at the next start (FR-010). |
| The target is on hold or the sender is over its rate limit. | Unauthorized | Refused as any directive (PB-5). |

## Assumptions

- **A1:** "Delegate a task" means a task directive (FR-001): the sender marks the directive as a task. A plain directive keeps today's behavior (PB-1), so a lead's short follow-up question does not open a new session.
- **A2:** Every parent agent can send task directives (a CEO to a lead, and a lead to a member), not only team leads, because 0002/FR-008 gives both the same directive right.
- **A3:** The session name uses the project's name as the office shows it at the time the session is named. A later rename of the project or the task does not rename earlier sessions.
- **A4:** The office reopens sessions by the CLI session id, never by the name, because names can repeat (US2 scenario 4) and `gemini` and `opencode` cannot reopen a session by its name.
- **A5:** A new task session gets the agent's startup prompt, submitted with the task (FR-002), so that it holds the same instructions as a new run, and the task needs no person to arrive. A run with no input holds the task session only when it continues no earlier session, holds no task session, and its CLI session id is known (FR-002).
- **A6:** 10 seconds is the wait for the CLI to show a new session or a name, as the 2-second wait of 0012/FR-003 is for one line of text. If a measurement shows that another number is needed, that is a change of this spec.
- **A7:** A new task session deletes nothing in the CLI's own storage: the earlier session stays in the CLI. The documentation of `claude` and `opencode` says so; that of `codex` and `gemini` does not, so the plan checks it with the installed versions before it relies on it.
- **A8:** The sender gives the task name, and the task id when it has one of its own (for example an issue number); otherwise the office gives `T-<number>`. Task ids are unique in the office (Q1).

## Out of scope

- Task sessions from the person's own actions: the desktop New task action, the task text that the person sets (0011/FR-003), and scheduled directives (0025) keep today's behavior.
- A link from a board card to a task (0027 to 0030); see A8.
- A plain directive that follows the sender's last task to its session after a switch: it goes into the current session (PB-1).
- A `gemini` checkpoint (`/resume save <tag>`) as a name: it saves a copy, not the session, so it does not meet FR-003. A `gemini` task session keeps its name in the office only (Q6).
- Deleting or pruning old task sessions in the CLI or in the office.
- A change of what the CLI shows in its own prompt bar or title.
- Split, declined: 10 ADDED and 3 MODIFIED requirements are over the Size limit of 10. A split into "0052 task sessions" (FR-001, FR-002, FR-004 to FR-006, FR-008, FR-010, and the three MODIFIED entries) and a later "session names" change (FR-003, FR-007, FR-009) was proposed. The owner keeps one change (Q5), because the new session and the name come in one step, so that no session is opened without a name.

## Clarifications

### Session 2026-12-12

- Q: Where do the task name and the task id come from, and where must a task id be unique? Answer: the lead (the sender) gives the task name, and the task id when it has one; otherwise the office gives `T-<number>`. Task ids are unique in the office (A8, FR-001).
- Q: Does the office submit the startup prompt of a new task session, together with the task? Answer: yes (FR-002, MODIFIED 0012/FR-002, MODIFIED 0019/PB-3).
- Q: Where the office cannot learn the id of a session that starts inside the CLI, is a restart of the CLI with a session id that the office chooses acceptable? Answer: yes; it is the main path for those CLIs (Context, FR-006).
- Q: Does a plain follow-up directive follow the sender's last task to its session? Answer: no, it goes to the current session (PB-1, Out of scope).
- Q: Split the change into task sessions and session names? Answer: no, keep one change (Out of scope).
- Q: How does a `gemini` task session get its name, as `gemini` cannot name a session? Answer: the name is kept in the office only (FR-003, US1 scenario 5).

## Deviations

- **Accepted on the owner's behalf on 2026-12-12 (the owner may overturn it): the `codex` session id is known only after the submit (FR-004).** The check of the installed `codex` 0.166.0 (plan T1 (c)) shows that the CLI writes its session file, and with it the session id, only when the first input is submitted. While the new run waits for input, or holds typed text, no file exists. So the office cannot know the id of a `codex` task session before it submits the task. Decision: for `codex`, the office finds the id right after the submit, within 15 seconds; if it is not found, the task session is listed as "cannot be reopened" and both action records say why. The new run of FR-006 does not apply to this case, because the task is already submitted. Other choice: treat `codex` as a CLI that cannot reopen a task session.
- **Accepted on the owner's behalf on 2026-12-12 (the owner may overturn it): the `opencode` name comes after the submit (FR-002 order).** The check of the installed `opencode` 2.2.5 (plan T1 (e)) shows that a session started with `--session <id>` exists only after the first input: before it, the request that sets the title answers "Session not found". FR-002 names the session before the submit. Decision: for `opencode`, the office submits first, waits until the session shows in the CLI's list, sets the name, and checks it within 10 seconds as FR-007 says. Other choice: keep the `opencode` name in the office only.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): a sender cannot make a new task with an id of the form `T-<number>` (FR-001).** A review found that a sender that gives a new task the id `T-` followed by 30 nines makes the office's next free number too long, so every later task without an id is refused. Decision: only the office makes a task with an id of the form `T-<number>` (in either case). A sender can continue an existing task with such an id, but a task directive that would make a new task with it is refused with "the form T-<number> is given by the office", and the refusal is recorded. Other choice: give the next free number from the office's own ids only.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): the project is shortened when the task name alone cannot make the session name fit (FR-003).** A review found that FR-003 keeps the project and the id whole, so a long project name with a long id gives a session name longer than the CLI's limit or 100 characters. Decision: the whole session name fits the shorter of the two limits. The office shortens the task name first, down to one character, then the project, and leaves the project out when no character of it fits. The id is never shortened. Other choice: keep the project whole and let the name pass the limit.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): a `codex` run with no input does not hold a new task session (FR-002).** `codex` writes its session, and with it the session id, only at the first submit (see the first deviation). A run that the person started has nothing that waits for that id once its start is over, so a task submitted into it could never be reopened. Decision: the office uses a run with no input only when the run continues no earlier session and its CLI session id is known; for `codex` it starts a task run, which finds the id after the submit. Other choice: watch for the id of the existing run from the time of the submit. The requirement text was updated in place to the behavior as built; this entry stays as history.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): only a run that started a new session holds a task without a new run (FR-002).** A review of a later change found that the last clause of FR-002 lets the office give a new task to a run that continued an earlier session, which holds the earlier history. Decision: the clause "WHEN the target run has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run session as the new task session." is replaced by "WHEN the target run started a new session and has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run session as the new task session, and SHALL NOT use the session of a run that a continue, a resume, or a wake continued." Such a run gets a new task run instead. The requirement text was updated in place to the behavior as built; this entry stays as history.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): a reopened run that ends before it first waits for input is not detected (FR-005).** The second guard of plan D10 is not built. When a reopened run ends before it first waits for input (for example the CLI prints that it found no conversation and exits), the office does not mark the task session "cannot be reopened". The delivery sees that the target is gone and withdraws the waiting directives with "is no longer running". The task session keeps `can_reopen`, so a later directive for the task tries the reopen again. Planned as follow-up work. Other choice: build the guard; it needs a change of the delivery's readiness handling.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): for `opencode`, the restart of a run with no input gets a new CLI session id (FR-002).** `opencode` cannot start with a session id that the office gives, so the restart of plan D5 makes a new id, not the id of the run. This differs from the plan, which says that the task session keeps the run's id; `claude` keeps its id. It is harmless: `opencode` stores a session only at its first input, so no history is lost. Other choice: keep the name in the office only and do not restart the run.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): resume (0013) and wake (0018) do not apply the task text and the records of a reopen (FR-009, FR-010).** A resume in bulk (0013) or a wake (0018) still reopens the agent's current task session (FR-008, US2 scenario 6), but it keeps the task text the agent has and writes none of the record entries of a reopen of that task session. Other choice: apply FR-009 and FR-010 to resume and wake.
- **Accepted on the owner's behalf on 2026-12-13 (the owner may overturn it): the sender learns from its action record, not from the answer, that the earlier history could not be reopened (FR-005).** The answer to a task directive goes at accept, before the office tries the reopen (plan D8, D10), so it cannot say that the reopen failed. Decision: when the CLI cannot reopen the task session, the office records that the session "cannot be reopened", with the reason, in the sender's and the target's action records, and the sender learns it there. Other choice: hold the answer until the reopen is done, which keeps the sender waiting for seconds.
