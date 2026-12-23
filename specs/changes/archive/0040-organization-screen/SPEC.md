---
status: shipped
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: full
capability: organization-view
supersedes: 0031/FR-001, 0002/FR-004, 0036/FR-001, 0031/SC-001, 0002/SC-002, 0033/SC-004
---

# 0040: Organization view

## Intent

Today the person reads the agents in two middle views: the Agents view lists every agent with its status, and the Team view shows the hierarchy and creates teams and members. Neither view renames or moves anything, and the person goes back and forth between them to see who runs, who needs them, and where an agent sits. This change puts both views into one Organization view: a tree of projects, teams, and agents with a search and a status filter, and the selected project, team, or agent on the right. Every function of the two views keeps a home, and the person can rename and move projects, teams, and agents, and change a team's lead or an agent's role, from the same place.

## Context

- This change extends the capability `agent-panel` ([living spec](../../../living/agent-panel/SPEC.md)). It shipped as the new capability `organization-view` (see Deviations). It also modifies 0002/FR-004 of [Agent hierarchy and directives](../../../living/agent-hierarchy/SPEC.md) and 0036/FR-001 of [Configurable shortcuts](../0036-configurable-shortcuts/SPEC.md).
- The open agent shortcuts 1 to 9 of 0036 (`Alt+1` to `Alt+9`, `Cmd+1` to `Cmd+9` on macOS) exist today. They open the Nth agent of the office's agent list. With many agents a position key does not help, so this change removes them (MODIFIED 0036/FR-001). The switcher and the jump stay. 0003/FR-004 keeps its text: no agent has its own shortcut after this change, so its shortcut clause applies to no key.
- 0044 (agent archive) turns the delete of an agent into an archive. The agent row offers Archive as 0044 defines it, in place of Delete (FR-007). Until 0044 ships, the row offers the delete of today in its place, with its questions (0002/FR-006, 0010/FR-005).
- 0037 (agent definition edit) changes an agent's name, command, folder, and project, and leaves the role and the parent out. This change owns the role and lead changes (FR-006), so the two do not overlap. The inline rename of an agent (FR-005) uses the name rules of 0037/FR-004; FR-005 adds the inline field and the rename of projects and teams.
- [inventory.md](inventory.md) lists every function of the Agents view and of the Team view, where it is now, and where it goes. [layout.md](layout.md) is a sketch of the regions, not a design. Both are part of this spec.
- The window keeps the regions of [0031](../0031-window-regions/SPEC.md). The tree is a middle view. The project or team detail shows in the agent region, in the place of the agent (A-1).
- Other open work changes the agent tabs: the agent definition edit in the Settings tab (0037), the dialog footer and close control, the select control, the preview in the Files tab, and the terminal settings (0038). This change does not redesign them. The agent tabs keep whatever those changes ship.
- This change gives terms of earlier changes a new meaning (Terms): "the Agents view", "the agent list", "a row of the Agents view", "the hierarchy view", and "the Team view" mean the Organization view or an agent row of its tree. With these meanings, these entries keep their text and need no change:
  - 0003/FR-002, 0003/FR-003, 0003/FR-004, 0003/FR-005, 0003/FR-008 (as modified by 0005 and 0031: "the last of the Office view and the Agents view" is the last of the Office view and the Organization view), and 0003 Key entities, Last view (see Key entities).
  - 0031/FR-003 (the project switcher and the search show above the Organization view), 0031/FR-004 (Space on an agent row of the tree selects the agent), 0031/FR-005 ("WHILE no agent is selected" means while the window has no selected item, see Terms), 0031/PB-1, 0031/PB-2 (the hierarchy view is the Organization view), 0031/SC-005, and 0031/SC-007.
  - 0033 Terms, Origin (a row of the Agents view is an agent row of the tree), 0033/FR-002, and 0033/SC-002.
  - 0005/FR-002, 0005/FR-003 ("the order of the Agents view" is the order of FR-001), 0005/FR-007 ("the same result as in the Agents view" compares with the status filter on All), 0005/PB-2, and 0005/SC-001 to 0005/SC-006.
  - 0032/PB-1, 0032/PB-2, 0032/SC-001, and 0032/SC-005.
  - 0024/FR-020 (`asks permission` and `compacting` show on the agent row), 0027/PB-7, 0029/PB-5, 0013/FR-001 (the "Resume interrupted" action shows in the Organization view header), and 0002/PB-1 ("outside the hierarchy" is the No team group of FR-001).
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Agent, status, project, CLI, desktop app | As defined in 0001. |
| Role, team, CEO, team lead, member, agent without a role | As defined in 0002. |
| Temp | As defined in 0020. |
| Needs you, item, latest event | As defined in 0008. |
| Window, navigation region, middle region, middle view, view tab, agent region, agent tab, open an agent, select an agent, project choice, last view | As defined in 0031, with the middle views of MODIFIED 0031/FR-001. |
| Organization view | The middle view of this change. It shows the tree, the search, the status filter, and the add actions. Where an earlier spec says "the Agents view", "the agent list", "the hierarchy view", or "the Team view", it means the Organization view. |
| Tree | The rows of the Organization view, in the places that FR-001 gives. |
| Row | One line of the tree: a project row, a team row, a group row, or an agent row. The CEO row is the agent row of the CEO. Where an earlier spec says "a row of the Agents view" or "an agent's row", it means an agent row. |
| Group row | The No project group or a No team group. It holds rows and has no detail and no actions. |
| Detail region | The agent region while it shows a project or a team (FR-003). |
| Selected item | The agent, team, or project that the agent region shows. A window has one selected item or none. While it is an agent, that agent is the selected agent of 0031. Where 0031/FR-005 says "WHILE no agent is selected", it means while the window has no selected item. |
| Status filter | The choice All, Running, or Needs you above the tree (FR-002). |
| Running | The status `starting`, `working`, or `waiting for input`. |
| Row action menu | The menu of actions of one row (FR-004 to FR-007). |
| Move to | The action that gives an agent another team, or a team another project (FR-006). |
| Change lead | The action that gives a team another lead from its members or the agents without a role (FR-006). On the row of a member or an agent without a role it is called Make lead. |
| Change of place | A move by Move to or a lead change by Change lead or Make lead. |
| One region at a time | The layout of 0033/FR-004 below 960 CSS px. Where 0033/FR-004 says "when the user opens an agent", it also means when the person selects a project or a team (FR-003). |

## User stories

### US1: See who runs and who needs me, by project and team (Priority: P1)

The person opens the Organization view and sees every project, its teams, and their agents in one tree. Counts on each project and team row, and a filter, show who runs and who needs the person. One more action opens the agent.

**Why this priority:** this is the daily view that the Agents view gives today. Without it the two old views cannot go.

**Independent test:** with 30 agents in 3 projects and 6 teams, 4 of them with a Needs you item, the person shows the Organization view, picks the Needs you filter, and opens the top agent in 2 actions within 5 seconds. The tree shows 4 agent rows with their project and team rows, and the agent's terminal shows in the agent region.

**Scenarios:**

1. Given a CEO, 3 projects with teams, and agents without a team, When the person shows the Organization view, Then the CEO row shows first, the project rows follow in the order of FR-001, the No project group shows last when it holds rows, and each team shows its lead first and then its members.
2. Given 6 running agents and 2 agents with items, When the person looks above the tree, Then the filter shows "All", "Running 6", and "Needs you 2" with each count as text, and each project and team row shows its counts of agents, running agents, and agents that need the person as text.
3. Given the Needs you filter, When the person looks at the tree, Then it shows only the agents with an item and the project and team rows above them, expanded.
4. Given a search text and the Running filter, When no agent matches both, Then the tree says that no agent matches and offers an action that clears the search and sets the filter to All.
5. Given an agent row, When the person clicks it or presses Enter on it, Then the agent opens in the agent region as 0031/FR-004 says, and the row shows as selected.
6. Given an agent opens from a desk, a Needs you item, the jump, or the switcher, When the Organization view shows, Then the agent row shows as selected, its collapsed project and team rows expand, and the row scrolls into view.

### US2: See and change a project or a team (Priority: P2)

The person selects a project row or a team row. The agent region shows that project or team: its name, its place, its counts, and its actions.

**Why this priority:** the project list of the Agents view and the team actions of the Team view need a home. US1 and US3 still work from the row action menu without the detail region.

**Independent test:** the person selects team "web" with Space. The agent region shows the name, the project, the lead with its status, the counts, and the actions New member, From template, Rename, Move to, Change lead, and Delete team. Keyboard focus stays on the row.

**Scenarios:**

1. Given the three regions show and a team row, When the person presses Space on it or clicks it, Then the agent region shows the team detail and no agent terminal, and keyboard focus stays on the row.
2. Given a project row, When the person presses Space on it or clicks it, Then the agent region shows the project detail: the name, the folder as read-only text, the counts, its teams, and the actions New team, New agent, From template, Rename, and Delete project.
3. Given a project row or a team row, When the person presses Enter on it, Then the row expands or collapses, and the selected item does not change.
4. Given a team is the selected item, When the person opens an agent by any route, Then the agent replaces the team in the agent region.
5. Given the Settings tab of the selected agent has changes that are not saved, When the person selects a team or a project, Then the window asks whether to discard the changes, and Cancel keeps the agent, the tab, and the changes.
6. Given one region shows at a time, When the person presses Space on a team row, Then the agent region shows the team detail with Back and keyboard focus on its heading, and Back returns focus to the row.

### US3: Build and keep up the organization from one view (Priority: P1)

The person creates projects, teams, and agents, renames them, starts and stops agents, archives agents, and deletes teams and projects that are not needed, from the Organization view header, a row action menu, or the detail region.

**Why this priority:** the Team view is the only place that creates the CEO, teams, and members today. It cannot go until these actions have a home.

**Independent test:** from the Organization view alone, the person builds the hierarchy of 0002/SC-001 (1 CEO, 2 team leads, 12 members) in under 10 minutes, renames one team, and deletes it. The 7 agents of that team keep running and show in the No team group of their project.

**Scenarios:**

1. Given a project row, When the person picks New team in its row action menu, Then the new team form opens with that project filled in.
2. Given a team row, When the person picks New member in its row action menu, Then the new agent form opens with the member role and that team filled in.
3. Given an agent row, When the person presses F2, types a name that no other agent has, and presses Enter, Then the row shows the new name, every window shows it within 2 seconds, and the agent keeps running without a restart.
4. Given a rename of a team to a name that another team has, ignoring case, When the person presses Enter, Then the field shows the reason, and the old name stays.
5. Given a team with 5 agents, When the person deletes the team and confirms, Then the 5 agents keep their status, have no role, and show in the No team group of their project.
6. Given a project that 3 agents use, When the person asks to delete it, Then the office refuses, names the 3 agents that use it, and changes nothing.
7. Given a running agent with 2 agents below it, When the person picks Stop in its row action menu, Then the window asks whether to stop only the agent or the agent and the 2 below it (0002/FR-007).

### US4: Move an agent or a team (Priority: P2)

The person moves a member to another team, an agent without a role into a team, or a team to another project. Nothing restarts.

**Why this priority:** today the person must delete and create an agent to change its team, and loses its session. US1 and US3 have value without it.

**Independent test:** a running member of team "web" has a Needs you item, and two windows are open. The person moves the member to team "api" with Move to. The member keeps the same CLI process and session, its terminal output goes on, its item stays, and both windows show it under "api" within 2 seconds.

**Scenarios:**

1. Given a member, When the person picks Move to, Then a choice of the other teams and the No team group of the agent's own project shows, with the current place not offered.
2. Given the person picks team "api", When the move is done, Then the agent is a member of "api", its parent is the lead of "api", it stays selected with keyboard focus on its row, and the row scrolls into view.
3. Given a team, When the person moves it to another project or to No project, Then the team, its lead, and its members show under the new place, and each agent keeps its own project.
4. Given the CEO, a team lead, or a temp, When the person opens its row action menu, Then Move to does not show. The team of a lead moves with Move to on the team row, and a lead's role changes with Change lead (US6).
5. Given a lead had sent a directive that waits for a member, When the person moves the member to another team, Then the directive is withdrawn and recorded as 0012/FR-005 says.
6. Given the target team is deleted in another window while the choice is open, When the person confirms, Then the office refuses, the choice shows the reason and the current teams, and nothing changes.
7. Given a report of a member waits in its lead's queue, When the person moves the member to another team, Then the report is withdrawn and recorded in the member's and the old lead's action records (0015/FR-005), and the member's next report goes to its new lead (0015/FR-002).
8. Given the lead of team "web" is on hold and no hold covers team "api", When the person moves a member of "web" to team "api", Then the move is done, the member is still held by a hold of its own, and its action record entry for the move names that hold.
9. Given the lead of team "api" is on hold, When the person moves an agent that is not held into team "api", Then the move is done, the hold of that lead covers the agent (0007/FR-004), and the result of the move names that hold.

### US5: Use the tree with the keyboard and a screen reader (Priority: P1)

The person moves through the tree, opens and selects rows, and runs every row action with the keyboard alone. A screen reader names each row with its kind, status, and counts.

**Why this priority:** every desktop app action must be available from the keyboard (0001/FR-028), and the Team view tree has these keys today.

**Independent test:** with the keyboard alone and 0 pointer actions, the person reaches each row kind, opens an agent, selects a team, renames a project, moves a member, and stops an agent. A screen reader reads the level, the position, the expanded state, the role, the status, and the counts of each row.

**Scenarios:**

1. Given keyboard focus on the tree, When the person presses Up, Down, Home, End, Left, or Right, Then focus moves as FR-008 says, and Tab leaves the tree in one press.
2. Given a row, When the person presses Shift+F10 or the Menu key, Then the row action menu opens with keyboard focus on its first action, and Escape closes it and puts focus back on the row.
3. Given a row, When the person types the first letters of a name, Then focus moves to the next shown row whose name starts with them.
4. Given an agent changes its status, When the tree shows it, Then a screen reader hears the change once.
5. Given the focused row leaves the tree by a delete, the filter, or a change in another window, When it goes, Then focus moves to the next shown row, else the previous shown row, else the parent row, and a screen reader hears that the row left.

### US6: Change a team's lead or an agent's role (Priority: P2)

The person gives a team another lead, makes a member or an agent without a role a lead, or takes the lead role from an agent. Nothing restarts, and no agent gets a notice.

**Why this priority:** today the person must delete and create agents to change a lead, and loses their sessions. US1 to US4 have value without it.

**Independent test:** team "web" has a running lead and 3 running members. The person picks Change lead on the team row, picks a member, keeps the old lead in the team, and confirms. The tree shows the member as the lead with the CEO as its parent, and the old lead and the other members as members under it, in two windows within 2 seconds. No agent restarts, and each agent whose role or parent changed has one action record entry with the person as actor.

**Scenarios:**

1. Given team "web" with a lead and members, When the person picks Change lead on the team row or in the team detail, Then a choice shows each member of "web" and each agent without a role that is not a temp, with the current lead not offered, and asks whether the old lead stays in the team as a member (the default) or leaves it as an agent without a role.
2. Given the person picks a member and keeps the default, When the change is done, Then the member is the lead of "web" with the CEO as its parent, and the old lead and every other member are members with the new lead as their parent.
3. Given the person picks that the old lead leaves the team, When the change is done, Then the old lead is an agent without a role in the No team group of its own project, and its temps stay under it.
4. Given an agent without a role, When the person picks Make lead on its row and picks team "api", Then the same choice of the old lead shows, and on confirm the agent is the lead of "api".
5. Given a member, When the person picks Move to and No team, Then it is an agent without a role; given an agent without a role, When the person moves it into a team, Then it is a member (US4).
6. Given the CEO or a temp, When the person opens its row action menu, Then Make lead and Change lead do not show.
7. Given the old lead of "web" is on hold and stays in the team, When the person confirms a lead change of "web", Then the change is done, the old lead is still on hold, and each other member that only its hold covered is still held by a hold of its own, named in its action record entry.
8. Given team "web" has no member and no agent without a role exists, When the person picks Change lead, Then the choice says that no agent can take the lead and offers no target.
9. Given the chosen agent was moved, archived, or made a lead in another window while the choice is open, When the person confirms, Then the office refuses, the choice shows the reason and the current agents, and nothing changes.

## Requirements

### ADDED

- **FR-001** (US1, US5): WHILE the Organization view shows, THE SYSTEM SHALL show the agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group last WHILE it holds rows; under a project row (or the No project group), its teams in the floor order of 0032 (the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item. The tree SHALL show each change of these values within 2 seconds.
- **FR-002** (US1): THE SYSTEM SHALL show above the tree the search for an agent by name of 0031/A5 and the status filter All, Running, and Needs you, each choice with the number of agents of the project choice and the search that it shows, as text; SHALL show an agent row only WHILE the agent is in the project choice, its name holds the search text (ignoring case), and it meets the filter (Running: a running status; Needs you: an item), with every project, team, group, and agent row above a shown agent row also shown, and the CEO row by the same rule; WHILE the search is empty and the filter is All, SHALL also show every project row of the project choice with its team rows, also when no agent row shows under them; WHILE the search is not empty or the filter is not All, SHALL show every row above a matching agent row expanded, whatever its collapsed state, and WHEN both are cleared, SHALL show each row as the person last left it; SHALL keep the filter per window across switches between middle views and not keep it in the last view; and IF the search is not empty or the filter is not All, and no agent row shows, THEN THE SYSTEM SHALL say that no agent matches and offer one action that clears the search and sets the filter to All.
- **FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as read-only text, its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, its counts, and the actions New member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there.
- **FR-004** (US3): THE SYSTEM SHALL offer in the Organization view header New project, New team, New agent (the temp choice of 0020 included), Create CEO WHILE no CEO exists, From template (0009), and "Resume interrupted" WHILE 0013/FR-001 offers it; and SHALL fill in the place from the row for each add action of a row action menu (FR-007): the project for New team, New agent, and From template on a project row, the team for New member and From template on a team row, and the CEO as the new lead's parent for New team on the CEO row. THE SYSTEM SHALL offer and accept only the roles that 0002/FR-001 allows at a place, and SHALL show the reason that the office gives for a refused create (0002/FR-003).
- **FR-005** (US3): WHEN the person renames a project, a team, or an agent, inline in its row (F2 or Rename in the row action menu) or in the detail region, THE SYSTEM SHALL save the name on Enter and keep the old name on Escape or when keyboard focus leaves the inline field; SHALL accept a name of 1 to 64 characters after the spaces at its ends are removed, unique among the projects, the teams, or the agents of the office without regard to case; IF the office refuses the name, THEN THE SYSTEM SHALL show the reason at the field, announce it, and keep the old name; IF the name changed in another window after the field opened, THEN THE SYSTEM SHALL save nothing and show the newer name at the field; SHALL record an agent's rename in its action record with the person as actor; SHALL show the new name in every window within 2 seconds; and SHALL NOT start, stop, or restart an agent or change a folder, a branch, or a worktree because of a rename.
- **FR-006** (US4, US6): WHEN the person picks Move to on a member or an agent without a role, THE SYSTEM SHALL offer as targets every team and the No team group of the agent's own project, except its current place, each with the name of the agent's new parent, make the agent a member of a chosen team with that team's lead as its parent, or an agent without a role for No team, and move its temps with it; WHEN the person picks Move to on a team, THE SYSTEM SHALL offer every project and No project, except its current place, and move the team with its lead and members. WHEN the person picks Change lead on a team row, in the team detail, or on the lead's agent row, or Make lead on the agent row of a member (for its own team) or of an agent without a role (for a team that the person picks), THE SYSTEM SHALL offer as the new lead each member of the team and each agent without a role that is not a temp, and ask whether the old lead stays in the team as a member (the default) or leaves it as an agent without a role; and on confirm SHALL, as one change, make the new lead the one lead of the team with the CEO as its parent WHILE a CEO exists and no parent otherwise, make every other member of the team, and the old lead when it stays, a member with the new lead as its parent, make an old lead that leaves an agent without a role in the No team group of its own project, and keep each temp under its parent. THE SYSTEM SHALL NOT offer Move to, Change lead, or Make lead for the CEO or a temp, and SHALL NOT offer Move to for a team lead. A change of place SHALL start, stop, or restart no agent, type nothing into any terminal, and send no notice to any agent; SHALL keep each agent's process, session, terminal output, working folder, own project, task text, item, notifications, and the window's selected item and agent tab; SHALL release no hold and keep each agent's hold state as it was: an agent that a hold covered before the change (its own hold or an ancestor's, 0007/FR-004) and that no held ancestor covers after it SHALL keep a hold of its own, with the actor and the reason of the nearest hold that covered it and the added reason that the hold was kept on a change of place, recorded as a hold under 0007/FR-010, shown in the list of held agents of 0007/FR-011, and named in its action record entry for the change, and an agent that the change puts under a held ancestor SHALL be covered by that hold as 0007/FR-004 says, with the hold named in the result of the change; SHALL apply the new tree at once to the rules of 0002/FR-008, 0007/FR-004, 0012/FR-005, 0015/FR-005, 0020/FR-004, and 0035; SHALL be recorded in the action record of each agent whose role or parent changed, or of the moved team's lead, with the person as actor and the old and new team, role, and parent; SHALL show in every window within 2 seconds; and SHALL keep keyboard focus on the changed row and scroll it into view. IF an agent or team is no longer at the place or in the role from which the choice opened, or the office refuses the change, THEN THE SYSTEM SHALL show the reason, show the current targets, and change nothing.
- **FR-007** (US3): THE SYSTEM SHALL open each row action menu on a secondary click on its row, from a menu sign on the row that is for the pointer only, adds no tab stop, and is not an accessible control inside the tree item, and from the keys of FR-008; SHALL offer in a project row's menu New team, New agent, From template, Rename, and Delete project; in a team row's menu New member, From template, Rename, Move to, Change lead, and Delete team; and in an agent row's menu (the CEO row included, which also offers New team) Open, Rename, Move to, Make lead, and Change lead where FR-006 allows them, Start WHILE the agent is not running and not asleep, Wake WHILE it is asleep, Stop (End temp for a temp) WHILE it is running, with the question of 0002/FR-007 for an agent with agents below it, and Archive with the question of 0044/FR-001 for an agent that is not a temp, each with the confirmations that it has today. WHEN the person deletes a team and confirms a question that names the number of agents that lose their team, THE SYSTEM SHALL delete only the team, keep every agent with its status, show its lead and members as agents without a role in the No team group of their own project, each temp under its parent, and apply the new tree at once, with the holds, as FR-006 says for a change of place. IF the agents that an archive or a stop with descendants would affect differ from those that its question named, THEN THE SYSTEM SHALL change nothing and ask again with the current agents. IF the person deletes a project that an agent or a team uses, THEN THE SYSTEM SHALL refuse, name the agents and the teams that use it, and change nothing.
- **FR-008** (US5): THE SYSTEM SHALL expose the tree as one tree with one tab stop, each row as a tree item with its level (its true depth), its position and set size, its expanded state where it has rows below it, and its selected state; SHALL give each agent row an accessible name with its name, role, status, the notes and the hold mark of FR-001, "needs you" with the latest event, its parent's name, and its project when it differs from its place, and each project and team row an accessible name with its kind, name, and counts; SHALL move keyboard focus with Up and Down to the previous and next shown row, Right to expand a collapsed row or else to its first row below, Left to collapse an expanded row or else to its parent row, Escape to collapse an expanded row (as the Team view does today), Home and End to the first and last shown row, and typing to the next row whose name starts with the typed text; SHALL act on Enter and Space as FR-003 and 0031/FR-004 say, on F2 with rename, on Delete with the archive question of FR-007 on an agent row (the End temp question on a temp row) and the delete question on a team or project row, and on Shift+F10 and the Menu key with the row action menu; SHALL make every row action also available in the detail region or the agent region; SHALL expose the status filter as a group of toggle buttons with their pressed state; SHALL keep keyboard focus on a row that stays in the tree, also at a new place; WHEN the focused row leaves the tree for any reason (a delete, the filter or the search, a stop, a dismissed item, a change in another window, or an ended temp), SHALL move focus to the next shown row, else the previous shown row, else the parent row, else the heading of the Organization view, and announce that the row left; and SHALL announce each status change once in the live region of the window, whatever views have a view tab.

### MODIFIED

- **0031/FR-001** (US1): THE SYSTEM SHALL show a navigation region with one row for each middle view, in the fixed order Office, Organization, Needs you, Tasks, Templates, Temps, Schedules, and, apart at the bottom of the region, Notifications, Safety, Settings, and About (0042), each row with the view's name as text, the Organization row with the number of agents in the project choice, the Needs you row with the number of items, and the Notifications row with the number of unread notifications, each number as text; and WHEN the user activates a row, THE SYSTEM SHALL show that middle view. (The Agents row and the Team row are gone. The Organization view replaces both, 0040.)
- **0002/FR-004** (US1): THE SYSTEM SHALL show each agent in the tree of the desktop app's Organization view under its project and its team, with the lead first in its team, the CEO at the top, an agent without a team in the No team group of its project, and a temp under its parent (0040/FR-001), and SHALL name the parent of each agent in its row's accessible name and in its Details tab.
- **0036/FR-001** (US1): The app uses the defaults above, by the operating system it runs on, without the row "Open agent 1 to 9": no app shortcut opens an agent by its position. A stored change for an open agent action is dropped when the app loads it, and the other stored changes stay. (modified by 0040)

### REMOVED

None as a whole requirement. The Agents view and the Team view go with MODIFIED 0031/FR-001 and 0002/FR-004. No requirement of them is lost: every function has a home ([inventory.md](inventory.md)). The open agent shortcuts 1 to 9 go with MODIFIED 0036/FR-001.

### PRESERVED

- **PB-1:** Every function of the Agents view and of the Team view in [inventory.md](inventory.md) stays available in the place that its last column names (0031/PB-1 and 0005/PB-2 under the Terms of this change).
- **PB-2:** The tree rules of 0002/FR-001 stay, also after a change of place: one CEO, one lead per team, a lead's parent is the CEO while one exists, a member's parent is its lead, and a create at a place that the rules do not allow is refused with the allowed roles (0002/FR-003). The question of 0002/FR-007 and the "End temp" wording of 0020 stay as they are. The delete questions of 0002/FR-006 and 0010/FR-005 move to the permanent delete of 0044.
- **PB-3:** An agent cannot rename or move a project, a team, or an agent, or change a lead or a role. Such a request from inside a session is refused, the agent learns the reason, and the refusal is recorded (0002/FR-008, 0002/FR-009). One exception: WHILE the agent switch of 0037 (`agents_edit_definitions`) is on, an agent may rename an agent in its own subtree, as 0037/FR-008 allows as part of a definition change. Every other part of this boundary stays.
- **PB-4:** Showing the Organization view, selecting, expanding, collapsing, filtering, searching, renaming, moving, or changing a lead starts, stops, or restarts no agent (0031/PB-6).
- **PB-5:** Every status shows as text, never color alone, and every action is available from the keyboard (0031/PB-7). The loading, server-not-reachable, and not-authorized states of 0001 show before the regions (0031/PB-5).
- **PB-6:** The agent region header, the Needs you banner, the agent tabs and their keys, and the opening of an agent by a desk, a Needs you item, a notification, the Schedules view, the jump, or the switcher work as before (0031/FR-004, 0031/FR-005).
- **PB-7:** The Office view keeps its behavior (0005, 0032). The status filter of FR-002 does not apply to it.
- **PB-8:** This change adds no app shortcut. It removes only the open agent shortcuts 1 to 9 (MODIFIED 0036/FR-001); every other key of 0036 stays. The region keys, the focus shortcut, and the one-region layout of 0033 work as before.
- **PB-9:** No office data leaves the user's machine (0001/FR-005).

## User experience

**Flow:**

1. The person activates the Organization row in the navigation region. The middle region shows the Organization view: the header with the add actions, the project switcher, the search, the status filter, and the tree.
2. The person reads the counts and picks a filter. The tree shows the matching agents and the rows above them.
3. The person opens an agent with a click or Enter. The agent region shows the agent on the Terminal tab (0031/FR-004).
4. The person selects a project or a team with a click or Space. The agent region shows its detail.
5. The person adds, renames, moves, changes a lead, starts, stops, archives, or deletes from the header, a row action menu, or the detail region. The tree shows the result in every window within 2 seconds.

**Design:** none. [layout.md](layout.md) is a sketch of the regions. The plan adds a fixed design before it builds the visuals.

**Visible states:**

| State | What the person sees | Covered by |
|---|---|---|
| Loading, server not reachable, not authorized | The states of 0001, before the regions. | PB-5 |
| Loading the tree, or the load failed | The loading state, or the reason with Try again, as the Agents view shows them today. | PB-1, Edge cases |
| Empty office | Text that the office has no agents, with Create the first agent, New project, and Create CEO. | FR-004, Edge cases |
| Empty project | A project row with no rows below it; its detail offers New team and New agent. | FR-001, FR-003 |
| Tree with rows | The rows of FR-001 with their counts. | FR-001, US1 scenario 1 |
| Filter or search with no match | The text that no agent matches and the clear action. | FR-002, US1 scenario 4 |
| Agent selected | The agent region of 0031. | FR-003, PB-6 |
| Project or team selected | The detail region. | FR-003, US2 |
| Rename field open, or refused | The field in the row or the detail region; the reason at the field. | FR-005, US3 scenario 4 |
| Move choice open, done, or refused | The choice of targets, each with the new parent; the result, with the hold that now covers the agent or that it keeps as its own; the reason and the current targets. | FR-006, US4 scenarios 6, 8, and 9 |
| Lead choice open, empty, or refused | The members and the agents without a role, with the old lead question; the text that no agent can take the lead; the result, with the holds that it names; the reason and the current agents. | FR-006, US6 scenarios 1, 7, 8, and 9 |
| Confirm questions | The questions of FR-007, asked again when the agents they name changed. | FR-007 |
| Office notice and sweep status | As the Agents view shows them today. | PB-1 |

**Accessibility:**

- The tree, its rows, and its keys follow FR-008. The status filter is a group of toggle buttons with their pressed state.
- Each count and each mark is text, and each row's accessible name holds it (FR-008).
- The row action menu, the Move to choice, and the lead choice close with Escape, and focus goes back to the row (0033/FR-003).
- The window keeps the landmarks of 0031 and the keys, reflow, zoom, contrast, and themes of 0033.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Project (extends 0001) | A named folder that agents and teams use. | name (can now change), folder | Name is unique in the office without regard to case. Teams and agents refer to it. |
| Team (extends 0002) | A group with one lead and zero or more members. | name (can now change), project (can now change), lead (can now change) | Name is unique in the office without regard to case. Always one lead. |
| Agent (extends 0001, 0002) | One agent CLI that the office runs. | name (can now change), team, role, and parent (change by Move to, Change lead, and Make lead) | Its own project does not change by a change of place. Leads at most one team. |
| Action record entry (extends 0001, 0002) | One recorded action. | action now also rename, move, and role change, with the old and new value, and the hold that an agent keeps as its own after a change of place | Actor is the person. Shows in the agent's details. |
| Selected item (extends 0031 Selected agent) | What the agent region shows. | kind (agent, team, or project), identity | One per window or none. Only a selected agent goes into the last view. |
| Status filter | The choice above the tree. | All, Running, or Needs you | One per window. Not kept in the last view. |
| Last view (modified, extends 0003 and 0031) | Where the person left the app. | project choice, selected agent, agent tab, last middle view (Office or Organization) | One per desktop app on the machine. A stored middle view Agents opens the Organization view. |

## Success criteria

### ADDED

- **SC-001:** For each row of [inventory.md](inventory.md), a test shows the function in the place that the row's last column names, 100% of rows.
- **SC-002:** With 30 agents in 3 projects and 6 teams, 4 of them with an item, from the Office view the person shows the Organization view, picks Needs you, and opens the top agent in 2 actions after the view shows, within 5 seconds, in 20 of 20 trials; and in 20 samples with All projects chosen and no search, while agents change status and items come and go, the counts of the filter equal the number of agents in the status bar and the number of items in the Needs you view within 2 seconds, 20 of 20 times.
- **SC-003:** A person builds the hierarchy of 0002/SC-001 (1 CEO, 2 team leads, 12 members) from the Organization view alone, without editing a file, in under 10 minutes.
- **SC-004:** In 10 of 10 moves of a running member to another team, with its terminal in the focused window, the agent keeps the same CLI process and session, shows no restart, its terminal output goes on, its item stays, 0 characters are typed into any terminal, and two open windows show the new place within 2 seconds; and in 5 of 5 moves of a member out from under the hold of its lead, the move is done and the member is still held by a hold of its own, named in its action record entry.
- **SC-005:** In 10 renames of each kind (project, team, agent), every window shows the new name within 2 seconds and 0 agents start, stop, or restart; 10 of 10 renames to a name taken without regard to case show the reason and keep the old name.
- **SC-006:** With the keyboard alone, the person runs each row action on each row kind (CEO, project, team, lead, member, agent without a role, temp) with 0 pointer actions.
- **SC-007:** An automated accessibility scan finds 0 serious or critical violations in the Organization view with every row kind shown, with a filter that matches nothing, with the project detail, with the team detail, with the row action menu open, and with the Move to choice open.
- **SC-008:** With 200 agents in 20 teams and 10 projects, a search or a filter change shows its result within 1 second, a status change shows on its row within 2 seconds, and an arrow key moves the focus mark within 100 ms, in 20 of 20 trials each.
- **SC-009:** With temps 3 deep under a member, each temp row shows under its parent with level 4, 5, and 6, and a screen reader reads those levels, 3 of 3.
- **SC-010:** When the person deletes a team with 5 running agents, 5 of 5 keep running with no restart and show in the No team group of their project within 2 seconds; when the person cancels, 0 change.
- **SC-011:** The existing tests that check a behavior this change keeps pass with only their way into the view changed; each existing test that checks the columns of the Agents view or the nesting of the Team tree is replaced by a test of FR-001 or FR-008 for the same fact, and the plan lists each replaced test, 100% of them; and while the Office view and the Organization view both have a view tab, 20 status changes give exactly 20 announcements (0032/SC-005).

- **SC-012:** In 10 of 10 lead changes of a team with a running lead and 3 running members, the agents keep the same CLI processes and sessions, 0 characters are typed into any terminal, the team has exactly 1 lead with the CEO as its parent and every member has the new lead as its parent in two open windows within 2 seconds, and each agent whose role or parent changed has 1 action record entry with the person as actor; and in 5 of 5 lead changes with the old lead on hold, the old lead is still on hold and every agent that was held before the change is still held after it.
- **SC-013:** After the change, a test presses `Alt+1` to `Alt+9` (`Cmd+1` to `Cmd+9` on macOS) from the window and from a focused terminal, and 0 agents open; the Shortcuts section of Settings lists no open agent action, and a stored value with open agent changes loads with its other changes kept.

### MODIFIED

- **0031/SC-001:** From the Office view, the user shows each of the 11 middle views with 1 action from the navigation region, 10 of 10 times with the keyboard and 10 of 10 times with the pointer, and each view shows its content as before.
- **0002/SC-002:** With 30 agents in 3 levels that run at the same time, the Organization view shows 100% of them in their place of 0040/FR-001, and the accessible name of 100% of the agent rows names the correct parent.
- **0033/SC-004:** At widths of 1440, 1300, 1299, 960, 959, and 360 CSS px, and at 1440 by 900 px with 200% zoom, the window shows 0 sideways scrolling and 0 clipped texts, the user reaches 11 of 11 middle views and the agent region, and 0 texts are smaller than 12 CSS px.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no agents and no projects. | Empty | The Organization view says that the office has no agents and offers Create the first agent, New project, and Create CEO. The Organization row shows 0. |
| A project has no team and no agent. | Empty | Its row shows with counts 0 and no rows below it. Its detail offers New team and New agent. |
| 200 agents, 20 teams, 10 projects. | Boundary | SC-008. Every shown row counts toward the set size and the typeahead, also while it is outside the visible area. |
| Temps nest 3 or more deep, or a team's chain is deep. | Boundary | Each row sits at its true depth (FR-008). A name too long for the row is cut with a visible sign, and the accessible name holds the full name. |
| An agent runs while its place or role changes. | Concurrent | FR-006: nothing restarts, nothing is typed into a terminal, and no agent gets a notice. A waiting directive whose sender is no longer an ancestor is withdrawn and recorded (0012/FR-005). A waiting report whose sender is no longer a child of its parent is withdrawn and recorded, and the next report goes to the new parent (0015/FR-005, 0015/FR-002). An agent-made schedule whose maker lost the target from its subtree is switched off with its off reason (0035). |
| A change of place or a team delete takes an agent out from under the hold of an agent, or puts it under one. | Boundary | The change is done, and no hold is released (FR-006, FR-007). An agent that was held and that no held ancestor covers after the change keeps a hold of its own, named in its action record entry; that hold copies the actor and the reason of the nearest hold that covered the agent, adds that it was kept on a change of place, is recorded as a hold under 0007/FR-010, and shows in the list of held agents of 0007/FR-011; its temps stay under it and stay covered. An agent put under a held ancestor is covered by that hold, and the result names the hold. The office hold covers every agent and does not change. |
| A team delete while its lead is on hold. | Boundary | The lead stays on hold. Each member that only the lead's hold covered keeps a hold of its own, named in its action record entry, with the actor and the reason of the lead's hold and the added reason that it was kept on a change of place, recorded under 0007/FR-010 and shown in the list of 0007/FR-011 (FR-006, FR-007). |
| A team has no member, and no agent without a role exists. | Empty | The lead choice says that no agent can take the lead and offers no target. The person adds a member first, or deletes the team (FR-006). |
| The old lead that stays in the team has temps. | Boundary | Its temps stay under it, now under a member (FR-006). |
| A lead change while a directive of the old lead waits for a member, or a report of a member waits for the old lead. | Concurrent | The directive is withdrawn and recorded (0012/FR-005). The report is withdrawn and recorded, and the next report goes to the new lead (0015/FR-005, 0015/FR-002). |
| The person asks to make the lead of another team the lead of this team. | Invalid | Not offered: an agent leads at most one team. The person first gives the other team a new lead (FR-006). |
| The agent or team moved in another window while the Move to choice is open. | Concurrent | The office refuses, and the choice shows the reason and the current place (FR-006). |
| The agents that a delete or stop question named change in another window before the person confirms. | Concurrent | Nothing changes, and the question asks again with the current agents (FR-007). |
| The name changes in another window while the rename field is open. | Concurrent | Nothing is saved, and the field shows the newer name (FR-005). |
| The moved agent's terminal shows in the focused window. | Boundary | The terminal keeps showing and taking typing. The tree moves the row and keeps it selected. |
| A move target is deleted or renamed in another window while the Move to choice is open. | Concurrent | The office refuses a deleted target, and the choice shows the reason and the current targets. A renamed target shows its new name. |
| A rename to a name that is taken, empty, or longer than 64 characters. | Invalid | The reason shows at the field, and the old name stays (FR-005). |
| Two windows show the Organization view. | Concurrent | Each window keeps its own selected item, expanded rows, and filter. A change in one shows in the other within 2 seconds. Keyboard focus on a row that another window moves follows the row, and that window does not scroll. |
| The selected team or project is deleted in another window. | Concurrent | The agent region says that it was deleted and asks the person to select an item. Keyboard focus that was in the agent region moves to the tree. |
| The person deletes a project that an agent or a team uses. | Invalid | The office refuses, names the agents and the teams that use it, and changes nothing (FR-007). |
| The filter or the search hides the selected item's row. | Boundary | The agent region keeps the selected item, as 0031 does when the project choice hides a row. |
| The Settings tab has changes that are not saved, and the person selects a team or a project. | Failure | The window asks whether to discard the changes. Cancel keeps the agent, the tab, and the changes (US2 scenario 5). |
| The detail region has a name that is not saved, and the person selects another item. | Failure | The same discard question shows. |
| A temp's parent leaves its team (move, lead change, or team delete). | Boundary | The temp stays under its parent. |
| A temp has no parent. | Boundary | It shows in the No team group of its own project, or of No project (FR-001). |
| The focused row leaves the tree. | Boundary | Focus moves as FR-008 says, and a screen reader hears that the row left. |
| The person uses only the keyboard, or a screen reader. | Boundary | FR-008, SC-006, SC-007. |
| The window shows one region at a time (0033). | Boundary | The tree shows alone. Opening an agent shows the agent region as 0033/FR-004 says. Selecting a project or team shows the detail region with Back and focus on its heading, and Back returns focus to the row (FR-003). |
| The server stops, or rejects the token. | Failure, Unauthorized | The states of 0001 show (PB-5). An action sent before shows its failure, and nothing changes. |
| The stored last view names the Agents view. | Boundary | The app opens the Organization view. |
| The stored last view names a selected agent that no longer exists. | Boundary | No item is selected, as in 0031. |

## Assumptions

- **A-1:** The detail region is the agent region of 0031, not a second column inside the middle view, so that the window keeps three regions and the one-region layout of 0033 needs no new rule.
- **A-2:** The view is named "Organization", and its navigation row takes the place of the Agents row in the order of 0031/FR-001. The owner confirmed the name.
- **A-3:** Teams show in the floor order of 0032, the newest team first, so that the tree and the building agree. Projects show by name, as the project list does today. Members show in the order of creation, as the Agents view does today.
- **A-4:** No shortcut opens an agent by its position. The owner sees no need for one with many agents, so the open agent shortcuts 1 to 9 go (MODIFIED 0036/FR-001), and the tree needs no order for them.
- **A-5:** Every row starts expanded in a new window. The expanded state is per window and is not kept in the last view.
- **A-6:** The search matches agent names only, as in the Office view (0031/A5). A team or project name does not match, but its row shows above a matching agent.
- **A-7:** The counts on a project or team row count the agents under it in the project choice, without the search and the filter, so that they stay stable while the person types.
- **A-8:** The CEO row shows only by the rule of FR-002, unlike the CEO floor of the Office view, which always shows.
- **A-9:** With a team or a project selected when the app closes, the next start shows no selected item.
- **A-10:** A rename changes the shown name only. Agents and schedules refer to an agent by its identity, so a rename breaks no link. A running CLI keeps any name it was started with until its next start.
- **A-11:** A report that waits in the old parent's queue when its sender moves is withdrawn and recorded (0015/FR-005). The next report goes to the new parent (0015/FR-002).
- **A-12:** The role changes are: a member becomes an agent without a role, and back, by Move to; a member or an agent without a role becomes a lead by Change lead or Make lead; a lead becomes a member or an agent without a role only by a Change lead that names its successor, so that a team always has one lead. The old lead stays in the team as a member by default, because that keeps its work with the team. The CEO role does not change.
- **A-13:** A team delete keeps each temp under its parent. This needs new behavior of the office: a team delete today removes the place of every agent of the team, temps included.
- **A-14:** The agent row's second line keeps both texts that the Agents view shows today (0003/FR-002): the task line with its age, then the last output line, cut with a visible sign when too long.
- **A-15:** A change of place or a team delete is allowed while a hold covers an agent that it moves, and it never releases a hold, so that a held agent cannot leave its hold as a side effect. An agent that was held (by its own hold or an ancestor's, 0007/FR-004) and that no held ancestor covers after the change keeps a hold of its own, named in its action record entry, with the actor and the reason of the nearest hold that covered it and the added reason that it was kept on a change of place (FR-006). An agent put under a held ancestor is covered by that hold, which is the normal reach of 0007/FR-004, and the result of the change names the hold. The office hold covers every agent and does not change. The owner decided this (Clarifications).
- **A-16:** A change of place types nothing into any terminal and sends no notice to any agent (FR-006). The agent learns its new parent or role from the office state when it next asks. The owner confirmed this.

## Out of scope

- Drag and drop in the tree. Move to is the one way to move, and it works with the keyboard and the pointer.
- Changing the CEO, or giving an agent the CEO role after it was created (A-12 names the role changes of this change).
- A change of a lead or a role by an agent (PB-3).
- The edit of an agent's command, folder, and project (0037).
- Changing a project's folder.
- Selecting more than one row, and actions on many rows at once.
- A new keyboard shortcut for the Organization view.
- Changes to the Office view.
- Changes to the agent tabs. The open work on them lands as it ships (Context).
- Split: proposed 0040 organization view and a separate rename, move, and role change; kept as one, because the owner asked for one screen that replaces both views and put the lead and role change in scope. The change has 11 ADDED and MODIFIED requirements; the lead change shares the rules of a move inside FR-006.

## Clarifications

### Session 2026-12-12

- Q: Keep the open agent shortcuts 1 to 9, in tree order? Answer: no. With many agents the owner sees no need for them. They exist today, so MODIFIED 0036/FR-001 removes them (A-4, PB-8, SC-013).
- Q: Does a move tell the moved agent? Answer: no, a move stays silent toward agents (A-16, FR-006).
- Q: Where does a project or team detail show? Answer: in the right panel, the agent region. While a project or a team is selected there, the region shows that detail and no agent terminal, because the focus is the structure (FR-003).
- Q: Is "Organization" the name of the view? Answer: yes (A-2).
- Q: Is a change of a team's lead or an agent's role after creation in scope? Answer: yes (US6, FR-006, SC-012, A-12).
- Q: Refuse a move or a team delete that takes an agent out from under a hold, or puts it under one? Answer: no, allow it, and keep each agent's hold state as it was. A change of place or a team delete never releases a hold: an agent that was held stays held, with a hold of its own where no held ancestor covers it after the change, named in its action record entry; an agent put under a held ancestor is covered by that hold, and the result names the hold (A-15, FR-006, FR-007). Resolved by the owner, 2026-12-12.
- Q: How does the agent row remove an agent? Answer: by Archive of 0044, which the owner approved (FR-007, Context).

## Deviations

- 2026-12-12, MODIFIED 0031/FR-001: the navigation has no Safety row. The Safety view was removed after this spec was approved (the hold switch moved to Settings), so the bottom rows are Notifications, Settings, and About. Owner decision: the Organization work does not add the Safety view again.
- 2026-12-12, MODIFIED 0031/SC-001 and 0033/SC-004: with no Safety row, the window has 10 middle views, not 11. The tests count 10 of 10 views. This follows from the owner decision above.
- 2026-12-12, capability: the change ships as the new living spec `specs/living/organization-view/SPEC.md`, not into `specs/living/agent-panel/SPEC.md`, which was at its limit of 30 requirements. Its MODIFIED entries replace the text in place in the living specs that hold them. Split approved by the maintainer.
