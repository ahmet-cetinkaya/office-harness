---
status: draft
shape: full
capability: agent-hierarchy
supersedes:
approved_by:
approved_at:
---

# 0074: CEO runs the whole organization

## Intent

The person wants to set up and run the whole organization through the CEO agent as well as through the window: projects, teams, team leads, members, their names and places, and the CLI settings of every agent. Today a CEO agent can create leads and members under it, start, stop, and give tasks to its descendants, and change the name, command, folder, or project of an agent below it. It cannot read the list of projects and teams, create or rename a project or a team, move a team or an agent to another place, change a team's lead, or change its own command. The CEO therefore cannot build a team from nothing, and the person must switch to the window for each of these steps. This change lets a CEO, and in a smaller part a team lead, do all of them through the agent channel, under the same rules, holds, limits, and record as the person, and under a switch that the person controls. The CEO acts on its own for everything except the actions that destroy or give away something that cannot be taken back: a delete, an archive, and a grant of a secret. For those the CEO asks, and the person confirms each one.

## Context

- What an agent may do today is in [Agent API](../../../docs/agent-api.md) and in [Agent hierarchy and directives](../../agent-hierarchy/SPEC.md). Observed in the code on `main`: the agent connection answers only `agent.whoami`, `agent.subtree`, `agent.create`, `agent.start`, `agent.new_task`, `agent.stop`, `directive.send`, `report.send`, `secret.available`, `secret.get`, and the board, schedule, and `agent.update` families; every other type, `project.*`, `team.*`, `hierarchy.*`, `settings.*`, and `template.*` included, is refused with the reason "an agent may only create, start, stop, give new tasks to, send directives to, and read the state of its own descendants" (`src/apps/office-harnessd/src/server/agent_call.rs:37-48` and `:69`).
- A create by an agent needs an existing team for a lead (`role.team_id is required for a lead`, `agent_call.rs:1138-1141`), so a CEO cannot raise a lead in a team that it cannot make. No agent creates a CEO (`agent_call.rs:1184`).
- `agent.update` changes name, command, folder, and project of a descendant only; the agent itself is no descendant of itself, so its own definition is refused (`src/apps/office-harnessd/src/server/agent_definitions.rs:91-94`), and an agent that holds a secret grant keeps command, folder, and project to the person (0037/FR-008).
- `agent.start` and `agent.new_task` open a new session of the target (`src/modules/agent/application/src/commands/start_agent/start_agent_handler.rs:41-47`). Continuing the last session (`agent.resume`, `agent.wake`, `session.continue`) is not in the agent list. A task directive with a task id reopens a task session (0052/FR-002).
- The person's own delete and archive each ask for a confirmation today (0044/FR-001, 0040/FR-003), and only the person grants a secret (0026/FR-005, 0026/FR-007). This change keeps the person as the one who decides these three actions and moves the decision to a Needs you item when an agent asks.
- 0068 (in progress) widens the answer of `agent.whoami` to the agent's own facts and its direct members. It does not list projects or teams.
- 0073 (CEO office guide) teaches the CEO the requests of this change; its default guide names only requests that the running office answers, and the owner asked that it cover all of the tools below.
- This change modifies 0002/FR-008, 0002/FR-009, 0007/FR-007, 0007/FR-009, the rate limit table of 0007, 0026/FR-005, 0026/FR-007, 0037/FR-003, 0037/FR-008, 0040/PB-3, and the Needs you term of 0008, because agents gain request types, a new limit, and a kind of Needs you item; the MODIFIED block holds their full revised text.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| CEO, team lead, member, agent without a role, subtree, descendant, directive | As defined in 0002. |
| Project, team | As defined in 0040 (Organization view) and 0002. |
| Definition agent, own subtree | As defined in 0037: a CEO or team lead; its descendants. |
| Structure switch | The new office setting "Agents may change the office structure" (FR-006). |
| Structure change | A create, rename, move, or lead change of a project, a team, or an agent's place (FR-002, FR-003). |
| CLI settings | The command, working folder, and project of an agent (0037/FR-002), and its name. |
| Confirmed action | A delete or an archive of a project, a team, or an agent, or a grant of a secret to an agent, that an agent asks for and the person confirms (FR-005). |
| Confirmation item | The Needs you item that holds one confirmed action while it waits for the person (FR-005). |

## User stories

### US1: The CEO builds a team from nothing (Priority: P1)

**Why this priority:** It is the owner's goal: set up projects and teams through the CEO. It also needs the read of FR-001, so it is the smallest slice that delivers value.

**Independent test:** The person starts a CEO in an office with no project and asks "set up a project named Web with a team named Frontend, a lead named Ada, and two members". The window then shows the project, the team, the lead Ada under the CEO, and the two members under Ada.

1. Given a CEO and the structure switch on, When the CEO reads the structure, Then it gets every project and team with their ids, names, leads, and members' roles.
2. Given a CEO, When it creates a project, a team in it, a lead in the team, and members under the lead, Then each shows in the Organization view at once and each adds one action record entry with the CEO as actor.
3. Given a team lead, When it reads the structure, Then it gets only its own team and its project.
4. Given a member, When it asks to create a project, Then the request is refused and recorded.

### US2: The CEO reorganizes and configures (Priority: P2)

**Why this priority:** After the first setup, teams and agents change. It builds on US1.

**Independent test:** The person asks the CEO to rename a team, move it to another project, move a member to another team of its subtree, and set the command of a lead to `codex`. The Organization view shows each change, and the lead starts with `codex` at its next start.

1. Given a team, When a CEO renames it or moves it to another project, Then the view shows the change and the rules of 0040 for names and places hold.
2. Given a member in the CEO's subtree, When a CEO or its team lead moves the member to another team or changes its lead within the subtree, Then the member's place changes under the rules of the person.
3. Given a stopped agent in the CEO's subtree, When the CEO changes its name, command, working folder, or project, Then the change is kept with no approval and the agent uses it from its next start.
4. Given a CEO that runs, When it asks to change its own command or working folder, Then the change is kept as pending and applies when the CEO has stopped, before its next start.
5. Given a request to move or configure an agent that is not in the caller's subtree, Then it is refused and recorded.

### US3: The person confirms what cannot be taken back (Priority: P2)

**Why this priority:** The owner wants the CEO to run the organization alone, but a delete, an archive, and a grant of a secret destroy or give away something that cannot be restored by another request, so the person decides each one.

**Independent test:** The CEO asks to archive a team lead named Ada. A Needs you item names the CEO, the archive, Ada, and the agents below Ada that the archive also ends. The person accepts. Ada and those agents are archived as the person's own archive does.

1. Given a CEO, When it asks to delete or archive a project, a team, or an agent, or to grant a secret to an agent of its own subtree, Then nothing changes and the person gets one Needs you item that names the action and its targets, also when the person confirmed an earlier request of the same agent.
2. Given that item, When the person accepts, Then the shown action runs as the person's own confirmed action and is recorded with the CEO as requester and the person as approver.
3. Given that item, When the person declines or the item stays open, Then nothing changes.
4. Given a CEO, When it asks to revoke a grant, Then the revoke is made at once with no item.

### US4: The CEO continues a descendant's earlier work (Priority: P3)

**Why this priority:** A CEO can start or stop a descendant today but can open only a new session or a task session. Picking up the last conversation is a smaller gain.

**Independent test:** A lead is stopped after a session. The CEO asks to continue it. The lead's terminal shows the continued session, or a new session with the reason.

1. Given a stopped descendant with an earlier session, When its CEO asks to continue it, Then the office continues the last session as the person's Resume does (0013/FR-003), or starts a new session and says why.
2. Given a descendant, When its CEO asks for its earlier sessions, Then it gets the list with the session times, the task names, and whether each can be reopened, and no terminal text.
3. Given an agent outside the CEO's subtree, Then the request is refused and recorded.

## Requirements

### ADDED

- **FR-001** (US1, US2): WHILE the structure switch is on, THE SYSTEM SHALL answer a read of the structure from a CEO with every project, every team (its project and lead), and every agent's id, name, role, status, command, working folder, and project, with stored secret values replaced (0026/FR-012) and no environment value; from a team lead with its own team, its project, and the same fields of the agents of its own subtree; and SHALL refuse the read from a member, an agent without a role, and a temp that is neither, and record the refusal.
- **FR-002** (US1): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO create a project, rename a project, create a team together with its lead in one change (so that a team never has no lead, 0002/FR-002), rename a team, and create team leads and members of its own subtree at the places that 0002/FR-003 allows, and let a team lead create and rename members of its own team, each under the name, place, and CLI settings rules that the person has (0040/FR-005, 0002/FR-002, 0002/FR-003, 0037/FR-004).
- **FR-003** (US2): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO move a team to another project, change the lead of a team to an agent of its own subtree, and move an agent of its own subtree to another team, and a team lead move a member of its own team only to a team that is also in the lead's subtree (none, while the lead leads one team), under the rules of 0040/FR-006; a request that changes a lead SHALL say whether the old lead stays as a member or leaves the team, and no request SHALL raise an agent to the CEO role or make an agent lead itself.
- **FR-004** (US2): WHILE the structure switch and the agent switch of 0037/FR-010 are on, THE SYSTEM SHALL let a CEO or a team lead change the CLI settings of an agent of its own subtree and its own command and working folder, under 0037/FR-002 to 0037/FR-007 and 0037/FR-009, with no approval of the person; WHEN the asking agent asks to change its own command or working folder while it is not stopped, THE SYSTEM SHALL keep the change as pending, show it as text in the agent's Settings tab with a way for the person to cancel it, apply it once the agent is not running and before its next start, and let a newer request of the same field replace it; and IF the target is a secret holder (0037/FR-008), THEN THE SYSTEM SHALL refuse a change of its command, working folder, or project, whoever asks.
- **FR-005** (US3): WHEN a CEO asks to delete or archive a project, a team, or an agent, or to grant a secret to an agent, and a team lead asks the same for an agent of its own subtree, THE SYSTEM SHALL change nothing and put one confirmation item in Needs you that shows the asking agent, the action, each target by name, and every agent that the action also ends or removes (as the person's own confirmation shows it, 0044/FR-001), and, for a grant, the secret name and never its value; THE SYSTEM SHALL run exactly the shown action as the person's confirmed action only when the person accepts that item, and SHALL check again every rule of the person's action when the person accepts (the target exists, the agent switch and holds, 0044, 0026/FR-005) and refuse a failed check with its reason; every request SHALL need its own acceptance each time, so that no earlier acceptance, no setting, and no "always allow" lets a later request pass; a newer request for the same action and target SHALL make the earlier item stale; an agent SHALL NOT accept, decline, or dismiss an item; the notification of the item SHALL carry no secret value; and a revoke of a grant by an agent of its own subtree SHALL need no item.
- **FR-006** (US1): THE SYSTEM SHALL offer the office setting "Agents may change the office structure" in the Safety group of Settings, on by default, and WHILE it is off THE SYSTEM SHALL refuse every request of FR-001 to FR-005 and FR-009 from agents with the reason that the person switched it off, and record each refusal.
- **FR-007** (US1, US2, US3): THE SYSTEM SHALL apply to each structure change, each change of CLI settings, and each request for a confirmed action by an agent the hold rules of 0007, a new limit "structure changes by one agent" (default 20 per 60 seconds), the action record with the agent as actor, and one notification for the person that names the agent and the change, with no command value; with a Needs you item only for a confirmed action (FR-005); and SHALL refuse and record a request that names an actor field.
- **FR-008** (US1, US2): IF an agent asks to change any setting, to create a CEO, to hold or release the office or another agent, to accept, decline, or dismiss a confirmation item, to delete or archive anything without the item of FR-005, or to read or change a secret value, THEN THE SYSTEM SHALL refuse the request with the reason that only the person does it, and record the refusal.
- **FR-009** (US4): WHILE the structure switch is on, WHEN a CEO or a team lead asks to continue the last session of a stopped descendant, THE SYSTEM SHALL continue it under the rules of 0013/FR-003 and 0018/FR-007, under the holds and limits of lifecycle requests, and WHEN it asks for the earlier sessions of a descendant, THE SYSTEM SHALL answer with the session times, task names, and whether each can be reopened, never with terminal text.
- **FR-010** (US1, US2): THE SYSTEM SHALL show every structure change and every change of CLI settings that an agent made in the Organization view and the Office view within 2 seconds, without a reload, as it shows a change of the person.

### MODIFIED

- **0002/FR-008** (US1, US2, US4): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office ([0030/FR-001](../task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../agent-definition/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO all of it, a team lead its own team and project), continue the last session of a stopped descendant and read its earlier sessions, change its own command or working folder (0074/FR-004), ask the person to confirm a delete, an archive, or a grant of a secret (0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team and move a member of its own team to another team of its subtree) under 0074/FR-002 to 0074/FR-003. (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074)
- **0002/FR-009** (US1, US2, US3): IF an agent asks for an action on an agent that is not its descendant, for a role or action that 0002/FR-008 does not allow, for an action of 0074 while the structure switch is off, for an action while it, its target, or the office is on hold, or for an action beyond a rate limit, THEN THE SYSTEM SHALL refuse the action, tell the agent the reason in the answer to its request, and record the refusal. (modified by 0007, 0074)
- **0007/FR-007** (US3): IF an agent's agent-made action would exceed one of the rate limits in the table under Assumption A3, with the row added by 0015, the row added by 0026, the row added by 0030, the row added by 0035, and the row added by 0074, THEN THE SYSTEM SHALL refuse the action with a reason that names the limit and its value, counting each kept board change by an agent, each kept schedule change by an agent, each kept definition change of an agent by an agent (0037), and each kept structure change by an agent, each kept change of CLI settings by an agent, and each request for a confirmed action (0074) as one action, and a read of the board, of schedules, or of the structure as none. (modified by 0026, 0030, 0035, 0037, 0074)
- **0007/FR-009** (US3): THE SYSTEM SHALL let the user change each rate limit in the office settings, the limit of reads of secrets by one agent (`limit_secret_reads_per_agent`) and the limit of board changes by one agent (`limit_board_changes_per_agent`), the limit of schedule changes by one agent (`limit_schedule_changes_per_agent`), the limit of structure changes by one agent (`limit_structure_changes_per_agent`, 1 to 100), and the cap of agent-made schedules per agent (`limit_schedules_per_agent`, 1 to 50) included, and SHALL apply a changed value to the next agent-made action, the limit of creates by one agent included, which also counts each kept definition change of an agent by an agent (0037). (modified by 0026, 0030, 0035, 0037, 0074)
- **0007/A3, table of rate limits, new row (no ID):** `| Structure changes by one agent (added by 0074) | 20 | A CEO that sets up 3 projects with their teams, leads, and members fits, and a loop stops. |`
- **0026/FR-005** (US1, US2): THE SYSTEM SHALL let the person grant a secret to an agent and revoke the grant, SHALL give a grant to no agent until the person does, SHALL NOT pass a grant to an agent's parent, children, or later agents, and SHALL let an agent read only the secrets it holds a grant for; WHILE the structure switch of 0074 is on, a CEO or a team lead MAY ask for a grant to an agent of its own subtree, and the grant SHALL be made only when the person accepts the confirmation item of 0074/FR-005, and MAY revoke a grant of an agent of its own subtree. (modified by 0074)
- **0026/FR-007** (US2, US4): IF an agent reads a secret that does not exist, was deleted, or was never granted to it, THEN THE SYSTEM SHALL answer `not_found` with one text that is the same in all three cases, so that an agent learns nothing about a secret it may not read. A user client cannot call the read request, and an agent cannot save, replace, or delete a secret, or grant a secret without the confirmation item of 0074/FR-005; both are refused as any request outside the caller's allowlist (0002). (modified by 0074)
- **0037/FR-003** (US1): WHILE an agent is `starting`, `working`, `waiting for input`, or `asleep`, THE SYSTEM SHALL show its command, working folder, and project as values that cannot change, with the reason as text, and SHALL refuse a change of them with the same reason, except for the pending change of an agent's own command or working folder that 0074/FR-004 keeps; WHEN an agent enters one of these statuses while the person has unsaved changes in these fields, THE SYSTEM SHALL lock the fields and show the person's unsaved values beside them until the person discards them. (modified by 0074)
- **0037/FR-008** (US4): WHILE the agent switch is on, THE SYSTEM SHALL let a definition agent change, on its own connection, the definition of an agent in its own subtree and its own command and working folder under FR-002 to FR-007 and FR-009 and 0074/FR-004, and SHALL replace each secret value in the name and the command that the agent sends as 0026/FR-012 does before it stores or sends them; WHEN such a change is kept, SHALL record it with the agent as actor (0001/FR-011) and add one notification for the person that names the agent, the target, and the changed fields, with no command value and no Needs you item; IF an agent asks to change the command, the working folder, or the project of a secret holder, THEN THE SYSTEM SHALL refuse the whole request with a reason that names the fields and does not say whether a grant or an environment variable makes the target a secret holder, as a failing field of the answer, record the refusal (0002/FR-009), and change nothing, and a change of the name alone stays allowed; and IF an agent whose role is member or that has no role asks, or the target is not the asking agent or in the asking agent's own subtree, or the agent switch is off, or the asking agent, the target, or the office is on hold, or the request is beyond the rate limit of agent creates by one agent (0007), THEN THE SYSTEM SHALL refuse the request, tell the agent the reason, record the refusal (0002/FR-009), and change nothing. (modified by 0074)
- **0040/PB-3:** An agent cannot rename or move a project, a team, or an agent, or change a lead or a role, except through the requests of 0074. Every other request of this kind from inside a session is refused, the agent learns the reason, and the refusal is recorded (0002/FR-008, 0002/FR-009). Two exceptions: WHILE the agent switch of 0037 (`agents_edit_definitions`) is on, an agent may rename an agent in its own subtree, as 0037/FR-008 allows as part of a definition change; and WHILE the structure switch of 0074 is on, a CEO may rename projects and teams, move teams, change the lead of a team, and move agents of its own subtree, and a team lead may move a member of its own team, as 0074/FR-002 and 0074/FR-003 allow, with no change of an agent's role to CEO. Every other part of this boundary stays. (modified by 0074)
- **0008, Terms, row "Needs you" (no ID):** `| Needs you | The list in the panel that this change adds. It holds at most one item per agent that waits for the person, and, by 0074, one confirmation item for each open request of an agent for a delete, an archive, or a grant of a secret. |`

### PRESERVED

- **PB-1:** The agent connection keeps refusing `terminal.*`, `settings.*`, and `template.*`, and a delete or an archive of a project, a team, or an agent without a confirmation item (0002/FR-009), and an agent never reaches an agent outside its subtree.
- **PB-2:** The definition rules of 0037 stay as they are for the name, the command, the working folder, and the project of an agent, including the secret-holder rule and the hold.
- **PB-3:** The board, schedule, directive, and report requests of agents keep their rules (0030, 0035, 0002/FR-008, 0015).
- **PB-4:** The person's own requests for the same changes keep their behavior, including their own confirmation of a delete and an archive; this change adds a route and does not change theirs. A confirmed action that the person accepts from a confirmation item runs with the same checks and the same results as the person's own.
- **PB-5:** No secret value is ever shown, read back, or sent to an agent that holds no grant for it (0026/FR-004, 0026/FR-007).

## User experience

- **Flow:** The window gets no new screen for the agent route. The Safety group of Settings gets one switch with a line that says what it allows. A confirmation item shows the agent, the action, the targets, and the actions Accept and Decline (the pattern of 0008). A pending command or folder of an agent shows in its Settings tab as text with "Cancel change". Changes by an agent show in the views as changes of the person do, with the notification of FR-007.
- **States:**
  - Switch on, off (FR-006); an agent's refusal shows in its action record with the reason.
  - Confirmation item open, accepted, declined, or stale because the target was deleted or changed meanwhile, or a newer request replaced it (FR-005).
  - Own change pending, applied, or cancelled (FR-004).
  - A refused request shows its reason to the agent in the answer and to the person in the record.
- **Accessibility:** the switch, the confirmation item, its actions, and "Cancel change" work with the keyboard alone, and every state shows as text (0001/FR-028).

## Key entities

- **Structure change:** the kind (create or rename project, create or rename team, create agent, move team, change team lead, move agent, change of CLI settings), the target, the old and new values, the asking agent, the time. It lives in the action record.
- **Confirmed action request:** the asking agent, the action (delete, archive, grant), the targets, and its state (open, accepted, declined, stale). It lives as a Needs you item.
- **Pending own change:** the agent, the field (command or working folder), the new value, and its state (pending, applied, cancelled). It lives in the agent's definition.

## Success criteria

- **SC-001:** In the independent test of US1, the window shows the project, the team, the lead, and the 2 members within 2 seconds of each request (5 of 5), and the record holds 5 entries with the CEO as actor.
- **SC-002:** For each of the 5 callers (a CEO, a team lead, a member, an agent without a role, a temp) the read of the structure answers only what FR-001 allows (5 of 5), and a lead's answer names 0 teams other than its own.
- **SC-003:** With the structure switch off, 14 of 14 requests (read, create project, rename project, create team, rename team, move team, change team lead, move agent, change of CLI settings of a descendant, change of its own command, continue, session list, archive request, grant request) are refused with the same reason and recorded.
- **SC-004:** A confirmed action changes nothing before the person accepts (0 of 3 kinds, delete, archive, and grant, change anything before accept) and runs exactly the shown action after accept (3 of 3); when a second request replaces the first while the item is open, the first item cannot be accepted (1 of 1), a request that follows an accepted one changes nothing until it is accepted itself (3 of 3), and an agent's accept of an item is refused and recorded (1 of 1).
- **SC-005:** A change of the CLI settings of a stopped descendant by a CEO is kept with no item (3 of 3: command, working folder, project), a change of the CEO's own command while it runs is pending and not used until it stops (1 of 1) and used at the next start (1 of 1), and a change of the command of a secret holder is refused (1 of 1).
- **SC-006:** After 21 structure changes by one agent in 60 seconds, the 21st is refused with the limit's name (1 of 1).
- **SC-007:** A continue of a stopped descendant by its CEO gives the same result as the person's Resume in 3 of 3 cases (continued, new session with the reason, refused by hold).
- **SC-008:** A setting change, a CEO create, a hold, and a read of a secret value by an agent are refused and recorded (4 of 4).
- **SC-009:** 0 of 5 notifications and items of FR-005 and FR-007 hold a secret value or a command value.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A CEO creates a project whose name exists. | Invalid | Refused with the rule of the person; nothing is created (FR-002). |
| A CEO moves a team to a project that was deleted meanwhile. | Concurrent | Refused as not found (FR-003). |
| Two agents rename the same team. | Concurrent | The later change wins and both are recorded (FR-007). |
| A confirmation item is open and its target is deleted, archived, or changed by the person. | Boundary | The item shows stale; it never applies an action other than the one shown (FR-005). |
| An agent asks for the same delete twice. | Boundary | One open item per action and target; the second request makes the first stale and shows its own (FR-005). |
| A CEO asks to archive itself or an agent outside its subtree. | Unauthorized | Refused with the role or subtree reason; no item (FR-005, FR-008). |
| A pending own command is open and the person changes the command in the window. | Concurrent | The person's value stands and the pending change is dropped with a note in the record (FR-004). |
| The office is on hold or the agent is on hold. | Boundary | Refused with the hold's reason (FR-007). |
| A request moves an agent so that it would lead its own lead. | Invalid | Refused with the cycle rule of 0002 (FR-003). |
| A CEO asks to raise another CEO. | Unauthorized | Refused (FR-008). |
| A team lead asks to rename a project. | Unauthorized | Refused with the role reason (FR-002). |
| The continue of FR-009 names a running agent. | Invalid | Refused as already running. |
| The person accepts a grant item and the secret was deleted meanwhile. | Concurrent | Refused as not found and the item shows stale (FR-005). |

## Assumptions

- **A1:** The structure switch is on by default, as the switches of 0035 and 0037 are, because the owner wants the CEO to set up teams; an existing office therefore gives its CEOs these powers on upgrade. The person turns it off in the Safety group. This is an owner decision (Clarifications).
- **A2:** Only a delete, an archive, and a grant of a secret need the person each time, with no standing approval and no switch that removes the step (owner decision, 2026-12-17: only truly destructive or irreversible actions wait for the person). Everything else of FR-001 to FR-004 the CEO does on its own, under the rules and limits of the person.
- **A3:** An own change of command or working folder needs no approval. This replaces the earlier rule of this draft that asked the person each time (owner decision, 2026-12-17, widened; the owner may overturn). The secret-holder rule of 0037/FR-008 stays, because it protects the secrets that the person granted.
- **A4:** The CLI of the CEO is its command line (0001/FR-012). Because 0037/FR-003 refuses a command change while the agent runs, an own change while it runs is pending and applies after the stop (FR-004).
- **A5:** Templates (0009) stay with the person; a CEO builds teams with FR-002 and FR-003.
- **A6:** FR-009 reuses the person's continue and its fallback rules; it adds no new session behavior.
- **A7:** A confirmation item is one item per request, so the "one item per agent" rule of 0008 does not apply to it (MODIFIED, 0008 Terms). It is ordered with the other items of Needs you by how long it has waited.
- **A8:** The acceptance of a confirmation item stands in for the confirmation dialog of the person's own action; the person is not asked a second time.

## Out of scope

- Templates for agents (`template.*`) and their import and export by agents.
- A delete or an archive by an agent without the person's confirmation, and settings changes by an agent.
- A CEO that creates another CEO.
- A team lead that creates a project or a team.
- Split: proposed 0074a (read and create structure, FR-001 to FR-003, FR-006 to FR-008, FR-010), 0074b (CLI settings and confirmed actions, FR-004, FR-005), 0074c (continue and session list, FR-009); kept as one, because the spec has 10 requirements, which is the limit of the size rule and not past it, and the three parts share one switch (FR-006), one limit (FR-007), and one record. The agent-hierarchy living spec is near 30 requirements: the ship step proposes its own split then.

## Clarifications

- Q: Does the structure switch default to on for existing offices? Answer: yes, as the switches of 0035 and 0037 do; the person turns it off in the Safety group (FR-006, A1). Decided on the owner's behalf, owner may overturn.
- Q: What may the CEO do on its own? Answer: the whole organization: projects, teams, team leads, members, moves, renames, and the CLI settings of agents, through the same checks as the window (FR-001 to FR-004). Only a delete, an archive, and a grant of a secret wait for the person's confirmation (FR-005). Owner decision, 2026-12-17.
- Q: May an agent change its own command or folder? Answer: yes, with no approval; while it runs the change is pending until it stops (FR-004, A3). Owner decision, 2026-12-17 (replaces the earlier approval rule); the owner may overturn.
- Q: Is 0074 split into 0074a, 0074b, and 0074c? Answer: no, it stays one spec at 10 requirements (Out of scope). Decided on the owner's behalf, owner may overturn.
- Q: Do the revised entries of 0002, 0007, 0008, 0026, 0037, and 0040 need text before approval? Answer: written in the MODIFIED block above; the plan merges them at ship.

## Deviations

None.
