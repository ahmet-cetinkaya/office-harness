# Agent hierarchy and directives

## Intent

Agents sit in a hierarchy of leads and members. A lead creates and directs other agents, and a directive reaches an agent as one safe input. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0002-agent-hierarchy](../changes/archive/0002-agent-hierarchy/SPEC.md)
- [0012-safe-directive-delivery](../changes/archive/0012-safe-directive-delivery/SPEC.md)
- [0052-task-sessions](../changes/archive/0052-task-sessions/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0002/FR-008 | 0014, 0015, 0026, 0030, 0035, 0037 | Change 0002, Requirements |
| 0002/FR-009 | 0007 | Change 0002, Requirements |
| 0002/FR-010 | 0012 | Change 0002, Requirements |
| 0002/FR-004, 0002/SC-002 | 0040 | Change 0002 |
| 0002/SC-005 | 0044 | Change 0002, Success criteria |
| 0012/FR-002 | 0024, 0052 | Change 0012, Requirements |
| 0012/FR-003 | 0025 | Change 0012, Requirements |
| 0012/FR-005 | 0025 | Change 0012, Requirements |

Changes of other capabilities that this file names:

- 0040: [Organization view](../organization-view/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)
- 0011: [Agent panel](../agent-panel/SPEC.md)
- 0014, 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0024: [Exact agent status from CLI hooks](../agent-status/SPEC.md)
- 0007: [Hold switch and agent action limits](../hold-and-limits/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0037: [Agent definition](../agent-definition/SPEC.md)
- 0019: [CLI sign-in check](../cli-sign-in-check/SPEC.md)

## Change 0002: Agent hierarchy

### Intent

With 12 or more agents, a flat set of terminals is hard to follow. This change organizes the agents of the office as a company: a CEO, teams with a team lead each, and members under the lead. A parent agent can create agents below it and send them directives, so that the CEO gives directives to team leads and a lead gives work to its members. This change covers R2 of `docs/PRD.md`.

### Requirements

- **0002/FR-001** (US1, US2): THE SYSTEM SHALL organize agents in a tree with the roles CEO, team lead, and member, where a team lead's parent is the CEO when a CEO exists and a member's parent is its team lead. A member has no child agents in the office.
- **0002/FR-002** (US1): THE SYSTEM SHALL let the user create a team with a name, an optional project, and one team lead.
- **0002/FR-003** (US1): THE SYSTEM SHALL let the user create an agent with a role only at a place in the tree that FR-001 allows, and SHALL name the allowed roles when it refuses another place.
- **0002/FR-004** (US1): THE SYSTEM SHALL show each agent in the tree of the desktop app's Organization view under its project and its team, with the lead first in its team, the CEO at the top, an agent without a team in the No team group of its project, and a temp under its parent (0040/FR-001), and SHALL name the parent of each agent in its row's accessible name and in its Details tab. (modified by 0040)
- **0002/FR-005** (US1): THE SYSTEM SHALL NOT limit the number of agents in an office to a fixed maximum.
- **0002/FR-006** (US1): WHEN the user deletes an agent that has descendants, THE SYSTEM SHALL show how many agents will stop and be deleted, and SHALL delete them only after the user confirms.
- **0002/FR-007** (US1): WHEN the user stops an agent that has descendants, THE SYSTEM SHALL offer to stop all of its descendants in the same action.
- **0002/FR-008** (US1, US2, US4): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office ([0030/FR-001](../task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../scheduled-directives/SPEC.md)), and change the definition of an agent of its own subtree ([0037/FR-008](../agent-definition/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037)
- **0002/FR-009** (US1, US2, US3): IF an agent asks for an action on an agent that is not its descendant, for a role or action that 0002/FR-008 does not allow, for an action while it, its target, or the office is on hold, or for an action beyond a rate limit, THEN THE SYSTEM SHALL refuse the action, tell the agent the reason in the answer to its request, and record the refusal. (modified by 0007)
- **0002/FR-010** (US2): WHEN a parent agent sends a directive, THE SYSTEM SHALL enter the directive text into the target agent's terminal as one unbroken input, at the time that 0012/FR-001 and 0012/FR-002 allow, followed by Enter when 0012/FR-003 allows it. (modified by 0012)
- **0002/FR-011** (US1, US2): THE SYSTEM SHALL add directives and refused actions to the action record and SHALL record a named agent as the actor of each action that an agent takes.

### Preserved behaviors

- **0002/PB-1:** An agent without a role keeps the behavior of 0001: the user creates, starts, attaches to, stops, and deletes it, and it shows outside the hierarchy.
- **0002/PB-2:** Each new task starts a new CLI session, also when a parent agent starts it (0001/FR-024).
- **0002/PB-3:** office-harness creates, changes, or deletes no file in an agent CLI's configuration, also when it lets agents call the office (0001/FR-021).
- **0002/PB-4:** Agents in the hierarchy keep running while no desktop app is open, and the teams and the tree stay across server and machine restarts (0001/FR-001, 0001/FR-004).
- **0002/PB-5:** Every desktop app action is available from the keyboard, including the actions that this change adds (0001/FR-028).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Agent (extends 0001) | One agent CLI that office-harness runs. | role (optional), parent agent (optional), team (optional) | Has at most one parent and belongs to at most one team. A member's team is its lead's team. |
| Team | A group of agents for one area or project. | name, project (optional) | Name is unique in the office. Has one team lead and zero or more members. |
| Directive | Text that a parent agent sends to a descendant. | sender agent, target agent, text, time | Recorded as an action record entry. |
| Action record entry (extends 0001) | One recorded action. | action now also `directive` and `refused`; actor can be a named agent | Belongs to the office and shows in the target agent's details; a refused directive also shows in the sender's details. |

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

## Change 0012: Safe directive delivery

### Intent

A parent agent's directive was typed into the target's terminal at once, with Enter, whenever the target ran. When the target's CLI showed a question for a person, the Enter or a letter of the text could answer it, and nobody saw it. This change puts each directive in a queue per target and types it only when the target waits for input, no person types or has unsent text there, no text the office typed without Enter waits there, and the screen shows no question that the office recognises. Enter follows only after the text, or the CLI's placeholder for it, shows at the input line. The sender learns whether its directive was submitted, waits, or was left unsubmitted, and a directive that cannot be typed in time is withdrawn and recorded. This change modifies 0002/FR-010 and amends 0011 (the task line shows the last submitted directive). What the screen checks cannot cover is under Residual risk in the change spec.

### Requirements

- **0012/FR-001** (US1): THE SYSTEM SHALL keep one queue of directives per target and SHALL type the directives of a queue one at a time, in the order it accepted them, each only after the previous one left the queue and the conditions of 0012/FR-002 hold again.
- **0012/FR-002** (US1): THE SYSTEM SHALL type a directive only WHILE the target waits for input, no person input reached the target's terminal in the last 30 seconds, no unsent person text waits at its input line, no pending office text (a startup prompt or an unsubmitted directive) waits in the target's current session, the bottom lines of the target's screen show no open question (a yes-or-no choice, a choice list with a selection mark, or a request for permission or approval), and, WHILE the target's session is exact (0024), no permission ask is open and no compaction runs (0024/FR-016); otherwise THE SYSTEM SHALL keep the directive in the queue. For a task directive that 0052/FR-002 delivers into a new task session, the startup prompt that the office typed at the start of that session is not pending office text, because 0052/FR-002 submits it with the task. (modified by 0024, 0052)
- **0012/FR-003** (US1): WHEN the system has typed a directive, THE SYSTEM SHALL press Enter only IF the end of the directive's text, or a new paste placeholder, appears at the input line of the target's screen within 2 seconds, and otherwise SHALL press no Enter, leave the typed text in the terminal, and record the directive as unsubmitted with the reason in the sender's and the target's action records; for a scheduled directive (0025), THE SYSTEM SHALL record it once, in the target's action record, with the schedule as the actor, and as an `unsubmitted` run result in the schedule's history. (modified by 0025)
- **0012/FR-004** (US2): WHEN the system accepts a directive, THE SYSTEM SHALL answer the sender that the directive was submitted, that it waits with its place in the target's queue, or that it was left unsubmitted; IF 20 directives already wait for the target, THEN THE SYSTEM SHALL refuse the directive, say that the target's queue is full, and record the refusal.
- **0012/FR-005** (US2): IF a waiting directive was not typed within 10 minutes, its target stopped running, the target is no longer the sender's descendant, a hold would now refuse the directive (0007/FR-002, 0007/FR-004, and for a scheduled directive 0025/FR-007), or the background server stops normally, THEN THE SYSTEM SHALL withdraw the directive without typing it and SHALL record the withdrawal with the directive text and the reason in the sender's and the target's action records; for a scheduled directive (0025), the condition that the target is no longer the sender's descendant does not apply, and THE SYSTEM SHALL record the withdrawal once, in the target's action record, with the schedule as the actor, and as a `withdrawn` run result in the schedule's history. (modified by 0025)

This change modified: 0002/FR-010. The final text is under the change that owns each id.

### Preserved behaviors

- **0012/PB-1:** The checks at sending stay as they are, with their refusals and records: the target must be a running descendant, the text must follow the directive rules (0002/FR-009, 0002/FR-011), and holds and rate limits apply (0007).
- **0012/PB-2:** An accepted directive is recorded once in the target's action record, with the sender as the actor (0002/FR-011). A directive that waits is accepted.
- **0012/PB-3:** The task line shows the text of the last directive that was submitted (0011/FR-002). A directive that waits, was withdrawn, or was left unsubmitted does not change it.
- **0012/PB-4:** The office writes nothing into a CLI's configuration (0001/FR-021). Both screen checks read only the screen copy that the office keeps.
- **0012/PB-5:** Person input reaches the terminal at once and unchanged (0001); the queue never holds it back.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Waiting directive | A directive the office accepted and has not typed yet. | sender, target, text, time accepted, place in the queue | Belongs to one target's queue until it is typed or withdrawn. Lives only while the background server runs; a normal stop withdraws it (0012/FR-005), and a crash drops it without a withdrawal entry. |

### Success criteria

- **0012/SC-001:** Of 50 directives sent to an agent whose screen shows a permission question, 0 characters are typed into its terminal while the question shows.
- **0012/SC-002:** Of 20 directives sent to an agent that shows an unrecognised question and does not echo input, 0 are followed by Enter.
- **0012/SC-003:** Of 20 directives sent while a person types into the target's terminal, 0 are typed earlier than 30 seconds after the person's last input.
- **0012/SC-004:** 10 directives sent in a row to one working agent are each typed exactly once, 100% in the order they were sent.
- **0012/SC-005:** 100% of withdrawn and unsubmitted directives have an entry with the text and the reason in the sender's and the target's action records.
- **0012/SC-006:** A directive sent to an agent that waits for input and echoes input, with no open question and no person input in the last 30 seconds, is submitted within 2 seconds of sending.
- **0012/SC-007:** Of 10 directives sent to an agent with pending office text, a pasted startup prompt or an unsubmitted directive, 0 are typed before a person input reaches that terminal.
- **0012/SC-008:** Of 10 directives sent while a person's half-typed line waits unsent, 0 are typed until the person sends or clears the line.

### Notes from Deviations

- **One delivery per target, not one write lock for all.** A delivery can wait up to 2 seconds for the input line, so the handler marks one delivery per target. Directives to other targets go on meanwhile, and writes and receipts of one target keep their order.
- **Readiness has three answers.** The handler needs only ready, busy, or gone, so the reasons a target is busy are not carried.
- **Input-line check by count.** The check counts how often the text's end, and a paste placeholder, show at the input line before and after typing, so a line that already held the same text elsewhere does not count.
- **Commits.** The hierarchy change and the server change do not build apart, so their code and tests are one commit, and the documents are another.
- **Gap found after ship (2026-11-23).** 0012/FR-002 is not met for an unnumbered choice list, such as the start question of `claude` in a new folder: the office typed the directive after the quiet period, without Enter (0012/FR-003 held). #127 closed it: the check now reads such a list as an open question.
- **A late sender in the full-queue race gives its rate slots back (0012/A6).** A6 says that a queue-full refusal takes no rate-limit slot and feeds no automatic hold. A directive that finds the queue full at the first check, which runs before the hold guard, never takes a slot. When two senders race for the last place, the later one has already passed the hold guard when the push finds the queue full. It gives its rate slots back then, so the refusal counts toward no limit, as the first check does. The refusal itself is not a rate-limit refusal.

## Change 0052: A new, named CLI session for each delegated task

### Intent

A lead's directive went into the session that its member's CLI already showed, so one CLI conversation mixed the history of many tasks. This change gives each delegated task its own new CLI session: before the office types the task, the member's CLI starts a new, empty session, and the session gets the name `<project> <task name> <task id>`. The office keeps which session belongs to which task, so the lead and the person can later reopen the task in that same session, with its history.

### Terms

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

### Requirements

A task directive carries a task name, a task id, or both. A plain directive keeps the behavior of 0002/FR-010 and 0012.

- **0052/FR-001** (US1): THE SYSTEM SHALL let a parent agent, within the rights of 0002/FR-008, send a directive as a task directive with a task name, a task id, or both, where a task name has 1 to 80 printable characters on one line, with no control or format characters (Unicode Cc and Cf) and no leading or trailing space, and a task id has 1 to 32 ASCII letters, digits, `.`, `_`, or `-`; WHEN the sender gives no task id, THE SYSTEM SHALL give the next free id of the form `T-<number>`; WHEN the sender gives the task id of an existing task and no task name, THE SYSTEM SHALL use that task's name; IF the sender gives no task name and a task id that names no task, THEN THE SYSTEM SHALL refuse the task directive, say that a new task needs a task name, and record the refusal; IF the task id exists with another task name, THEN THE SYSTEM SHALL refuse the task directive, say that the id names another task without naming it, and record the refusal; and THE SYSTEM SHALL answer the sender with the task id, as well as the delivery answer of 0012/FR-004.
- **0052/FR-002** (US1, US4): WHEN the system delivers a task directive whose task has no task session on the target, THE SYSTEM SHALL, in this order and each step only while the delivery conditions hold: open a new task session in the target's CLI that holds none of the target's earlier conversation, keep the task session (FR-004), name it (FR-003), and submit the agent's startup prompt followed by the task text as one input; THE SYSTEM SHALL type no other office input into the target between these steps, and SHALL count the 10 minutes of 0012/FR-005 until the task is submitted; and WHEN the target's run has had no input other than its unsubmitted startup prompt, continues no earlier session, holds no task session, and has a known CLI session id, THE SYSTEM SHALL use that run's session as the new task session, and, for any other run, SHALL start a new task run.
- **0052/FR-003** (US1, US3): THE SYSTEM SHALL form the session name from the target's project name, the task name, and the task id, separated by one space each, each character of the project name that FR-001 forbids in a task name replaced by a space and the spaces at its ends removed, the project left out when the agent has no project or the project name is then empty, and the task name shortened, never the project or the id, to the name limit of the target's CLI or to 100 characters, whichever is shorter; WHERE the target's CLI, at its installed version, is known to name a session, THE SYSTEM SHALL give the task session this name in the CLI, and SHALL never type a name command without the name; WHERE it is not, THE SYSTEM SHALL type no name command and keep the name in the office only.
- **0052/FR-004** (US2): THE SYSTEM SHALL keep, for each task session, the agent, the task id, the task name, the session name, whether the CLI shows the name, the CLI session id, whether the CLI can reopen it, the start time, the time of last use, and the last submitted text of the task, across restarts of the background server and of the machine; WHERE the target's CLI can reopen a session by id, THE SYSTEM SHALL know the CLI session id of each task session before it submits the task.
- **0052/FR-005** (US2): WHEN the system delivers a task directive whose task already has a task session on the target, THE SYSTEM SHALL type the text into that session: under the delivery conditions when it is the current task session, and otherwise after it reopens that session by its CLI session id under the delivery conditions; THE SYSTEM SHALL open no new session and change no name for it; IF the CLI cannot reopen it, THEN THE SYSTEM SHALL open a new task session for the task by FR-002, keep the earlier one listed as "cannot be reopened", and answer the sender that the earlier history could not be reopened.
- **0052/FR-006** (US4): IF no new session shows within 10 seconds after the system asked the target's CLI for one, THEN THE SYSTEM SHALL type neither the name nor the task text, SHALL record in the sender's and the target's action records whether the command reached the earlier session as input, as yes, no, or unknown when the office cannot tell, SHALL start a new run for the task once by 0001/FR-024 when the delivery conditions hold, and, IF that run fails to start, SHALL withdraw the task directive and record the withdrawal with the reason in both action records.
- **0052/FR-007** (US4): IF the target's CLI refuses the name, or does not show it within 10 seconds, THEN THE SYSTEM SHALL submit the task into the new task session, keep the session name in the office only, and record that the CLI does not show the name in the target's action record.
- **0052/FR-008** (US2): WHEN the person picks a task session in an agent's session list, THE SYSTEM SHALL reopen it at once by its CLI session id, as 0001/FR-025 continues a session; WHEN the system continues an agent's last session (0013/FR-003, 0018/FR-007), THE SYSTEM SHALL reopen the agent's current task session when it has one; and THE SYSTEM SHALL never reopen a session by its name.
- **0052/FR-009** (US2, US3): THE SYSTEM SHALL show, as text, the task id and the task name before the task line of an agent whose current task session belongs to a task; WHEN a task session is reopened, THE SYSTEM SHALL set the agent's task text to the last submitted text of that task; and THE SYSTEM SHALL show each task session in the agent's session list with its session name, task id, start time, time of last use, whether the CLI shows the name, and whether the CLI can reopen it.
- **0052/FR-010** (US1, US4): THE SYSTEM SHALL record in the target's action record, with the sender as the actor (the person for a reopen that the person picks), each new task session, each name given, each reopen, each new run of FR-006, each name kept in the office only, each withdrawal, and, at the first start after a server end without a normal stop, each task directive that the end cut off, with the task id; for a withdrawal and a cut-off task directive, THE SYSTEM SHALL also record it in the sender's action record.

This change modified: 0012/FR-002 (final text under Change 0012), 0019/PB-3 (see [CLI sign-in check](../cli-sign-in-check/SPEC.md)), and 0011/PB-2 (see [Agent panel](../agent-panel/SPEC.md)).

### User experience

- **Flow:** the lead sends a task directive. The lead's answer gives the task id and says submitted, waits (with the place in the queue), or left unsubmitted (0012/FR-004). A later withdrawal, new run, or cut-off shows in the lead's and the member's action records. The member's terminal shows the new session, then the name, then the startup prompt and the task. The member's row shows the task id and name before the task text.
- **Session list:** the agent's session list shows one line per task session: the session name, the task id, the start time, the time of last use, "name not in the CLI" when FR-003 or FR-007 kept the name in the office only, and "cannot be reopened" when the CLI cannot reopen it. The reopen action is not offered on a line that cannot be reopened.
- **States:** a task that waits (US1 scenario 4); a new task session (US1); a reopened session (US2); a name kept in the office only (US1 scenario 5, FR-007); a new run after a failed new session (FR-006); a withdrawal (FR-006, US4 scenario 6); a cut-off task directive after a crash (US4 scenario 7); a refused task directive (FR-001, Edge cases); an empty session list says that the agent has no sessions yet, as today.
- **No design link:** the change adds text to existing places (the task line, the session list, the action record). The plan adds a fixed design only if it adds a new control.
- **Accessibility:** every new text shows as text, never only as color or an icon (0001/FR-028). The session list and its reopen action work with the keyboard alone, and a screen reader reads the session name and the two states of FR-009.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Task | The work that task directives name. | task id, task name, time first sent | The task id is unique in the office. A task can have task sessions on more than one agent. |
| Task session | The CLI session that the office opened for one task on one agent. | session name, name in the CLI (yes or no), CLI session id, can be reopened (yes or no), start time, time of last use, last submitted text | Belongs to one agent and one task, and to one run. An agent has at most one task session for each task that can be reopened; earlier ones stay listed as "cannot be reopened" (FR-005). |
| Directive (extends 0002) | Text that a parent agent sends to a descendant. | adds: task (optional) | A task directive refers to one task. |
| Action record entry (extends 0002) | One recorded action. | adds the actions: task session opened, named, name kept in the office, reopened, new run, withdrawn, cut off; each with the task id | Shows in the target agent's details; a withdrawal and a cut-off also show in the sender's details. |

### Success criteria

- **SC-001:** Of 20 task directives sent to 4 members, one of each of `claude`, `codex`, `gemini`, and `opencode`, each after an earlier task, 20 of 20 tasks arrive as the first submitted input of a new session, after the startup prompt, with 0 person actions, and 0 arrive in the session of an earlier task.
- **SC-002:** For each CLI that is known to name a session, 10 of 10 task sessions show their session name in the CLI's own session list; for each other CLI, 10 of 10 show it in the office's session list with "name not in the CLI".
- **SC-003:** After a server restart, the person reopens 10 of 10 earlier task sessions of CLIs that can reopen a session, and each shows the history of its own task.
- **SC-004:** Of 10 task directives with a task id that already has a task session on the target, 10 of 10 go into that session, and 0 new sessions open.
- **SC-005:** Of 20 task directives sent while the target works, shows a question, or a person types, 0 characters of the new session command, the name, or the task text are typed before the delivery conditions hold.
- **SC-006:** Of 10 task directives to a CLI that ignores the new session command, 10 of 10 tasks arrive in a new run; of 10 to a CLI that refuses the name, 10 of 10 arrive in a new task session marked "name not in the CLI"; each has an action record entry with the task id and the reason, and 0 task texts arrive in an earlier session.
- **SC-007:** Of 20 task directives with task names that hold `/`, quotes, or text that looks like a CLI command, to each of the four CLIs, 0 session names reach the model as a prompt, and 0 commands other than the name command run.

### Edge cases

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

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0002-agent-hierarchy - 2026-11-23
- 0012-safe-directive-delivery - 2026-11-23
- 0037-edit-agent-definition - 2026-12-12
- 0052-task-sessions - 2026-12-13
- 0044-agent-archive - 2026-12-13 - modified 0002/SC-005; the change itself is folded into [Agent archive](../agent-archive/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
