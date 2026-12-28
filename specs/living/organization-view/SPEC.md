# Organization view

## Intent

The person sees every project, team, and agent of the office in one tree, finds who runs and who needs them, and renames, moves, and changes the lead of projects, teams, and agents from the same place. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0040-organization-screen](../../changes/archive/0040-organization-screen/SPEC.md), with its [inventory](../../changes/archive/0040-organization-screen/inventory.md), [layout](../../changes/archive/0040-organization-screen/layout.md), [replaced tests](../../changes/archive/0040-organization-screen/replaced-tests.md), and [QA report](../../changes/archive/0040-organization-screen/qa-report.md)
- [0097-project-folder](../../changes/archive/0097-project-folder/SPEC.md), with its [QA report](../../changes/archive/0097-project-folder/qa-report.md)
- [0098-simple-create-dialogs](../../changes/archive/0098-simple-create-dialogs/SPEC.md), with its [QA report](../../changes/archive/0098-simple-create-dialogs/qa-report.md); the user stories and the drawings of the dialogs are in that spec

## How to read this file

- An id such as `0040/FR-004` names the requirement `FR-004` of change 0040.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0040/FR-003, by 0097, 0098, and 0101; 0040/FR-004, 0040/FR-006, and 0040/PB-2, by 0098; 0040/FR-001, by 0044 ([Agent archive](../agent-archive/SPEC.md)), 0098, 0101, and 0114; 0040/FR-007, by 0044, 0098, and 0100; 0040/FR-008, by 0044 and 0101 (0100 and 0101: [Memory of projects and teams](../project-team-memory/SPEC.md)); and 0040/PB-3, by 0074 ([Agent hierarchy and directives](../agent-hierarchy/SPEC.md)); each shows its final text and ends with its "(modified by ...)" note.

Requirements of other capabilities that 0040 modified, with their final text there:

| Requirement | Final text is under |
|---|---|
| 0031/FR-001, 0031/SC-001 | [Agent panel](../agent-panel/SPEC.md), Change 0031 |
| 0002/FR-004, 0002/SC-002 | [Agent hierarchy and directives](../agent-hierarchy/SPEC.md), Change 0002 |
| 0033/SC-004 | [Window accessibility](../window-accessibility/SPEC.md), Change 0033 |
| 0036/FR-001 | [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md), Change 0036 |

## Change 0040: Organization view

### Intent

Today the person reads the agents in two middle views: the Agents view lists every agent with its status, and the Team view shows the hierarchy and creates teams and members. Neither view renames or moves anything, and the person goes back and forth between them to see who runs, who needs them, and where an agent sits. This change puts both views into one Organization view: a tree of projects, teams, and agents with a search and a status filter, and the selected project, team, or agent on the right. Every function of the two views keeps a home, and the person can rename and move projects, teams, and agents, and change a team's lead or an agent's role, from the same place.

### Context

- This change was written for the capability `agent-panel` ([living spec](../agent-panel/SPEC.md)). It shipped as the new capability `organization-view`, because `agent-panel` was at its size limit. It also modifies 0002/FR-004 of [Agent hierarchy and directives](../agent-hierarchy/SPEC.md) and 0036/FR-001 of [Configurable shortcuts](../../changes/archive/0036-configurable-shortcuts/SPEC.md).
- The open agent shortcuts 1 to 9 of 0036 (`Alt+1` to `Alt+9`, `Cmd+1` to `Cmd+9` on macOS) exist today. They open the Nth agent of the office's agent list. With many agents a position key does not help, so this change removes them (MODIFIED 0036/FR-001). The switcher and the jump stay. 0003/FR-004 keeps its text: no agent has its own shortcut after this change, so its shortcut clause applies to no key.
- 0044 (agent archive) turns the delete of an agent into an archive. The agent row offers Archive as 0044 defines it, in place of Delete (FR-007). Before 0044 shipped, the row offered the delete of that time in its place, with its questions (0002/FR-006, 0010/FR-005). 0044 shipped as [Agent archive](../agent-archive/SPEC.md).
- 0037 (agent definition edit) changes an agent's name, command, folder, and project, and leaves the role and the parent out. This change owns the role and lead changes (FR-006), so the two do not overlap. The inline rename of an agent (FR-005) uses the name rules of 0037/FR-004; FR-005 adds the inline field and the rename of projects and teams.
- [inventory.md](../../changes/archive/0040-organization-screen/inventory.md) lists every function of the Agents view and of the Team view, where it is now, and where it goes. [layout.md](../../changes/archive/0040-organization-screen/layout.md) is a sketch of the regions, not a design. Both are part of this spec.
- The window keeps the regions of [0031](../../changes/archive/0031-window-regions/SPEC.md). The tree is a middle view. The project or team detail shows in the agent region, in the place of the agent (A-1).
- Other open work changes the agent tabs: the agent definition edit in the Settings tab (0037), the dialog footer and close control, the select control, the preview in the Files tab, and the terminal settings (0038). This change does not redesign them. The agent tabs keep whatever those changes ship.
- This change gives terms of earlier changes a new meaning (Terms): "the Agents view", "the agent list", "a row of the Agents view", "the hierarchy view", and "the Team view" mean the Organization view or an agent row of its tree. With these meanings, these entries keep their text and need no change:
  - 0003/FR-002, 0003/FR-003, 0003/FR-004, 0003/FR-005, 0003/FR-008 (as modified by 0005 and 0031: "the last of the Office view and the Agents view" is the last of the Office view and the Organization view), and 0003 Key entities, Last view (see Key entities).
  - 0031/FR-003 (the project switcher and the search show above the Organization view), 0031/FR-004 (Space on an agent row of the tree selects the agent), 0031/FR-005 ("WHILE no agent is selected" means while the window has no selected item, see Terms), 0031/PB-1, 0031/PB-2 (the hierarchy view is the Organization view), 0031/SC-005, and 0031/SC-007.
  - 0033 Terms, Origin (a row of the Agents view is an agent row of the tree), 0033/FR-002, and 0033/SC-002.
  - 0005/FR-002, 0005/FR-003 ("the order of the Agents view" is the order of FR-001), 0005/FR-007 ("the same result as in the Agents view" compares with the status filter on All), 0005/PB-2, and 0005/SC-001 to 0005/SC-006.
  - 0032/PB-1, 0032/PB-2, 0032/SC-001, and 0032/SC-005.
  - 0024/FR-020 (`asks permission` and `compacting` show on the agent row), 0027/PB-7, 0029/PB-5, 0013/FR-001 (the "Resume interrupted" action shows in the Organization view header), and 0002/PB-1 ("outside the hierarchy" is the No team group of FR-001).
- The requirements describe behavior only. The plan decides how to build them.

### Terms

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

### Requirements

- **0040/FR-001** (US1, US5): WHILE the Organization view shows, THE SYSTEM SHALL show the active agents of the project choice in a tree with, at level 1, the CEO row first, then one project row per project in the order of the project list (by name, ignoring case), then the No project group WHILE it holds rows, then the Archived group last WHILE it holds rows (0044/FR-005); under a project row (or the No project group), its teams in the order of the floors inside a project group (0005/FR-003, the newest team first), then a No team group WHILE the project has agents without a team; under a team row, its lead first WHILE it has one, then its members in the order of creation; under an agent row, its temps, and the temps of those temps at the next level, also when the parent is a member of a team; an agent without a team, and a temp without a parent, in the No team group of its own project, or of No project WHILE it has no project; and a team's lead or member whose own project differs from the team's project under that team, with its own project as text on its row. WHILE one project is chosen, THE SYSTEM SHALL show the row of another project, or the No project group, only above a shown agent row, and SHALL count in it only the agents of the project choice. Each agent row SHALL show the agent's name, "CEO", "lead", or "temp" where it applies, its status as text with a glyph and the notes `asks permission` and `compacting` (0024/FR-020), "On hold" while the agent is on hold, or "held by" and the ancestor's name while the hold of an ancestor covers it (0007/FR-004), a Needs you mark while it has an item, and a second line with the task line and its age (0011/FR-001) followed by the last output line, or the last output line alone while it has no task text. Each project and team row SHALL show its name and, as text, the number of agents under it in the project choice, the number of them that are running, and the number of them with an item, without archived agents, and the memory mark of 0101/FR-006 WHILE it applies. The tree SHALL show each change of these values within 2 seconds. (modified by 0044, 0098, 0101) (modified by 0114)
- **0040/FR-002** (US1): THE SYSTEM SHALL show above the tree the search for an agent by name of 0031/A5 and the status filter All, Running, and Needs you, each choice with the number of agents of the project choice and the search that it shows, as text; SHALL show an agent row only WHILE the agent is in the project choice, its name holds the search text (ignoring case), and it meets the filter (Running: a running status; Needs you: an item), with every project, team, group, and agent row above a shown agent row also shown, and the CEO row by the same rule; WHILE the search is empty and the filter is All, SHALL also show every project row of the project choice with its team rows, also when no agent row shows under them; WHILE the search is not empty or the filter is not All, SHALL show every row above a matching agent row expanded, whatever its collapsed state, and WHEN both are cleared, SHALL show each row as the person last left it; SHALL keep the filter per window across switches between middle views and not keep it in the last view; and IF the search is not empty or the filter is not All, and no agent row shows, THEN THE SYSTEM SHALL say that no agent matches and offer one action that clears the search and sets the filter to All.
- **0040/FR-003** (US1, US2): WHEN the person clicks a project or team row or presses Space on it, THE SYSTEM SHALL make it the selected item and show in the agent region, as the detail region: for a project, its name with Rename, its folder as text with Change folder (0097/FR-001), its counts of FR-001, its teams, and the actions New team, New agent, From template, and Delete project; for a team, its name with Rename, its project with Move to, its lead with its status and Change lead, or "no lead" with Add lead WHILE it has none, its counts, and the actions Add member, From template, and Delete team; WHILE a project or a team is the selected item, THE SYSTEM SHALL show its detail in the agent region in two detail tabs, Overview, which shows first and holds what this requirement names for the item and the memory line of 0101/FR-006, and Memory (0101/FR-001), and no agent terminal and no agent tab, and SHALL keep every agent running as before; WHILE the three regions show, THE SYSTEM SHALL keep keyboard focus on the row, and WHILE one region shows at a time, SHALL show the detail region with Back and move keyboard focus to its heading, where Back returns focus to the row. WHEN the person presses Enter on a project, team, or group row, THE SYSTEM SHALL expand or collapse it; a click or Space on a group row changes no selection. WHEN the person opens or selects an agent by any route (0031/FR-004), THE SYSTEM SHALL make that agent the selected item in place of a team or project. WHEN an item becomes the selected item by any route, THE SYSTEM SHALL expand the rows above it once, keep a later collapse by the person, and scroll its row into view; and WHILE the Organization view shows the selected item's row, SHALL mark it as selected with a sign that is not color alone. THE SYSTEM SHALL keep a selected agent in the last view and SHALL NOT keep a selected team or project there. (modified by 0097, 0098, 0101)
- **0040/FR-004** (US3): THE SYSTEM SHALL offer in the Organization view header New project, New team, New agent (the temp choice of 0020 included), Create CEO WHILE no CEO exists, From template (0009), and "Resume interrupted" WHILE 0013/FR-001 offers it; and SHALL fill in the place from the row for each add action of a row action menu (FR-007): the project for New team, New agent, and From template on a project row, the team for Add lead, Add member, and From template on a team row; New team on the CEO row fills in no project. THE SYSTEM SHALL offer and accept only the roles that 0002/FR-001 allows at a place, and SHALL show the reason that the office gives for a refused create (0002/FR-003). (modified by 0098)
- **0040/FR-005** (US3): WHEN the person renames a project, a team, or an agent, inline in its row (F2 or Rename in the row action menu) or in the detail region, THE SYSTEM SHALL save the name on Enter and keep the old name on Escape or when keyboard focus leaves the inline field; SHALL accept a name of 1 to 64 characters after the spaces at its ends are removed, unique among the projects, the teams, or the agents of the office without regard to case; IF the office refuses the name, THEN THE SYSTEM SHALL show the reason at the field, announce it, and keep the old name; IF the name changed in another window after the field opened, THEN THE SYSTEM SHALL save nothing and show the newer name at the field; SHALL record an agent's rename in its action record with the person as actor; SHALL show the new name in every window within 2 seconds; and SHALL NOT start, stop, or restart an agent or change a folder, a branch, or a worktree because of a rename.
- **0040/FR-006** (US4, US6): WHEN the person picks Move to on a member or an agent without a role, THE SYSTEM SHALL offer as targets every team and the No team group of the agent's own project, except its current place, each with the name of the agent's new parent, make the agent a member of a chosen team with the parent that 0002/FR-001 gives, or an agent without a role for No team, and move its temps with it; WHEN the person picks Move to on a team, THE SYSTEM SHALL offer every project and No project, except its current place, and move the team with its lead and members. WHEN the person picks Change lead, which shows only for a team with a lead, on a team row, in the team detail, or on the lead's agent row, or Make lead on the agent row of a member (for its own team) or of an agent without a role (for a team that the person picks), THE SYSTEM SHALL, for a team without a lead, make the agent its lead with no question about an old lead (0098/FR-004), and, for a team with a lead, offer as the new lead each member of the team and each agent without a role that is not a temp, and ask whether the old lead stays in the team as a member (the default) or leaves it as an agent without a role; and on confirm SHALL, as one change, make the new lead the one lead of the team with the CEO as its parent WHILE a CEO exists and no parent otherwise, make every other member of the team, and the old lead when it stays, a member with the new lead as its parent, make an old lead that leaves an agent without a role in the No team group of its own project, and keep each temp under its parent. THE SYSTEM SHALL NOT offer Move to, Change lead, or Make lead for the CEO or a temp, and SHALL NOT offer Move to for a team lead. A change of place SHALL start, stop, or restart no agent, type nothing into any terminal, and send no notice to any agent; SHALL keep each agent's process, session, terminal output, working folder, own project, task text, item, notifications, and the window's selected item and agent tab; SHALL release no hold and keep each agent's hold state as it was: an agent that a hold covered before the change (its own hold or an ancestor's, 0007/FR-004) and that no held ancestor covers after it SHALL keep a hold of its own, with the actor and the reason of the nearest hold that covered it and the added reason that the hold was kept on a change of place, recorded as a hold under 0007/FR-010, shown in the list of held agents of 0007/FR-011, and named in its action record entry for the change, and an agent that the change puts under a held ancestor SHALL be covered by that hold as 0007/FR-004 says, with the hold named in the result of the change; SHALL apply the new tree at once to the rules of 0002/FR-008, 0007/FR-004, 0012/FR-005, 0015/FR-005, 0020/FR-004, and 0035; SHALL be recorded in the action record of each agent whose role or parent changed, or of the moved team's lead, with the person as actor and the old and new team, role, and parent; SHALL show in every window within 2 seconds; and SHALL keep keyboard focus on the changed row and scroll it into view. IF an agent or team is no longer at the place or in the role from which the choice opened, or the office refuses the change, THEN THE SYSTEM SHALL show the reason, show the current targets, and change nothing. (modified by 0098)
- **0040/FR-007** (US3): THE SYSTEM SHALL open each row action menu on a secondary click on its row, from a menu sign on the row that is for the pointer only, adds no tab stop, and is not an accessible control inside the tree item, and from the keys of FR-008; SHALL offer in a project row's menu New team, New agent, From template, Rename, and Delete project; in a team row's menu Add lead WHILE the team has none, Add member, From template, Rename, Move to, Change lead WHILE the team has a lead, and Delete team; in an active agent row's menu (the CEO row included, which also offers New team) Open, Rename, Move to, Make lead, and Change lead where FR-006 allows them, Start WHILE the agent is not running and not asleep, Wake WHILE it is asleep, Stop (End temp for a temp) WHILE it is running, with the question of 0002/FR-007 for an agent with agents below it, and Archive with the question of 0044/FR-001 for an agent that is not a temp, each with the confirmations that it has today; and in an archived agent row's menu Open, Restore, and Delete permanently with the count of 0002/FR-006 and the worktree question of 0010/FR-005 (0044/FR-005, 0044/FR-007). WHEN the person deletes a team and confirms a question that names the number of agents that lose their team and the number of memory entries of the team, THE SYSTEM SHALL delete only the team and its memory entries (0100/FR-007), keep every agent with its status, show its lead and members as agents without a role in the No team group of their own project, each temp under its parent, and apply the new tree at once, with the holds, as FR-006 says for a change of place. IF the agents that an archive, a permanent delete, or a stop with descendants would affect differ from those that its question named, or a delete of a project or a team would remove another number of memory entries than its question named, THEN THE SYSTEM SHALL change nothing and ask again with the current agents. IF the person deletes a project that an agent or a team uses, archived ones included, THEN THE SYSTEM SHALL refuse, name the agents and the teams that use it with each archived one marked as archived, and change nothing. (modified by 0044, 0098, 0100)
- **0040/FR-008** (US5): THE SYSTEM SHALL expose the tree as one tree with one tab stop, each row as a tree item with its level (its true depth), its position and set size, its expanded state where it has rows below it, and its selected state; SHALL give each agent row an accessible name with its name, role, status, the notes and the hold mark of FR-001, "needs you" with the latest event, its parent's name, and its project when it differs from its place, and each project and team row an accessible name with its kind, name, and counts, and with the numbers of the memory mark as words WHILE it shows (0101/FR-006); SHALL move keyboard focus with Up and Down to the previous and next shown row, Right to expand a collapsed row or else to its first row below, Left to collapse an expanded row or else to its parent row, Escape to collapse an expanded row (as the Team view does today), Home and End to the first and last shown row, and typing to the next row whose name starts with the typed text; SHALL act on Enter and Space as FR-003 and 0031/FR-004 say, on F2 with rename, on Delete with the archive question of FR-007 on an active agent row, the permanent delete question of 0044/FR-007 on an archived agent row, the End temp question on a temp row, and the delete question on a team or project row, and on Shift+F10 and the Menu key with the row action menu; SHALL make every row action also available in the detail region or the agent region; SHALL expose the status filter as a group of toggle buttons with their pressed state; SHALL keep keyboard focus on a row that stays in the tree, also at a new place; WHEN the focused row leaves the tree for any reason (a delete, the filter or the search, a stop, a dismissed item, a change in another window, or an ended temp), SHALL move focus to the next shown row, else the previous shown row, else the parent row, else the heading of the Organization view, and announce that the row left; and SHALL announce each status change once in the live region of the window, whatever views have a view tab. (modified by 0044, 0101)

### Preserved behaviors

- **0040/PB-1:** Every function of the Agents view and of the Team view in [inventory.md](../../changes/archive/0040-organization-screen/inventory.md) stays available in the place that its last column names (0031/PB-1 and 0005/PB-2 under the Terms of this change).
- **0040/PB-2:** The tree rules of 0002/FR-001 stay, also after a change of place: one CEO, at most one lead per team, a lead's parent is the CEO while one exists, a member's parent is its lead, or the parent that 0002/FR-001 gives WHILE the team has none, and a create at a place that the rules do not allow is refused with the allowed roles (0002/FR-003). The question of 0002/FR-007 and the "End temp" wording of 0020 stay as they are. The delete questions of 0002/FR-006 and 0010/FR-005 move to the permanent delete of 0044. (modified by 0098)
- **0040/PB-3:** An agent cannot rename or move a project, a team, or an agent, or change a lead or a role, except through the requests of 0074. Every other request of this kind from inside a session is refused, the agent learns the reason, and the refusal is recorded (0002/FR-008, 0002/FR-009). Two exceptions: WHILE the agent switch of 0037 (`agents_edit_definitions`) is on, an agent may rename an agent in its own subtree, as 0037/FR-008 allows as part of a definition change; and WHILE the structure switch of 0074 is on, a CEO may rename projects and teams, move teams, change the lead of a team, and move agents of its own subtree, and a team lead may rename members of its own team, as 0074/FR-002 and 0074/FR-003 allow, with no change of an agent's role to CEO. Every other part of this boundary stays. (modified by 0074)
- **0040/PB-4:** Showing the Organization view, selecting, expanding, collapsing, filtering, searching, renaming, moving, or changing a lead starts, stops, or restarts no agent (0031/PB-6).
- **0040/PB-5:** Every status shows as text, never color alone, and every action is available from the keyboard (0031/PB-7). The loading, server-not-reachable, and not-authorized states of 0001 show before the regions (0031/PB-5).
- **0040/PB-6:** The agent region header, the Needs you banner, the agent tabs and their keys, and the opening of an agent by a desk, a Needs you item, a notification, the Schedules view, the jump, or the switcher work as before (0031/FR-004, 0031/FR-005).
- **0040/PB-7:** The Office view keeps its behavior (0005, 0032). The status filter of FR-002 does not apply to it.
- **0040/PB-8:** This change adds no app shortcut. It removes only the open agent shortcuts 1 to 9 (MODIFIED 0036/FR-001); every other key of 0036 stays. The region keys, the focus shortcut, and the one-region layout of 0033 work as before.
- **0040/PB-9:** No office data leaves the user's machine (0001/FR-005).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Project (extends 0001) | A named folder that agents and teams use. | name (can now change), folder | Name is unique in the office without regard to case. Teams and agents refer to it. |
| Team (extends 0002) | A group with one lead and zero or more members. | name (can now change), project (can now change), lead (can now change) | Name is unique in the office without regard to case. Always one lead. |
| Agent (extends 0001, 0002) | One agent CLI that the office runs. | name (can now change), team, role, and parent (change by Move to, Change lead, and Make lead) | Its own project does not change by a change of place. Leads at most one team. |
| Action record entry (extends 0001, 0002) | One recorded action. | action now also rename, move, and role change, with the old and new value, and the hold that an agent keeps as its own after a change of place | Actor is the person. Shows in the agent's details. |
| Selected item (extends 0031 Selected agent) | What the agent region shows. | kind (agent, team, or project), identity | One per window or none. Only a selected agent goes into the last view. |
| Status filter | The choice above the tree. | All, Running, or Needs you | One per window. Not kept in the last view. |
| Last view (modified, extends 0003 and 0031) | Where the person left the app. | project choice, selected agent, agent tab, last middle view (Office or Organization) | One per desktop app on the machine. A stored middle view Agents opens the Organization view. |

### Success criteria

- **0040/SC-001:** For each row of [inventory.md](../../changes/archive/0040-organization-screen/inventory.md), a test shows the function in the place that the row's last column names, 100% of rows.
- **0040/SC-002:** With 30 agents in 3 projects and 6 teams, 4 of them with an item, from the Office view the person shows the Organization view, picks Needs you, and opens the top agent in 2 actions after the view shows, within 5 seconds, in 20 of 20 trials; and in 20 samples with All projects chosen and no search, while agents change status and items come and go, the counts of the filter equal the number of agents in the status bar and the number of items in the Needs you view within 2 seconds, 20 of 20 times.
- **0040/SC-003:** A person builds the hierarchy of 0002/SC-001 (1 CEO, 2 team leads, 12 members) from the Organization view alone, without editing a file, in under 10 minutes.
- **0040/SC-004:** In 10 of 10 moves of a running member to another team, with its terminal in the focused window, the agent keeps the same CLI process and session, shows no restart, its terminal output goes on, its item stays, 0 characters are typed into any terminal, and two open windows show the new place within 2 seconds; and in 5 of 5 moves of a member out from under the hold of its lead, the move is done and the member is still held by a hold of its own, named in its action record entry.
- **0040/SC-005:** In 10 renames of each kind (project, team, agent), every window shows the new name within 2 seconds and 0 agents start, stop, or restart; 10 of 10 renames to a name taken without regard to case show the reason and keep the old name.
- **0040/SC-006:** With the keyboard alone, the person runs each row action on each row kind (CEO, project, team, lead, member, agent without a role, temp) with 0 pointer actions.
- **0040/SC-007:** An automated accessibility scan finds 0 serious or critical violations in the Organization view with every row kind shown, with a filter that matches nothing, with the project detail, with the team detail, with the row action menu open, and with the Move to choice open.
- **0040/SC-008:** With 200 agents in 20 teams and 10 projects, a search or a filter change shows its result within 1 second, a status change shows on its row within 2 seconds, and an arrow key moves the focus mark within 100 ms, in 20 of 20 trials each.
- **0040/SC-009:** With temps 3 deep under a member, each temp row shows under its parent with level 4, 5, and 6, and a screen reader reads those levels, 3 of 3.
- **0040/SC-010:** When the person deletes a team with 5 running agents, 5 of 5 keep running with no restart and show in the No team group of their project within 2 seconds; when the person cancels, 0 change.
- **0040/SC-011:** The existing tests that check a behavior this change keeps pass with only their way into the view changed; each existing test that checks the columns of the Agents view or the nesting of the Team tree is replaced by a test of FR-001 or FR-008 for the same fact, and the plan lists each replaced test, 100% of them; and while the Office view and the Organization view both have a view tab, 20 status changes give exactly 20 announcements (0032/SC-005).

- **0040/SC-012:** In 10 of 10 lead changes of a team with a running lead and 3 running members, the agents keep the same CLI processes and sessions, 0 characters are typed into any terminal, the team has exactly 1 lead with the CEO as its parent and every member has the new lead as its parent in two open windows within 2 seconds, and each agent whose role or parent changed has 1 action record entry with the person as actor; and in 5 of 5 lead changes with the old lead on hold, the old lead is still on hold and every agent that was held before the change is still held after it.
- **0040/SC-013:** After the change, a test presses `Alt+1` to `Alt+9` (`Cmd+1` to `Cmd+9` on macOS) from the window and from a focused terminal, and 0 agents open; the Shortcuts section of Settings lists no open agent action, and a stored value with open agent changes loads with its other changes kept.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no agents and no projects. | Empty | The Organization view says that the office has no agents and offers Create the first agent, New project, and Create CEO. The Organization row shows 0. |
| A project has no team and no agent. | Empty | Its row shows with counts 0 and no rows below it. Its detail offers New team and New agent. |
| 200 agents, 20 teams, 10 projects. | Boundary | SC-008. Every shown row counts toward the set size and the typeahead, also while it is outside the visible area. |
| Temps nest 3 or more deep, or a team's chain is deep. | Boundary | Each row sits at its true depth (FR-008). A name too long for the row is cut with a visible sign, and the accessible name holds the full name. |
| An agent runs while its place or role changes. | Concurrent | FR-006: nothing restarts, nothing is typed into a terminal, and no agent gets a notice. A waiting directive whose sender is no longer an ancestor is withdrawn and recorded (0012/FR-005). A waiting report whose receiver is no longer above its sender is withdrawn and recorded, and the next report goes to the new parent (0015/FR-005, 0015/FR-002). An agent-made schedule whose maker lost the target from its subtree is switched off with its off reason (0035). |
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

### Assumptions

- **A-1:** The detail region is the agent region of 0031, not a second column inside the middle view, so that the window keeps three regions and the one-region layout of 0033 needs no new rule.
- **A-2:** The view is named "Organization", and its navigation row takes the place of the Agents row in the order of 0031/FR-001. The owner confirmed the name.
- **A-3:** Teams show in the order of the floors inside a project group (0005/FR-003, as modified by 0114), the newest team first, so that the tree and the building agree. Projects show by name, as the project list does today. Members show in the order of creation, as the Agents view does today.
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

### Notes from Deviations

- 2026-12-12, MODIFIED 0031/FR-001: the navigation has no Safety row. The Safety view was removed after this spec was approved (the hold switch moved to Settings), so the bottom rows are Notifications, Settings, and About. Owner decision: the Organization work does not add the Safety view again.
- 2026-12-12, MODIFIED 0031/SC-001 and 0033/SC-004: with no Safety row, the window has 10 middle views, not 11. The tests count 10 of 10 views. This follows from the owner decision above.
- 2026-12-12, capability: the change ships as the new living spec `specs/living/organization-view/SPEC.md`, not into `specs/living/agent-panel/SPEC.md`, which was at its limit of 30 requirements. Its MODIFIED entries replace the text in place in the living specs that hold them. Split approved by the maintainer.

## Change 0097: Folder of a project

### Context

A project has a name and a folder. The person can rename it, but its folder is read-only text: when the folder moves on the disk, or was wrong from the start, the only way out is to make the project again and move every agent. This change lets the person pick another folder for a project where its folder shows, and says before the save what that does to the agents that work there.

| Fact before this change | Source |
|---|---|
| The detail region of a project shows its folder as read-only text. No request changes it. | 0040/FR-003 |
| An agent without a working folder of its own starts in the folder of its project. | 0001/FR-012 |
| A session that started in another folder is not continued; the next start is a new session with the reason. | 0037/FR-007 |
| A directive or a report to an asleep agent whose last session cannot be continued is refused. The person's wake, a schedule, and the CEO's wake start a new session instead. | 0059/FR-001, 0018/FR-007, 0025/FR-010, 0088/FR-008 |
| "Open with editor" opens the folder of the project of the agent, also when the Files tab shows another folder. | 0043/FR-005 |
| A CEO reads the id and the name of each project, not its folder. | 0074/FR-001 |
| An agent with its own worktree works in that worktree, whatever the folder of its project is. | 0037/FR-006 |
| A project folder must be an absolute path. An import may bring a path of another system. | 0001/FR-013, 0061 |

### Terms

| Term | Meaning |
|---|---|
| Folder agent | An agent of the project, archived ones and temps included, that has neither a working folder of its own nor its own worktree, so it starts in the folder of the project. An agent made from a template without a working folder is one. |
| Moved session | The last session of a folder agent, when it started in another folder than the folder of the project now. |

### Requirements

- **0097/FR-001** (US1): WHEN the person activates "Change folder" in the detail region of a project, THE SYSTEM SHALL open a dialog with the folder of the project in a folder field with the choose-folder button of 0041, the folder agents by name with their status, and the sentences of the User experience that apply; WHEN the person saves, THE SYSTEM SHALL change the folder of the project and no other value, start, stop, or restart no agent, move or change no file, show the new folder in every window within 2 seconds, and add one entry to the action record of each folder agent with the old folder, the new folder, and the actor; and IF the new path is not absolute, does not name an existing folder, or the folder of the project changed after the dialog opened, THEN THE SYSTEM SHALL change nothing and show the reason at the field, with the newer folder in the last case.
- **0097/FR-002** (US1): WHILE a folder agent runs in a session that started before the change, THE SYSTEM SHALL keep the folder of that session for everything that belongs to the running session (its terminal, its Files tab, and the "Open with editor" button of that tab), and SHALL use the new folder from the next start of the agent.
- **0097/FR-003** (US1): WHILE the folder of a project does not exist on this machine, THE SYSTEM SHALL say so as text beside the folder in the detail region, with "Change folder" as the way out.
- **0097/FR-004** (US1): WHEN a directive or a report wakes an asleep folder agent whose last session is a moved session, THE SYSTEM SHALL start the agent in a new session in the folder of the project now, as the person's wake does (0018/FR-007), with the reason in the wake entry, and SHALL refuse nothing for that reason; the same SHALL hold for an agent that is going to sleep and for an agent that ran during the change and fell asleep later.

The entries that this change modified have their final text under their own change: 0040/FR-003 above, 0002/FR-008, 0074/FR-001, and 0074/FR-005 in [Agent hierarchy and directives](../agent-hierarchy/SPEC.md), 0018/FR-005, 0059/FR-001, and 0059/FR-004 in [Idle sleep](../idle-sleep/SPEC.md), 0043/FR-005 and 0043/FR-007 in [Open with editor](../open-with-editor/SPEC.md), and 0009/FR-002 in [Agent templates](../agent-templates/SPEC.md).

### Preserved behaviors

- **0097/PB-1:** An agent with a working folder of its own, and an agent with its own worktree, start in the same folder before and after the change (0037/FR-006).
- **0097/PB-2:** A session that started in another folder is not continued: a wake or a resume starts a new session with the reason, and a pick of that session is refused (0037/FR-007).
- **0097/PB-3:** The working folder of an agent itself still changes only while the agent is not running (0037/FR-003).
- **0097/PB-4:** The new project form keeps its fields, checks, and messages (0040/FR-004).

### User experience

- Entry: "Change folder" beside the folder in the detail region of a project. The row action menu of a project does not get it.
- States: open, saving (the button is off), refused (reason at the field, announced), saved (the dialog closes, focus goes back to "Change folder", and the window announces "Folder of Site changed.").
- The list of folder agents is a list for a screen reader too, with the status of each agent as text. When it is long, it scrolls inside the dialog, and the keyboard reaches and scrolls it.
- "This folder does not exist on this machine." is the description of the "Change folder" button, so a screen reader reads it with the button. It is not announced on its own when it appears.

The project in the detail region:

```text
[folder icon] Project Site
Name     Site
Folder   /work/site                 [Change folder]
         This folder does not exist on this machine.     (only when it is so)
Agents   4 agents, 1 running
```

The dialog, with folder agents in each status:

```text
+-- Change folder of Site -------------------------- x -+
| Folder                                                |
| [/work/site-new                      ] [Choose]       |
|                                                       |
| 4 agents start in this folder:                        |
|   Bo, working       keeps the old folder until its    |
|                     next start                        |
|   Cy, stopped                                         |
|   Ed, asleep        the next wake, also by a          |
|                     directive, starts a new session   |
|   Di, archived                                        |
| Their next start is a new session: a session from the |
| old folder cannot be continued.                       |
| Agents with their own folder or worktree do not       |
| change. No file is moved.                             |
|-------------------------------------------------------|
| [Save folder] [Cancel]                                |
+-------------------------------------------------------+
```

With no folder agent, the dialog says "No agent starts in this folder." in place of the list.

The item in Needs you for a CEO:

```text
Ada (CEO) asks to change the folder of project Site
  from  /work/site
  to    /work/site-new
  Affects: Bo (working), Cy (stopped), Ed (asleep), Di (archived)
  [Accept] [Decline]
```

### Success criteria

- **0097/SC-001:** After a change, a stopped folder agent and a restarted folder agent start in the new folder (2 of 2), and an agent with its own folder and one with its own worktree start in their old folder (2 of 2).
- **0097/SC-002:** While a folder agent runs, a change of the folder leaves the same process and session (1 of 1), its Files tab shows the old folder until the session ends (1 of 1), and its next start is a new session with the reason (1 of 1).
- **0097/SC-003:** Each of 4 refused saves (a relative path, a path that does not exist, a path that is a file, a folder changed in another window) changes 0 values and shows its reason.
- **0097/SC-004:** A request of a CEO changes 0 values before accept and the shown folder after accept (1 of 1); the same request of a team lead, a member, and a temp is refused and recorded (3 of 3).
- **0097/SC-005:** After a change, the first wake of an asleep folder agent by each of 5 wakers (the person, a directive, a report, a schedule, its CEO) starts a new session in the new folder with the reason (5 of 5), 0 of them is refused, and, for an agent without a startup prompt, the directive, the report, and the scheduled directive are typed there (3 of 3); a directive to an asleep agent whose session cannot be continued for another reason is refused as today (1 of 1).
- **0097/SC-006:** While a folder agent runs, "Open with editor" opens the folder that its Files tab shows (1 of 1), and the folder that a CEO reads in the structure is accepted as the current folder of its request (1 of 1).
- **0097/SC-007:** An automated accessibility scan finds 0 serious or critical violations in the open dialog, and the person reaches and saves the change with the keyboard alone.

### Edge cases

- The new folder is the current one: the save closes the dialog and records nothing.
- An asleep folder agent: the first wake by anyone starts a new session with the reason (FR-004). The dialog lists it as asleep and says so before the save.
- An asleep folder agent with a startup prompt: the new session shows that prompt without Enter, and a waiting directive or report waits behind it, as in every new session (0012/FR-002). It is withdrawn after 10 minutes with the reason, unless the person sends or clears the prompt before that (0012/FR-005).
- An answer from Needs you wakes such an agent: the answer is withdrawn, because the agent started a new session (0055/FR-003).
- The new session of such a wake ends by itself in the check period: nothing starts again, and the waiting entries are withdrawn with the reason (0059/FR-004).
- A folder agent starts between the opening of the dialog and the save: the start uses either the old or the new folder, never a mix (0037/FR-005).
- The project is deleted in another window: the dialog closes with the message that a delete dialog gives today.
- The path came from another system through an import: it shows as text with the sentence of FR-003, and the person picks a folder of this machine.
- The folder agents differ at acceptance from those that the item of a CEO shows: the item is stale and changes nothing (0074/FR-005).

### Assumptions

- **0097/A1:** The change is allowed while folder agents run. A lock would make the person stop a whole project for a change that only the next start uses.
- **0097/A2:** A folder that does not exist is refused here, although the new project form takes one: here agents already depend on the folder.
- **0097/A3:** The CEO needs the person for this change, because it touches agents that hold secret grants, whose folder a CEO may not change alone (0037/FR-008).
- **0097/A4:** 0098 also changes 0040/FR-003 and 0002/FR-008. The change that ships second takes the text of the first one with its own clause.
- **0097/A5:** Only a moved session gets a new session from a directive or a report. Every other reason why a session cannot be continued keeps the refusal of 0059, because there the person or the CLI has something to repair.


## Change 0098: Create a project, a team, and an agent one at a time

### Terms

| Term | Meaning |
|---|---|
| Team without a lead | A team that has no lead yet. It can have members. |
| Place | What the New agent dialog says about where the agent goes: CEO, lead of a team, member of a team, or none. |

### Requirements

- **0098/FR-001** (US1): THE SYSTEM SHALL ask in the new project form only for the name and the folder, and in the new team form only for the name and the project, with "No project" as a choice and the project of the row filled in; and SHALL say in the new team form that a lead and members are added after it.
- **0098/FR-002** (US1): THE SYSTEM SHALL use the new agent form (0047) for every agent that the person creates without a template: New agent, Add lead, Add member, and Create CEO; WHERE the form has a place, it SHALL show the place as fixed text, SHALL show the project of a team as fixed text in place of the project choice, and SHALL leave out the temporary agent choice; and every other field, check, and refusal message SHALL be the same as for New agent.
- **0098/FR-003** (US1): WHILE a team has no lead, THE SYSTEM SHALL show "no lead" as text in its row and in the detail region, include it in the accessible name of the row, and offer Add lead in the row action menu and in the detail region; and SHALL show the team in the Office view with its name, an empty lead office with the text "no lead", and the desks of its members.
- **0098/FR-004** (US1, US2): WHEN a team without a lead gets a lead, by Add lead, Make lead, a template, or an agent request, THE SYSTEM SHALL make every member of the team a member with the new lead as its parent, keep its holds as 0040/FR-006 keeps them for a change of lead, keep each waiting directive to it and each waiting report from it in the queue of the receiver that it was sent to (0015/FR-005), and restart no session; SHALL change no archived member, which gets its parent when it is restored (0044/FR-006); and IF the team got a lead after the dialog opened, THEN THE SYSTEM SHALL create no agent and say that the team has a lead now, with its name.

### Preserved behaviors

- **0098/PB-1:** A team request that names a lead makes the team and its lead in one change, or neither, as today (0074/FR-002).
- **0098/PB-2:** A team with a lead cannot lose it: Change lead names the new one, a lead is offered no Move to, and the archive of a lead archives its team (0040/FR-006, 0044/FR-003).
- **0098/PB-3:** A team template keeps its lead entry, and a team made from it has its lead and members at once (0009/FR-003, 0009/FR-004).
- **0098/PB-4:** New agent without a place keeps its fields, their order, the temporary agent choice, and its result (0047, 0020/FR-001).
- **0098/PB-5:** A delete of a team deletes only the team and keeps every agent (0040/FR-007).

### User experience

- Labels: "New member" becomes "Add member" everywhere; "Create CEO" keeps its name. The dialog title is always "New agent".
- After New team, the new team row is selected, so the detail region shows Add lead and Add member.
- The place and the fixed project are readable text that belongs to the form, not disabled controls, so a screen reader reads them with the form. The focus goes to Name when the form opens.
- After a create in the Organization view, the focus goes to the row of the new team or agent. After a create from a floor menu of the Office view, it goes back to the floor whose menu opened the form. Add lead and Add member are in the row action menu and work with the keyboard alone.
- The refusal of FR-004 is announced, like every refusal of a form.
- States of the forms: open, saving (the button is off), refused (reason at the field, announced), saved (the dialog closes and the row shows).

### Success criteria

- **0098/SC-001:** In the independent test of US1, each of the 4 creations takes one dialog, the new project form and the new team form have exactly 2 fields each, and the lead ends as the parent of the member (1 of 1).
- **0098/SC-002:** New agent, Add lead, Add member, and Create CEO show the same command presets and the same fields apart from the table of the User experience (4 of 4), and the app has 1 form that creates an agent without a template.
- **0098/SC-003:** When a team with 2 running members gets a lead, both keep their process and session (2 of 2), both report to the lead (2 of 2), a hold that covered them still covers them (2 of 2), each gets one briefing update (2 of 2), and a report that waited for the CEO and a directive that waited for a member are typed to the CEO and to that member (2 of 2), also when the server restarts between the arrival of the lead and the typing (2 of 2).
- **0098/SC-004:** A directive from the CEO reaches a member of a team without a lead, and its report reaches the CEO; without a CEO its report reaches the person (3 of 3).
- **0098/SC-005:** A CEO request for a team with a lead gives the same result as before (1 of 1), one without a lead makes a team without agents (1 of 1), and a second lead for a team is refused with the name of the first (1 of 1).
- **0098/SC-006:** A team without a lead stays the same after a server restart, and after an export and an import of the office (2 of 2), with its member under the CEO, with its member in an office without a CEO, and with an archived member (3 of 3); and a member without a lead in a team that has one is refused at the import (1 of 1).
- **0098/SC-007:** An automated accessibility scan finds 0 serious or critical violations in the New agent dialog with each of the 4 places and in the detail region of a team without a lead, and the person makes a team, its lead, and a member with the keyboard alone, with the focus on Name at each open and on the new row after each create (3 of 3).
- **0098/SC-008:** A member that was archived in a team without a lead returns under the CEO, under the person when no CEO exists, and under the new lead when the team got one meanwhile (3 of 3); and a member that was archived before a Change lead returns under the new lead (1 of 1).

### Edge cases

- Two windows add a lead to the same team: the second gets the reason of FR-004 and no agent.
- A member whose team has no lead, and a CEO is made or restored later: the member gets the CEO as its parent, as a lead does today.
- The CEO is archived while a team has no lead: its members go to the archive with the CEO, and the team stays, empty and without a lead. A restore of a member puts it back into that team, under the parent of that moment (0044/FR-006).
- A team without a lead and without members: it shows with "no lead, 0 agents", and Delete team names 0 agents.
- A team without a project: the form shows "No project" as fixed text and asks for a working folder with the reason that New agent gives today.
- The wizard was closed in the Project and team step by an older version with a lead name entered: the step opens with the project and team values, and the lead name is not used.
- The office is on hold, or the structure switch is off: a request of a CEO is refused as before (0074/FR-006, 0074/FR-007).
- A temp is asked for in a team without a lead: it is refused with the reason that a lead comes first, because a temp ends with its parent there and could take members with it. The app offers no temp for a team.
- An agent asks for a lead, or for a member of a team without a lead, while the structure switch is off: it is refused, because it changes the structure (0074/FR-006). A member under a lead stays possible.
- An older office holds a team whose lead was deleted: at the start the team becomes a team without a lead.
- An import file has a lead agent in a team that names no lead: the file is refused. An export writes no parent for an archived member whose parent is gone.

### Assumptions

- **0098/A1:** Until a team has a lead, its members report to the CEO, as a lead does, because then the CEO can direct them and no agent is out of reach.
- **0098/A2:** A team template keeps its lead entry. It is a saved whole team, and making it asks only for the names and the project.
- **0098/A3:** The place is fixed text in the dialog. A person who wants another place closes it and uses the other row; Move to changes it later.
- **0098/A4:** An agent cannot archive a team (0074), so a team without a lead needs no archive of its own.
- **0098/A5:** An export file of an office that has a team without a lead may need a newer format version; an older app then refuses the file with its reason (0061/FR-004).
- **0098/A6:** 0097 also changes 0040/FR-003 and 0002/FR-008. The change that ships second takes the text of the first one with its own clause.
- **0098/A7:** A waiting report stays while its receiver is still above the sender. This also covers a lead that becomes a member and a member that moves to another team under the same CEO: the text was written for that CEO, and nobody else would get it. A report to an agent that is no longer above the sender is withdrawn as today.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0040-organization-screen - 2026-12-12 - new capability; 0040 named `agent-panel`, which was at its size limit; split approved by the maintainer
- 0044-agent-archive - 2026-12-13 - modified 0040/FR-001, 0040/FR-007, and 0040/FR-008; the change itself is folded into [Agent archive](../agent-archive/SPEC.md)
- 0074-ceo-office-control - 2026-12-18
- 0097-project-folder - 2026-12-23 - modified 0040/FR-003
- 0098-simple-create-dialogs - 2026-12-23 - modified 0040/FR-001, 0040/FR-003, 0040/FR-004, 0040/FR-006, 0040/FR-007, and 0040/PB-2
- 0100-project-team-memory - 2026-12-27 - modified 0040/FR-007; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0101-memory-tab-checks - 2026-12-27 - modified 0040/FR-001, 0040/FR-003, and 0040/FR-008; its own requirements are in [Memory of projects and teams](../project-team-memory/SPEC.md)
- 0114-floors-by-project - 2026-12-28 - modified 0040/FR-001 and A-3 in words only; its own requirements are in [Office scene](../office-scene/SPEC.md)
