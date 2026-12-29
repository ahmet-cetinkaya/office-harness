# Hold switch and agent action limits

## Intent

A hold switch stops agents from acting, and rate limits and action records keep a looping agent from running away. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0007-hold-and-limits](../../changes/archive/0007-hold-and-limits/SPEC.md)
- [0088-ceo-always-awake](../../changes/archive/0088-ceo-always-awake/SPEC.md), folded in as the modified row of the rate limit table only; its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Modified requirements:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0007/FR-006 | 0118 | Change 0007, Requirements |
| 0007/FR-007 | 0026, 0030, 0035, 0037, 0074, 0090, 0100, 0102, 0107 | Change 0007, Requirements |
| 0007/FR-009 | 0026, 0030, 0035, 0037, 0074, 0100 | Change 0007, Requirements |
| 0007/FR-010 | 0025 | Change 0007, Requirements |
| 0007/A3, row "Starts, stops, and new tasks by one agent" | 0088 | Rate limits, below |

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0088, 0118: [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0074, 0102: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003: [Agent panel](../agent-panel/SPEC.md)
- 0015: [Agent state and reports in the hierarchy](../agent-reports/SPEC.md)
- 0107: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0025: [Scheduled directives](../scheduled-directives/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0100: [Memory of projects and teams](../project-team-memory/SPEC.md)

## Change 0007: Hold switch and agent action limits

### Intent

With 0002, agents create agents, start and stop them, start new tasks, and send directives without the user. One agent that loops can flood a terminal with directives or churn agents faster than the user can read. This change gives the user one action that holds every agent-made action in the office, a hold for one agent and its descendants, and rate limits that refuse an agent's actions beyond a set pace. The terminals keep running through a hold. This change amends the approved 0002.

### Requirements

- **0007/FR-001** (US1): THE SYSTEM SHALL let the user hold and release the whole office with one action each from the desktop app.
- **0007/FR-002** (US1): WHILE the office is on hold, THE SYSTEM SHALL refuse every agent-made action with the reason that the office is on hold.
- **0007/FR-003** (US2): THE SYSTEM SHALL let the user hold and release one agent from the desktop app.
- **0007/FR-004** (US2): WHILE an agent is on hold, THE SYSTEM SHALL refuse every agent-made action taken by that agent or one of its descendants, and every agent-made action whose target is that agent or one of its descendants, with the reason that the agent is on hold.
- **0007/FR-005** (US1, US2): WHILE the office or an agent is on hold, THE SYSTEM SHALL keep every agent's terminal and CLI running, deliver the user's typing, and carry out the user's own actions from the desktop app as without a hold.
- **0007/FR-006** (US1, US2): THE SYSTEM SHALL keep the office hold and every agent hold across server and machine restarts until the user releases it or, for a hold that the office set on a CEO, starts that CEO (0118/FR-001). (modified by 0118)
- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, the row added by 0035, the row added by 0074, and the row added by 0100, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept comment, each kept attachment, and each copy of an attachment that an agent gets from a card (0090), each kept schedule change by an agent, each kept definition change of an agent by an agent (0037), and each kept structure change by an agent, each kept rename of a session by an agent (0102), each kept change of CLI settings by an agent, each request for a confirmed action (0074), and each memory write (0100) as one action, except one that 0107/FR-002 refuses, and a read of the board, of a card, of schedules, of the structure, or of the memory as none. (modified by 0026, 0030, 0035, 0037, 0074, 0090, 0100, 0102, 0107)
- **0007/FR-008** (US3): WHEN an agent is refused by a rate limit for the third time within 60 seconds, THE SYSTEM SHALL put that agent on hold and notify the user once, naming the agent.
- **0007/FR-009** (US3): THE SYSTEM SHALL let the user change each rate limit in the office settings, the limit of reads of secrets by one agent (`limit_secret_reads_per_agent`) and the limit of board changes by one agent (`limit_board_changes_per_agent`), the limit of schedule changes by one agent (`limit_schedule_changes_per_agent`), the limit of structure changes by one agent (`limit_structure_changes_per_agent`, 1 to 100), the limit of memory writes by one agent (1 to 100), and the cap of agent-made schedules per agent (`limit_schedules_per_agent`, 1 to 50) included, and SHALL apply a changed value to the next agent-made action, the limit of creates by one agent included, which also counts each kept definition change of an agent by an agent (0037). (modified by 0026, 0030, 0035, 0037, 0074, 0100)
- **0007/FR-010** (US1, US2, US3): THE SYSTEM SHALL add every hold, release, and refusal of this change to the action record, with the user as the actor of a hold or release that the user takes, the office as the actor of an automatic hold, the refused agent as the actor of a refusal of an agent-made action, and the schedule (its name and its id) as the actor of a refusal of a schedule run (0025/FR-007). A refused directive of an agent appears in the action record of the sender and in the action record of the target; a refused run of a schedule appears once, in the action record of its target. (modified by 0025)
- **0007/FR-011** (US1, US2): THE SYSTEM SHALL show in the desktop app, as text, whether the office is on hold and which agents are on hold.

This change modified: 0003/FR-006, 0002/FR-009. The final text is under the change that owns each id. [Change 0026](../agent-secrets/SPEC.md), change 0030, change 0035, change 0037, and change 0074 later modified 0007/FR-007 and 0007/FR-009; the text above is final.

### Preserved behaviors

- **0007/PB-1:** The user's own actions from the desktop app (create, start, stop, delete, new task, typing into a terminal) are never held or rate-limited (0002 A1; 0001/FR-017 as modified by 0003).
- **0007/PB-2:** A hold refuses new agent-made actions only; it stops no running CLI and closes no terminal. Stopping a CLI stays the existing stop action (0001, 0002/FR-007).
- **0007/PB-3:** office-harness creates, changes, or deletes no file in an agent CLI's configuration (0001/FR-021).
- **0007/PB-4:** Every desktop app action is available from the keyboard, including the hold and release actions (0001/FR-028).
- **0007/PB-5:** The tree rules of 0002 stay as they are: three levels, directives down only, a member creates no office agents (0002/FR-001, 0002/FR-008).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Office hold | Whether the office holds agent-made actions. | on or off, since when, who set it | One per office; stored. |
| Agent hold | Whether one agent and its subtree are held. | on or off, since when, who set it (user or office), the reason | At most one per agent; stored with the agent; removed with the agent. |
| Rate limit setting | One limit of Assumption A3. | kind, value, default | One per kind in the office settings. |
| Action record entry (extends 0002) | One recorded action. | actions now also `hold`, `release`; actor can be the office for an automatic hold | Belongs to the office. |

### Success criteria

- **0007/SC-001:** In a test where one agent asks to send 100 directives within 10 seconds, at most 10 directives reach terminals, and 100% of the refused requests show in the action record with the agent as actor and a reason: the limit for the refusals before the automatic hold, and the hold for the refusals after it.
- **0007/SC-002:** After the user presses the office hold action, 100% of agent-made actions are refused, measured from the first request after the action, while 100% of the user's typed keys still reach the terminals.
- **0007/SC-003:** After a server restart with the office on hold, 0 agent-made actions succeed until the user releases the hold.
- **0007/SC-004:** A looping agent that hits a limit 3 times within 60 seconds causes exactly 1 notification to the user and is on hold after the third refusal.
- **0007/SC-005:** The user holds the office from the keyboard in 1 key press from any panel view, a focused terminal included (A9, as changed by Deviations, D9 = b). The first approved text said "whose keyboard focus is outside a terminal".

### Notes from Deviations

- **Correction (2026-12-08): the action record does not say who made a schedule.** 0007/FR-010 said that the actor of a refused schedule run carries the note that the person made it. The desktop action entry shows the schedule by its name and the first 8 characters of its id and has no field for the maker (see the same correction under 0025/FR-012 in `specs/living/scheduled-directives/SPEC.md`).
- **Hold shortcut from a terminal (D9 = b, owner-decided 2026-11-19).** This changes A9 and SC-005. `Ctrl+Shift+H` is one of the app shortcuts that a focused terminal lets out (0003's MODIFIED 0001/FR-017 gets the office hold shortcut beside the focus, agent, and switcher shortcuts). The user holds or releases the office in 1 key press from any panel view, a focused terminal included. The CLI no longer gets `Ctrl+Shift+H`.

### Rate limits (assumption A3 of 0007)

The rate limits and their defaults, each counted over a rolling 60 seconds:

| Limit | Default | Reason |
|---|---|---|
| Directives sent by one agent | 10 | A lead that briefs 8 members in one burst fits; a loop does not. |
| Directives sent to one target agent | 3 | One terminal is one input stream; more is flooding. |
| Agents created by one agent | 5 | A lead that creates a 5-member team fits. |
| Starts, stops, new tasks, sleeps, and wakes by one agent (sleeps and wakes added by 0088) | 10 | One restart round of a 5-member team fits twice, and a CEO that puts 5 idle members to sleep and wakes them fits. |
| Reports sent by one agent (added by 0015) | 5 | An agent reports each step of a short task, and a loop stops. |
| Reads of secrets by one agent (added by 0026) | 20 | An agent reads each secret once per task, and a loop stops. |
| Board changes by one agent (added by 0030) | 20 | A lead that sets up the cards of a 5-member plan fits, and a loop stops. |
| Schedule changes by one agent (added by 0035) | 10 | A lead that sets up the nightly, weekly, and hourly checks of its team fits, and a loop stops. |
| Structure changes by one agent (added by 0074) | 20 | A CEO that sets up 3 projects with their teams, leads, and members fits, and a loop stops. |
| Memory writes by one agent (added by 0100) | 20 | An agent that writes down what one task taught it fits, and a loop stops. |

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0007-hold-and-limits - 2026-11-23
- 0037-edit-agent-definition - 2026-12-12
- 0074-ceo-office-control - 2026-12-18
- 0088-ceo-always-awake - 2026-12-21 - modified the rate limit row "Starts, stops, and new tasks by one agent" of 0007/A3 (sleeps and wakes added); its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- 0102-session-rename - 2026-12-23 - modified 0007/FR-007; the change itself is folded into [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0107-needs-you-documents - 2026-12-27 - modified 0007/FR-007; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
- 0100-project-team-memory - 2026-12-27 - modified 0007/FR-007 and 0007/FR-009 (one row added to the rate limits); its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0118-start-ends-office-hold - 2026-12-29 - modified 0007/FR-006; its own requirements are in [CEO keep-awake](../ceo-keep-awake/SPEC.md)
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
