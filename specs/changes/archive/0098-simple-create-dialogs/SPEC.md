---
status: shipped
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
shape: full
capability: organization-view
---

# 0098: Create a project, a team, and an agent one at a time

## Intent

Creating a team asks for the lead as well, in plain text fields that lack the easy choice of a program that New agent has, and creating a member opens a third form. The person wants each creation to ask only for the thing itself: a project, a team, and then, as a separate step, its lead and its members, always in the same New agent dialog. For that a team must be able to exist without a lead.

## Context

| Fact today | Source |
|---|---|
| A team is made together with its lead, and never has none. | 0002/FR-002, 0074/FR-002 |
| "New team" asks for the name, the project, and the lead's name, command, and folder as plain text. | 0040/FR-004 |
| "New member" and "Create CEO" open a form of their own without the command presets, the persona, and the worktree choice's place of the new agent form. | 0047/FR-001 |
| The setup wizard asks for the name of the lead beside the name of the team. | 0078/FR-005 |
| A lead without a CEO reports to the person. | 0002/FR-001 |

## Terms

| Term | Meaning |
|---|---|
| Team without a lead | A team that has no lead yet. It can have members. |
| Place | What the New agent dialog says about where the agent goes: CEO, lead of a team, member of a team, or none. |

## User stories

### US1: The person makes a team and fills it step by step (Priority: P1)

**Why this priority:** it is the owner's wish, and the most used path of a new office.

**Independent test:** in an office with a CEO, make a project, a team in it, a member, and then a lead, each from its own dialog.

- **S1:** Given the New team dialog, When the person enters a name, picks a project, and saves, Then the tree shows the team under the project with the text "no lead" and with the actions Add lead and Add member.
- **S2:** Given a team without a lead, When the person activates Add lead, Then the New agent dialog opens with the place "Lead of team Web" and the project of the team filled in, and with the same command presets as New agent.
- **S3:** Given a team without a lead with 2 members, When the person adds a lead, Then both members report to the new lead, and no session restarts.
- **S4:** Given a team with a lead, When the person opens its menu, Then it offers Add member and Change lead, and no Add lead.

### US2: A CEO makes a team without a lead (Priority: P2)

**Why this priority:** an existing request with a lead must keep working, and the guide must teach the new choice.

**Independent test:** a CEO sends a team request with a lead and one without, then creates a lead for the second team.

- **S1:** Given the structure switch is on, When a CEO creates a team without a lead, Then the team exists in its reach, and the CEO can add a lead or a member to it, rename it, and move it.

### US3: The setup wizard asks only for the project and the team (Priority: P2)

**Why this priority:** the first start should follow the same rule as the rest of the app.

**Independent test:** run the wizard on an empty office with a project and a team.

- **S1:** Given the Project and team step, When the person enters a project and a team name and goes on, Then the office has the team without a lead, and the Done step says where to add one.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL ask in the new project form only for the name and the folder, and in the new team form only for the name and the project, with "No project" as a choice and the project of the row filled in; and SHALL say in the new team form that a lead and members are added after it.
- **FR-002** (US1): THE SYSTEM SHALL use the new agent form (0047) for every agent that the person creates without a template: New agent, Add lead, Add member, and Create CEO; WHERE the form has a place, it SHALL show the place as fixed text, SHALL show the project of a team as fixed text in place of the project choice, and SHALL leave out the temporary agent choice; and every other field, check, and refusal message SHALL be the same as for New agent.
- **FR-003** (US1): WHILE a team has no lead, THE SYSTEM SHALL show "no lead" as text in its row and in the detail region, include it in the accessible name of the row, and offer Add lead in the row action menu and in the detail region; and SHALL show the team in the Office view with its name, an empty lead office with the text "no lead", and the desks of its members.
- **FR-004** (US1, US2): WHEN a team without a lead gets a lead, by Add lead, Make lead, a template, or an agent request, THE SYSTEM SHALL make every member of the team a member with the new lead as its parent, keep its holds as 0040/FR-006 keeps them for a change of lead, keep each waiting directive to it and each waiting report from it in the queue of the receiver that it was sent to (0015/FR-005), and restart no session; SHALL change no archived member, which gets its parent when it is restored (0044/FR-006); and IF the team got a lead after the dialog opened, THEN THE SYSTEM SHALL create no agent and say that the team has a lead now, with its name.

### MODIFIED

- **0002/FR-001** (US1, US2): THE SYSTEM SHALL organize agents in a tree with the roles CEO, team lead, and member, where a team lead's parent is the CEO when a CEO exists and a member's parent is its team lead, or, WHILE its team has no lead, the CEO when a CEO exists and otherwise the person. A member has no child agents in the office. (modified by 0098)
- **0002/FR-002** (US1): THE SYSTEM SHALL let the user create a team with a name, an optional project, and at most one team lead, which the user can add later. (modified by 0098)
- **0002/FR-008** (US1, US2, US4, 0088/US4, 0088/US5): THE SYSTEM SHALL let a running agent, from inside its own session, create, start, and stop agents, start new tasks, send directives, and read the state of agents only within its own descendants and only for the roles that FR-001 allows, send reports only to its own parent or to the person, read only the secrets that the person granted to that agent, and, for an agent whose role is CEO or team lead, read the board and make, edit, move, and delete cards of the board of the office and comment on cards and add and get their attachments ([0030/FR-001](../../../living/task-board/SPEC.md)), read schedules and make, edit, switch, and delete schedules of its own subtree ([0035/FR-001](../../../living/scheduled-directives/SPEC.md)), change the definition of an agent of its own subtree ([0037/FR-008](../../../living/agent-definition/SPEC.md)), put an idle agent of its own subtree to sleep and wake an asleep agent of its own subtree ([0088/FR-007, 0088/FR-008](../../../living/ceo-keep-awake/SPEC.md)), and, WHILE the structure switch of 0074 is on, read the structure of the office (a CEO every project and team, the fields of the agents of its own subtree, and only the id, name, role, and place of other agents; a team lead its own team, its project, and its own subtree, 0074/FR-001), continue the last session of an interrupted descendant and read its earlier sessions, ask the person to confirm a delete, an archive, a restore, a permanent delete, a grant of a secret, a change of the folder of a project (a CEO only), or a change of its own command or working folder (0074/FR-004, 0074/FR-005), revoke a grant of an agent of its own subtree, and, for a CEO, create and rename projects and teams, create teams with or without their leads, move teams, change the lead of a team, and move an agent of its own subtree to another team (a team lead: create and rename members of its own team) under 0074/FR-002 and 0074/FR-003, and, for any agent, list the cards of which it is the assignee, read such a card, and comment on it and add and get its attachments ([0090/FR-008](../../../living/task-page/SPEC.md)). (modified by 0014, 0015, 0026, 0030, 0035, 0037, 0074, 0088, 0090, 0097, 0098)
- **0040/FR-001** (US1, US5): WHILE the Organization view shows, THE SYSTEM SHALL show the active agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group WHILE it holds rows, then the Archived group last WHILE it holds rows (0044/FR-005); under a project row (or the No project group), its teams in the floor order of 0032 (the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first WHILE it has one, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item, without archived agents. The tree SHALL show each change of these values within 2 seconds. (modified by 0044, 0098)
- **0040/FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as text with Change folder (0097/FR-001), its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, or "no lead" with Add lead WHILE it has none, its counts, and the actions Add member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there. (modified by 0097, 0098)
- **0040/FR-004** (US3): THE SYSTEM SHALL offer in the Organization view header New project, New team, New agent (the temp choice of 0020 included), Create CEO WHILE no CEO exists, From template (0009), and "Resume interrupted" WHILE 0013/FR-001 offers it; and SHALL fill in the place from the row for each add action of a row action menu (FR-007): the project for New team, New agent, and From template on a project row, the team for Add lead, Add member, and From template on a team row; New team on the CEO row fills in no project. THE SYSTEM SHALL offer and accept only the roles that 0002/FR-001 allows at a place, and SHALL show the reason that the office gives for a refused create (0002/FR-003). (modified by 0098)
- **0040/FR-006** (US4, US6): WHEN the person picks Move to on a member or an agent without a role, THE SYSTEM SHALL offer as targets every team and the No team group of the agent's own project, except its current place, each with the name of the agent's new parent, make the agent a member of a chosen team with the parent that 0002/FR-001 gives, or an agent without a role for No team, and move its temps with it; WHEN the person picks Move to on a team, THE SYSTEM SHALL offer every project and No project, except its current place, and move the team with its lead and members. WHEN the person picks Change lead, which shows only for a team with a lead, on a team row, in the team detail, or on the lead's agent row, or Make lead on the agent row of a member (for its own team) or of an agent without a role (for a team that the person picks), THE SYSTEM SHALL, for a team without a lead, make the agent its lead with no question about an old lead (0098/FR-004), and, for a team with a lead, offer as the new lead each member of the team and each agent without a role that is not a temp, and ask whether the old lead stays in the team as a member (the default) or leaves it as an agent without a role; and on confirm SHALL, as one change, make the new lead the one lead of the team with the CEO as its parent WHILE a CEO exists and no parent otherwise, make every other member of the team, and the old lead when it stays, a member with the new lead as its parent, make an old lead that leaves an agent without a role in the No team group of its own project, and keep each temp under its parent. THE SYSTEM SHALL NOT offer Move to, Change lead, or Make lead for the CEO or a temp, and SHALL NOT offer Move to for a team lead. A change of place SHALL start, stop, or restart no agent, type nothing into any terminal, and send no notice to any agent; SHALL keep each agent's process, session, terminal output, working folder, own project, task text, item, notifications, and the window's selected item and agent tab; SHALL release no hold and keep each agent's hold state as it was: an agent that a hold covered before the change (its own hold or an ancestor's, 0007/FR-004) and that no held ancestor covers after it SHALL keep a hold of its own, with the actor and the reason of the nearest hold that covered it and the added reason that the hold was kept on a change of place, recorded as a hold under 0007/FR-010, shown in the list of held agents of 0007/FR-011, and named in its action record entry for the change, and an agent that the change puts under a held ancestor SHALL be covered by that hold as 0007/FR-004 says, with the hold named in the result of the change; SHALL apply the new tree at once to the rules of 0002/FR-008, 0007/FR-004, 0012/FR-005, 0015/FR-005, 0020/FR-004, and 0035; SHALL be recorded in the action record of each agent whose role or parent changed, or of the moved team's lead, with the person as actor and the old and new team, role, and parent; SHALL show in every window within 2 seconds; and SHALL keep keyboard focus on the changed row and scroll it into view. IF an agent or team is no longer at the place or in the role from which the choice opened, or the office refuses the change, THEN THE SYSTEM SHALL show the reason, show the current targets, and change nothing. (modified by 0098)
- **0040/FR-007** (US3): THE SYSTEM SHALL open each row action menu on a secondary click on its row, from a menu sign on the row that is for the pointer only, adds no tab stop, and is not an accessible control inside the tree item, and from the keys of FR-008; SHALL offer in a project row's menu New team, New agent, From template, Rename, and Delete project; in a team row's menu Add lead WHILE the team has none, Add member, From template, Rename, Move to, Change lead WHILE the team has a lead, and Delete team; in an active agent row's menu (the CEO row included, which also offers New team) Open, Rename, Move to, Make lead, and Change lead where FR-006 allows them, Start WHILE the agent is not running and not asleep, Wake WHILE it is asleep, Stop (End temp for a temp) WHILE it is running, with the question of 0002/FR-007 for an agent with agents below it, and Archive with the question of 0044/FR-001 for an agent that is not a temp, each with the confirmations that it has today; and in an archived agent row's menu Open, Restore, and Delete permanently with the count of 0002/FR-006 and the worktree question of 0010/FR-005 (0044/FR-005, 0044/FR-007). WHEN the person deletes a team and confirms a question that names the number of agents that lose their team, THE SYSTEM SHALL delete only the team, keep every agent with its status, show its lead and members as agents without a role in the No team group of their own project, each temp under its parent, and apply the new tree at once, with the holds, as FR-006 says for a change of place. IF the agents that an archive, a permanent delete, or a stop with descendants would affect differ from those that its question named, THEN THE SYSTEM SHALL change nothing and ask again with the current agents. IF the person deletes a project that an agent or a team uses, archived ones included, THEN THE SYSTEM SHALL refuse, name the agents and the teams that use it with each archived one marked as archived, and change nothing. (modified by 0044, 0098)
- **0040/PB-2:** The tree rules of 0002/FR-001 stay, also after a change of place: one CEO, at most one lead per team, a lead's parent is the CEO while one exists, a member's parent is its lead, or the parent that 0002/FR-001 gives WHILE the team has none, and a create at a place that the rules do not allow is refused with the allowed roles (0002/FR-003). The question of 0002/FR-007 and the "End temp" wording of 0020 stay as they are. The delete questions of 0002/FR-006 and 0010/FR-005 move to the permanent delete of 0044. (modified by 0098)
- **0044/FR-006** (US2): WHEN the person restores an archived agent and confirms a question that names the agents of its archive set that are still archived and below it, and its archived team, THE SYSTEM SHALL make them active again, stopped, each at its last place WHERE that place is valid under 0002/FR-001, and otherwise as an agent without a role in the No team group of its own project with the reason shown. A lead's last place is valid while its team is archived with it, and the lead takes the active CEO as its parent, or none while no CEO is active; a member's last place is valid while its team is active, and the member takes the parent that 0002/FR-001 gives there at the restore: the lead that the team has then, or, WHILE the team has no lead, the active CEO when one exists and otherwise the person. THE SYSTEM SHALL keep every item of FR-002, the hold included; SHALL NOT switch on a schedule that the archive switched off; and SHALL record one restore entry in the action record of each restored agent with the person as actor. IF the agent is a CEO and an active CEO exists, THEN THE SYSTEM SHALL refuse with that reason and change nothing; and IF the agents or the team that the question named changed, THEN THE SYSTEM SHALL change nothing and ask again with the current ones. (modified by 0098)
- **0074/FR-002** (US1): WHILE the structure switch is on, THE SYSTEM SHALL let a CEO create a project, rename a project, create a team, together with its lead in one change WHERE the request names a lead and without a lead otherwise (0002/FR-002), where a team without a lead counts as part of the subtree of the CEO, rename a team, and create team leads and members of its own subtree at the places that 0002/FR-003 allows, and let a team lead create and rename members of its own team, each under the name, place, and CLI settings rules that the person has (0040/FR-005, 0002/FR-002, 0002/FR-003, 0037/FR-004). (modified by 0098)
- **0078/FR-005** (US2): THE SYSTEM SHALL offer in the Project and team step an optional project (a name, and a folder with the folder picker) and, only after a project is entered, an optional team (a name), SHALL create the project, then the team without a lead (0002/FR-002), when the person goes on, with the checks of 0040/FR-005, and SHALL create nothing when the person presses "Skip this step". (modified by 0098)
- **0078/FR-007** (US1): THE SYSTEM SHALL show in the Done step what the wizard made (the CEO, and the project and team if any, with a line that a lead and members are added in the Organization view or by the CEO), a line that the CEO starts with the CEO guide that applies, which the person can read and change in Settings (0073/FR-003), and the line of FR-004 about the structure setting with its state now, and the action "Open the Office view"; WHEN the person presses it, THE SYSTEM SHALL set the setup state to done, close the wizard, and show the Office view with the new agents. (modified by 0098)
- **0078/SC-009:** A project and team made in the Project and team step show in the Organization view with the text "no lead" in 1 of 1 runs, and with Skip this step 0 are made. (modified by 0098)
- **0005/FR-003** (US1; 0072/US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 604 CSS px tall and the CEO floor holds no temp, and scrolls with them as the top floor WHILE the floor area is less tall or the CEO floor holds a temp; below it, one team floor per team, numbered from 1 in the order in which the existing teams were created, the newest team at the top, each team floor with the lead's desk alone in a lead office, which stays as an empty room with the text "no lead" WHILE the team has no lead, and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role. (modified by 0032; modified by 0051 and 0072: the rule that follows holds in the scene, which is the only drawing of the building; on every team floor, the lead office is a walled room in the back left corner with a door in its right wall, of one size on every floor: one desk column wide, and as deep as the back row with the lead's plate; the member desks fill the rest of the grid in reading order, beside the room first and then in the rows in front, under the room too, and on a floor one desk column wide all in front of it; the room has its own window on its back wall, centred behind the lead, with the floor sign above it; no window, picture, or shelf on the back wall crosses a wall of the room) (modified by 0098)
- **0015/FR-005** (US1): IF the sender's parent is not running and is neither asleep nor going to sleep (0059/FR-001, 0059/FR-002), THEN THE SYSTEM SHALL refuse a report to it, say that the parent is not running, and record the refusal; IF the agent that a waiting report was sent to is no longer above its sender in the tree, THEN THE SYSTEM SHALL withdraw it as 0012/FR-005 withdraws a directive whose target left the sender's subtree, EXCEPT a waiting report or end notice of a temp that the system ended, which stays in the queue. (modified by 0020, 0059, 0098)
- **0063/FR-002** (US1): WHEN the background server starts with kept entries, THE SYSTEM SHALL first withdraw, with the reason, each kept entry for which one of these now holds: for each entry kind except a scheduled directive and a report, the target is no longer the sender's descendant; for a report, the agent that it was sent to is no longer above its sender in the tree, except a report or end notice of a temp that the system ended (0015/FR-005); or a hold would refuse it, and SHALL record each withdrawal in the action records that 0058/FR-003 names for its entry kind; THE SYSTEM SHALL record in each target's action record one entry with the number of entries kept; WHILE a target shows `interrupted` because the background server ended, or is within the check period of a continue of a resume in bulk, or has been started by 0013/FR-004 after that check period and has not run again, THE SYSTEM SHALL keep its entries in the queue, SHALL type nothing into its terminal, and SHALL apply to them no condition of 0012/FR-005 other than the target is no longer the sender's descendant and a hold would now refuse the entry, so that this exception narrows only the condition "its target stopped running" of 0012/FR-005 and pauses the 10-minute count, and a hold set or a sender moved in that time still withdraws the entry; THE SYSTEM SHALL not count the 10-minute limit of 0012/FR-005 for those entries while the target has not run again, and SHALL go on with the count from the time already counted when the target runs again; THE SYSTEM SHALL let 0012/FR-005 and 0018/FR-005 decide for the entries of a target with another status; and IF the target has not run again 24 hours after the first server start since the target last ran, also across later restarts, THEN THE SYSTEM SHALL withdraw its kept entries, with the reason that the target did not run again within 24 hours, and record each withdrawal in the action records that 0058/FR-003 names for its entry kind. (modified by 0098)
- **0075/FR-003** (US2): WHEN the person makes a secondary click on a floor, or on a floor's empty space, in the Office view, THE SYSTEM SHALL open the floor menu with the add actions that 0040/FR-004 and 0040/FR-007 give a team row, with the team as the place; WHEN the floor is the CEO's floor, THE SYSTEM SHALL offer New team as the CEO row does, and New agent, From template, and Create CEO WHILE no CEO exists (0040/FR-004); WHEN the floor is the No team floor, THE SYSTEM SHALL offer New agent and From template for its project, as a project row does (the No project floor: New agent only, as the header does), because that floor has no row actions in 0040; THE SYSTEM SHALL offer on every floor menu one add action for an agent, Add member on a team floor and New agent on every other floor, and on a team floor also Add lead WHILE the team has no lead, with the floor's team or project as the place when it has one, and no add action that the matching row or the header of 0040 does not offer; and a secondary click on a plate SHALL open the menu of its desk. (modified by 0098)
- **0075/SC-008:** On each of the floors of an office with a CEO, 2 teams, and the No team floor (4 of 4 floors), the floor menu offers the add action of FR-003 with the right place: Add member on the 2 team floors, with Add lead on one of them that has no lead, and New agent on the CEO floor and the No team floor, and 0 floor menus offer an add action that the matching row or header of the Organization view lacks. (modified by 0098)
- **0075/A6:** A team floor offers Add member, and Add lead WHILE the team has no lead, and not New agent, because a team row of 0040/FR-007 offers only these; offering both would add an action that the Organization view lacks (0005/PB-2). (modified by 0098)

### PRESERVED

- **PB-1:** A team request that names a lead makes the team and its lead in one change, or neither, as today (0074/FR-002).
- **PB-2:** A team with a lead cannot lose it: Change lead names the new one, a lead is offered no Move to, and the archive of a lead archives its team (0040/FR-006, 0044/FR-003).
- **PB-3:** A team template keeps its lead entry, and a team made from it has its lead and members at once (0009/FR-003, 0009/FR-004).
- **PB-4:** New agent without a place keeps its fields, their order, the temporary agent choice, and its result (0047, 0020/FR-001).
- **PB-5:** A delete of a team deletes only the team and keeps every agent (0040/FR-007).

### Edge case that changes

- **0040, "An agent runs while its place or role changes":** the sentence on a waiting report reads "A waiting report whose receiver is no longer above its sender is withdrawn and recorded, and the next report goes to the new parent (0015/FR-005, 0015/FR-002)."

### Entries that hold as they are

- **0068/FR-001, 0068/FR-008, 0079/FR-002:** "its lead" there is the parent of the agent, as it already is for a team lead, whose lead is the CEO. So the briefing of a member of a team without a lead names the CEO or the person.
- **0068/FR-004:** a lead that arrives changes the lead of each member, so each running member gets one briefing update.
- **0044/FR-001, 0044/FR-003:** a team goes to the archive only with its lead, so a team without one is never archived. When the CEO is archived, the members of such a team are in the count of the question, and the team stays.
- **0061/FR-004:** its rule on places refers to 0002/FR-001, so an import takes a member without a lead where that rule allows it, and refuses it elsewhere.
- **0040/FR-007, 0074/FR-005:** a team without a lead counts as a team that uses its project, and its delete by a CEO needs the person as for every team.

## User experience

- Labels: "New member" becomes "Add member" everywhere; "Create CEO" keeps its name. The dialog title is always "New agent".
- After New team, the new team row is selected, so the detail region shows Add lead and Add member.
- The place and the fixed project are readable text that belongs to the form, not disabled controls, so a screen reader reads them with the form. The focus goes to Name when the form opens.
- After a create in the Organization view, the focus goes to the row of the new team or agent. After a create from a floor menu of the Office view, it goes back to the floor whose menu opened the form. Add lead and Add member are in the row action menu and work with the keyboard alone.
- The refusal of FR-004 is announced, like every refusal of a form.
- States of the forms: open, saving (the button is off), refused (reason at the field, announced), saved (the dialog closes and the row shows).

New project and New team:

```text
+-- New project ------------------- x -+   +-- New team ---------------------- x -+
| Name                                 |   | Name                                 |
| [                                  ] |   | [                                  ] |
| Folder                               |   | Project                              |
| [                      ] [Choose]    |   | [Site                             v] |
|--------------------------------------|   | You add a lead and members after     |
| [Create project] [Cancel]            |   | this.                                |
+--------------------------------------+   |--------------------------------------|
                                           | [Create team] [Cancel]               |
                                           +--------------------------------------+
```

The one New agent dialog, opened by Add lead on the team Web:

```text
+-- New agent ------------------------------------- x -+
| Place     Lead of team Web                           |
| Project   Site                                       |
|                                                      |
| Name                                                 |
| [                                                  ] |
| Command                                              |
| claude [arguments                                  ] |
| Command preset                                       |
| [Claude Code                                      v] |
| Working folder                                       |
| [                                       ] [Choose]   |
| ( ) Git worktree isolation                           |
| Persona ...                                          |
|------------------------------------------------------|
| [Create agent] [Cancel]                              |
+------------------------------------------------------+

Opened by   Place shows              Project      Temporary agent
New agent   no Place line            a choice     a choice
Add lead    Lead of team Web         fixed text   not shown
Add member  Member of team Web       fixed text   not shown
Create CEO  CEO of the office        a choice     not shown
```

The tree and the detail region of a team without a lead:

```text
v [folder] Site   1 agent
  v [people] Web   no lead, 1 agent
      Cy   stopped

[people] Team Web
Name      Web
Project   Site        [Move to]
Lead      no lead     [Add lead]
Agents    1 agent
[Add member] [From template] [Rename] [Delete team]
```

From template on a team row fills in the team. An agent template then offers the place Lead WHILE the team has none, and Member.

What an agent sends and reads:

- `team.create` takes `lead` as an optional field. Without it the answer names the team and no lead.
- `agent.create` takes a team as the place of a lead or a member, so a CEO can fill a team that has no lead.
- `structure.read` and `agent.whoami` give no lead for such a team; a member of it reads its parent as its lead, the CEO or the person.
- The CEO guide says: "A team has members and at most one lead", shows the lead as optional in `team.create`, and shows how to add a lead later. Its version goes up by one.

## Success criteria

- **SC-001:** In the independent test of US1, each of the 4 creations takes one dialog, the new project form and the new team form have exactly 2 fields each, and the lead ends as the parent of the member (1 of 1).
- **SC-002:** New agent, Add lead, Add member, and Create CEO show the same command presets and the same fields apart from the table of the User experience (4 of 4), and the app has 1 form that creates an agent without a template.
- **SC-003:** When a team with 2 running members gets a lead, both keep their process and session (2 of 2), both report to the lead (2 of 2), a hold that covered them still covers them (2 of 2), each gets one briefing update (2 of 2), and a report that waited for the CEO and a directive that waited for a member are typed to the CEO and to that member (2 of 2), also when the server restarts between the arrival of the lead and the typing (2 of 2).
- **SC-004:** A directive from the CEO reaches a member of a team without a lead, and its report reaches the CEO; without a CEO its report reaches the person (3 of 3).
- **SC-005:** A CEO request for a team with a lead gives the same result as before (1 of 1), one without a lead makes a team without agents (1 of 1), and a second lead for a team is refused with the name of the first (1 of 1).
- **SC-006:** A team without a lead stays the same after a server restart, and after an export and an import of the office (2 of 2), with its member under the CEO, with its member in an office without a CEO, and with an archived member (3 of 3); and a member without a lead in a team that has one is refused at the import (1 of 1).
- **SC-007:** An automated accessibility scan finds 0 serious or critical violations in the New agent dialog with each of the 4 places and in the detail region of a team without a lead, and the person makes a team, its lead, and a member with the keyboard alone, with the focus on Name at each open and on the new row after each create (3 of 3).
- **SC-008:** A member that was archived in a team without a lead returns under the CEO, under the person when no CEO exists, and under the new lead when the team got one meanwhile (3 of 3); and a member that was archived before a Change lead returns under the new lead (1 of 1).

## Edge cases

- Two windows add a lead to the same team: the second gets the reason of FR-004 and no agent.
- A member whose team has no lead, and a CEO is made or restored later: the member gets the CEO as its parent, as a lead does today.
- The CEO is archived while a team has no lead: its members go to the archive with the CEO, and the team stays, empty and without a lead. A restore of a member puts it back into that team, under the parent of that moment (0044/FR-006).
- A team without a lead and without members: it shows with "no lead, 0 agents", and Delete team names 0 agents.
- A team without a project: the form shows "No project" as fixed text and asks for a working folder with the reason that New agent gives today.
- The wizard was closed in the Project and team step by an older version with a lead name entered: the step opens with the project and team values, and the lead name is not used.
- The office is on hold, or the structure switch is off: a request of a CEO is refused as before (0074/FR-006, 0074/FR-007).

## Assumptions

- **A1:** Until a team has a lead, its members report to the CEO, as a lead does, because then the CEO can direct them and no agent is out of reach.
- **A2:** A team template keeps its lead entry. It is a saved whole team, and making it asks only for the names and the project.
- **A3:** The place is fixed text in the dialog. A person who wants another place closes it and uses the other row; Move to changes it later.
- **A4:** An agent cannot archive a team (0074), so a team without a lead needs no archive of its own.
- **A5:** An export file of an office that has a team without a lead may need a newer format version; an older app then refuses the file with its reason (0061/FR-004).
- **A6:** 0097 also changes 0040/FR-003 and 0002/FR-008. The change that ships second takes the text of the first one with its own clause.

- **A7:** A waiting report stays while its receiver is still above the sender. This also covers a lead that becomes a member and a member that moves to another team under the same CEO: the text was written for that CEO, and nobody else would get it. A report to an agent that is no longer above the sender is withdrawn as today.

## Out of scope

- Taking the lead away from a team without naming another one.
- A place choice (team and role) inside the New agent dialog.
- The kind icons of the tree, which come as their own change.
- New command presets.
- Split: proposed "team without a lead" and "one New agent dialog"; kept as one, because the New team form can lose its lead fields only when both ship.

## Deviations

Behavior that the build added beside the entries above; each is an edge case in the living spec.

- A temp is asked for in a team without a lead: it is refused with the reason that a lead comes first, because a temp ends with its parent there and could take members with it. The app offers no temp for a team.
- An agent asks for a lead, or for a member of a team without a lead, while the structure switch is off: it is refused, because it changes the structure (0074/FR-006). A member under a lead stays possible.
- An older office holds a team whose lead was deleted: at the start the team becomes a team without a lead.
- An import file has a lead agent in a team that names no lead: the file is refused. An export writes no parent for an archived member whose parent is gone.
