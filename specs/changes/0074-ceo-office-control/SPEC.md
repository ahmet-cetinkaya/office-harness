---
status: draft
shape: full
capability: agent-hierarchy
supersedes:
approved_by:
approved_at:
---

# 0074: CEO controls the office structure

## Intent

The person wants to set up and run the office through the CEO agent as well as through the window. Today a CEO agent can create leads and members under it, start, stop, and give tasks to its descendants, and change the name, command, folder, or project of an agent below it. It cannot read the list of projects and teams, create or rename a project or a team, move a team or an agent to another place, change a team's lead, or change its own command. The CEO therefore cannot build a team from nothing, and the person must switch to the window for each of these steps. This change lets a CEO, and in a smaller part a team lead, do them through the agent channel, under the same rules, holds, limits, and record as the person, and under a switch that the person controls.

## Context

- What an agent may do today is in [Agent API](../../../docs/agent-api.md) and in [Agent hierarchy and directives](../../agent-hierarchy/SPEC.md). Observed in the code on `main`: the agent connection answers only `agent.whoami`, `agent.subtree`, `agent.create`, `agent.start`, `agent.new_task`, `agent.stop`, `directive.send`, `report.send`, `secret.available`, `secret.get`, and the board, schedule, and `agent.update` families; every other type, `project.*`, `team.*`, `hierarchy.*`, `settings.*`, and `template.*` included, is refused with the reason "an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants" (`src/apps/office-harnessd/src/server/agent_call.rs:37-48` and `:69`).
- A create by an agent needs an existing team for a lead (`role.team_id is required for a lead`, `agent_call.rs:1138-1141`), so a CEO cannot raise a lead in a team that it cannot make. No agent creates a CEO (`agent_call.rs:1184`).
- `agent.update` changes name, command, folder, and project of a descendant only; the agent itself is no descendant of itself, so its own definition is refused (`src/apps/office-harnessd/src/server/agent_definitions.rs:91-94`), and an agent that holds a secret grant keeps command, folder, and project to the person (0037/FR-008).
- `agent.start` and `agent.new_task` open a new session of the target (`src/modules/agent/application/src/commands/start_agent/start_agent_handler.rs:41-47`). Continuing the last session (`agent.resume`, `agent.wake`, `session.continue`) is not in the agent list. A task directive with a task id reopens a task session (0052/FR-002).
- 0068 (in progress) widens the answer of `agent.whoami` to the agent's own facts and its direct members. It does not list projects or teams.
- 0073 (CEO office guide) teaches the CEO the requests of this change; it names only requests that the running office answers.
- This change modifies 0002/FR-008 and 0002/FR-009 by adding request types for agents. The plan finds their final text in the living spec.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| CEO, team lead, member, agent without a role, subtree, descendant, directive | As defined in 0002. |
| Project, team | As defined in 0040 (Organization view) and 0002. |
| Definition agent, own subtree | As defined in 0037: a CEO or team lead; its descendants. |
| Structure switch | The new office setting "Agents may change the office structure" (FR-006). |
| Structure change | A create, rename, move, or lead change of a project, a team, or an agent's place (FR-002 to FR-004). |
| Own definition change | A change by an agent of its own command or working folder (FR-005). |

## User stories

### US1: The CEO builds a team from nothing (Priority: P1)

**Why this priority:** It is the owner's goal: set up projects and teams through the CEO. It also needs the read of FR-001, so it is the smallest slice that delivers value.

**Independent test:** The person starts a CEO in an office with no project and asks "set up a project named Web with a team named Frontend and a lead named Ada". The window then shows the project, the team, and the lead Ada under the CEO.

1. Given a CEO and the structure switch on, When the CEO reads the structure, Then it gets every project and team with their ids, names, leads, and members' roles.
2. Given a CEO, When it creates a project, a team in it, and a lead in the team, Then each shows in the Organization view at once and each adds one action record entry with the CEO as actor.
3. Given a team lead, When it reads the structure, Then it gets only its own team and its project.
4. Given a member, When it asks to create a project, Then the request is refused and recorded.

### US2: The CEO reorganizes (Priority: P2)

**Why this priority:** After the first setup, teams change. It builds on US1.

**Independent test:** The person asks the CEO to rename a team, move it to another project, and move a member to another team of its subtree. The Organization view shows each change.

1. Given a team, When a CEO renames it or moves it to another project, Then the view shows the change and the rules of 0040 for names and places hold.
2. Given a member in the CEO's subtree, When a CEO or its team lead moves the member to another team or changes its lead within the subtree, Then the member's place changes under the rules of the person.
3. Given a request to move an agent that is not in the caller's subtree, Then it is refused and recorded.

### US3: The CEO changes its own CLI with the person's approval (Priority: P2)

**Why this priority:** The owner wants the CEO to configure its own harness, but an agent that picks its own program and folder can run anything, so the person must decide.

**Independent test:** The CEO asks to change its own command from `claude` to `claude --model opus`. A Needs you item shows the change. The person accepts. The CEO's next session starts with the new command.

1. Given a CEO that runs, When it asks to change its own command, Then nothing changes yet and the person gets a Needs you item that shows the old and the new command.
2. Given that item, When the person accepts, Then the change is kept, takes effect at the agent's next start, and is recorded with the CEO as requester and the person as approver.
3. Given that item, When the person declines or the item stays open, Then the command stays as it was.
4. Given an agent that holds a secret grant or an environment variable of the office additions, When it asks to change its own command or folder, Then the request is refused (0037/FR-008).

### US4: The CEO continues a descendant's earlier work (Priority: P3)

**Why this priority:** A CEO can start or stop a descendant today but can open only a new session or a task session. Picking up the last conversation is a smaller gain.

**Independent test:** A lead is stopped after a session. The CEO asks to continue it. The lead's terminal shows the continued session, or a new session with the reason.

1. Given a stopped descendant with an earlier session, When its CEO asks to continue it, Then the office continues the last session as the person's Resume does (0013/FR-003), or starts a new session and says why.
2. Given a descendant, When its CEO asks for its earlier sessions, Then it gets the list with the session times, the task names, and whether each can be reopened, and no terminal text.
3. Given an agent outside the CEO's subtree, Then the request is refused and recorded.

## Requirements

### ADDED

- **FR-001** (US1): WHILE the structure switch is on, THE SYSTEM SHALL answer a read of the structure from a CEO with every project, every team (its project and lead), and every agent's id, name, and role; from a team lead with its own team and project; and SHALL refuse the read from a member, an agent without a role, and a temp that is neither, and record the refusal.
- **FR-002** (US1): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO create a project and rename a project, create a team together with its lead in one change (so that a team never has no lead, 0002/FR-002), and rename a team, under the name and place rules that the person has (0040/FR-005, 0002/FR-002, 0002/FR-003).
- **FR-003** (US2): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO move a team to another project and change the lead of a team to an agent of its own subtree, under the rules that the person has.
- **FR-004** (US2): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO move an agent of its own subtree to another team and change a team's lead, and a team lead move a member of its own team only to a team that is also in the lead's subtree (none, while the lead leads one team), under the rules of 0040/FR-006; a request that changes a lead SHALL say whether the old lead stays as a member or leaves the team, and no request SHALL raise an agent to the CEO role or make an agent lead itself.
- **FR-005** (US3): WHEN a CEO or a team lead asks to change its own command or working folder, THE SYSTEM SHALL change nothing, put one Needs you item that shows the asking agent and the old and the new value in full with stored secret values replaced (0026/FR-012), and apply exactly the shown value, only when the person accepts it and only while the agent is stopped (0037/FR-003); WHEN the person accepts, THE SYSTEM SHALL check again every rule of 0037 (valid command and folder, the secret-holder rule, the hold) and refuse a failed check with its reason; a newer request of the same agent and field SHALL make the earlier item stale; an agent SHALL NOT accept, decline, or dismiss an item; and the notification of the change SHALL carry no command or folder value. IF the agent holds a secret grant or an environment variable of the office additions, THEN THE SYSTEM SHALL refuse the request and record it (0037/FR-008). The switch of 0037/FR-010 and the limit of FR-007 apply to the request.
- **FR-006** (US1): THE SYSTEM SHALL offer the office setting "Agents may change the office structure" in the Safety group of Settings, on by default, and WHILE it is off THE SYSTEM SHALL refuse every request of FR-001 to FR-005 and FR-009 from agents with the reason that the person switched it off, and record each refusal.
- **FR-007** (US1, US2): THE SYSTEM SHALL apply to each structure change by an agent the hold rules of 0007, a new limit "structure changes by one agent" (default 20 per 60 seconds), the action record with the agent as actor, and one notification for the person that names the agent and the change, with no Needs you item; and SHALL refuse and record a request that names an actor field.
- **FR-008** (US1, US2): IF an agent asks to delete or archive a project, a team, or an agent, to change any setting, or to create a CEO, THEN THE SYSTEM SHALL refuse the request with the reason that only the person does it, and record the refusal.
- **FR-009** (US4): WHILE the structure switch is on, WHEN a CEO or a team lead asks to continue the last session of a stopped descendant, THE SYSTEM SHALL continue it under the rules of 0013/FR-003 and 0018/FR-007, under the holds and limits of lifecycle requests, and WHEN it asks for the earlier sessions of a descendant, THE SYSTEM SHALL answer with the session times, task names, and whether each can be reopened, never with terminal text.
- **FR-010** (US1): THE SYSTEM SHALL show every structure change that an agent made in the Organization view and the Office view within 2 seconds, without a reload, as it shows a change of the person.

### PRESERVED

- **PB-1:** The agent connection keeps refusing `terminal.*`, `settings.*`, `template.*`, `agent.delete`, and the delete and archive requests of projects and teams (0002/FR-009), and an agent never reaches an agent outside its subtree.
- **PB-2:** The definition rules of 0037 stay as they are for the name, the command, the working folder, and the project of a descendant, including the secret-holder rule and the hold.
- **PB-3:** The board, schedule, directive, and report requests of agents keep their rules (0030, 0035, 0002/FR-008, 0015).
- **PB-4:** The person's own requests for the same changes keep their behavior; this change adds a route and does not change theirs.

## User experience

- **Flow:** The window gets no new screen for the agent route. The Safety group of Settings gets one switch with a line that says what it allows. A Needs you item for an own definition change shows the agent, the old and the new value, and the actions Accept and Decline (the pattern of 0008). Changes by an agent show in the views as changes of the person do, with the notification of FR-007.
- **States:**
  - Switch on, off (FR-006); an agent's refusal shows in its action record with the reason.
  - Needs you item open, accepted, declined, or stale because the agent was deleted or changed meanwhile (FR-005).
  - A refused request shows its reason to the agent in the answer and to the person in the record.
- **Accessibility:** the switch, the Needs you item, and its actions work with the keyboard alone, and every state shows as text (0001/FR-028).

## Key entities

- **Structure change:** the kind (create or rename project, create or rename team, move team, change team lead, move agent), the target, the old and new values, the asking agent, the time. It lives in the action record.
- **Own definition proposal:** the asking agent, the field (command or working folder), the old and new value, and its state (open, accepted, declined, stale). It lives as a Needs you item.

## Success criteria

- **SC-001:** In the independent test of US1, the window shows the project, the team, and the lead within 2 seconds of each request (3 of 3), and the record holds 3 entries with the CEO as actor.
- **SC-002:** For each of the 5 callers (a CEO, a team lead, a member, an agent without a role, a temp) the read of the structure answers only what FR-001 allows (5 of 5), and a lead's answer names 0 teams other than its own.
- **SC-003:** With the structure switch off, 11 of 11 requests (read, create project, rename project, create team, rename team, move team, change team lead, move agent, own definition change, continue, session list) are refused with the same reason and recorded.
- **SC-004:** An own definition change keeps nothing before the person accepts (0 of 3 attempts change the command before accept) and keeps the new value after accept of a stopped agent (3 of 3); when a second request replaces the first while the item is open, the first item cannot be accepted (1 of 1), and accept of a running agent is refused (1 of 1).
- **SC-005:** A delete, an archive, a setting change, and a CEO create by an agent are refused and recorded (4 of 4).
- **SC-006:** After 21 structure changes by one agent in 60 seconds, the 21st is refused with the limit's name (1 of 1).
- **SC-007:** A continue of a stopped descendant by its CEO gives the same result as the person's Resume in 3 of 3 cases (continued, new session with the reason, refused by hold).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A CEO creates a project whose name exists. | Invalid | Refused with the rule of the person; nothing is created (FR-002). |
| A CEO moves a team to a project that was deleted meanwhile. | Concurrent | Refused as not found (FR-003). |
| Two agents rename the same team. | Concurrent | The later change wins and both are recorded (FR-007). |
| An own definition proposal is open and the agent is archived, runs, or its command changed by the person. | Boundary | The item shows stale or waits for the agent to stop; it never applies a value other than the one shown (FR-005). |
| An agent asks for its own definition change twice. | Boundary | One open item per agent and field; the second request makes the first stale and shows its own value (FR-005). |
| The office is on hold or the agent is on hold. | Boundary | Refused with the hold's reason (FR-007). |
| A request moves an agent so that it would lead its own lead. | Invalid | Refused with the cycle rule of 0002 (FR-004). |
| A CEO asks to raise another CEO. | Unauthorized | Refused (FR-008). |
| A team lead asks to rename a project. | Unauthorized | Refused with the role reason (FR-002). |
| The continue of FR-009 names a running agent. | Invalid | Refused as already running. |

## Assumptions

- **A1:** The structure switch is on by default, as the switches of 0035 and 0037 are, because the owner wants the CEO to set up teams; an existing office therefore gives its CEOs these powers on upgrade. The person turns it off in the Safety group. This is an owner decision (Clarifications).
- **A2:** Only the person deletes or archives a project, a team, or an agent (FR-008). A CEO that wants a deletion reports it.
- **A3:** An own definition change needs the person for every change, because an agent that sets its own program and folder can run anything. A person who wants no approval step can change the command in the window.
- **A4:** The CLI of the CEO is its command line (0001/FR-012). Because 0037/FR-003 refuses a command change while the agent runs, the person accepts only after stopping the agent; the next start uses the new command.
- **A5:** Templates (0009) stay with the person; a CEO builds teams with FR-002 to FR-004.
- **A6:** FR-009 reuses the person's continue and its fallback rules; it adds no new session behavior.

## Out of scope

- Templates for agents (`template.*`) and their import and export by agents.
- Deleting or archiving anything by an agent, and settings changes by an agent.
- A CEO that creates another CEO.
- A team lead that creates a project or a team.
- Split: proposed 0074a (read and create structure, FR-001 to FR-004, FR-006 to FR-008, FR-010), 0074b (own definition change, FR-005, capability agent-definition), 0074c (continue and session list, FR-009, capability bulk-resume); the split is the owner's decision (Clarifications). The count of 10 requirements is at the limit, and the agent-hierarchy living spec would pass 30 requirements with the merge.

## Clarifications

- Deferred: owner decision on the split into 0074a, 0074b, and 0074c, and on the default-on structure switch for existing offices.
- Deferred: MODIFIED blocks with the full revised text of 0002/FR-008, 0002/FR-009, 0007/FR-007, 0007/FR-009, and the A3 table of 0007, which the new requests change; to be written when the owner settles the split, before approval.

The agent-hierarchy living spec 0040/PB-3 ("An agent cannot rename or move a project, a team, or an agent, or change a lead or a role") is modified by this change; the revised text is part of the Deferred block above.

## Deviations

None.
