# Agent hierarchy and directives

## Intent

Agents sit in a hierarchy of leads and members. A lead creates and directs other agents, and a directive reaches an agent as one safe input. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0002-agent-hierarchy](../../changes/archive/0002-agent-hierarchy/SPEC.md)
- [0052-task-sessions](../../changes/archive/0052-task-sessions/SPEC.md)
- [0074-ceo-office-control](../../changes/archive/0074-ceo-office-control/SPEC.md)
- [0102-session-rename](../../changes/archive/0102-session-rename/SPEC.md)
- [0109-person-rename-at-once](../../changes/archive/0109-person-rename-at-once/SPEC.md)
- [0088-ceo-always-awake](../../changes/archive/0088-ceo-always-awake/SPEC.md), folded in as the modified 0002/FR-008 only; its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement              | Modified by                              | Final text is under           |
| ------------------------ | ---------------------------------------- | ----------------------------- |
| 0002/FR-008              | 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097, 0098, 0100, 0101, 0102 | Change 0002, Requirements     |
| 0002/FR-001, 0002/FR-002 | 0098                                     | Change 0002, Requirements     |
| 0002/FR-009              | 0007, 0074                               | Change 0002, Requirements     |
| 0002/FR-010              | 0012                                     | Change 0002, Requirements     |
| 0002/FR-004, 0002/SC-002 | 0040                                     | Change 0002                   |
| 0002/SC-005              | 0044                                     | Change 0002, Success criteria |
| 0052/FR-003              | 0102                                     | Change 0052, Requirements     |
| 0074/FR-006, 0074/FR-007, 0074/FR-009 | 0102                        | Change 0074, Requirements     |
| 0074/FR-001              | 0097                                     | Change 0074, Requirements     |
| 0074/FR-005              | 0097, 0100, 0107                         | Change 0074, Requirements     |
| 0074/FR-002              | 0098                                     | Change 0074, Requirements     |
| 0102/FR-006, 0102/FR-007 | 0109                                     | Change 0102, Requirements     |
| 0102/SC-002, 0102/SC-009 | 0109                                     | Change 0102, Success criteria |

Changes of other capabilities that this file names:

- 0012: [Directive delivery](../directive-delivery/SPEC.md)
- 0088: [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0040, 0097, 0098: [Organization view](../organization-view/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0014, 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0073, 0096: [Agent briefing](../agent-briefing/SPEC.md) and [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0013: [Resume all interrupted agents](../bulk-resume/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0037: [Agent definition](../agent-definition/SPEC.md)
- 0019: [CLI sign-in check](../cli-sign-in-check/SPEC.md)
- 0107: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0100, 0101: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0002: Agent hierarchy

### Intent

With 12 or more agents, a flat set of terminals is hard to follow. This change organizes the agents of the office as a company: a CEO, teams with a team lead each, and members under the lead. A parent agent can create agents below it and send them directives, so that the CEO gives directives to team leads and a lead gives work to its members. This change covers R2 of `docs/PRD.md`.

### Requirements

- **0002/FR-001** (US1, US2): THE SYSTEM SHALL organize agents in a tree with the roles CEO, team lead, and member, where a team lead's parent is the CEO when a CEO exists and a member's parent is its team lead, or, WHILE its team has no lead, the CEO when a CEO exists and otherwise the person. A member has no child agents in the office. (modified by 0098)
- **0002/FR-002** (US1): THE SYSTEM SHALL let the user create a team with a name, an optional project, and at most one team lead, which the user can add later. (modified by 0098)
- **0002/FR-003** (US1): THE SYSTEM SHALL let the user create an agent with a role only at a place in the tree that FR-001 allows, and SHALL name the allowed roles when it refuses another place.
- **0002/FR-004** (US1): THE SYSTEM SHALL show each agent in the tree of the desktop app's Organization view under its project and its team, with the lead first in its team, the CEO at the top, an agent without a team in the No team group of its project, and a temp under its parent (0040/FR-001), and SHALL name the parent of each agent in its row's accessible name and in its Details tab. (modified by 0040)
- **0002/FR-005** (US1): THE SYSTEM SHALL NOT limit the number of agents in an office to a fixed maximum.
- **0002/FR-006** (US1): WHEN the user deletes an agent that has descendants, THE SYSTEM SHALL show how many agents will stop and be deleted, and SHALL delete them only after the user confirms.
- **0002/FR-007** (US1): WHEN the user stops an agent that has descendants, THE SYSTEM SHALL offer to stop all of its descendants in the same action.
- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, rename the current session of an agent of its own subtree (0102/FR-001, 0102/FR-002), ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with or without their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../task-page/SPEC.md)), and, for any agent with a project or a team in its reach, search, read, and add to the memory of the projects and teams in its reach and propose changes of it, its removal included (0100/FR-002 to 0100/FR-006, 0101/FR-007). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097, 0098, 0100, 0101, 0102)
- **0002/FR-009** (US1, US2, US3): IF an agent asks for an action on an agent that is not its descendant, for a role or action that 0002/FR-008 does not allow, for an action of 0074 while the structure switch is off, for an action while it, its target, or the office is on hold, or for an action beyond a rate limit, THEN THE SYSTEM SHALL refuse the action, tell the agent the reason in the answer to its request, and record the refusal. (modified by 0007, 0074)
- **0002/FR-010** (US2): WHEN a parent agent sends a directive, THE SYSTEM SHALL enter the directive text into the target agent's terminal as one unbroken input, at the time that 0012/FR-001 and 0012/FR-002 allow, followed by Enter when 0012/FR-003 allows it. (modified by 0012)
- **0002/FR-011** (US1, US2): THE SYSTEM SHALL add directives and refused actions to the action record and SHALL record a named agent as the actor of each action that an agent takes.

### Preserved behaviors

- **0002/PB-1:** An agent without a role keeps the behavior of 0001: the user creates, starts, attaches to, stops, and deletes it, and it shows outside the hierarchy.
- **0002/PB-2:** Each new task starts a new CLI session, also when a parent agent starts it (0001/FR-024).
- **0002/PB-3:** office-harness creates, changes, or deletes no file in an agent CLI's configuration, also when it lets agents call the office (0001/FR-021).
- **0002/PB-4:** Agents in the hierarchy keep running while no desktop app is open, and the teams and the tree stay across server and machine restarts (0001/FR-001, 0001/FR-004).
- **0002/PB-5:** Every desktop app action is available from the keyboard, including the actions that this change adds (0001/FR-028).

### Key entities

| Entity                             | Represents                                      | Key attributes                                                        | Identity and relationships                                                                                             |
| ---------------------------------- | ----------------------------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Agent (extends 0001)               | One agent CLI that office-harness runs.         | role (optional), parent agent (optional), team (optional)             | Has at most one parent and belongs to at most one team. A member's team is its lead's team.                            |
| Team                               | A group of agents for one area or project.      | name, project (optional)                                              | Name is unique in the office. Has one team lead and zero or more members.                                              |
| Directive                          | Text that a parent agent sends to a descendant. | sender agent, target agent, text, time                                | Recorded as an action record entry.                                                                                    |
| Action record entry (extends 0001) | One recorded action.                            | action now also `directive` and `refused`; actor can be a named agent | Belongs to the office and shows in the target agent's details; a refused directive also shows in the sender's details. |

### Success criteria

- **0002/SC-001:** A user builds a 15-agent, 3-level hierarchy (1 CEO, 2 team leads, 12 members) from the desktop app alone, without editing any file, in under 10 minutes.
- **0002/SC-002:** With 30 agents in 3 levels that run at the same time, the Organization view shows 100% of them in their place of 0040/FR-001, and the accessible name of 100% of the agent rows names the correct parent. (modified by 0040)
- **0002/SC-003:** In a test of 20 agent requests that FR-008 does not allow, 100% are refused, and 100% show in the action record with the actor and the reason.
- **0002/SC-004:** In a test of 100 directives sent while the user types in the target terminal, 100% arrive as one unbroken input followed by Enter.
  - Amended by 0012: while the user types, or leaves typed text unsent, the directives wait in the target's queue and are typed after the user's input, each as one unbroken input followed by Enter (0012/FR-002, 0012/SC-003, 0012/SC-008).
- **0002/SC-005:** Archiving a team lead with N members archives exactly N + 1 agents after the user confirms, and 0 agents when the user cancels; deleting that archived lead permanently removes exactly N + 1 agents after the user confirms, and 0 when the user cancels. (modified by 0044)
- **0002/SC-006:** A team lead agent creates a member and gives it a directive with 0 user actions between the two steps.

### Notes from Deviations

- **A5 was not shipped until (closed): leads did not move under a CEO that the user creates later.** Requirement (A5): when the user creates a CEO later, the existing team leads move under it. Shipped: a lead takes the CEO as its parent only when it is placed, and only if a CEO exists then (`resolved_parent` in `src/modules/hierarchy/domain/src/services/tree_rules.rs:128`). No code rewrites `parent_agent_id` of the leads when a CEO is placed; the only write of the place is for the one agent that is placed (`src/modules/hierarchy/infrastructure/src/services/agent_places.rs:55`). A lead that was placed before the CEO keeps no parent, so the descendant rule (`is_descendant_of`, `tree_rules.rs:171`) does not make it a descendant of the CEO. The tree view still shows the team. Reason: not recorded. This is a gap in the code, tracked as a code bug (see the QA report), not a decision to drop A5. Recorded 2026-11-23. Fixed on 2026-11-23: placing a CEO now moves every team lead that has no parent under the CEO, in the same transaction as the CEO's own place write (`AgentPlaces::adopt_parentless_leads`, called from `HierarchyRepository::place_agent`). Tests: `placing_a_ceo_moves_the_parentless_leads_under_it` and `a_failed_ceo_placement_moves_no_lead` (`hierarchy_repository_tests.rs`), and the wire test `a_ceo_created_after_a_team_takes_the_team_lead_under_it` (`tests/agent_subtree.rs`). An office saved before the fix is repaired once at each start: when exactly one CEO exists, every lead without a parent moves under it (`HierarchyRepository::repair_parentless_leads`; tests in `H/tests/startup.rs`). Shipped behavior now matches A5; this Deviation is closed.

## Change 0052: A new, named CLI session for each delegated task

### Intent

A lead's directive went into the session that its member's CLI already showed, so one CLI conversation mixed the history of many tasks. This change gives each delegated task its own new CLI session: before the office types the task, the member's CLI starts a new, empty session, and the session gets the name `<project> <task name> <task id>`. The office keeps which session belongs to which task, so the lead and the person can later reopen the task in that same session, with its history.

### Terms

| Term                                                  | Meaning                                                                                                                                                                                                                  |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Agent, project, CLI, office additions, startup prompt | As defined in 0001.                                                                                                                                                                                                      |
| Run                                                   | A session as 0001 defines it: one run of an agent CLI, from its start to its end.                                                                                                                                        |
| Parent agent, team lead, member, directive            | As defined in 0002.                                                                                                                                                                                                      |
| Delivery conditions                                   | The conditions of 0012/FR-002 (as modified here) under which the office may type into a target's terminal.                                                                                                               |
| Office input                                          | Any text that the office types into a terminal: a directive, a report (0015), an end notice (0020/FR-007), a scheduled directive (0025), a startup prompt, and the inputs of this change.                                |
| Task text, task line                                  | As defined in 0011.                                                                                                                                                                                                      |
| Task directive                                        | A directive that a parent agent sends as a task: it carries a task name, a task id, or both, with its text.                                                                                                              |
| Plain directive                                       | A directive that is not a task directive.                                                                                                                                                                                |
| Task                                                  | The work that task directives name. It has one task id and one task name.                                                                                                                                                |
| Task id                                               | The text that names one task in the office. The sender gives it, or the office gives the next free id of the form `T-<number>`.                                                                                          |
| Task session                                          | The CLI's own session (its conversation and history) that the office opened for one task on one agent.                                                                                                                   |
| Session name                                          | The text `<project> <task name> <task id>`, formed by FR-003.                                                                                                                                                            |
| Name in the CLI                                       | The session name as the CLI's own session list shows it.                                                                                                                                                                 |
| CLI session id                                        | The id that the CLI itself gives a session, and with which the CLI can reopen it.                                                                                                                                        |
| Current task session                                  | The task session that the agent's CLI shows now, if any.                                                                                                                                                                 |
| Reopen                                                | Bring a task session back into the agent's CLI, with its history, by its CLI session id.                                                                                                                                 |
| New session shown                                     | The office learns a CLI session id for the target other than the one before, or, for a new run, the run has started.                                                                                                     |
| Previous session, last session                        | Where 0001/FR-025, 0013, and 0018 say "previous session" or "last session", they mean a task session of the agent when the run holds task sessions: the one that the person picks, or the current task session (FR-008). |

### Requirements

A task directive carries a task name, a task id, or both. A plain directive keeps the behavior of 0002/FR-010 and 0012.

- **0052/FR-001** (US1): THE SYSTEM SHALL let a parent agent, within the rights of 0002/FR-008, send a directive as a task directive with a task name, a task id, or both, where a task name has 1 to 80 printable characters on one line, with no control or format characters (Unicode Cc and Cf) and no leading or trailing space, and a task id has 1 to 32 ASCII letters, digits, `.`, `_`, or `-`; WHEN the sender gives no task id, THE SYSTEM SHALL give the next free id of the form `T-<number>`; WHEN the sender gives the task id of an existing task and no task name, THE SYSTEM SHALL use that task's name; IF the sender gives no task name and a task id that names no task, THEN THE SYSTEM SHALL refuse the task directive, say that a new task needs a task name, and record the refusal; IF the task id exists with another task name, THEN THE SYSTEM SHALL refuse the task directive, say that the id names another task without naming it, and record the refusal; and THE SYSTEM SHALL answer the sender with the task id, as well as the delivery answer of 0012/FR-004.
- **0052/FR-002** (US1, US4): WHEN the system delivers a task directive whose task has no task session on the target, THE SYSTEM SHALL, in this order and each step only while the delivery conditions hold: open a new task session in the target's CLI that holds none of the target's earlier conversation, keep the task session (FR-004), name it (FR-003), and submit the agent's startup prompt followed by the task text as one input; THE SYSTEM SHALL type no other office input into the target between these steps, and SHALL count the 10 minutes of 0012/FR-005 until the task is submitted; and WHEN the target's run has had no input other than its unsubmitted startup prompt, continues no earlier session, holds no task session, and has a known CLI session id, THE SYSTEM SHALL use that run's session as the new task session, and, for any other run, SHALL start a new task run.
- **0052/FR-003** (US1, US3): THE SYSTEM SHALL form the session name from the target's project name, the task name, and the task id, separated by one space each, each character of the project name that FR-001 forbids in a task name replaced by a space and the spaces at its ends removed, the project left out when the agent has no project or the project name is then empty, and the task name shortened, never the project or the id, to the name limit of the target's CLI or to 100 characters, whichever is shorter, and SHALL keep this name until a rename replaces it (0102/FR-001); WHERE the target's CLI, at its installed version, is known to name a session, THE SYSTEM SHALL give the task session this name in the CLI, and SHALL never type a name command without the name; WHERE it is not, THE SYSTEM SHALL type no name command for the new task session and keep the name in the office only. (modified by 0102)
- **0052/FR-004** (US2): THE SYSTEM SHALL keep, for each task session, the agent, the task id, the task name, the session name, whether the CLI shows the name, the CLI session id, whether the CLI can reopen it, the start time, the time of last use, and the last submitted text of the task, across restarts of the background server and of the machine; WHERE the target's CLI can reopen a session by id, THE SYSTEM SHALL know the CLI session id of each task session before it submits the task.
- **0052/FR-005** (US2): WHEN the system delivers a task directive whose task already has a task session on the target, THE SYSTEM SHALL type the text into that session: under the delivery conditions when it is the current task session, and otherwise after it reopens that session by its CLI session id under the delivery conditions; THE SYSTEM SHALL open no new session and change no name for it; IF the CLI cannot reopen it, THEN THE SYSTEM SHALL open a new task session for the task by FR-002, keep the earlier one listed as "cannot be reopened", and answer the sender that the earlier history could not be reopened.
- **0052/FR-006** (US4): IF no new session shows within 10 seconds after the system asked the target's CLI for one, THEN THE SYSTEM SHALL type neither the name nor the task text, SHALL record in the sender's and the target's action records whether the command reached the earlier session as input, as yes, no, or unknown when the office cannot tell, SHALL start a new run for the task once by 0001/FR-024 when the delivery conditions hold, and, IF that run fails to start, SHALL withdraw the task directive and record the withdrawal with the reason in both action records.
- **0052/FR-007** (US4): IF the target's CLI refuses the name, or does not show it within 10 seconds, THEN THE SYSTEM SHALL submit the task into the new task session, keep the session name in the office only, and record that the CLI does not show the name in the target's action record.
- **0052/FR-008** (US2): WHEN the person picks a task session in an agent's session list, THE SYSTEM SHALL reopen it at once by its CLI session id, as 0001/FR-025 continues a session; WHEN the system continues an agent's last session (0013/FR-003, 0018/FR-007), THE SYSTEM SHALL reopen the agent's current task session when it has one; and THE SYSTEM SHALL never reopen a session by its name.
- **0052/FR-009** (US2, US3): THE SYSTEM SHALL show, as text, the task id and the task name before the task line of an agent whose current task session belongs to a task; WHEN a task session is reopened, THE SYSTEM SHALL set the agent's task text to the last submitted text of that task; and THE SYSTEM SHALL show each task session in the agent's session list with its session name, task id, start time, time of last use, whether the CLI shows the name, and whether the CLI can reopen it.
- **0052/FR-010** (US1, US4): THE SYSTEM SHALL record in the target's action record, with the sender as the actor (the person for a reopen that the person picks), each new task session, each name given, each reopen, each new run of FR-006, each name kept in the office only, each withdrawal, and, at the first start after a server end without a normal stop, each task directive that the end cut off, with the task id; for a withdrawal and a cut-off task directive, THE SYSTEM SHALL also record it in the sender's action record.

This change modified: 0012/FR-002 (final text under Change 0012 in [Directive delivery](../directive-delivery/SPEC.md)), 0019/PB-3 (see [CLI sign-in check](../cli-sign-in-check/SPEC.md)), and 0011/PB-2 (see [Agent panel](../agent-panel/SPEC.md)).

### User experience

- **Flow:** the lead sends a task directive. The lead's answer gives the task id and says submitted, waits (with the place in the queue), or left unsubmitted (0012/FR-004). A later withdrawal, new run, or cut-off shows in the lead's and the member's action records. The member's terminal shows the new session, then the name, then the startup prompt and the task. The member's row shows the task id and name before the task text.
- **Session list:** the agent's session list shows one line per task session: the session name, the task id, the start time, the time of last use, "name not in the CLI" when FR-003 or FR-007 kept the name in the office only, and "cannot be reopened" when the CLI cannot reopen it. The reopen action is not offered on a line that cannot be reopened.
- **States:** a task that waits (US1 scenario 4); a new task session (US1); a reopened session (US2); a name kept in the office only (US1 scenario 5, FR-007); a new run after a failed new session (FR-006); a withdrawal (FR-006, US4 scenario 6); a cut-off task directive after a crash (US4 scenario 7); a refused task directive (FR-001, Edge cases); an empty session list says that the agent has no sessions yet, as today.
- **No design link:** the change adds text to existing places (the task line, the session list, the action record). The plan adds a fixed design only if it adds a new control.
- **Accessibility:** every new text shows as text, never only as color or an icon (0001/FR-028). The session list and its reopen action work with the keyboard alone, and a screen reader reads the session name and the two states of FR-009.

### Key entities

| Entity                             | Represents                                                        | Key attributes                                                                                                                            | Identity and relationships                                                                                                                                                              |
| ---------------------------------- | ----------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Task                               | The work that task directives name.                               | task id, task name, time first sent                                                                                                       | The task id is unique in the office. A task can have task sessions on more than one agent.                                                                                              |
| Task session                       | The CLI session that the office opened for one task on one agent. | session name, name in the CLI (yes or no), CLI session id, can be reopened (yes or no), start time, time of last use, last submitted text | Belongs to one agent and one task, and to one run. An agent has at most one task session for each task that can be reopened; earlier ones stay listed as "cannot be reopened" (FR-005). |
| Directive (extends 0002)           | Text that a parent agent sends to a descendant.                   | adds: task (optional)                                                                                                                     | A task directive refers to one task.                                                                                                                                                    |
| Action record entry (extends 0002) | One recorded action.                                              | adds the actions: task session opened, named, name kept in the office, reopened, new run, withdrawn, cut off; each with the task id       | Shows in the target agent's details; a withdrawal and a cut-off also show in the sender's details.                                                                                      |

### Success criteria

- **SC-001:** Of 20 task directives sent to 4 members, one of each of `claude`, `codex`, `gemini`, and `opencode`, each after an earlier task, 20 of 20 tasks arrive as the first submitted input of a new session, after the startup prompt, with 0 person actions, and 0 arrive in the session of an earlier task.
- **SC-002:** For each CLI that is known to name a session, 10 of 10 task sessions show their session name in the CLI's own session list; for each other CLI, 10 of 10 show it in the office's session list with "name not in the CLI".
- **SC-003:** After a server restart, the person reopens 10 of 10 earlier task sessions of CLIs that can reopen a session, and each shows the history of its own task.
- **SC-004:** Of 10 task directives with a task id that already has a task session on the target, 10 of 10 go into that session, and 0 new sessions open.
- **SC-005:** Of 20 task directives sent while the target works, shows a question, or a person types, 0 characters of the new session command, the name, or the task text are typed before the delivery conditions hold.
- **SC-006:** Of 10 task directives to a CLI that ignores the new session command, 10 of 10 tasks arrive in a new run; of 10 to a CLI that refuses the name, 10 of 10 arrive in a new task session marked "name not in the CLI"; each has an action record entry with the task id and the reason, and 0 task texts arrive in an earlier session.
- **SC-007:** Of 20 task directives with task names that hold `/`, quotes, or text that looks like a CLI command, to each of the four CLIs, 0 session names reach the model as a prompt, and 0 commands other than the name command run.

### Edge cases

| Case                                                                                                                            | Kind         | Required behavior                                                                                                                                                                                                                                                        |
| ------------------------------------------------------------------------------------------------------------------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Task name is empty, longer than 80 characters, has a line break, a control or format character, or a leading or trailing space. | Invalid      | The office refuses the task directive, names the rule, and records the refusal (0002/FR-009). Nothing is typed.                                                                                                                                                          |
| Task id has a space, a `/`, a non-ASCII letter, or more than 32 characters.                                                     | Invalid      | Refused as above.                                                                                                                                                                                                                                                        |
| The sender gives no task name and a task id that names no task.                                                                 | Invalid      | Refused; the answer says that a new task needs a task name (FR-001).                                                                                                                                                                                                     |
| The sender gives a task id of an existing task and no task name.                                                                | Boundary     | The office uses that task's name (FR-001, US2 scenario 2).                                                                                                                                                                                                               |
| The sender gives a task id that exists with another task name.                                                                  | Concurrent   | Refused; the answer says that the id names another task and does not name that task (FR-001).                                                                                                                                                                            |
| The project name holds a character that the task name rules forbid.                                                             | Invalid      | That character becomes a space in the session name (FR-003).                                                                                                                                                                                                             |
| The session name is longer than the CLI's limit or 100 characters.                                                              | Boundary     | The task name is shortened; the project and the task id stay whole (FR-003).                                                                                                                                                                                             |
| The task name starts with `/` or holds text that looks like a CLI command.                                                      | Unauthorized | The name is only the argument of the name command, on one line, and the office types a name command only to a CLI that is known to run it (FR-003, SC-007).                                                                                                              |
| Two agents in the same folder and CLI have task sessions with the same name.                                                    | Concurrent   | Each reopen uses the CLI session id of its own agent (FR-008).                                                                                                                                                                                                           |
| The target works on a turn of another task when the task directive arrives.                                                     | Concurrent   | The directive waits in the queue (0012); the new session opens only when the delivery conditions hold. The office never interrupts a turn.                                                                                                                               |
| A plain directive waits behind a task directive in the same queue.                                                              | Concurrent   | It goes, in order, into the session that the CLI shows after the task directive: the new task session.                                                                                                                                                                   |
| A report or an end notice comes for the target while the steps of FR-002 run.                                                   | Concurrent   | It waits until the task is submitted (FR-002).                                                                                                                                                                                                                           |
| The target is a temp, or an agent that has just started, and its run has had no input but the startup prompt.                   | Boundary     | The office uses that run's session for the task only when the run continues no earlier session, holds no task session, and its CLI session id is known; it opens no second session then (FR-002). Otherwise a new task run starts. The task session ends no temp (PB-4). |
| A member sends a task directive, or a lead sends one outside its subtree.                                                       | Unauthorized | Refused with the reason and recorded, as any directive (0002/FR-009).                                                                                                                                                                                                    |
| The target's CLI is not `claude`, `codex`, `gemini`, or `opencode`.                                                             | Boundary     | Each task gets a new run (0001/FR-024); the name is kept in the office only; the session cannot be reopened (FR-005, FR-009).                                                                                                                                            |
| The CLI opens a new session inside the run but the office cannot learn its CLI session id.                                      | Failure      | No new session shows; the office types no task into it and starts a new run, in which it knows the id (FR-006).                                                                                                                                                          |
| A task session was deleted outside the office, so the CLI cannot reopen it.                                                     | Failure      | The reopen fails with the CLI's reason; the office opens a new task session, lists the earlier one as "cannot be reopened", and tells the sender (FR-005).                                                                                                               |
| The server ends without a normal stop during the steps.                                                                         | Failure      | The task session stays listed; the cut-off task directive is recorded at the next start (FR-010).                                                                                                                                                                        |
| The target is on hold or the sender is over its rate limit.                                                                     | Unauthorized | Refused as any directive (PB-5).                                                                                                                                                                                                                                         |

### Assumptions

- **A1:** "Delegate a task" means a task directive (FR-001): the sender marks the directive as a task. A plain directive keeps today's behavior (PB-1), so a lead's short follow-up question does not open a new session.
- **A2:** Every parent agent can send task directives (a CEO to a lead, and a lead to a member), not only team leads, because 0002/FR-008 gives both the same directive right.
- **A3:** The session name uses the project's name as the office shows it at the time the session is named. A later rename of the project or the task does not rename earlier sessions.
- **A4:** The office reopens sessions by the CLI session id, never by the name, because names can repeat (US2 scenario 4) and `gemini` and `opencode` cannot reopen a session by its name.
- **A5:** A new task session gets the agent's startup prompt, submitted with the task (FR-002), so that it holds the same instructions as a new run, and the task needs no person to arrive. A run with no input holds the task session only when it continues no earlier session, holds no task session, and its CLI session id is known (FR-002).
- **A6:** 10 seconds is the wait for the CLI to show a new session or a name, as the 2-second wait of 0012/FR-003 is for one line of text. If a measurement shows that another number is needed, that is a change of this spec.
- **A7:** A new task session deletes nothing in the CLI's own storage: the earlier session stays in the CLI. The documentation of `claude` and `opencode` says so; that of `codex` and `gemini` does not, so the plan checks it with the installed versions before it relies on it.
- **A8:** The sender gives the task name, and the task id when it has one of its own (for example an issue number); otherwise the office gives `T-<number>`. Task ids are unique in the office (Q1).

### Out of scope

- Task sessions from the person's own actions: the desktop New task action, the task text that the person sets (0011/FR-003), and scheduled directives (0025) keep today's behavior.
- A link from a board card to a task (0027 to 0030); see A8.
- A plain directive that follows the sender's last task to its session after a switch: it goes into the current session (PB-1).
- A `gemini` checkpoint (`/resume save <tag>`) as a name: it saves a copy, not the session, so it does not meet FR-003. A `gemini` task session keeps its name in the office only (Q6).
- Deleting or pruning old task sessions in the CLI or in the office.
- A change of what the CLI shows in its own prompt bar or title.
- Split, declined: 10 ADDED and 3 MODIFIED requirements are over the Size limit of 10. A split into "0052 task sessions" (FR-001, FR-002, FR-004 to FR-006, FR-008, FR-010, and the three MODIFIED entries) and a later "session names" change (FR-003, FR-007, FR-009) was proposed. The owner keeps one change (Q5), because the new session and the name come in one step, so that no session is opened without a name.

### Notes from Deviations

- **The `codex` session id is known only after the submit (FR-004) (accepted 2026-12-12, the owner may overturn it).** The check of the installed `codex` 0.166.0 (plan T1 (c)) shows that the CLI writes its session file, and with it the session id, only when the first input is submitted. While the new run waits for input, or holds typed text, no file exists. So the office cannot know the id of a `codex` task session before it submits the task. Decision: for `codex`, the office finds the id right after the submit, within 15 seconds; if it is not found, the task session is listed as "cannot be reopened" and both action records say why. The new run of FR-006 does not apply to this case, because the task is already submitted. Other choice: treat `codex` as a CLI that cannot reopen a task session.
- **The `opencode` name comes after the submit (FR-002 order) (accepted 2026-12-12, the owner may overturn it).** The check of the installed `opencode` 2.2.5 (plan T1 (e)) shows that a session started with `--session <id>` exists only after the first input: before it, the request that sets the title answers "Session not found". FR-002 names the session before the submit. Decision: for `opencode`, the office submits first, waits until the session shows in the CLI's list, sets the name, and checks it within 10 seconds as FR-007 says. Other choice: keep the `opencode` name in the office only.
- **A sender cannot make a new task with an id of the form `T-<number>` (FR-001) (accepted 2026-12-13, the owner may overturn it).** A review found that a sender that gives a new task the id `T-` followed by 30 nines makes the office's next free number too long, so every later task without an id is refused. Decision: only the office makes a task with an id of the form `T-<number>` (in either case). A sender can continue an existing task with such an id, but a task directive that would make a new task with it is refused with "the form T-<number> is given by the office", and the refusal is recorded. Other choice: give the next free number from the office's own ids only.
- **The project is shortened when the task name alone cannot make the session name fit (FR-003) (accepted 2026-12-13, the owner may overturn it).** A review found that FR-003 keeps the project and the id whole, so a long project name with a long id gives a session name longer than the CLI's limit or 100 characters. Decision: the whole session name fits the shorter of the two limits. The office shortens the task name first, down to one character, then the project, and leaves the project out when no character of it fits. The id is never shortened. Other choice: keep the project whole and let the name pass the limit.
- **A `codex` run with no input does not hold a new task session (FR-002) (accepted 2026-12-13, the owner may overturn it).** `codex` writes its session, and with it the session id, only at the first submit (see the first deviation). A run that the person started has nothing that waits for that id once its start is over, so a task submitted into it could never be reopened. Decision: the office uses a run with no input only when the run continues no earlier session and its CLI session id is known; for `codex` it starts a task run, which finds the id after the submit. Other choice: watch for the id of the existing run from the time of the submit. The requirement text was updated in place to the behavior as built; this entry stays as history.
- **Only a run that started a new session holds a task without a new run (FR-002) (accepted 2026-12-13, the owner may overturn it).** A review of a later change found that the last clause of FR-002 lets the office give a new task to a run that continued an earlier session, which holds the earlier history. Decision: the clause "WHEN the target run has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run session as the new task session." is replaced by "WHEN the target run started a new session and has had no input other than its unsubmitted startup prompt, THE SYSTEM SHALL use that run session as the new task session, and SHALL NOT use the session of a run that a continue, a resume, or a wake continued." Such a run gets a new task run instead. The requirement text was updated in place to the behavior as built; this entry stays as history.
- **A reopened run that ends before it first waits for input is not detected (FR-005) (accepted 2026-12-13, the owner may overturn it).** The second guard of plan D10 is not built. When a reopened run ends before it first waits for input (for example the CLI prints that it found no conversation and exits), the office does not mark the task session "cannot be reopened". The delivery sees that the target is gone and withdraws the waiting directives with "is no longer running". The task session keeps `can_reopen`, so a later directive for the task tries the reopen again. Planned as follow-up work. Other choice: build the guard; it needs a change of the delivery's readiness handling.
- **For `opencode`, the restart of a run with no input gets a new CLI session id (FR-002) (accepted 2026-12-13, the owner may overturn it).** `opencode` cannot start with a session id that the office gives, so the restart of plan D5 makes a new id, not the id of the run. This differs from the plan, which says that the task session keeps the run's id; `claude` keeps its id. It is harmless: `opencode` stores a session only at its first input, so no history is lost. Other choice: keep the name in the office only and do not restart the run.
- **Resume (0013) and wake (0018) do not apply the task text and the records of a reopen (FR-009, FR-010) (accepted 2026-12-13, the owner may overturn it).** A resume in bulk (0013) or a wake (0018) still reopens the agent's current task session (FR-008, US2 scenario 6), but it keeps the task text the agent has and writes none of the record entries of a reopen of that task session. Other choice: apply FR-009 and FR-010 to resume and wake.
- **The sender learns from its action record, not from the answer, that the earlier history could not be reopened (FR-005) (accepted 2026-12-13, the owner may overturn it).** The answer to a task directive goes at accept, before the office tries the reopen (plan D8, D10), so it cannot say that the reopen failed. Decision: when the CLI cannot reopen the task session, the office records that the session "cannot be reopened", with the reason, in the sender's and the target's action records, and the sender learns it there. Other choice: hold the answer until the reopen is done, which keeps the sender waiting for seconds.

## Change 0074: CEO runs the whole organization

### Intent

The person wants to set up and run the whole organization through the CEO agent as well as through the window: projects, teams, team leads, members, their names and places, and the CLI settings of every agent. Today a CEO agent can create leads and members under it, start, stop, and give tasks to its descendants, and change the name, command, folder, or project of an agent below it. It cannot read the list of projects and teams, create or rename a project or a team, move a team or an agent to another place, change a team's lead, or change its own command. The CEO therefore cannot build a team from nothing, and the person must switch to the window for each of these steps. This change lets a CEO, and in a smaller part a team lead, do all of them through the agent channel, under the same rules, holds, limits, and record as the person, and under a switch that the person controls. The CEO acts on its own for everything except the actions that destroy, give away, or widen something that the person must see first: a delete, an archive, a restore, a grant of a secret, and a change of the asking agent's own command or working folder. For those the CEO asks, and the person confirms each one after seeing what it changes.

### Terms

| Term                                                                         | Meaning                                                                                                                                                                                                                                         |
| ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| CEO, team lead, member, agent without a role, subtree, descendant, directive | As defined in 0002.                                                                                                                                                                                                                             |
| Project, team                                                                | As defined in 0040 (Organization view) and 0002.                                                                                                                                                                                                |
| Definition agent, own subtree, agent switch, secret holder                   | As defined in 0037: a CEO or team lead; its descendants; the setting "Agents may edit agent definitions" (0037/FR-010); an agent with a grant or an environment variable.                                                                       |
| Structure switch                                                             | The new office setting "Agents may change the office structure" (FR-006).                                                                                                                                                                       |
| Structure change                                                             | A create, rename, move, or lead change of a project, a team, or an agent's place (FR-002, FR-003).                                                                                                                                              |
| CLI settings                                                                 | The command, working folder, and project of an agent (0037/FR-002), and its name.                                                                                                                                                               |
| Own change                                                                   | A change of the asking agent's own command or working folder (FR-004).                                                                                                                                                                          |
| Confirmed action                                                             | A delete or an archive of a project or a team, an archive of an active agent, a restore or a permanent delete of an archived agent, a grant of a secret to an agent, or an own change, that an agent asks for and the person confirms (FR-005). |
| Confirmation item                                                            | The Needs you item that holds one confirmed action while it waits for the person (FR-005).                                                                                                                                                      |
| Person-approved settings                                                     | The command and working folder of an agent as the person last set them in the window or last saw them in a confirmation item that the person accepted (FR-010). An agent that an agent created has none until the person sets or accepts them.  |

### Requirements

- **0074/FR-001** (US1, US2): WHILE the structure switch is on, THE SYSTEM SHALL answer a read of the structure from a CEO with every project and its folder, every team (its project and lead), the id, name, role, status, command, working folder, and project of every agent of its own subtree, with stored secret values replaced (0026/FR-012) and no environment value, and only the id, name, role, and place of every other agent; from a team lead with its own team, its project, and the same fields of the agents of its own subtree; and SHALL refuse the read from a member, an agent without a role, and a temp that is neither, and record the refusal. (modified by 0097)
- **0074/FR-002** (US1): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO create a project, rename a project, create a team, together with its lead in one change WHERE the request names a lead and without a lead otherwise (0002/FR-002), where a team without a lead counts as part of the subtree of the CEO, rename a team, and create team leads and members of its own subtree at the places that 0002/FR-003 allows, and let a team lead create and rename members of its own team, each under the name, place, and CLI settings rules that the person has (0040/FR-005, 0002/FR-002, 0002/FR-003, 0037/FR-004). (modified by 0098)
- **0074/FR-003** (US2): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO move a team to another project, change the lead of a team to an agent of its own subtree, and move an agent of its own subtree to another team, under the rules of 0040/FR-006; a request that changes a lead SHALL say whether the old lead stays as a member or leaves the team; THE SYSTEM SHALL refuse a move of an agent or a team by a team lead, a request that raises an agent to the CEO role, and a request that makes an agent lead itself, and record each refusal.
- **0074/FR-004** (US2): THE SYSTEM SHALL keep a change of the CLI settings of an agent of the asking agent's own subtree under 0037/FR-008 and its agent switch alone, with no approval of the person; WHILE the structure switch and the agent switch are on, WHEN a CEO or a team lead asks for an own change, THE SYSTEM SHALL change nothing and put a confirmation item (FR-005) that shows the field, its current value, and the new value, each with every secret value replaced (0026/FR-012); WHEN the person accepts it, THE SYSTEM SHALL apply the change at once if the asking agent is stopped, or else keep it as pending, show it as text in the agent's Settings tab with a way for the person to cancel it, and apply it once the agent is not running and before its next start; WHEN a pending own change is about to apply, THE SYSTEM SHALL check again both switches, the holds, the secret-holder rule, and 0037/FR-002 to 0037/FR-007, and IF a check fails, THEN SHALL drop the change, record the reason, and tell the asking agent; a newer accepted own change of the same field SHALL replace a pending one; and IF the asking agent is a secret holder (0037/FR-008), THEN THE SYSTEM SHALL refuse its own change with no item.
- **0074/FR-005** (US3): WHEN a CEO asks to delete or archive a project or a team of its own subtree, to change the folder of a project, to archive an agent of its own subtree, to restore or permanently delete an archived agent whose last place was in its own subtree (the asking agent names it by the id it knew before the archive, and the office never lists an archived agent to an agent), or to grant a secret to an agent of its own subtree, or a team lead asks the same for an agent of its own subtree, or either asks for an own change (FR-004), THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends, removes, or restores (as the person's own confirmation shows it, 0044/FR-001, 0044/FR-006, 0044/FR-007), the number of memory entries that a delete removes (0100/FR-007), and, for a change of the folder of a project, its folder now, the new folder, and each folder agent (0097 Terms), and, for a grant, the secret name and never its value, and the content of FR-010, and, WHERE the request names a document that keeps the rules of 0107/FR-002, that document below the actions, which changes nothing in what the office shows or runs; IF the document breaks one of those rules, THEN THE SYSTEM SHALL refuse the request and make no item; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the switches and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; IF the agents that the action would also end, remove, or restore at acceptance differ from those that the item shows, THEN THE SYSTEM SHALL change nothing and make the item stale (0040/FR-007); every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; THE SYSTEM SHALL keep at most 10 open confirmation items per asking agent and refuse a further request with the reason until the person answers one; THE SYSTEM SHALL tell the asking agent when its item is accepted and done, declined, stale, or refused at acceptance, with the reason; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value and no command value; THE SYSTEM SHALL refuse at request time, with the reason that only an archived agent is deleted permanently, tell the asking agent the reason, record the refusal, and make no item for a request to delete permanently an agent that is not archived; and a revoke of a grant of an agent of its own subtree SHALL need no item. (modified by 0097, 0100, 0107)
- **0074/FR-006** (US1): THE SYSTEM SHALL offer the office setting "Agents may change the office structure" in the Safety group of Settings, directly after the switch "Agents may edit agent definitions", on by default, and WHILE it is off THE SYSTEM SHALL refuse every request of FR-001 to FR-005 and FR-009, and every rename of a session (0102/FR-002), from agents, except the changes of 0037/FR-008 that FR-004 keeps, with the reason that the person switched it off, and record each refusal. (modified by 0102)
- **0074/FR-007** (US1, US2, US3): THE SYSTEM SHALL apply to each structure change, each change of CLI settings, and each request for a confirmed action by an agent the hold rules of 0007, a new limit "structure changes by one agent" (default 20 per 60 seconds), the action record with the agent as actor, and one notification for the person that names the agent and the change, with no command value; with a Needs you item only for a confirmed action (FR-005); SHALL show each structure change and each change of CLI settings that an agent made in the Organization view and the Office view within 2 seconds, without a reload, as it shows a change of the person; SHALL apply the hold rules, the same limit, and the action record to a rename of a session by an agent, with no notification (0102/FR-002); and SHALL refuse and record a request that names an actor field. (modified by 0102)
- **0074/FR-008** (US1, US2): IF an agent asks to change any setting, to create a CEO, to hold or release the office or another agent, to accept, decline, or dismiss a confirmation item, to delete, archive, or restore anything without the item of FR-005, or to read or change a secret value, THEN THE SYSTEM SHALL refuse the request with the reason that only the person does it, and record the refusal.
- **0074/FR-009** (US4): WHILE the structure switch is on, WHEN a CEO or a team lead asks to continue the last session of an interrupted descendant, THE SYSTEM SHALL continue it under the rules of 0013/FR-003 and 0018/FR-007, under the holds and limits of lifecycle requests, and WHEN it asks for the earlier sessions of a descendant, THE SYSTEM SHALL answer with the session times, the session name and whether the CLI shows it (0102/FR-004), task names, and whether each can be reopened, never with terminal text.
- **0074/FR-010** (US3): WHEN a confirmation item for a grant shows, THE SYSTEM SHALL show in it, in the app only, the target's current command and working folder with every secret value replaced (0026/FR-012), and mark as "changed by an agent" each of the two that differs from the target's person-approved settings, with the agent that made the last change and its time, or mark both as "set by an agent, never approved" WHILE the target has no person-approved settings; WHEN the person saves the command or working folder of an agent in the window, or accepts a confirmation item that showed them, THE SYSTEM SHALL keep the shown values as that agent's person-approved settings.

This change modified: 0002/FR-008 and 0002/FR-009 (final text under Change 0002 in this file); 0007/FR-007, 0007/FR-009, and the rate limit table of 0007/A3 ([Hold switch and agent action limits](../hold-and-limits/SPEC.md)); the Needs you row of the Terms of 0008, 0008/FR-004, and 0008/FR-005 ([Needs-you queue](../needs-you-queue/SPEC.md)); 0026/FR-005 and 0026/FR-007 ([Secrets that reach running agents](../agent-secrets/SPEC.md)); 0037/FR-003 and 0037/FR-008 ([Agent definition](../agent-definition/SPEC.md)); 0040/PB-3 ([Organization view](../organization-view/SPEC.md)); 0044/FR-004, one Edge case, and one Out of scope line of 0044 ([Agent archive](../agent-archive/SPEC.md)); and 0049/FR-011 ([Settings and About](../settings-and-about/SPEC.md)). The preserved behaviors, the user stories, and the Clarifications are in the archived spec.

### User experience

- **Flow:** The window gets no new screen for the agent route. The Safety group of Settings gets one switch with a line that says what it allows. A confirmation item shows the agent, the action, the targets, and the actions Accept and Decline (the pattern of 0008); an own change item also shows the field, its current value, and its new value; a grant item also shows the target's command and working folder with their marks (FR-010). A pending own change shows in the agent's Settings tab as text with "Cancel change". Changes by an agent show in the views as changes of the person do, with the notification of FR-007.
- **States:**
  - Switch on, off (FR-006); an agent's refusal shows in its action record with the reason.
  - Confirmation item open, accepted, declined, or stale because the target was deleted or changed meanwhile, the set of affected agents changed, or a newer request replaced it (FR-005).
  - Own change waiting for the person, accepted and pending, applied, dropped at apply with the reason, or cancelled (FR-004).
  - Grant item with no mark, with "changed by an agent", or with "set by an agent, never approved" (FR-010).
  - A refused request shows its reason to the agent in the answer and to the person in the record.
- **Accessibility:** the switch, the confirmation item, its actions, and "Cancel change" work with the keyboard alone, and every state and mark shows as text (0001/FR-028).

### Key entities

- **Structure change:** the kind (create or rename project, create or rename team, create agent, move team, change team lead, move agent, change of CLI settings), the target, the old and new values, the asking agent, the time. It lives in the action record.
- **Confirmed action request:** the asking agent, the action (delete, archive, restore, permanent delete, grant, own change), the targets, the agents that the action also ends or removes, and its state (open, accepted, declined, stale). It lives as a Needs you item.
- **Pending own change:** the agent, the field (command or working folder), the new value, and its state (pending, applied, dropped, cancelled). It lives in the agent's definition.
- **Person-approved settings:** the command and working folder that the person last set or accepted for an agent, and, for each later change by an agent, the agent and the time. It lives in the agent's definition.

### Success criteria

- **0074/SC-001:** In the independent test of US1, the window shows the project, the team, the lead, and the 2 members within 2 seconds of each request (5 of 5), and the record holds 5 entries with the CEO as actor.
- **0074/SC-002:** For each of the 5 callers (a CEO, a team lead, a member, an agent without a role, a temp) the read of the structure answers only what FR-001 allows (5 of 5), a lead's answer names 0 teams other than its own, and the CEO's answer holds 0 commands or working folders of agents outside its subtree.
- **0074/SC-003:** With the structure switch off, 16 of 16 requests (read, create project, rename project, create team, rename team, move team, change team lead, move agent, own change, continue, session list, archive request, restore request, permanent delete request, grant request, revoke) are refused with the same reason and recorded, and a change of the command of a stopped descendant with the agent switch on is kept (1 of 1).
- **0074/SC-004:** A confirmed action changes nothing before the person accepts (0 of 4 kinds, delete, archive, grant, and own change, change anything before accept) and runs exactly the shown action after accept (4 of 4); when a second request replaces the first while the item is open, the first item cannot be accepted (1 of 1); when an agent below an archive target is added before the accept, the item turns stale and nothing changes (1 of 1); a request that follows an accepted one changes nothing until it is accepted itself (4 of 4); an agent's accept of an item is refused and recorded (1 of 1); the 11th open item of one agent is refused (1 of 1); and the asking agent learns the outcome in 4 of 4 cases (accepted and done, declined, stale, refused at accept).
- **0074/SC-005:** A change of the CLI settings of a stopped descendant by a CEO is kept with no item (3 of 3: command, working folder, project); a CEO's own change of its command shows an item with the current and the new value and 0 secret values (1 of 1), changes nothing before accept (1 of 1), applies at once while the CEO is stopped (1 of 1), is pending while it runs and used at the next start (1 of 1), and is dropped with the reason when the structure switch is turned off before it applies (1 of 1); an own change of a secret holder and a change of the command of a secret holder are refused (2 of 2).
- **0074/SC-006:** After 21 structure changes by one agent in 60 seconds, the 21st is refused with the limit's name (1 of 1).
- **0074/SC-007:** A continue of an interrupted descendant by its CEO gives the same result as the person's Resume in 3 of 3 cases (continued, new session with the reason, refused by hold).
- **0074/SC-008:** A setting change, a CEO create, a hold, and a read of a secret value by an agent are refused and recorded (4 of 4).
- **0074/SC-009:** 0 of 6 notifications of FR-005 and FR-007 (delete, archive, grant, own change, structure change, change of CLI settings) hold a secret value or a command value, and 0 of 3 confirmation items (grant, own command, own working folder) hold a secret value.
- **0074/SC-010:** A grant item shows the target's command and working folder with 0 secret values (1 of 1); after the person set the target's command and no agent changed it, the item shows no mark (1 of 1); after an agent revokes the target's grant and changes its command, the item marks the command as "changed by an agent" with that agent (1 of 1); for a target that an agent created, both fields show "set by an agent, never approved" (1 of 1).
- **0074/SC-011:** A request to delete permanently an active agent is refused at request time with the reason, the asking agent learns it, and 0 items are made (1 of 1); a request to restore and a request to delete permanently an archived agent of the asker's subtree each make 1 item and change nothing before accept (2 of 2), and run exactly the shown action after accept (2 of 2).

### Edge cases

| Case                                                                                                    | Kind         | Required behavior                                                                                                                        |
| ------------------------------------------------------------------------------------------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| A CEO creates a project whose name exists.                                                              | Invalid      | Refused with the rule of the person; nothing is created (FR-002).                                                                        |
| A CEO moves a team to a project that was deleted meanwhile.                                             | Concurrent   | Refused as not found (FR-003).                                                                                                           |
| Two agents rename the same team.                                                                        | Concurrent   | The first rename is kept. The later rename names the old name in `expected_name`, so it fails as stale and is recorded (FR-007); the agent reads the team again and asks again. |
| A confirmation item is open and its target is deleted, archived, or changed by the person.              | Boundary     | The item shows stale; it never applies an action other than the one shown (FR-005).                                                      |
| An agent is added below an archive target, or one leaves it, while the item is open.                    | Concurrent   | At accept the item turns stale and nothing changes; the agent may ask again (FR-005).                                                    |
| An agent asks for the same delete twice.                                                                | Boundary     | One open item per action and target; the second request makes the first stale and shows its own (FR-005).                                |
| An agent has 10 open items and asks again.                                                              | Boundary     | Refused with the reason until the person answers one (FR-005).                                                                           |
| The asking agent is archived or deleted while its item is open.                                         | Concurrent   | The item shows stale and cannot be accepted (FR-005, 0008/FR-005).                                                                       |
| The person opens the asking agent or its terminal while the item is open.                               | Boundary     | The item stays (0008/FR-004 as modified).                                                                                                |
| A CEO asks to archive itself or an agent outside its subtree.                                           | Unauthorized | Refused with the role or subtree reason; no item (FR-005, FR-008).                                                                       |
| A CEO asks to delete permanently an agent that is active.                                               | Invalid      | Refused at request time with the reason that only an archived agent is deleted permanently; the CEO learns the reason; no item (FR-005). |
| A CEO asks to restore or delete permanently an archived agent whose last place was outside its subtree. | Unauthorized | Refused with the subtree reason; no item (FR-005, FR-008).                                                                               |
| An accepted own change is pending and the person changes the command in the window.                     | Concurrent   | The person's value stands and the pending change is dropped with a note in the record (FR-004).                                          |
| An accepted own change is pending and the CEO becomes a secret holder before it stops.                  | Boundary     | The change is dropped at apply with the reason (FR-004).                                                                                 |
| An own change names a secret value in the command.                                                      | Boundary     | The item and the kept value show the secret replaced (FR-004, 0026/FR-012).                                                              |
| An agent revokes a grant, changes the target's command, and asks for the grant again.                   | Boundary     | The grant item shows the new command marked "changed by an agent" with that agent (FR-010).                                              |
| The office is on hold or the agent is on hold.                                                          | Boundary     | Refused with the hold's reason (FR-007).                                                                                                 |
| A request moves an agent so that it would lead its own lead.                                            | Invalid      | Refused with the cycle rule of 0002 (FR-003).                                                                                            |
| A team lead asks to move a member.                                                                      | Unauthorized | Refused with the role reason (FR-003).                                                                                                   |
| A CEO asks to raise another CEO.                                                                        | Unauthorized | Refused (FR-008).                                                                                                                        |
| A team lead asks to rename a project.                                                                   | Unauthorized | Refused with the role reason (FR-002).                                                                                                   |
| The continue of FR-009 names a running agent.                                                           | Invalid      | Refused as already running.                                                                                                              |
| The person accepts a grant item and the secret was deleted meanwhile.                                   | Concurrent   | Refused as not found and the item shows stale (FR-005).                                                                                  |

### Assumptions

- **0074/A1:** The structure switch is on by default, as the switches of 0035 and 0037 are, because the owner wants the CEO to set up teams; an existing office therefore gives its CEOs these powers on upgrade. An own change still needs the person's acceptance each time, so the default gives no agent a way to change its own command alone. The person turns the switch off in the Safety group. This is an owner decision.
- **0074/A2:** Only a delete, an archive, a restore, a permanent delete, a grant of a secret, and an own change need the person each time, with no standing approval and no switch that removes the step (owner decision, 2026-12-17, widened on review 2026-12-18). Everything else of FR-001 to FR-004 the CEO does on its own, under the rules and limits of the person.
- **0074/A3:** An own change of command or working folder needs the person's acceptance, which shows the new value with secrets replaced, because a CEO that rewrites its own command can, for example, turn off the permission prompts of its CLI. This replaces the earlier rule of this draft that needed no approval (owner decision on review, 2026-12-18). The secret-holder rule of 0037/FR-008 stays, because it protects the secrets that the person granted.
- **0074/A4:** The CLI of the CEO is its command line (0001/FR-012). Because 0037/FR-003 refuses a command change while the agent runs, an accepted own change while it runs is pending and applies after the stop (FR-004).
- **0074/A5:** Templates (0009) stay with the person; a CEO builds teams with FR-002 and FR-003.
- **0074/A6:** FR-009 reuses the person's continue and its fallback rules; it adds no new session behavior.
- **0074/A7:** A confirmation item is one item per request, so the "one item per agent" rule of 0008 does not apply to it (MODIFIED, 0008 Terms). It is ordered with the other items of Needs you by how long it has waited. The cap of 10 open items per asking agent keeps a loop from filling Needs you; the rate limit of FR-007 still counts each request.
- **0074/A8:** The acceptance of a confirmation item stands in for the confirmation dialog of the person's own action; the person is not asked a second time.
- **0074/A9:** A team lead leads one team (0002 key entities), so a move of a member to another team of the lead's subtree has no target; moves are a CEO's request only.
- **0074/A10:** The person-approved settings start from the values that the person last saved; an office that upgrades takes each agent's current command and working folder as person-approved, because the person could see and change them before this change.
- **0074/A11:** A change of the CLI settings of a descendant stays under 0037 and its agent switch alone, as it ships today, so that turning off the structure switch takes away no power that 0037 gave; the structure switch covers only what 0074 adds.

### Out of scope

- Templates for agents (`template.*`) and their import and export by agents.
- A delete, an archive, a restore, or a permanent delete by an agent without the person's confirmation, and settings changes by an agent.
- A CEO that creates another CEO.
- A team lead that creates a project or a team, or moves an agent.
- Split: proposed 0074a (read and create structure, FR-001 to FR-003, FR-006 to FR-008), 0074b (own change, confirmed actions, and the grant item, FR-004, FR-005, FR-010), 0074c (continue and session list, FR-009); kept as one, because the spec has 10 requirements, which is the limit of the size rule and not past it, and the three parts share one switch (FR-006), one limit (FR-007), and one record. The agent-hierarchy living spec is near 30 requirements: the ship step proposes its own split then.

### Notes from Deviations

- **DV-1 (FR-005), decided on the owner's behalf, 2026-12-18.** The office has no archive of a project or a team for the person: a project or a team can only be deleted, and archiving a team lead already archives its team (0044). PB-4 keeps the person's routes as they are, so no archive route is added. A request of an agent to archive a project or a team is refused with the reason "a project or a team has no archive; ask to archive the team's lead" and recorded, and no item is made. The owner may overturn this.
- **DV-2 (FR-001), decided on the owner's behalf, 2026-12-18.** The read of the structure leaves out the command and the working folder of an agent of the subtree that holds a secret grant or an environment variable, and passes every text through the visible-text filter. Reason: the office replaces only stored secret values, so a credential typed into a command would reach the asking agent, and 0037/FR-008 already keeps the definition of a secret holder from agents. The owner may overturn this.
- **DV-3 (FR-009), found in the build, 2026-12-18.** An agent continue (`agent.resume`) works only on an interrupted descendant, because the person's Resume takes only that status. A descendant in another status that is not running is refused with "the agent is no longer interrupted"; a stopped agent is started with `agent.start`. The owner kept this on 2026-12-18, and FR-009, US4, and SC-007 now say interrupted.
- **DV-4 (SC-003), found in the build, 2026-12-18.** SC-003 counts 19 requests, not 16, because the listed request kinds expand to 19 request types. The owner may overturn this.
- **DV-5 (FR-004), found in the build, 2026-12-18.** The person gets a new read `agent.pending_change {agent_id}` that answers `{pending_command, pending_folder}`, so that the Settings tab can show a pending own change as text. The owner may overturn this.
- **DV-6 (FR-004), found in the build, 2026-12-18.** An accepted own change of a running agent waits for a start from stopped. A new task or a wake of the running or asleep agent leaves it pending. The owner may overturn this.

## Change 0102: Rename the current session of an agent

### Intent

A person who runs an office wants each session to carry a name that says what was done in it. Today a session gets a name only when a task directive opens it. A CEO or a team lead cannot name the session that a descendant is in now, and the person cannot either. After this change both can, at any time, without a new session, without an interruption, and without a turn of the model.

### Terms

| Term | Meaning |
|---|---|
| Current session | The session of the agent's latest run, whether the agent runs now or not. A session that was continued is one session, however many runs it has. |
| Session name | The name of a session in the office. A task session starts with the name of 0052/FR-003; any other session starts with none. |
| Name in the CLI | The name of the same session in the CLI's own session list. |
| Name command | The one line that gives the current session a name inside a running CLI: `/rename <name>` in `codex`, `/name <name>` in `pi`. |
| Name of the person | A session name that the person gave with a rename and has not cleared. |

### Requirements

- **0102/FR-001** (US1, US2): WHEN a CEO or a team lead asks to rename the current session of a descendant, or the person asks it for any agent that is not archived, THE SYSTEM SHALL replace the session name in the office at once, whatever the agent does, and SHALL start, stop, or continue nothing for it. The name follows the rules of a task name (0052/FR-001: 1 to 80 printable characters on one line, no control or format character, no leading or trailing space). THE SYSTEM SHALL replace each stored secret value in it by `[secret NAME]` (0026/FR-012) before it keeps, records, or sends the name, and SHALL check the length again after that. IF the name breaks a rule, or the agent has no session yet, THEN THE SYSTEM SHALL refuse the request, name the rule but not the value, and keep the old name. The task name and the task id of a task session stay as they are.
- **0102/FR-002** (US1): THE SYSTEM SHALL let an agent rename only WHILE the structure switch is on (0074/FR-006), only with the role CEO or team lead, only for an agent of its own subtree and not for itself, under the hold rules of 0007 and the limit "structure changes by one agent" (0074/FR-007), and SHALL refuse every other request and record the refusal. THE SYSTEM SHALL record each rename in the action record of the target with the old name, the new name, and the actor, and SHALL send no notification and no Needs you item for it.
- **0102/FR-003** (US1, US2): WHEN a session is renamed WHILE its agent runs, THE SYSTEM SHALL also give the name to the CLI: for `opencode`, by the CLI's own title command as a process of its own (as 0052 does), at once; for `claude`, by FR-007; for `codex` and `pi`, by the name command as one paste, under the conditions of 0012/FR-002, only WHILE the CLI has its paste mode on, and with the Enter rule of 0012/FR-003. THE SYSTEM SHALL build the command from the stored name at the moment it types, and SHALL look at the input line again in the same step as the paste: IF the person types there or has unsent text, THEN THE SYSTEM SHALL type nothing and let the command wait, which counts as no try. IF the input line does not show the command in time and the person typed nothing after it, THEN THE SYSTEM SHALL press no Enter, remove its own text, try once more when the conditions hold again, and after a second failure remove its text again and keep the name in the office only. IF the person typed or clicked after the paste, or the input line still shows the command after its removal, THEN THE SYSTEM SHALL leave the line alone, keep the name in the office only, and count the command as pending office text (0012/FR-002), so that no directive is typed behind it; THE SYSTEM SHALL say so in the reason and in the waiting list (0058/FR-002), and SHALL let the directives go on when the line is clear. A name command that the office removed SHALL NOT hold a directive. A name command that has to wait keeps one place in the queue of the agent, has no 10-minute limit (0012/FR-005), and is replaced by a newer rename. THE SYSTEM SHALL drop it when the session ends, when another session becomes the current one, when a hold would refuse it, when the asking agent is no longer above the target or no longer a CEO or team lead, when the structure switch is off and an agent asked, when the person withdraws it, or when the background server ends. THE SYSTEM SHALL offer no edit for it in the waiting list (0058/FR-004) and record each drop and each withdrawal, with its reason, in the action record of the target and of the asking agent. For `agy`, `gemini`, and any other command, for an agent that does not run, and for a full queue, THE SYSTEM SHALL keep the name in the office only.
- **0102/FR-004** (US1, US2): THE SYSTEM SHALL read the name back from the session data of the CLI after it sent the name, for at most 10 seconds, and SHALL say that the CLI shows the name only when it read exactly that name. The answer to a rename SHALL hold the session name in the office and one of three states: `shown` (the CLI has the name), `waiting` (the CLI gets it when the agent is free), or `office_only`, with the reason. `session.list` SHALL answer, for each session, its name and whether the CLI shows it, for the person and for an agent.
- **0102/FR-005** (US1): THE SYSTEM SHALL NOT treat a name command as work: it SHALL leave the task text of the agent as it is, cause no "finished" notification, no Needs you item, and no wake, and count as no input of the person.
- **0102/FR-006** (US2): THE SYSTEM SHALL show the session name on the line of each session that has one, and SHALL offer "Rename" on the line of the current session only, with a text field that holds the current name, Save, and Cancel. WHEN the person saves an empty field, THE SYSTEM SHALL clear the name of the person: a task session gets the name of 0052/FR-003 again, and any other session has none; a name that the CLI has already stays there, and a name that waits for the CLI is dropped. The list of an archived agent offers no rename. THE SYSTEM SHALL show a rename by an agent in an open list within 2 seconds, without a reload. WHILE the CLI does not show the name of the current session, THE SYSTEM SHALL say on its line when the CLI gets it, with one of the texts under Line texts, and SHALL change the text within 2 seconds after the case changed. (modified by 0109)
- **0102/FR-007** (US1, US2): WHEN the person renames a session of `claude` that runs, THE SYSTEM SHALL give the name with the name command `/rename <name>` under every rule that FR-003 has for `codex` and `pi`. THE SYSTEM SHALL type nothing into `claude` for a rename by an agent. For a rename by an agent, and for a name of the person that the command could not give (it was not typed, not sent, or the read back did not find the name), WHILE the session runs with the office settings file (0024/FR-001), THE SYSTEM SHALL give the name in the answer to the next prompt report of the main conversation, and in no other answer; a command that was withdrawn is not such a case. WHEN the office continues a session of `claude` or `pi` whose name the CLI does not show, THE SYSTEM SHALL give the name with the name option of the start, where the installed version has it. Until one of the two happened, the state is `waiting`; for a `claude` session without the office settings file that no command gave the name, the state is `office_only` until its next start. (modified by 0109)
- **0102/FR-008** (US1, US2): WHEN a secret is saved, replaced, or deleted, or the store is reset, THE SYSTEM SHALL replace its values in the stored session names in the same step as in the briefing texts (0096/FR-002), and in each name that waits for a CLI. It does not change a name that a CLI has already. An open session list SHALL show the changed name without a reload.
- **0102/FR-009** (US1, US2): WHILE a session has a name of the person, THE SYSTEM SHALL refuse a rename by an agent with the reason that the person named the session, record the refusal, and keep the name.

### Preserved behaviors

- **0102/PB-1:** A session is continued or reopened by its CLI session id, never by its name (0052/FR-008), so a rename cannot break a continue, a resume, or a wake.
- **0102/PB-2:** A later task directive with the same task id goes into the same session and changes no name (0052/FR-005).
- **0102/PB-3:** The conditions for typing into a terminal stay the ones of 0012/FR-002; this change adds none and weakens none.
- **0102/PB-4:** The office writes no file of a CLI (0001/FR-021).
- **0102/PB-5:** `agent.update` renames the agent and never its session.

### User experience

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

### Key entities

- **Session:** gets a name (none until a rename), whether the CLI shows it, and whether the person gave it. All runs of one continued session have the same three.
- **Task session:** keeps its name field; a rename replaces the text in it. It also gets whether the person gave the name.

### Success criteria

- **0102/SC-001:** Of 10 renames of an agent that works on a turn, 10 of 10 show in `session.list` in the answer after the rename, and 0 turns are interrupted.
- **0102/SC-002:** With the installed `codex`, `opencode`, and `pi` in a closed box with a stub model, a rename of an idle session shows in the CLI's own data in 3 of 3, and causes 0 model requests. In `claude` it shows there after the next message, and after a continue (2 of 2). (modified by 0109: a rename by the person shows in a waiting `claude` at once, 0109/SC-001)
- **0102/SC-003:** 5 of 5 names with `@`, `/`, `$HOME`, quotes, or `#` arrive in each of the four CLIs unchanged.
- **0102/SC-004:** 7 of 7 bad requests are refused, recorded, and change nothing: an agent outside the subtree, the caller itself, a member as caller, the switch off, a hold, the limit, and a session that the person named. After the person clears the name, the last one is taken.
- **0102/SC-005:** 6 of 6 bad names are refused and the old name stays: empty (from an agent), 81 characters, a line break, a format character, a leading space, and a trailing space.
- **0102/SC-006:** A name that holds a stored secret value shows the placeholder in the list, the record, the events, the typed line, and the answer to a prompt report (5 of 5); the value is in none of them.
- **0102/SC-007:** After a continue and after a server restart the session keeps its name (2 of 2).
- **0102/SC-008:** In the built app, the person renames the current session with the keyboard alone (1 of 1).
- **0102/SC-009:** In `claude` with the stub model, no request after a rename holds a text about the name, by an agent and by the person (2 of 2), and 0 bytes are typed. (modified by 0109: now 0109/SC-001 and 0109/SC-003)
- **0102/SC-010:** With a CLI that never turns its paste mode on, 0 bytes are typed and the state is `office_only` (1 of 1). With one that never shows the command, the office tries twice, no Enter is pressed, the input line is empty after it, the state is `office_only`, and the next directive is delivered (1 of 1). When the person clicks, or types a letter and deletes it, in that time, no key of the office removes a character of the person, the next directive waits, and it is delivered after the line is clear (2 of 2).
- **0102/SC-011:** A waiting name command is dropped and recorded for the switch off, a lost role, a hold, and a lost place above the target (4 of 4), and a secret saved while it waits is in the typed line 0 times (1 of 1).
- **0102/SC-012:** With a name that waits for `claude`, a clear by the person and a secret saved after the rename each change the next answer: no name, and the placeholder (2 of 2).

### Edge cases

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
| `opencode` runs with `--standalone`, which the office adds to every run (0080/FR-002). | Boundary | The title command runs with `--standalone` too and reaches the stored session, so the name is shown. The open screen can keep the old name. |
| The person renames the session inside the CLI. | Boundary | The office does not follow it. |
| The same name again. | Boundary | Accepted; the office tries the CLI again when the CLI does not show it. |

### Assumptions

- **A1:** `claude` tells its model "The user named this session ..." after its own `/rename`, so a name that an agent chose would read as words of the user. Therefore the office does not use `/rename` there. With the answer to the prompt report and with the start option, no such text was in the requests of the check. If a later version adds it there too, this stays a limit, on these grounds: the request of the owner asks for the name in the list of the CLI; only a CEO or a team lead above the agent can set it, and it can send that agent any directive; and the name is one line of at most 80 characters. The release notes say so.
- **A2:** Renaming when the agent works was safe in `codex` and `pi` in the box. The office still waits, because the rules of 0012/FR-002 protect an open question and the text of the person.
- **A3:** A rename is small, so it sends no notification. The action record keeps the old name and the actor.
- **A4:** The backup keeps the names of task sessions, as today, and carries no other session.
- **A5:** The line of the default CEO guide and of the default team lead text gets the name of the new request, so that an agent knows it. This is approved (2026-12-23); the words are in the plan (D8). Deviation, accepted on the same day: the team lead text leaves out the words "(name its current session)", because with them it has 4,008 characters and a person can save at most 4,000 (0079/FR-006).
- **A6:** 0096 merges first, because FR-008 uses its step. 0097, 0098, and 0100 also change 0002/FR-008; each change that merges later adds its clause to the text that is on the main line then.
- **A7:** The title command of `opencode`, the answer to a prompt report, and the start option take the stored name right before they give it, without holding the change of a secret. A secret that is saved in these milliseconds can still reach the CLI in the name; the stored name is replaced as always (FR-008). For the typed command this cannot happen.

### Out of scope

- A name for an earlier session, and a rename by an agent of its own session.
- Following a name that the CLI or the person gave inside the CLI.
- Giving a new `codex` task session its first name in the CLI. This change makes it possible; it is a change of its own.
- `agy`: its documentation lists `/rename`, but it was not run, so it stays with the office name.

## Change 0109: A rename by the person reaches claude at once

### Intent

The person renames the session of a `claude` agent that waits for input and expects the name in `claude` at once, as in `codex` and `pi`. Today `claude` gets it with its next message, and the line says only that the name is not there. This change gives the name of the person to a waiting `claude` at once, and each line says when a name that is not there yet will arrive.

### Terms

As in 0102: current session, session name, name in the CLI, name command. The name command of `claude` is `/rename <name>`, for a name of the person only.

This change modified: 0102/FR-006, 0102/FR-007, 0102/SC-002, and 0102/SC-009. The final text is under Change 0102.

### Line texts

The first case that fits counts. The texts are for the line of the current session; the line of an earlier session keeps "name not in the CLI". `session.list` names the case in the field `name_arrival` of a session whose name the CLI does not show.

| Case | Text | `name_arrival` |
|---|---|---|
| The name command waits in the queue, or it is being typed and the office still looks for the name in the CLI. | "the CLI gets this name when the agent is free" | `when_free` |
| The name waits for the next prompt report. | "the CLI gets this name with the next message" | `with_next_message` |
| The CLI takes a name at a start, and the session can continue. | "the CLI gets this name when the session continues" | `at_next_continue` |
| Any other case. | "name not in the CLI" | no field |

### Preserved behaviors

- **0109/PB-1:** A rename by an agent types nothing into `claude`, and no request of `claude` holds a text about that name (0102/A1).
- **0109/PB-2:** The conditions for typing into a terminal stay the ones of 0012/FR-002: nothing is typed while the agent works, while a question is open, or while the person has text at the line (0102/PB-3).
- **0109/PB-3:** `codex`, `pi`, and `opencode` get a name as before (0102/FR-003), with one difference for `codex` and `pi`: when the office looks whether the name command stands at the input line, it no longer counts the rows over a blank row or a border.
- **0109/PB-4:** A name command is no work: no task text, no "finished" notification, no Needs you item (0102/FR-005).

### Success criteria

- **0109/SC-001:** With the installed `claude` in a closed box with a stub model, a rename by the person of a session that waits shows in the data of `claude` and in its `/resume` list in the answer to the rename (5 of 5 names of 0102/SC-003, and 1 of 1 before the first message), with 0 model requests and 0 prompt reports.
- **0109/SC-002:** In the same box, an open question and unsent text of the person at the line each stay unchanged while a rename waits, and the name arrives after the line is free (2 of 2). A rename while the agent works does not interrupt the turn and arrives after it (1 of 1).
- **0109/SC-003:** A rename by an agent types 0 bytes into `claude`, and no request holds a text about the name (1 of 1). This and SC-001 replace 0102/SC-009, and the part about `claude` in 0102/SC-002 holds for a rename by an agent.
- **0109/SC-004:** When `claude` has its paste mode off, or never shows the command, the name goes with the answer to the next prompt report (2 of 2). After the person withdraws the waiting command, the next answer holds no name (1 of 1).
- **0109/SC-005:** The line shows the right text in each of the four cases (4 of 4), also to a screen reader.

### Edge cases

- The person renames while a name of an agent waits for the next message: the name of the person takes its place and is typed.
- The message comes before the command: the command is typed after that turn.
- `claude` runs without the settings file of the office: the command is typed all the same. When it fails, the name comes when the session continues.

### Assumptions

- **0109/A1:** After its own `/rename`, `claude` tells its model with the next message "The user named this session ...". For a name of the person this is true, so it is accepted. It is the reason why the office still does not type the name of an agent (0102/A1). Seen in `claude` 2.1.354: the command makes no model request and no prompt report, and stores the name at once, also before the first message.

### Out of scope

- A first name for a task session, which `claude` gets at its start (0052).
- The line of an earlier session, and a new field in the session list that an agent reads.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The split lines record the split of the office spec and the move of change 0012.

- 0002-agent-hierarchy - 2026-11-23
- 0012-safe-directive-delivery - 2026-11-23
- 0037-edit-agent-definition - 2026-12-12
- 0052-task-sessions - 2026-12-13
- 0044-agent-archive - 2026-12-13 - modified 0002/SC-005; the change itself is folded into [Agent archive](../agent-archive/SPEC.md)
- 0074-ceo-office-control - 2026-12-18
- 0088-ceo-always-awake - 2026-12-21 - modified 0002/FR-008 (sleep and wake by an agent); its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0097-project-folder - 2026-12-23 - modified 0002/FR-008, 0074/FR-001, and 0074/FR-005; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0098-simple-create-dialogs - 2026-12-23 - modified 0002/FR-001, 0002/FR-002, 0002/FR-008, and 0074/FR-002; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0102-session-rename - 2026-12-23 - modified 0002/FR-008, 0052/FR-003, 0074/FR-006, 0074/FR-007, and 0074/FR-009, and, in other capabilities, 0007/FR-007, 0012/FR-005, 0024/FR-005, and 0073/FR-001
- 0109-person-rename-at-once - 2026-12-25 - modified 0102/FR-006, 0102/FR-007, 0102/SC-002, and 0102/SC-009; corrected on 2026-12-27: the row of `when_free` under Line texts also names a command that is being typed and read back
- 0107-needs-you-documents - 2026-12-27 - modified 0074/FR-005; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0100-project-team-memory - 2026-12-27 - modified 0002/FR-008 and 0074/FR-005; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0101-memory-tab-checks - 2026-12-27 - modified 0002/FR-008; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
- split - 2026-12-13 - 0012/FR-001 to 0012/FR-005 and the rest of change 0012 moved to `specs/living/directive-delivery/SPEC.md` (capability `directive-delivery`)
