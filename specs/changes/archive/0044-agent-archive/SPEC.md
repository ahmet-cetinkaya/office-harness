---
status: shipped
shape: full
capability: agent-archive
supersedes: 0001/FR-012, 0040/FR-001, 0040/FR-007, 0002/SC-005
approved_by: ahmet-cetinkaya
approved_at: 2026-12-11
---

# 0044: Archive an agent instead of deleting it

## Intent

Today a delete of an agent stops it and removes it for good: its row, its sessions, its office additions, its secret grants, its holds, its Needs you items, and the schedules that target it go, and only the action record and the files on disk stay. A person who deletes the wrong agent, or who wants an agent back next month, has to build it again and loses its sessions and grants. This change makes the normal remove an archive: the agent stops and leaves the active organization, but the office keeps everything it has, and the person can see it and restore it later. A permanent delete stays, as a second step from the archive only.

## Context

- This change extends the capability `server-and-terminal` ([living spec](../../../living/server-and-terminal/SPEC.md)), which owns create, start, stop, and delete of an agent (0001/FR-012). It also modifies 0002/SC-005 of [Agent hierarchy and directives](../../../living/agent-hierarchy/SPEC.md), and 0040/FR-001 and 0040/FR-007 of the [Organization view](../0040-organization-screen/SPEC.md). 0002/FR-006 keeps its text: it now applies to the permanent delete of FR-007.
- This change builds on 0040 (the Organization view). 0040 is not shipped yet. This change ships after it, and its ship step waits for 0040 (spec contract, Requirement IDs). If 0040 changes before it ships, this spec follows its final text.
- What a delete does today, in short (all of it stays true for the permanent delete of FR-007):
  - The office stops the agent if it runs, with the grace of a normal stop. A stop that fails keeps the agent.
  - A delete of an agent with agents below it asks with their count and deletes the deepest first, the agent itself last (0002/FR-006). A plain delete with agents below it, or with a count that changed, is refused.
  - The office removes the agent, its office additions, its sessions, and their processes; removes its holds, its Needs you items, and its secret grants (0026/FR-009); switches off the schedules that target it (0025/FR-010); and clears the board links to it. Board cards stay.
  - The delete asks whether to keep or remove own worktrees (0010/FR-005, 0010/FR-006). The agent's working folder and other files on disk stay.
  - The action record keeps its entries (0001/FR-011). Every window shows the change.
  - A temp that ends is removed as a delete does (0020/FR-006). An agent cannot delete an agent from inside its session.
- No part of today's delete was found that removes the team of a deleted lead; the plan checks what happens to that team. With this change a lead reaches the permanent delete only through the archive, together with its team (FR-003, FR-007).
- MODIFIED 0040/FR-008: the Delete key asks the archive question on an active agent row, the permanent delete question on an archived agent row, as MODIFIED 0040/FR-007 offers them, and the End temp question on a temp row.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term                                                                    | Meaning                                                                                                                                                         |
| ----------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Agent, status, project, CLI, desktop app, action record, session        | As defined in 0001.                                                                                                                                             |
| Role, team, CEO, team lead, member, agent without a role, descendant    | As defined in 0002.                                                                                                                                             |
| Hold                                                                    | As defined in 0007.                                                                                                                                             |
| Needs you, item                                                         | As defined in 0008.                                                                                                                                             |
| Temp, finished temp entry                                               | As defined in 0020.                                                                                                                                             |
| Secret grant                                                            | As defined in 0026.                                                                                                                                             |
| Organization view, tree, row, group row, row action menu, selected item | As defined in 0040.                                                                                                                                             |
| Active agent                                                            | An agent that is not archived. Every agent today is active.                                                                                                     |
| Archive (verb)                                                          | The person's action that makes an agent archived (FR-001). It replaces the delete of today in every place where the person deletes an agent that is not a temp. |
| Archived agent                                                          | An agent that the office keeps but does not run, count, or show in the active organization (FR-002).                                                            |
| Archive set                                                             | The agents that one archive action archived together: the agent the person picked and its descendants that are not temps.                                       |
| Last place                                                              | The parent, role, and team that an agent had when it was archived.                                                                                              |
| Archived team                                                           | A team whose lead was archived (FR-003). It keeps its name, project, lead, and members.                                                                         |
| Restore                                                                 | The person's action that makes an archived agent active again (FR-006).                                                                                         |
| Delete permanently                                                      | The delete of today, offered only for an archived agent (FR-007).                                                                                               |
| Archived group                                                          | The group row at the end of the tree that holds the archived agents (FR-005).                                                                                   |

## User stories

### US1: Remove an agent without losing it (Priority: P1)

The person removes an agent that they do not need now. The agent stops and leaves the organization, but its sessions, files, memory, action record, and secret grants stay.

**Why this priority:** this is the change the owner asked for. Without it, a remove still loses the agent's sessions and grants.

**Independent test:** a running member with 2 sessions, 1 secret grant, an own worktree, and 12 action record entries is archived. It stops, it leaves its team row and every count, and after a server restart it still has its 2 sessions, its grant, its worktree with its changes, and its 12 action record entries plus one archive entry.

**Scenarios:**

1. Given a running agent without a role, When the person picks Archive in its row action menu and confirms, Then the agent stops with the grace of a normal stop, leaves the tree, the counts, the Office view, the Needs you view, and the status bar within 2 seconds, and shows in the Archived group.
2. Given a team lead with 4 members, When the person picks Archive, Then the question says that the lead and the 4 members are archived, 5 in all, and that the team goes to the archive with them; When the person confirms, Then all 5 stop and leave the tree with the team row.
3. Given an agent with an own worktree, When the person archives it, Then the office asks nothing about the worktree, and the worktree, its branch, and its changes stay.
4. Given the question is open, When the person cancels, Then no agent stops and nothing changes.
5. Given a lead with 2 members and one stop fails, When the person confirms the archive, Then no agent of the set is archived, the lead, the members, and the team stay active, and the window names the agent whose stop failed. A temp that the archive had already stopped stays ended: an ended temp is not brought back.
6. Given the agent has a Needs you item and a waiting directive, When it is archived, Then the item leaves the Needs you view and the directive is withdrawn and recorded (0012/FR-005).
7. Given a member that has a running temp, When the person archives the member, Then the question names the temp as ended, the temp ends as a stop with an ancestor ends it (0020/FR-005), and only the member goes to the archive.
8. Given a lead is on hold, When the person archives it and later restores it, Then the hold is still on after the restore.

### US2: Find and restore an archived agent (Priority: P1)

The person finds an archived agent, reads what it did, and brings it back to its last place. It comes back stopped, with its sessions, so the person can continue its last session.

**Why this priority:** an archive that the person cannot undo is a delete with extra steps.

**Independent test:** the person finds an archived member by search, opens it, reads its action record and the last output of its terminal, restores it, and continues its last session. The member shows in its team under its lead, and the CLI continues the same session.

**Scenarios:**

1. Given 3 archived agents, When the person shows the Organization view, Then the Archived group shows last in the tree, collapsed, with the number 3 as text, and the counts of the project and team rows and the status filter do not count them.
2. Given a search text that an archived agent's name holds, When the person types it, Then the Archived group expands and shows that agent.
3. Given an archived agent row, When the person opens it, Then the agent region shows its Details tab with the action record, its sessions, its last place, and the time it was archived, and its Terminal tab shows its last stored output without input; and Start, Wake, Stop, and the Continue action of a session do not show.
4. Given an archived member whose lead and team are active, When the person picks Restore, Then the member shows under its lead in its team, stopped, within 2 seconds, and keeps its sessions, grants, worktree, and action record.
5. Given an archived lead whose team was archived with 4 members, When the person picks Restore, Then the question says that the lead, the team, and the 4 members are restored, 5 agents in all; When the person confirms, Then the team row and its 5 agents show at their last place, all stopped.
6. Given an archived member whose lead was restored alone, deleted, or archived in another set, When the person restores it, Then it shows as an agent without a role in the No team group of its own project, and the window says why.
7. Given an archived CEO and an active CEO, When the person picks Restore, Then the office refuses with the reason that the office has a CEO, and nothing changes.

### US3: Delete an agent for good (Priority: P2)

The person deletes an archived agent permanently when they are sure. The delete of today runs, with its questions.

**Why this priority:** the person must still be able to remove an agent and its data for good, but this is rare, and US1 and US2 work without it.

**Independent test:** the person deletes an archived agent with an own worktree permanently. The office asks the worktree question of 0010/FR-005, then removes the agent, its sessions, and its secret grants; the action record keeps its entries; and the agent no longer shows in the Archived group.

**Scenarios:**

1. Given an active agent, When the person opens its row action menu or its Details tab, Then Archive shows and Delete permanently does not.
2. Given an archived agent, When the person picks Delete permanently, Then the question names the agent, says that its sessions, office additions, and secret grants go and that this cannot be undone, and asks the worktree question of 0010/FR-005 where it applies.
3. Given an archived lead with its archived team and 4 members, When the person deletes the lead permanently and confirms the count of 5, Then the 5 agents and the team are removed, and the action record keeps their entries.
4. Given a temp, When the person opens its row action menu, Then End temp shows and Archive does not (PB-2).

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person archives an active agent that is not a temp and confirms, THE SYSTEM SHALL archive the agent and every active descendant of it that is not a temp as one archive set, and SHALL end each temp below it as a stop with an ancestor ends a temp (0020/FR-005, 0020/FR-006). Before the archive, THE SYSTEM SHALL ask one question that names the agent, the number of agents archived with it and the total, the temps that end, the team that goes to the archive with a lead (FR-003), and that the archived agents keep their sessions and files and can be restored; and SHALL ask no worktree question. From the confirm to the end of the archive, THE SYSTEM SHALL refuse every agent-made action by or on an agent of the set; SHALL stop each running agent of the set with the grace of a normal stop and wake no asleep one; and SHALL archive the whole set as one change only after every stop succeeded. IF a stop fails, or the agents of the set differ from those that the question named, THEN THE SYSTEM SHALL archive no agent, name each agent whose stop failed, and ask again with the current agents for a changed set. THE SYSTEM SHALL record one archive entry in the action record of each agent of the set with the person as actor. Each agent of the set that has no hold of its own and that a hold of an ancestor covers (0007/FR-004) SHALL keep a hold of its own, named in its archive entry, with the actor and the reason of the nearest hold that covered it and the added reason that it was kept on an archive, as 0040/A-15 does for a change of place.
- **FR-002** (US1): WHILE an agent is archived, THE SYSTEM SHALL keep its name, CLI command, working folder, own project, last place, office additions, sessions, stored terminal output, task text, action record, own worktrees and branches, secret grants, board links, and hold, and its files on disk, across server and machine restarts; SHALL NOT start, wake, continue, or type into it, by any actor or schedule; and SHALL NOT show or count it in the tree outside the Archived group, the status filter, the Organization row of the navigation region, the Office view, the lead choice of Change lead and Make lead (0040/FR-006), the Needs you view, the status bar, the list of agents on hold (0007/FR-011), the agent shortcuts, the switcher, or the bulk resume of 0013. WHEN an agent is archived, THE SYSTEM SHALL remove its Needs you items; withdraw and record each directive and report that waits in its queue, or that it sent and that waits in another queue (0012/FR-005, 0015/FR-005); and switch off each agent schedule that targets it, each new-temp schedule whose parent it is (0034/FR-006), and each schedule that it made (0035), with the off reason that the agent is archived. IF the person saves or switches on a schedule whose target or parent is archived, THEN THE SYSTEM SHALL refuse it with that reason.
- **FR-003** (US1, US2): WHEN the person archives a team lead, THE SYSTEM SHALL make its team an archived team with its project, its lead, and its members, and SHALL NOT show the team in the tree, the Office view, a Move to choice, or a team choice of a form. WHEN an archived team's lead is restored, THE SYSTEM SHALL make the team active again at its project with the members restored with the lead. A member restored without its lead leaves the archived team. THE SYSTEM SHALL keep the name of an archived team and of an archived agent taken for the name rules of 0040/FR-005.
- **FR-004** (US1, US2): IF a request reaches the office in the name of an archived agent, a secret read included, THEN THE SYSTEM SHALL refuse it with the reason that the agent is archived and record the refusal, where a secret read answers as 0026/FR-007 does. IF an agent asks from inside its session for an action on an archived agent or an archived team, or for the state of one, THEN THE SYSTEM SHALL refuse it, tell the agent the reason that the agent or team is archived WHERE 0002/FR-008 would allow the action on an active one and the reason of 0002/FR-009 otherwise, and record the refusal; and THE SYSTEM SHALL NOT list archived agents or archived teams in an answer to an agent. THE SYSTEM SHALL NOT let an agent archive, restore, or delete permanently.
- **FR-005** (US2): WHILE at least one archived agent is in the project choice, THE SYSTEM SHALL show the Archived group as 0040/FR-001 places it, collapsed in a new window, with the number of archived agents of the project choice as text, and under it one agent row per archived agent, sorted by name without regard to case, each with its name, "archived" as its status, its last place and own project as text, and the date it was archived; SHALL match the search of 0040/FR-002 against archived agents too and expand the group while a search shows a match in it; SHALL hide the group while the status filter is Running or Needs you; and WHEN the person opens an archived agent, SHALL show the agent region with the Details tab (action record, sessions without Continue, last place, archive time and actor) and the Terminal tab with the last stored output and no input. The row action menu and the Details tab of an archived agent SHALL offer Open, Restore, and Delete permanently, and no other agent action.
- **FR-006** (US2): WHEN the person restores an archived agent and confirms a question that names the agents of its archive set that are still archived and below it, and its archived team, THE SYSTEM SHALL make them active again, stopped, each at its last place WHERE that place is valid under 0002/FR-001, and otherwise as an agent without a role in the No team group of its own project with the reason shown. A lead's last place is valid while its team is archived with it, and the lead takes the active CEO as its parent, or none while no CEO is active; a member's last place is valid while its lead is active and leads its team. THE SYSTEM SHALL keep every item of FR-002, the hold included; SHALL NOT switch on a schedule that the archive switched off; and SHALL record one restore entry in the action record of each restored agent with the person as actor. IF the agent is a CEO and an active CEO exists, THEN THE SYSTEM SHALL refuse with that reason and change nothing; and IF the agents or the team that the question named changed, THEN THE SYSTEM SHALL change nothing and ask again with the current ones.
- **FR-007** (US3): WHEN the person deletes an archived agent permanently and confirms, THE SYSTEM SHALL do what a delete does before this change for that agent and for every archived agent of its archive set below it, with the count question of 0002/FR-006 and the worktree questions of 0010/FR-005 and 0010/FR-006; SHALL remove its archived team with it; and SHALL keep the action record entries and the finished temp entries. THE SYSTEM SHALL offer Delete permanently only for an archived agent. IF the person asks to delete a project that an archived agent or an archived team uses, THEN THE SYSTEM SHALL refuse as 0040/FR-007 does and name each archived one as archived.

### MODIFIED

- **0001/FR-012** (US1, US2, US3): THE SYSTEM SHALL let the user create an agent with a name, a CLI command, a working folder, and an optional project, and start, stop, and archive it from the desktop app, and restore and delete permanently an archived agent (0044).
- **0040/FR-001** (US1, US2): WHILE the Organization view shows, THE SYSTEM SHALL show the active agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group WHILE it holds rows, then the Archived group last WHILE it holds rows (0044/FR-005); under a project row (or the No project group), its teams in the floor order of 0032 (the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item, without archived agents. The tree SHALL show each change of these values within 2 seconds. (modified by 0044)
- **0040/FR-007** (US1, US2, US3): THE SYSTEM SHALL open each row action menu on a secondary click on its row, from a menu sign on the row that is for the pointer only, adds no tab stop, and is not an accessible control inside the tree item, and from the keys of FR-008; SHALL offer in a project row's menu New team, New agent, From template, Rename, and Delete project; in a team row's menu New member, From template, Rename, Move to, Change lead, and Delete team; in an active agent row's menu (the CEO row included, which also offers New team) Open, Rename, Move to, Make lead, and Change lead where FR-006 allows them, Start WHILE the agent is not running and not asleep, Wake WHILE it is asleep, Stop (End temp for a temp) WHILE it is running, with the question of 0002/FR-007 for an agent with agents below it, and Archive with the question of 0044/FR-001 for an agent that is not a temp, each with the confirmations that it has today; and in an archived agent row's menu Open, Restore, and Delete permanently with the count of 0002/FR-006 and the worktree question of 0010/FR-005 (0044/FR-005, 0044/FR-007). WHEN the person deletes a team and confirms a question that names the number of agents that lose their team, THE SYSTEM SHALL delete only the team, keep every agent with its status, show its lead and members as agents without a role in the No team group of their own project, each temp under its parent, and apply the new tree at once, with the holds, as FR-006 says for a change of place. IF the agents that an archive, a permanent delete, or a stop with descendants would affect differ from those that its question named, THEN THE SYSTEM SHALL change nothing and ask again with the current agents. IF the person deletes a project that an agent or a team uses, archived ones included, THEN THE SYSTEM SHALL refuse, name the agents and the teams that use it with each archived one marked as archived, and change nothing. (modified by 0044)
- **0040/FR-008** (US1, US2): THE SYSTEM SHALL expose the tree as one tree with one tab stop, each row as a tree item with its level (its true depth), its position and set size, its expanded state where it has rows below it, and its selected state; SHALL give each agent row an accessible name with its name, role, status, the notes and the hold mark of FR-001, "needs you" with the latest event, its parent's name, and its project when it differs from its place, and each project and team row an accessible name with its kind, name, and counts; SHALL move keyboard focus with Up and Down to the previous and next shown row, Right to expand a collapsed row or else to its first row below, Left to collapse an expanded row or else to its parent row, Escape to collapse an expanded row (as the Team view does today), Home and End to the first and last shown row, and typing to the next row whose name starts with the typed text; SHALL act on Enter and Space as FR-003 and 0031/FR-004 say, on F2 with rename, on Delete with the archive question of FR-007 on an active agent row, the permanent delete question of 0044/FR-007 on an archived agent row, the End temp question on a temp row, and the delete question on a team or project row, and on Shift+F10 and the Menu key with the row action menu; SHALL make every row action also available in the detail region or the agent region; SHALL expose the status filter as a group of toggle buttons with their pressed state; SHALL keep keyboard focus on a row that stays in the tree, also at a new place; WHEN the focused row leaves the tree for any reason (a delete, the filter or the search, a stop, a dismissed item, a change in another window, or an ended temp), SHALL move focus to the next shown row, else the previous shown row, else the parent row, else the heading of the Organization view, and announce that the row left; and SHALL announce each status change once in the live region of the window, whatever views have a view tab.

### REMOVED

None.

### PRESERVED

- **PB-1:** The permanent delete removes what a delete removes today, secret grants included (0026/FR-009), and keeps the action record (0001/FR-011). 0002/FR-006, 0010/FR-005, 0010/FR-006, and 0020/PB-4 keep their text and apply to it.
- **PB-2:** A temp is never archived. A temp that ends, also by the stop of an archive, is removed as today and adds its finished temp entry (0020/FR-005, 0020/FR-006). Its row action menu offers End temp as 0040/FR-007 says.
- **PB-3:** Stop, sleep, and wake of an active agent work as before (0001, 0018). A stopped agent is not archived and keeps its place, its counts, and its row.
- **PB-4:** The person's own actions work while a hold applies (0007/FR-005). A hold of an ancestor does not block an archive or a restore. A restore to a place under the hold of an ancestor is allowed, as 0040/A-15 allows, because it starts no agent and only adds a limit.
- **PB-5:** The team delete of 0040/FR-007 deletes only the team and keeps every agent, as 0040 says. It does not archive.
- **PB-6:** No office data leaves the user's machine (0001/FR-005). Archived data stays readable only by the OS user who owns the office (0001/FR-009).

## User experience

**Flow:**

1. The person picks Archive in an agent row's menu, on its Details tab, or with the Delete key on its row.
2. The question names the agents and the team that go to the archive. The person confirms.
3. The agents stop and leave the tree. The Archived group shows its new number.
4. Later, the person expands the Archived group or searches by name, opens an archived agent, and reads its record and last output.
5. The person picks Restore and confirms. The agents show at their last place, stopped. Or the person picks Delete permanently and answers the questions of today.

**Design:** none. The plan adds a fixed design for the Archived group and the archived agent region before it builds the visuals.

**Visible states:**

| State                                         | What the person sees                                                                                            | Covered by                    |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------- | ----------------------------- |
| Archive question                              | The agent, the count below it, the total, the team that goes with a lead, and that everything can be restored.  | FR-001, US1 scenario 2        |
| Archive refused                               | The reason (a failed stop, or a changed set with the new question).                                             | FR-001, US1 scenario 5        |
| No archived agent                             | No Archived group.                                                                                              | FR-005                        |
| Archived group                                | The group row last in the tree with its number as text, collapsed until opened or until a search matches in it. | FR-005, US2 scenarios 1 and 2 |
| Archived agent open                           | Details and Terminal tabs, read only, with Restore and Delete permanently.                                      | FR-005, US2 scenario 3        |
| Restore question and result                   | The agents and team that come back; the reason for each agent that comes back without its last place.           | FR-006, US2 scenarios 5 and 6 |
| Restore refused                               | The reason, for example that the office has a CEO.                                                              | FR-006, US2 scenario 7        |
| Permanent delete questions                    | The count, the worktree question, and that it cannot be undone.                                                 | FR-007, US3 scenario 2        |
| Loading, server not reachable, not authorized | The states of 0001. An action sent before shows its failure, and nothing changes.                               | Edge cases                    |

**Accessibility:**

- The Archived group is a group row of 0040: a tree item with its level, its expanded state, and an accessible name with "Archived" and its number. Its agent rows have the accessible name of 0040/FR-008 with "archived" as the status.
- Archive, Restore, and Delete permanently are reachable with the keyboard alone, from the row action menu and the Details tab (0040/FR-008).
- When an archive or a permanent delete takes the focused row out of the active tree, focus moves as 0040/FR-008 says, and the window announces that the agent was archived or deleted.
- The status "archived" is text, never color alone.

## Key entities

| Entity                             | Represents                                   | Key attributes                                                                          | Identity and relationships                                                                                                 |
| ---------------------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Agent (extends 0001, 0002)         | One agent CLI that the office runs or keeps. | archived or active; when archived: archive time, archive actor, last place, archive set | Same identity across archive and restore. An archived agent has no active child; its last place may name an active parent. |
| Team (extends 0002)                | A group with one lead.                       | archived or active                                                                      | Archived with its lead (FR-003). Its name stays taken.                                                                     |
| Archive set                        | The agents one archive action archived.      | the agent the person picked, the agents below it, the time                              | Restore and Delete permanently act on the members of a set that are still archived (FR-006, FR-007).                       |
| Action record entry (extends 0001) | One recorded action.                         | kinds archive and restore, with the person as actor                                     | Kept by a permanent delete.                                                                                                |

## Success criteria

### ADDED

- **SC-001:** In 10 of 10 archives of a running agent with sessions, a secret grant, an own worktree with changes, and board links, followed by a server restart and a restore, the agent comes back stopped with the same sessions, grant, worktree changes, board links, and action record entries plus one archive and one restore entry; and its last session continues with the Continue action.
- **SC-002:** Archiving a team lead with N members archives exactly N + 1 agents and the team after the person confirms, and 0 when the person cancels; and a restore of that lead brings back exactly N + 1 agents and the team at their last places.
- **SC-003:** With 30 active and 20 archived agents, the counts of the status filter, of each project and team row, of the Office view, and of the status bar equal the number of active agents in 20 of 20 samples; and an agent shortcut never opens an archived agent.
- **SC-004:** In 10 of 10 tries, an agent that asks from inside its session to start, direct, or read an archived agent that it may act on gets a refusal with the reason that the agent is archived, and the refusal is in the action record; a list that the agent asks for omits the archived agent; and a request in the name of an archived agent, a secret read included, is refused and recorded.
- **SC-005:** Each of the 9 rows of the visible states table shows as the table says, and the person runs Archive, Restore, and Delete permanently with the keyboard alone with 0 pointer actions.
- **SC-006:** An automated accessibility scan finds 0 serious or critical violations in the Organization view with the Archived group expanded, with an archived agent open, and with the archive, restore, and permanent delete questions open.

### MODIFIED

- **0002/SC-005:** Archiving a team lead with N members archives exactly N + 1 agents after the user confirms, and 0 agents when the user cancels; deleting that archived lead permanently removes exactly N + 1 agents after the user confirms, and 0 when the user cancels.

## Edge cases

| Case                                                                                   | Kind                  | Required behavior                                                                                                                                                                                                                                                                                                                                            |
| -------------------------------------------------------------------------------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| No agent is archived.                                                                  | Empty                 | The Archived group does not show.                                                                                                                                                                                                                                                                                                                            |
| The person archives the CEO with every agent below it.                                 | Boundary              | The question names the total. Every lead, member, and team below the CEO goes to the archive, and every temp below it ends. Agents without a role stay active. The Organization view offers Create CEO (0040/FR-004).                                                                                                                                        |
| The archived agent is asleep.                                                          | Boundary              | It is not woken. It is archived with its sessions.                                                                                                                                                                                                                                                                                                           |
| The person picks a temp.                                                               | Boundary              | Archive does not show; End temp does (PB-2).                                                                                                                                                                                                                                                                                                                 |
| A temp is below the archived agent.                                                    | Boundary              | The temp ends as a stop with an ancestor ends it, with its keep rule, and is not in the archive set (FR-001, 0020/FR-006).                                                                                                                                                                                                                                   |
| An agent below the archived agent is already archived from an earlier set.             | Boundary              | It stays in its own set and is not counted again.                                                                                                                                                                                                                                                                                                            |
| A member is restored while its lead is still archived.                                 | Boundary              | The member comes back as an agent without a role in the No team group of its own project, and the window says why (FR-006).                                                                                                                                                                                                                                  |
| The last place's team was deleted, or its role is now taken.                           | Boundary              | The agent comes back without a role in the No team group (FR-006).                                                                                                                                                                                                                                                                                           |
| A name of an archived agent or team is typed for a new agent, a new team, or a rename. | Invalid               | The office refuses with the reason that an archived agent or team has the name (FR-003).                                                                                                                                                                                                                                                                     |
| A project that only archived agents use is deleted.                                    | Invalid               | The office refuses and names them as archived (FR-007).                                                                                                                                                                                                                                                                                                      |
| A schedule targets the archived agent.                                                 | Boundary              | It is switched off with the off reason that the agent is archived. A restore does not switch it on.                                                                                                                                                                                                                                                          |
| A board card is assigned to the archived agent.                                        | Boundary              | The card keeps the link and shows the agent as archived. An agent that asks to assign a card to it is refused (FR-004).                                                                                                                                                                                                                                      |
| The agent is on hold, or a hold of an ancestor covers it.                              | Boundary              | A hold of an ancestor that covers the agent becomes the agent's own hold at the archive (FR-001). A hold on the agent stays while it is archived, leaves the list of agents on hold, and is on again after the restore (FR-002, FR-006). A hold of an ancestor does not block (PB-4). A restore under a held ancestor puts the agent under that hold (PB-4). |
| The stop of one agent of a set fails.                                                  | Failure               | No agent of the set is archived, the agent whose stop failed is named, and the reason shows (FR-001). A temp that the archive had already stopped stays ended for good.                                                                                                                                                                                      |
| Another window archives, restores, or deletes the same agent while a question is open. | Concurrent            | The office refuses a stale question, changes nothing, and asks again with the current agents (FR-001, FR-006).                                                                                                                                                                                                                                               |
| An agent sends a directive or a report to an agent while it is archived.               | Concurrent            | The office refuses it with the reason that the agent is archived (FR-004).                                                                                                                                                                                                                                                                                   |
| The server stops, or rejects the token, during an archive or a restore.                | Failure, Unauthorized | The states of 0001 show. The agents that the office archived or restored before the stop stay so after the restart; the rest stay as they were.                                                                                                                                                                                                              |
| An agent asks from inside its session to archive, restore, or delete permanently.      | Unauthorized          | The office refuses and records it (FR-004).                                                                                                                                                                                                                                                                                                                  |

## Assumptions

- **A-1:** Archive is the only remove that the person reaches from an active agent. The permanent delete needs the agent to be archived first (FR-007). This is a default that the owner is asked to confirm.
- **A-2:** An archive takes the agent's descendants with it, as a delete does today, so that no active agent is left with an archived parent. The person who wants to keep the members moves them first (0040/FR-006).
- **A-3:** An archive of a lead takes its team to the archive (FR-003), so that no active team is left without a lead and a restore gives back the team as it was.
- **A-4:** An archive ends the temps below the agent instead of archiving them (PB-2), so that the archive does not fill with short-lived agents. The finished temp entry of 0020 stays the record of an ended temp.
- **A-5:** Archived agents and teams keep their names taken (FR-003), so that a restore never meets a name conflict.
- **A-6:** The archive keeps an agent until the person deletes it permanently. No archived agent is removed by time or by count.
- **A-7:** A restore brings the agent back stopped, never running, so that a restore types nothing into a terminal and starts no CLI.
- **A-8:** Archived agents show in the Organization view, as a group at the end of the tree, not in a new middle view, so that the navigation order of 0031 does not change and 0040/FR-001 changes only by one group row.
- **A-9:** Secret grants of an archived agent stay. No request in its name is answered while it is archived (FR-004). The person can still revoke them in the secrets view (0026).
- **A-10:** A hold on an archived agent stays and comes back on with the restore (FR-002, FR-006), so that an archive and a restore never clear a hold, also an automatic one (0007/FR-008), without the person releasing it. For the same reason an archive turns a covering hold of an ancestor into the agent's own hold (FR-001), so that a restore to another place, or a change of the ancestor's hold, does not drop it.

## Out of scope

- A remove of a team, a project, or a schedule into an archive. The team delete of 0040 keeps its behavior (PB-5).
- Automatic removal of archived agents by age or count (A-6).
- Export or move of an archived agent to another office or machine.
- Editing an archived agent: rename, Move to, definition edit, or a new task. The person restores it first. The office refuses these requests for an archived agent with the reason that it is archived, as it refuses a start (FR-002): the definition change, the task text, the office additions, and the commit view of its files.
- Archive by an agent from inside its session (FR-004).
- Split: proposed 0044 archive and restore, and a later change for the Archived group and the permanent delete; kept as one, because a remove without its view and its undo must not ship alone. 7 ADDED and 4 MODIFIED requirements, 11 in all.

## Clarifications

### Session 2026-12-11

The owner accepted the recommended default of each open decision.

- Q: Where do archived agents show? -> A: In a group row at the end of the Organization tree.
- Q: Is a permanent delete offered only from the archive, or also on an active agent? -> A: Only from the archive.
- Q: What happens when an agent with agents below it is archived? -> A: They are archived together, after a question that gives the count.
- Q: What happens to the team of an archived team lead? -> A: The team goes to the archive with its lead.
- Q: What happens to temps below an archived agent? -> A: They end as they do today and are not archived.
- Q: What happens to a hold on an archived agent? -> A: It stays and comes back with the restore.
- Q: Do the names of archived agents and teams stay taken? -> A: Yes, until a permanent delete.
- Q: Are archived agents cleaned up by age or count? -> A: No; they are kept until a permanent delete.

## Deviations

- 2026-12-13, `agent.list_archived` is a new request, not a second list in one snapshot answer. The contract planned one person snapshot with `agents` and `archived_agents`. The server answers `agent.list` with the active agents only and `agent.list_archived` with the archived ones, each with `archive: { at, by, set_id, last_place }`. Reason: `agent.list` is the answer that every active consumer already reads, so it filters at the source (plan D3), and a client that does not ask for the archive never reads it. The window reads both and keeps two lists. The events `agent.archived` and `agent.restored` move agents between them. No requirement changes.
- 2026-12-13, an extra schedule migration, number 0008 (`0008_schedule_agent_archived.sql`, first written as 0007 and renumbered after the import migration 0007 of 0061 reached main). The plan named only the agent migration. The off reason `agent_archived` of FR-002 is a value of a `CHECK` constraint on the schedule table, which cannot grow in place, so the migration rebuilds the schedule table as 0006 did and keeps the off reason `imported` of 0007 and keeps every schedule, run, and change. Its test is `the_script_of_the_agent_archived_reason_keeps_every_schedule_and_run`.
- 2026-12-13, the temps of an archived set end with the existing text "stopped by the person". The archive stops each temp through the stop of the agent module, and a temp that a stop ends gets the end reason of a stop (0020/FR-005, 0020/FR-006). The finished temp entry does not say that an archive caused it. The record of the archived agent has the archive entry, which names the set. The owner may ask for its own end reason.
- 2026-12-13, the agent migration is 0015, after 0052. The plan wrote 0014. 0052 merged to `main` first with `0014_task_sessions.sql`, so this change renamed its script to `0015_agent_archive.sql` and added it after that script (PLAN.md T2 rule a). Its migration test starts from a version 14 database with the task rows of 0052.
- 2026-12-13, O1 default, decided on the owner's behalf (the owner may overturn it). A database used before this change can hold teams whose lead was deleted. The change leaves them as they are and does not show them as archived teams. A permanent delete of an archived lead removes its team, so the change adds no such team. Removing the old rows needs a separate fix or an owner decision for option (b) or (c) of the plan.
- 2026-12-13, 0040/FR-008 is MODIFIED. The spec first kept its text, but that text asks the archive question on every agent row, and an archived agent row asks the permanent delete. The MODIFIED entry replaces it in place in the Organization view.
- 2026-12-13, capability: the change ships as the new living spec `specs/living/agent-archive/SPEC.md`, not into `specs/living/server-and-terminal/SPEC.md`. Its ADDED requirements and success criteria are folded there, with the preserved behaviors. Its MODIFIED entries replace the text in place in the living specs that hold them: 0001/FR-012 in `specs/living/server-and-terminal/SPEC.md`, 0002/SC-005 in `specs/living/agent-hierarchy/SPEC.md`, and 0040/FR-001 and 0040/FR-007 in `specs/living/organization-view/SPEC.md`. Decided on the owner's behalf by the maintainer; the owner may overturn it.
