# Office scene

## Intent

An optional scene draws the agents as people in an office, beside the same list and terminals. This file is the current truth of the part of that capability that has shipped and merged here: the building of 0005 and 0032, the mascots of 0076 in the small icons of the agents, the light signal of 0081 between desks, the floors by project of 0114, and the cork boards of 0115. Its drawing, the scene of 0051 and 0070 (the only drawing since 0072), is in [Office isometric](../office-isometric/SPEC.md), and the furniture of 0064 in [Office furniture](../office-furniture/SPEC.md). Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0005-office-scene](../../changes/archive/0005-office-scene/SPEC.md)
- [0032-office-building](../../changes/archive/0032-office-building/SPEC.md)
- [0053-pi-agent-kind](../../changes/archive/0053-pi-agent-kind/SPEC.md) (modifies the term Character kind of 0032 only; its other entries are in [Server and terminal](../server-and-terminal/SPEC.md))
- [0072-flat-view-removal-and-error-reports](../../changes/archive/0072-flat-view-removal-and-error-reports/SPEC.md) (modifies entries of 0005 and 0032 only; its other entries are in [Office isometric](../office-isometric/SPEC.md), [Office furniture](../office-furniture/SPEC.md), [Server and terminal](../server-and-terminal/SPEC.md), and [Issue reporting](../issue-reporting/SPEC.md))
- [0075-office-agent-menu](../../changes/archive/0075-office-agent-menu/SPEC.md) (modifies entries of 0005 and 0032 only; its other entries are in [Office menus](../office-menus/SPEC.md))
- [0076-agent-mascots](../../changes/archive/0076-agent-mascots/SPEC.md) (its modified entries of 0051 are in [Office isometric](../office-isometric/SPEC.md))
- [0081-agent-signal](../../changes/archive/0081-agent-signal/SPEC.md)
- [0114-floors-by-project](../../changes/archive/0114-floors-by-project/SPEC.md) (its modified entries of 0040, 0051, and 0064 are in the files of those changes)
- [0115-cork-board](../../changes/archive/0115-cork-board/SPEC.md) (its modified entries of 0051 and 0064 are in the files of those changes)

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: the table below lists them. Each entry under Change 0005 keeps the original id with the final text and a note that names the change that modified it. Change 0032 replaced the picture of the scene, and 0031 moved the scene into the window. Change 0051 changed 0032/FR-001, 0032/SC-007, and 0005/FR-003 for the Isometric style only; those rows are in [Office isometric](../office-isometric/SPEC.md). Change 0072 removed the Flat building and modified the entries that its row of the table lists, change 0075 modified the entries of its row, change 0076 modified the entries of its row, and change 0098 modified 0005/FR-003; each carries its note.
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](../agent-panel/SPEC.md) give. An older entry that keeps its text is to be read with them.

  | Requirement                                                                                                                      | Modified by      |
  | -------------------------------------------------------------------------------------------------------------------------------- | ---------------- |
  | 0005/FR-001, 0005/FR-006, 0005/SC-005, 0005/SC-006, 0005/PB-2                                                                    | 0031             |
  | 0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009, 0005/SC-001, 0005/SC-002, 0005/SC-003, 0005/SC-004, 0005/SC-007 | 0032             |
  | 0005 Key entities, Desk and Floor                                                                                                | 0032             |
  | 0005 Key entities, Department                                                                                                    | removed by 0032  |
  | 0005 Key entities, Last view                                                                                                     | 0031             |
  | 0005/A1 (assumption)                                                                                                             | replaced by 0032 |
  | 0005/FR-002, 0005/FR-003, 0005/FR-007, 0032/A1, 0032/FR-001, 0032/FR-004, 0032/SC-007                                            | 0072             |
  | 0005/FR-008, 0005/PB-1, 0032/FR-004, 0032/PB-1, 0032/PB-5, Edge case "The office has no agents"                                  | 0075             |
  | 0032/FR-001, 0032/SC-007                                                                                                         | 0076             |
  | 0005/FR-009, 0032/FR-005, 0032/SC-006                                                                                            | 0081             |
  | 0005/FR-003, 0032/FR-004, 0032/SC-001, 0032/A9                                                                                   | 0114             |
  | 0114/FR-004, 0114/FR-007, 0114/SC-007, 0114 User experience, Edge case of a floor too narrow for a board                         | 0115             |

Changes of other capabilities that this file names:

- 0051, 0070, 0072: [Office isometric](../office-isometric/SPEC.md)
- 0064: [Office furniture](../office-furniture/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0001, 0053, 0072: [Server and terminal](../server-and-terminal/SPEC.md)
- 0072: [Issue reporting](../issue-reporting/SPEC.md)
- 0075: [Office menus](../office-menus/SPEC.md)

## Change 0005: Office scene

### Intent

The owner liked the idea of an office that he can look at, but he disliked walking to an agent to see its result and the slow moves between projects. This change adds an optional second view to the panel: a flat picture of the office in which each agent sits at a desk, each project is a floor, and each team is a department. The picture shows what the panel list shows, and the user opens any agent's terminal from a desk in one step. It adds no way to do work that the panel cannot do. This change covers R7 of `docs/PRD.md`.

### Requirements

- **0005/FR-001** (US1): THE SYSTEM SHALL show the office scene as the Office view, the default middle view, beside the other middle views, and SHALL let the user switch between the Office view and any other middle view with one action each. (modified by 0031)
- **0005/FR-002** (US2; 0072/US1): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL show one desk for every agent of the project choice, each with a plate whose line 1 shows the agent's name, followed by "CEO", "lead", or "temp" where it applies, and whose line 2 shows the agent's status as the full status word of 0001/FR-014, never shortened and never by the eyes alone, and SHALL mark the selected agent's desk with a sign that is not color alone. The last output line shows in the focus card and the accessible name (0032/FR-002), in the agent's terminal, and in the Agents view, not on the plate. (modified by 0032 and 0072: "WHILE the Office view shows" reads "WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005)")
- **0005/FR-003** (US1; 0072/US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 604 CSS px tall and the CEO floor holds no temp, and scrolls with them as the top floor WHILE the floor area is less tall or the CEO floor holds a temp; below it, one team floor per team, in project groups: from the top, the groups follow the order of the projects in the Organization view (by name, ignoring case), and the floors of the teams without a project stand below the last group; inside a group, and among the teams without a project, the newest team is on top; the team floors are numbered from the bottom up from 1, with no gaps, over all teams of the office; each team floor with the lead's desk alone in a lead office, which stays as an empty room with the text "no lead" WHILE the team has no lead, and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role. (modified by 0032; modified by 0051 and 0072: the rule that follows holds in the scene, which is the only drawing of the building; on every team floor, the lead office is a walled room in the back left corner with a door in its right wall, of one size on every floor: one desk column wide, and as deep as the back row with the lead's plate; the member desks fill the rest of the grid in reading order, beside the room first and then in the rows in front, under the room too, and on a floor one desk column wide all in front of it; the room has its own window on its back wall, centred behind the lead, with the floor sign above it; no window, picture, or shelf on the back wall crosses a wall of the room) (modified by 0098) (modified by 0114)
- **0005/FR-004** (US1): WHEN the status or the last output line of an agent changes, THE SYSTEM SHALL update the desk of that agent without a user action.
- **0005/FR-005** (US1): WHEN the user opens a desk, THE SYSTEM SHALL open that agent's live terminal in the same window, with keyboard focus, as 0003/FR-004 does for the agent list.
- **0005/FR-006** (US2): WHEN the user switches from one middle view to another, THE SYSTEM SHALL keep the project choice, the search for an agent by name, and the selected agent with its agent tab. (modified by 0031)
- **0005/FR-007** (US2; 0072/US1): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL apply the project choice and the search for an agent by name to the desks, with the same result as in the Agents view, SHALL always show the CEO floor, SHALL say on the CEO floor that the CEO is outside the project choice or the search WHILE the CEO's desk does not match, and SHALL show a team floor or the No team floor only while at least one of its desks matches; and IF no desk matches, THEN THE SYSTEM SHALL say that no agent matches the search and offer an action that clears the search, also while the error of 0051/FR-005 shows. Typing in the search does not move keyboard focus: focus stays in the search field, and no first-match desk takes it (0032, Notes from Deviations). (modified by 0032 and 0072: "WHILE the Office view shows" reads "WHILE the Office view shows the scene (not ...)", and ", also while the error of 0051/FR-005 shows" is added)
- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order, and, WHILE the office has no agent, on the CEO floor (0075/FR-007); SHALL open the floor menu of a floor from the Menu key or Shift+F10 on that floor's row of the Floors list (0075/FR-008), and, WHILE the Floors list is hidden in the icon layout, from the agent menu of a desk (0075/FR-009) and from the tab stop of a floor that has no desk (0075/FR-010); SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab. (modified by 0032, 0075: the floor menu routes and the tab stop of a floor with no desk are added)
- **0005/FR-009** (US4): WHERE the user's system asks to reduce motion, THE SYSTEM SHALL show the building with no moving or flashing element, no signal of 0081, each character with the eyes of its status, and the sleep sign still. (modified by 0032 and 0081)

This change modified: 0003/FR-008. The final text is under 0003/FR-008.

Modified by later changes: 0005/FR-001, FR-006 (by 0031) and 0005/FR-002, FR-003, FR-007, FR-008, FR-009 (by 0032), and 0005/FR-003 for the Isometric style only (by 0051); the entries above carry the final text. Read this section with the meanings of 0031: "the panel" is the window, "the scene" is the Office view.

### Preserved behaviors

- **0005/PB-1:** The scene shows data and starts no action of its own: a primary click, Enter, or Space on it does not create, start, stop, archive, or delete agents, and it sends no input to any terminal except through the terminal that the user opens (0001/FR-017). The agent menu and the floor menu of 0075 may start, stop, wake, archive, and add agents, each only after the person picks the action, and each does what the same action of the Organization view does. (modified by 0075)
- **0005/PB-2:** The window is the main interface (`docs/PRD.md` section 4.1, as 0031 amends it). The Agents view keeps every function of the agent list, and the Office view adds no agent function that the Agents view lacks. Both views open an agent and select an agent without opening it (0031/FR-004). (modified by 0031)
- **0005/PB-3:** Every state shows as text, never color alone (0001/FR-014), and every scene action is available from the keyboard (0001/FR-028).
- **0005/PB-4:** Opening or closing the scene starts, stops, or changes no agent. Agents keep running while no desktop app is open (0001/FR-019).
- **0005/PB-5:** office-harness sends no office data outside the user's machine; the scene reads the same data as the panel and stores nothing else (0001/FR-005).
- **0005/PB-6:** The scene writes no CLI configuration file and no project file (0001/FR-021).

### Key entities

| Entity                   | Represents                        | Key attributes                                                          | Identity and relationships                                                                                                                          |
| ------------------------ | --------------------------------- | ----------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Desk                     | One agent in the scene.           | agent name, status, last output line                                    | One per agent. Shows an existing agent; it is not stored. (modified by 0032: see Change 0032, Key entities)                                         |
| Floor                    | The desks of one project.         | project name, agent count                                               | One per project, plus "No project". Not stored. (modified by 0032: a floor is now one team, the CEO floor, or the No team floor)                    |
| Department               | The desks of one team on a floor. | team name                                                               | One per team. Exists only where 0002 is present. Not stored. (removed by 0032: the team floor takes its place)                                      |
| Last view (extends 0003) | Where the user left the app.      | last middle view (Office or Agents), in addition to the 0003 attributes | One per desktop app on the machine, as in 0003 A4. (modified by 0031: the open view is the last of the Office view and the Agents view that showed) |

### Success criteria

- **0005/SC-001:** With 12 agents in 3 teams, a user who sees the Agents view switches to the Office view, finds a named agent's desk, and opens its terminal in under 10 seconds. (modified by 0032)
- **0005/SC-002:** After an agent's status changes, its plate shows the new status, and after its last output line changes, its focus card and its accessible name show the new line, within 2 seconds in 100% of 50 changes of each kind. (modified by 0032)
- **0005/SC-003:** In the Office view and the Agents view, the same 12 agents show the same status text, on the plate and in the row, and the same last output line, in the focus card and in the row, in 100% of 50 samples. (modified by 0032)
- **0005/SC-004:** With 100 agents in 10 teams, the Office view shows in under 2 seconds after the user switches to it, and the user finds and opens a named agent's terminal in under 15 seconds. (modified by 0032)
- **0005/SC-005:** With only the keyboard, a user switches from the Agents view to the Office view, opens a desk, switches back to the Agents view, and selects a row with Space while focus stays on the row, with 0 pointer actions. (modified by 0031)
- **0005/SC-006:** After a round trip from the Agents view to the Office view and back, the project choice and the selected agent equal their earlier values in 100% of 20 trials. (modified by 0031)
- **0005/SC-007:** With the system setting "reduce motion" on, a scan of the building while 12 agents change status finds 0 moving or flashing elements, and 12 of 12 characters show the eyes of their status. (modified by 0032)

### Assumptions replaced

- **0005/A1** (replaced by 0032): A1 said that the scene is a flat, two-dimensional picture and that no avatar walks between desks. 0032/A1 replaces it: the building is a fixed picture with depth, seen from the front and above, and the characters move in place. No figure walks, and the owner's dislike of walking to an agent still holds. The assumptions A2 to A5 of 0005 stay as they were.

## Change 0032: Office building

### Intent

The owner wants an office that he can read at a glance: the CEO on top in its own office, each team on its own floor, each team lead alone in a lead office, and the members in rows. Each agent is a small character with eyes that look alive and that repeat its status, while the status itself stays as text on a name plate. This change draws the office scene of 0005 as this building, in the Office view of 0031. It changes what the scene shows and how the user moves in it, not what the user can do.

### Terms

| Term                                                                                     | Meaning                                                                                                                                                                                                                 |
| ---------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Agent, status, CLI, command                                                              | As defined in 0001.                                                                                                                                                                                                     |
| Role, team, CEO, team lead, member, parent                                               | As defined in 0002.                                                                                                                                                                                                     |
| Needs you, item, latest event, wait time                                                 | As defined in 0008.                                                                                                                                                                                                     |
| Temp                                                                                     | As defined in 0020.                                                                                                                                                                                                     |
| Office view, Agents view, navigation region, agent region, selected agent, open an agent | As defined in 0031.                                                                                                                                                                                                     |
| Building                                                                                 | The Office view as this change draws it: the floors stacked from the CEO floor at the top to the No team floor at the bottom.                                                                                           |
| CEO floor                                                                                | The top floor. It holds the CEO's office with the CEO's desk and, outside that office, the desks of the CEO's temps. While the floor area is tall enough, it stays in view while the other floors scroll (0005/FR-003). |
| Floor area                                                                               | The part of the Office view under its header that shows the floors.                                                                                                                                                     |
| Team floor                                                                               | The floor of one team (0002/FR-002), labelled with its number and the team's name, for example "2 · mobile".                                                                                                            |
| No team floor                                                                            | The bottom floor, labelled "0 · No team". It holds the desks of agents without a role (0002/PB-1).                                                                                                                      |
| Lead office                                                                              | A room on a team floor that holds only the team lead's desk, labelled "lead office".                                                                                                                                    |
| Desk                                                                                     | One agent in the building: a desk with the agent's character behind it and a plate in front of it.                                                                                                                      |
| Plate                                                                                    | The text of a desk. Line 1 is the agent's name, followed by "CEO", "lead", or "temp" for those agents. Line 2 is the status.                                                                                            |
| Character                                                                                | The picture of an agent at its desk, with eyes. It is decoration: it carries no fact that the plate and the accessible name do not carry.                                                                               |
| Character kind                                                                           | The look of a character. It follows the agent's CLI command: one kind each for `claude`, `codex`, `gemini`, `opencode`, and `pi`, and one general kind for any other command. (`pi` added by 0053)                      |
| Sleep sign                                                                               | The "z z" beside the character of an `asleep` agent.                                                                                                                                                                    |
| Needs you signs                                                                          | The signs on the desk of an agent with a Needs you item: a dashed ring around the plate and a bell beside the character.                                                                                                |
| Focus card                                                                               | A small card next to a desk that shows while the desk has keyboard focus or the pointer is over it.                                                                                                                     |
| Reading order                                                                            | On a floor: the lead office first, then the member desks row by row, each row from left to right. In the building: the CEO floor first, then the floors from top to bottom.                                             |

### Requirements

- **0032/FR-001** (US2; 0072/US1): THE SYSTEM SHALL draw the character of each agent wherever the app shows one outside the scene (beside the agent's name in the agent region, in the Organization view, and in the Needs you list) as the mascot that the Office view draws for the agent, with its fallback to the kind mascot and the general mascot (0051/FR-009, 0076/FR-001), hidden from assistive technology, with the eyes that the table "Eyes by status" gives for the agent's status; and IF no mascot can be made at all for an agent, THEN THE SYSTEM SHALL draw the character of the agent's CLI command kind in original art that uses no logo, mascot, or brand color of a CLI vendor, or else a plain placeholder character, and leave the name and the status text unchanged. (modified by 0051 for the Isometric style only: in the scene, 0051/FR-009 and 0051/A15 decide which mascot shows and whether a brand color shows; modified by 0072: "each desk's character" reads "the character of each agent wherever the app shows one outside the scene (beside the agent's name in the agent region and in the Needs you list)", and "the plate" reads "the name and the status text", because no Flat desk or plate remains; the note of 0051 is reworded: "the rule that the art uses no logo, mascot, or brand color of a CLI vendor holds for the Flat style; in the Isometric style, ..." reads "in the scene, ...", because the Flat style is gone; the note and the text now agree; modified by 0076: the rule that outside the scene the art uses no logo, mascot, or brand color of a CLI vendor now holds only for the characters that serve as the fallback; the provider mascots of 0051/A15 show outside the scene too)
- **0032/FR-002** (US2, US3): THE SYSTEM SHALL give each desk an accessible name with the agent's name, role, team, and status, the latest event and the wait time of its Needs you item when it has one, and its last output line, and SHALL show the same facts as text in a focus card while the desk has keyboard focus or the pointer is over it; the focus card SHALL stay while the pointer is over it and SHALL hide on Escape without a move of keyboard focus.
- **0032/FR-003** (US2): WHILE an agent has a Needs you item, THE SYSTEM SHALL show the Needs you signs on its desk.
- **0032/FR-004** (US1; 0072/US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, in the project groups of 0114/FR-003, each with the floor's label and its number of Needs you items as text, also WHILE the Preparing text or the error shows (the rows and their counts follow the office, not the drawing); and WHEN the user activates a row, THE SYSTEM SHALL show the Office view and, WHILE the scene shows, scroll to that floor and put keyboard focus on its first desk in reading order, or, WHILE the Preparing text or the error shows, keep keyboard focus on the row and announce the Preparing text (0070/FR-005) or the error text once, also when the activation itself makes the Office view show the error (0072/FR-001); and WHILE the scene shows, WHEN the user presses the Menu key or Shift+F10 on a row, THE SYSTEM SHALL open the floor menu of that floor (0075/FR-008), which leaves the activation of the row as it is. (modified by 0072: the clauses about the Preparing text and the error are added; modified by 0075: the floor menu key is added) (modified by 0114)
- **0032/FR-005** (US4): WHILE the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters, the sleep sign, and the signals of 0081, the characters and the sleep sign in place, each desk on its own timing, with no flash and with no element, a signal excepted, that changes more than 3 times per second; SHALL change the eyes at a status change at once, without a transition; and SHALL stop every animation while the window is hidden and on floors outside the visible area. (modified by 0081)

This change modified 0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009, and the success criteria 0005/SC-001 to 0005/SC-004 and 0005/SC-007. The final text is under Change 0005, with notes. It replaced assumption 0005/A1 (see Assumptions replaced above). The entity Department is removed.

### Preserved behaviors

- **0032/PB-1:** A primary click or Enter on a desk starts no action of its own: it opens the agent, Space selects it as Space on a row of the Agents view does (0031/FR-004), and nothing else happens (0005/PB-1). The agent menu and the floor menu of 0075 are the only route from the scene to an action that starts, stops, wakes, archives, adds, or moves an agent, and each runs only after the person picks it. (modified by 0075: "a click" reads "a primary click" and the menus are added, as in 0051/PB-2)
- **0032/PB-2:** Every status shows as text, never color alone (0001/FR-014, 0005/PB-3), and `asks permission` and `compacting` show in the Agents view and in the details as before (0024/FR-020).
- **0032/PB-3:** A desk shows each change of its agent's status and last output line without a user action (0005/FR-004).
- **0032/PB-4:** The building stores nothing and needs no new data from the server: the character kind comes from the agent's command. The character art comes with the app, and no office data leaves the user's machine (0005/PB-5, 0001/FR-005).
- **0032/PB-5:** The user does not place, move, or rename desks. The layout follows the data (0005 A3). (modified by 0075: the agent menu of a desk offers Rename and Move to, which change the agent and not the place of the desk; the layout still follows the data, and the user still does not place or drag a desk)

### Key entities

| Entity                 | Represents                                                  | Key attributes                                                             | Identity and relationships                                                                                     |
| ---------------------- | ----------------------------------------------------------- | -------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Desk (modified)        | One agent in the building.                                  | name, role label, status, last output line, Needs you item, character kind | One per agent. Shows an existing agent; it is not stored.                                                      |
| Floor (modified)       | The desks of one team, the CEO floor, or the No team floor. | number, label, number of Needs you items                                   | One per team, plus the CEO floor and the No team floor. Not stored. It replaces the floor per project of 0005. |
| Lead office (added)    | The room of one team lead on its team floor.                | the lead's desk                                                            | One per team. Not stored.                                                                                      |
| Character kind (added) | The look of an agent's character.                           | the CLI command it follows                                                 | Comes from the agent's command. Not stored.                                                                    |
| Department (removed)   | The desks of one team on a project floor.                   |                                                                            | The team floor takes its place.                                                                                |

### Success criteria

- **0032/SC-001:** With a CEO, 3 teams, 2 agents without a role, and 1 temp, the building shows the CEO floor on top, the 3 team floors in the order and with the numbers of 0005/FR-003, the No team floor with 2 desks at the bottom, each lead alone in its lead office, the members in the order of the Agents view, and the temp on its parent's floor with "temp", in 100% of 10 samples; after a fourth team is created, the numbers of the floors below it do not change, and each team floor above it has a number one higher. (modified by 0114)
- **0032/SC-002:** For each of the 8 statuses of 0001/FR-014, the plate shows the full status word, 8 of 8; with the characters hidden, a user names the status of 8 of 8 desks from the plates; 0 plates show a short form of a status.
- **0032/SC-003:** With 5 agents with items on 3 floors, 5 of 5 desks show the Needs you signs, 5 of 5 accessible names and focus cards say that the agent needs the user with the latest event and the wait time, and the counts of the Floors list equal the items per floor in 100% of 20 samples.
- **0032/SC-004:** With 30 agents and the keyboard alone, the user reaches each of the 30 desks with the keys of 0005/FR-008, opens an agent with Enter, and selects an agent with Space while focus stays on the desk, with 0 pointer actions.
- **0032/SC-005:** While the Office view and the Agents view both have a view tab, 20 status changes give exactly 20 announcements in the live region. On Linux this is verified by the live-region text in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).
- **0032/SC-006:** With "reduce motion" off, a 60-second scan of the building with 30 agents finds 0 flashes, 0 elements other than signals of 0081 that change more than 3 times per second, and no floor on which all desks blink at the same moment; while the window is hidden, and on floors outside the visible area, 0 animations run. (modified by 0081)
- **0032/SC-007:** 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command show 5 different character kinds beside their names in the agent region; with every mascot and the art blocked, 5 of 5 show the placeholder character and an unchanged name and status text; a review of the art of the characters that serve as the fallback (0076/FR-001) finds 0 logos, mascots, or brand colors of a CLI vendor. (modified by 0051 for the Isometric style only: in the scene, 0051/SC-012 replaces it; modified by 0072: it holds for the characters beside agent names, "beside their names in the agent region" is added, and "an unchanged plate" reads "an unchanged name and status text"; the note of 0051 is reworded: "it holds for the Flat style; in the Isometric style, 0051/SC-012 replaces it" reads "in the scene, 0051/SC-012 replaces it"; modified by 0076: the mascots of 0076/FR-001 show beside the names too, so the review of 0 logos, mascots, or brand colors holds only for the characters that serve as the fallback, and the blocked-art case also blocks every mascot)
- **0032/SC-008:** With a temp whose parent is the CEO, a project choice that hides the CEO's desk, a floor area of 604 and of 603 CSS px, a CEO floor with and without a temp, and a middle region of 360 CSS px, the building shows the temp on the CEO floor outside the CEO's office, the text that the CEO is outside the project choice (0 texts that the office has no CEO), the CEO floor without a temp in view while the floors scroll at 604 and scrolling with them at 603, the CEO floor with a temp scrolling with them at 604, and the lead office above the member rows on each team floor at 360, in 10 of 10 samples.

**Eyes by status** (read with 0032/FR-001):

| Status (0001/FR-014) | Eyes                               | Other signs                                  |
| -------------------- | ---------------------------------- | -------------------------------------------- |
| `working`            | Look down at the laptop and blink. | The laptop screen is lit.                    |
| `waiting for input`  | Wide open, look forward.           | None, unless the agent has a Needs you item. |
| `failed`             | X shapes.                          | None.                                        |
| `asleep`             | Closed.                            | The sleep sign.                              |
| `stopped`            | Open, faded, no blink.             | The character is faded.                      |
| `starting`           | Half open.                         | None.                                        |
| `exited`             | Closed.                            | No sleep sign. The laptop is closed.         |
| `interrupted`        | Half open, look to the side.       | None.                                        |

### Edge cases

| Case                                                                                                    | Kind                  | Required behavior                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------------------------------------- | --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The office has no agents.                                                                               | Empty                 | The CEO floor says that the office has no agents yet and shows no button; the person adds the first agent from the floor menu of 0075 or from the window's own actions (0001, 0040/FR-004). No other floor shows. (modified by 0075) |
| The office has no CEO.                                                                                  | Empty                 | The CEO floor shows with the text that the office has no CEO.                                                                                                                                                                        |
| The office has a CEO, but the project choice or the search hides the CEO's desk.                        | Boundary              | The CEO floor shows the CEO's office empty, with the text that the CEO is outside the project choice or the search, never the text that the office has no CEO (0005/FR-007).                                                         |
| A team has no members.                                                                                  | Empty                 | Its floor shows the lead office and the text that the team has no members.                                                                                                                                                           |
| No agent is without a role.                                                                             | Empty                 | The No team floor does not show.                                                                                                                                                                                                     |
| No desk matches the search, or the search text is only spaces.                                          | Empty, Invalid        | 0005/FR-007. Only spaces count as no search, as in 0005.                                                                                                                                                                             |
| The lead does not match the search, but a member does.                                                  | Boundary              | The floor shows, and the lead office shows as an empty labelled room.                                                                                                                                                                |
| A team is deleted.                                                                                      | Concurrent            | Its floor goes, and the floors above it go down by one number.                                                                                                                                                                       |
| An agent changes team or role.                                                                          | Concurrent            | Its desk moves to its new floor. When it had keyboard focus, focus stays on it.                                                                                                                                                      |
| The agent of the focused desk is deleted, or a temp ends (0020).                                        | Concurrent            | Focus moves to the next desk, to the previous desk when none follows, and to the heading of the Office view when no desk is left; the change is announced (as in 0005).                                                              |
| A name is too long for the plate.                                                                       | Boundary              | The name is cut with a visible sign. The accessible name and the focus card hold the full name.                                                                                                                                      |
| The agent has no output yet.                                                                            | Boundary              | The focus card says that there is no output yet, never an old line of another agent.                                                                                                                                                 |
| 100 or more agents.                                                                                     | Boundary              | The floors scroll. The CEO floor stays at the top while the floor area is at least 604 CSS px tall and the CEO floor holds no temp. No text gets smaller (0005/SC-004, 0033).                                                        |
| A temp's parent has no role.                                                                            | Boundary              | The temp's desk is on the No team floor.                                                                                                                                                                                             |
| A temp's parent is the CEO.                                                                             | Boundary              | The temp's desk is on the CEO floor, outside the CEO's office, and the CEO floor scrolls with the other floors, whatever the floor area height (0005/FR-003).                                                                        |
| The middle region is too narrow for the lead office and one member desk side by side, as at 360 CSS px. | Boundary              | The lead office stands above the member rows (0005/FR-003).                                                                                                                                                                          |
| The floor area is less than 604 CSS px tall, as at 200% zoom in a 900 px tall window.                   | Boundary              | The CEO floor scrolls with the other floors as the top floor (0005/FR-003).                                                                                                                                                          |
| The user activates the Floors row of a floor that shows no desk, such as a CEO floor without a CEO.     | Boundary              | The Office view scrolls to that floor, and focus goes to the first desk below it in reading order, or stays on the row when the building shows no desk.                                                                              |
| The art of a character kind does not load.                                                              | Failure               | FR-001.                                                                                                                                                                                                                              |
| The user turns "reduce motion" on or off while the building shows.                                      | Boundary              | The building follows the new setting at once.                                                                                                                                                                                        |
| The window is hidden or minimized.                                                                      | Boundary              | Every animation stops (FR-005).                                                                                                                                                                                                      |
| The server stops, or rejects the token.                                                                 | Failure, Unauthorized | The states of 0001 show (0031 PB-5).                                                                                                                                                                                                 |

### Assumptions

- **0032/A1:** The building is a fixed picture: the user does not turn, tilt, or zoom a camera. The characters of the scene are the mascots of 0051/FR-009, made in code and drawn with the scene; the characters beside agent names are original art that comes with the app (0032/A4). Decided when this spec was requested. (modified by 0072: "The characters are images made once from 3D models, so the scene looks 3D and stays as light as a flat picture. A first release may use flat placeholder characters and change the art later." is replaced, because it described the Flat building and conflicted with 0051/FR-009)
- **0032/A2:** The view is from the front and above, so that the desks stand in rows that read from left to right, in the same order as the keyboard moves. An angle from the side made labels collide with 30 agents.
- **0032/A3:** One character per CLI, not per agent, so no character picker is needed. The plate gives each agent its identity. `gemini` has its own kind because 0001 supports it.
- **0032/A4:** The characters are original art. The CLI vendors' marks are not used, so no permission is needed and no endorsement is implied.
- **0032/A5:** Agents without a role sit on the No team floor at the bottom, so that the CEO office holds the CEO alone. A temp of the CEO sits on the CEO floor, outside the CEO's office, because a temp sits on the floor of its parent.
- **0032/A6:** All floors are stacked in one scroll area, and the CEO floor is pinned at the top while the floor area is tall enough (A12). The Floors list in the navigation region is the jump list.
- **0032/A7:** The eyes of `starting`, `exited`, and `interrupted` are defaults; the design does not draw them.
- **0032/A8:** At rest, the plate does not say "needs you" in words. The Needs you signs are shapes, the accessible name and the focus card hold the text, and the short Needs you list of 0031 shows the same fact as text on the same screen. A third plate line would push the rows further apart.
- **0032/A9:** The number of a team floor is its place from the bottom in the order of 0005/FR-003 among the existing teams. A new, deleted, or moved team changes the numbers of the floors above its place, and of no floor below it. (modified by 0114)
- **0032/A10:** Keyboard focus enters the building at the selected agent's desk, or else at the first desk in reading order, which is the CEO's desk when it shows.
- **0032/A11:** The motion periods of the design (blinks about every 5 seconds, a bob of 2 px every 2 to 4 seconds, a slow breath) are design values. FR-005 bounds them.
- **0032/A12:** The height of 500 CSS px under which the CEO floor stops staying in view is an estimate: about twice the height of the CEO floor in the design. A pinned CEO floor in a short floor area would leave too little room for the other floors. The plan confirms the value by measurement and records a change of it as a deviation.

## Change 0076: Office mascots in the small icons

### Intent

Each place that shows a small icon of an agent (the rows of the Organization view, the header of the agent region, the header of an archived agent, the Needs you list, and the other small icons) still draws the flat character of the early Office view. The Office view draws solid mascots (0051/FR-009) and the Flat building is gone (0072), so these icons look like an older product. Every such place shows the mascot that the Office view draws for the same agent, so an agent is recognized by one picture everywhere, and the person accepts the provider mascots outside the scene too (owner decision, 2026-12-17).

### Requirements

- **0076/FR-001**: WHILE a place of the app shows a small icon of an agent, THE SYSTEM SHALL draw on it the mascot that the Office view draws for the same agent: the same kind choice, with the same rule for the provider mascot, the kind mascot, the general mascot, and the look-alike of `pi` (0051/FR-009), and the same eyes for the agent's status, the faded form while the agent is stopped or archived (an asleep agent shows the closed eyes without the fade), with no flat character left in that place; the places are the rows of the Organization view (active and archived), the header of the agent region, the header of an archived agent, the Needs you list, and each other place that draws the character of 0032/FR-001 when this change is planned, which the plan names; the mascot colors do not follow the icon color choice (0071/PB-3); IF the mascot of the agent's kind cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, as the Office view does (0051/FR-009); and IF no mascot can be made at all, THEN THE SYSTEM SHALL draw the character of 0032/FR-001 that the place shows today. This is the one fallback rule of this change; 0032/FR-001 and 0051/FR-009 as modified below refer to it.
- **0076/FR-002**: THE SYSTEM SHALL keep each mascot current within 2 seconds of a change of the agent's kind, command, or status, with the status also shown as text and glyph as before (0040/FR-001, 0001/FR-028), and SHALL show for an archived agent the faded mascot.
- **0076/FR-003**: THE SYSTEM SHALL draw each mascot at a size that fits its place (the row height of 0040/FR-001 and the layout of each other place stay), SHALL draw it without the 3D scene being open or ready (a place works while the Office view is Unavailable), and SHALL give it no accessible name of its own, because the accessible name of its place already states the agent's role and status (0040/FR-008), and the kind stays visible as text where the place shows it today.

This change modified 0032/FR-001 and 0032/SC-007 (final text under Change 0032), and 0051/FR-009 and 0051/A15 (final text in [Office isometric](../office-isometric/SPEC.md)).

### Preserved behaviors

- **0076/PB-1:** A place keeps its text, glyph, notes, marks, second line, order, and keys (0040/FR-001, 0040/FR-008, 0033/SC-002).
- **0076/PB-2:** The Office view keeps drawing its mascots as 0051/FR-009 says; this change draws them in more places and changes no mascot.
- **0076/PB-3:** The Organization view loads and works when the scene cannot start (0070/FR-002): rows, actions, and keys do not depend on the scene's check result.
- **0076/PB-4:** The Organization view keeps its speed with many agents: with 200 agents the results of 0040/SC-008 still hold.

### Success criteria

- **0076/SC-001:** For 6 agents of 6 kinds (`claude`, `codex`, `gemini`, `opencode`, `pi`, and a general command), 6 of 6 Organization rows, 6 of 6 agent region headers, and 6 of 6 Needs you entries show the same mascot as the agent's desk in the Office view, compared as the kind choice and the status eyes.
- **0076/SC-002:** 0 flat characters (0032) show in any place that shows a small icon of an agent, in a count of every such place with an agent, except where FR-001 names the fallback.
- **0076/SC-003:** With the scene Unavailable, 6 of 6 rows still show their mascots.
- **0076/SC-004:** Within 2 seconds of a status change, 5 of 5 rows show the new eyes, and an archived agent's row shows the faded form (1 of 1).
- **0076/SC-005:** With the provider mascot of 1 kind made impossible, its places show the same kind mascot or general mascot as its desk (1 of 1); with every mascot made impossible, each place shows the character of 0032/FR-001 that it shows today (1 of 1); and 0 errors show (2 of 2).
- **0076/SC-006:** An automated accessibility scan finds 0 serious or critical violations with the tree open (0040/SC-007 method), and the accessible names of the places are unchanged (0040/FR-008).

### Edge cases

| Case                                          | Kind     | Required behavior                                                                                                                                      |
| --------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| An agent whose kind the office does not know. | Boundary | The general mascot, as in the Office view (FR-001).                                                                                                    |
| Hundreds of rows shown.                       | Boundary | The tree scrolls as today and PB-4 holds (FR-003).                                                                                                     |
| The person picks another icon color.          | Boundary | The mascots keep their colors, as in the Office view (FR-001, 0071/PB-3).                                                                              |
| The 3D scene cannot draw or is lost.          | Failure  | Places keep their mascots, because they do not need the scene, and never show an error because of it (FR-003).                                         |
| The mascot of a kind cannot be made.          | Failure  | The place shows the kind mascot or the general mascot, as the desk does; with no mascot at all, the character of 0032/FR-001; the text stays (FR-001). |
| A temp row.                                   | Boundary | The temp shows the mascot of its kind, as its desk does (FR-001).                                                                                      |

### Assumptions

- **0076/A1:** "The Organization screen" and "everywhere agents show a small icon" in the owner's request cover each place that draws the small character of an agent today: the Organization rows, the agent region header, the archived header, and the Needs you list; the plan finds any other place by searching for the character, and each shows the mascot too.
- **0076/A2:** The mascot in a small place is a still picture; it needs no motion (0051/FR-007 calm rules).
- **0076/A3:** "Where a mascot exists" means each kind of FR-001; the fallback of FR-001 is for a mascot that cannot be made, because the general mascot covers every other program, and the character of 0032/FR-001 shows only when no mascot can be made at all.

### Out of scope

- New mascots, new colors, and changes to the Office view's drawing.
- Showing the status glyph differently; the glyph and the status text stay.

## Change 0081: A light signal between agents

### Intent

When one agent sends something to another agent (a directive, a report, or an action on an agent of its subtree), a calm pulse of light runs from the sender's desk to the receiver's desk along a thin line in the theme accent, and fades. It is slow and soft, limited in number during a burst, and absent when the system asks to reduce motion or the scene cannot show it.

### Terms

- **Signal event:** an action record entry with an agent as actor, another agent as target, a result of success, and one of the kinds in 0081/FR-001.
- **Signal:** the light effect that shows one signal event: a thin line between the two desks and a short bright pulse that travels along it from the sender's desk to the receiver's desk. It is an effect of light on the scene, not an object of it.
- **Sender, receiver:** the agent that is the actor of a signal event, and the agent that is its target.

### Requirements

- **0081/FR-001** (US1): WHILE the scene shows and the system does not ask to reduce motion, WHEN the office records a signal event, which is an action record entry of success with an agent as actor and another agent as target, of the kind directive, report, create, start, stop, new task, continue, or definition change, and the desk of the sender and the desk of the receiver both show when the entry arrives or within the 1 second that FR-004 allows, THE SYSTEM SHALL show one signal from the desk of the sender to the desk of the receiver; and SHALL show no signal for a refused or failed entry, for an entry that has the person, a schedule, or the office as actor, for an entry with no target agent, for an entry whose actor and target are one agent, or for a read that writes no entry.
- **0081/FR-002** (US1): THE SYSTEM SHALL draw a signal as a thin line between the two desks, visible only while the signal runs, with a short bright pulse that travels along it from the sender's desk to the receiver's desk and ends in a soft glow on the receiver's desk, in the accent color of the current theme (0071), above the floors and the furniture and below the plates and the focus card, so that no plate or focus card is covered and no text is made harder to read.
- **0081/FR-003** (US1): THE SYSTEM SHALL run each signal for at least 0.8 seconds and at most 2.4 seconds from its start to its end, the longer for the longer line, and SHALL raise and lower the brightness of a signal smoothly, each rise and each fall over at least 300 milliseconds, with no flash and no step; except that a signal that ends early because reduce motion turns on, or because its sender or receiver stops showing, fades out within 200 milliseconds with no flash, and a signal that ends because the window hides or the scene is lost ends with the drawing and draws no fade.
- **0081/FR-004** (US2): THE SYSTEM SHALL join the signal events of one sender and one receiver (the direction counts: A to B is not B to A) that fall within 2 seconds after the first event of the group into one signal, the later events of the group adding no signal and using no start slot, and open a new group at the first event after that time; SHALL show at most 6 signals at once; SHALL start at most 3 signals in any second, at least 350 milliseconds apart; and SHALL show no signal for a signal event that would have to wait more than 1 second to start, and no signal later for it, so that a signal never shows more than 1 second after its event.
- **0081/FR-005** (US3): WHERE the system asks to reduce motion, THE SYSTEM SHALL show no signal and no line, and WHEN the setting turns on while a signal runs, THE SYSTEM SHALL end that signal within 200 milliseconds (FR-003), and WHEN it turns off, THE SYSTEM SHALL show the signals of the signal events that come after it.
- **0081/FR-006** (US3): THE SYSTEM SHALL show no signal, and none later, for a signal event that comes while the scene is Unavailable, shows the Preparing text, or does not show, while the window is hidden or minimized, or while the sender or the receiver has no desk that shows; SHALL decide at the start of a signal whether any part of its line lies in the visible part of the building: a signal whose whole line is outside it at its start does not run, is not retried when the person scrolls, and uses no start slot of FR-004, and a signal that runs draws only the part of its line that is inside the visible part as the person scrolls; and SHALL show no signal for an entry that was recorded before the Office view showed.
- **0081/FR-007** (US2): THE SYSTEM SHALL draw a frame for the signals only while at least one runs, at most 30 frames in a second, and none while none runs, and SHALL keep the scroll budget of 0051/SC-008 and the memory budget of 0051/SC-010 with 6 signals running and the idle budget of 0051/SC-009 while none runs; the open-time budget of 0051/SC-007 is not changed, because no signal runs at open (FR-006).
- **0081/FR-008** (US3): THE SYSTEM SHALL keep each signal out of the keyboard order, out of the announcements to screen readers, and out of the pointer's way (a pointer move or click on a desk under a line reaches the desk), and SHALL make the brightest point of a signal at least 3 to 1 against the floor behind it for every palette of 0071 in the light theme and in the dark theme, taking the accent of the palette and, where that accent gives less than 3 to 1, lightening or darkening it within its hue until it does.
- **0081/FR-009** (US1): THE SYSTEM SHALL play no sound for a signal, SHALL store nothing about a signal, and SHALL take a signal only from the action record entries that the office already sends to every user client in the `action.recorded` message (0001 client protocol).

This change modified 0032/FR-005, 0005/FR-009, and 0032/SC-006 (final text under Changes 0032 and 0005).

### Preserved behaviors

- **0081/PB-1:** A desk, a plate, and a focus card behave as before: hover, click, Enter, Space, the agent menu, and the keyboard moves give the same results with and without a signal (0051/PB-2, 0075).
- **0081/PB-2:** The status of each agent, its eyes, its plate, and its announcements stay as they are: 20 status changes give 20 announcements, and a signal gives none (0051/SC-005, 0005/SC-003).
- **0081/PB-3:** The scene stores nothing about agents and needs no new data from the server (0051/PB-3); the office adds no request, event, or setting for signals.
- **0081/PB-4:** The scene draws no frame while nothing changes and no animation runs, and none while the window is hidden (0051/FR-007); the idle budget of 0051/SC-009 and the open-time, scroll, and memory budgets of 0051/SC-007, 0051/SC-008, and 0051/SC-010 hold.
- **0081/PB-5:** The action record, the Needs you list, the notifications, and the agents' details are not changed by a signal, and a signal does not replace any of them.

### Success criteria

- **0081/SC-001:** With 3 floors and 12 agents showing and the scene Available, 20 signal events between 20 different pairs, spaced 1 second apart, give 20 signals, each starting on the desk of its sender and ending on the desk of its receiver (20 of 20); 10 refused requests, 10 reads that write no entry, and 10 actions of the person, a schedule, or the office give 0 signals.
- **0081/SC-002:** Each of the 20 signals of SC-001 runs at least 0.8 seconds and at most 2.4 seconds (20 of 20), and the one with the longest line runs longer than the one with the shortest line (1 of 1).
- **0081/SC-003:** With 40 signal events from one sender to 40 receivers within 5 seconds, a count every 100 milliseconds finds at most 6 signals at once (0 counts above 6), no 1-second window with more than 3 starts (0 windows), and 0 signals that start more than 1 second after their event; 5 events between one pair within 2 seconds give 1 signal (1 of 1); events of one pair at 0, 1.5, and 3 seconds give 2 signals (1 of 1); an event from B to A within the group window of A to B gives its own signal (1 of 1).
- **0081/SC-004:** In a 60-second scan with 30 agents and bursts of signal events, the scene shows 0 flashes, 0 steps in brightness, and each signal that runs to its end rises and falls in brightness over at least 300 milliseconds (every such signal of the scan); 0032/SC-006 passes as modified.
- **0081/SC-005:** With "reduce motion" on, 20 signal events give 0 signals and 0 moving elements (20 of 20); turning it on while a signal runs ends that signal within 200 milliseconds (1 of 1); turning it off, the next signal event shows a signal (1 of 1).
- **0081/SC-006:** For 10 signal events whose sender or receiver is archived, deleted, or hidden by the project choice or the search, 0 signals show; with the scene Unavailable and with the Preparing text, 20 signal events give 0 signals and 0 frames drawn for them; with the window hidden for 10 seconds and 20 signal events, 0 frames are drawn, and no signal shows when the window shows again.
- **0081/SC-007:** With 30 agents, no change, and no signal, the scene draws 0 frames in 10 seconds with "reduce motion" on and at most 12 frames per second with it off (0051/SC-009); while signals run, it draws at most 30 frames per second; with 100 agents in 10 teams and 6 signals running, 95 percent of frames in a scroll of 10 seconds take 17 ms or less (0051/SC-008), and the processes of the app use at most 2 MB more memory than without signals and stay inside 0051/SC-010 (1 of 1), on the reference computer of 0051/A8.
- **0081/SC-008:** The brightest point of a signal is at least 3 to 1 against the floor behind it for each of the 14 palettes of 0071 in the light theme and in the dark theme (28 of 28), and its hue is within 10 degrees of the accent of the palette (28 of 28).
- **0081/SC-009:** While 20 signals run, 0 announcements are made, 0 tab stops are added, 5 of 5 clicks on a desk under a line open that agent as without a signal, and 5 of 5 plates under a line stay uncovered and readable.
- **0081/SC-010:** 20 signals play 0 sounds, and a reload of the app after them shows 0 stored signals.

### Edge cases

| Case                                                                                             | Kind         | Required behavior                                                                                                                                      |
| ------------------------------------------------------------------------------------------------ | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| The office has no agent, or only one.                                                            | Empty        | No signal (FR-001).                                                                                                                                    |
| The sender and the receiver are one agent.                                                       | Invalid      | No signal (FR-001).                                                                                                                                    |
| A directive that waits in the queue and is typed later.                                          | Boundary     | The signal shows when the office records the entry, not when the text is typed (FR-001).                                                               |
| A directive that the office refuses (not a descendant, not running, hold, limit).                | Unauthorized | No signal (FR-001).                                                                                                                                    |
| 100 signal events at once.                                                                       | Boundary     | At most 6 signals at once, at most 3 starts in a second, the rest not shown, no signal later than 1 second after its event (FR-004).                   |
| Two signals cross, or end on one desk.                                                           | Boundary     | Both show; the lines cross without effect on each other (FR-004).                                                                                      |
| The line runs between two floors, or across the floor that stays in view.                        | Boundary     | It runs between the desks across the scene, and only the part inside the visible part of the building shows (FR-006).                                  |
| The person scrolls while a signal runs, or scrolls a line into view after its start was refused. | Concurrent   | A running signal stays on its desks and shows only inside the visible part; a signal not started because its line was outside is not retried (FR-006). |
| The window is hidden while a signal runs.                                                        | Boundary     | The signal ends with the drawing and draws no fade; none shows when the window shows again (FR-003, FR-006).                                           |
| The system turns reduce motion on or off while signals run.                                      | Concurrent   | The signals end within 200 milliseconds, or the next ones show (FR-003, FR-005).                                                                       |
| The accent color or the theme changes while a signal runs.                                       | Concurrent   | The signal shows in the new color from the next frame (FR-002, FR-008).                                                                                |
| The sender or the receiver is archived or deleted while the signal runs.                         | Concurrent   | The signal ends within 200 milliseconds (FR-003, FR-006).                                                                                              |
| The scene is lost while a signal runs (the error shows).                                         | Failure      | The signals end with the scene and draw no fade (FR-003, FR-006).                                                                                      |
| The entry stream is interrupted and resumes.                                                     | Failure      | Entries that arrive after the resume show as new events, and entries that were missed show no signal (FR-006).                                         |
| A created or started agent whose desk shows only after its entry arrives.                        | Boundary     | The signal shows when the desk shows within 1 second after the entry; later, or never, no signal shows (FR-001, FR-004, A1).                           |
| The app connects and loads the entries that the office kept.                                     | Boundary     | The stored entries show no signal; only entries recorded while the view shows do (FR-006).                                                             |

### Assumptions

- **0081/A1:** The action record entries that the office sends to the app hold the actor, the target agent, the kind, the result, and the time, and arrive as they are made (the `action.recorded` message of the client protocol, 0001). The plan checks that each kind of FR-001 reaches the app with its actor and its target, and that the desk of a created or started agent shows by the time its entry arrives or within the 1 second that FR-004 allows; a kind or a timing that does not hold is a gap that the plan reports, and this change adds no event for it.
- **0081/A2:** A signal for a report goes to the parent agent of the sender; a report for the person has no receiver desk and shows no signal (FR-001).
- **0081/A3:** The line between the two desks is the straight line in the scene between their points; it may cross walls and floors, because it is light and not an object. A route along the sides of the building is not part of this change.
- **0081/A4:** A signal in the scene is not a solid object of 0051/FR-008; it is an effect of light, as the glow of a window is, and it adds no object to the scene and no model or image file.
- **0081/A5:** The numbers of FR-003 and FR-004 (0.8 to 2.4 seconds, 6 at once, 3 starts in a second, 350 milliseconds apart, 1 second of waiting, 2 seconds of joining) are limits that keep the effect calm; the plan chooses the exact look inside them. A longer line runs longer, up to the limit.
- **0081/A6:** With reduce motion on, the signal does not show at all, not as a still line, because 0005/FR-009 asks for no moving or flashing element and a line that appears and goes would be a change that the setting asks to avoid. The agents' details still show every action.
- **0081/A7:** The person's own messages, answers, and typing have no desk to start from and show no signal; showing the person as a source is not part of this change.

### Out of scope

- A setting that turns signals off, or sets their strength. The owner may ask for one; reduce motion is the only switch.
- A still or text alternative with reduce motion on.
- Sound, a count or badge of messages, a history of signals, and a click on a signal.
- Signals for status changes, terminal output, schedules, the office, or the person.
- Signals in the Organization view, the Agents view, or any view other than the Office view.
- A route of the line along the building, a curve, or a line that stays visible after the signal.
- A new request, event, or stored value of the server.
- Split: no split proposed. The 9 ADDED requirements are one capability (the signal) and fit one plan; the 3 MODIFIED entries restate existing text and only add the signal.

## Change 0114: Teams of one project stand together

### Intent

The Office view orders its floors by the age of the teams, so the teams of one project can stand far apart, and nothing in the building or in the Floors list says which project a team works on. This change puts the teams of one project next to each other, in one frame with one label, and names the team and its project under each floor and on a board on its wall.

### Terms

| Term          | Meaning                                                                                                     |
| ------------- | ----------------------------------------------------------------------------------------------------------- |
| Project group | The floors of the teams of one project. A team without a project is in no group.                            |
| Project frame | The softly tinted ground with round corners under a project group, with the project label at its top.       |
| Project label | The name of the project.                                                                                    |
| Caption       | The line of text under a floor, for example "Floor 4 · Payments · Garden Planner · 3 agents · 1 need you".  |
| Name board    | The board on the back wall of a team floor that shows the team and its project as if written with a marker. |

### User stories

- **US1 (P1): See which teams belong together.** The person sees at a glance which teams work on the same project. _Why first:_ it is the wish itself; the other two add detail. _Independent test:_ an office with 3 projects shows 3 closed groups.
  - **S1:** Given two projects whose teams were created in turns, when the Office view shows, then the floors of each project stand next to each other in one frame with one label.
  - **S2:** Given the same office, when the person reads the Floors list, then it has the same groups in the same order.
- **US2 (P2): Read a floor alone.** The person has scrolled to one floor and knows its team and project without looking for the label. _Why second:_ a tall group hides its label. _Independent test:_ a reader of one caption alone names the team and the project.
  - **S1:** Given a floor in the middle of a group, when the label is out of view, then the caption names the team and the project.
- **US3 (P3): The office feels lived in.** The board on the wall carries the names. _Why last:_ it repeats the caption. _Independent test:_ a reader of one board alone names the team and the project.
  - **S1:** Given a floor wide enough for a board, when the Office view shows, then the board shows the team and the project as if written with a marker.
  - **S2:** Given a team without a project, when its board shows, then it has the team and no second line.

### Requirements

- **0114/FR-001** (US1): THE SYSTEM SHALL draw one project frame with one project label around the floors of each project group that shows at least one floor, also around a group of one floor. The CEO floor, the floor of a team without a project, and the No team floor SHALL stand outside every frame. A frame SHALL have no line around it, except WHILE a forced-colors mode is on, where a border SHALL take the place of the tint. All frames SHALL look alike; the label, never a color, tells the projects apart.
- **0114/FR-002** (US1): THE SYSTEM SHALL give each project group, in the building and in the Floors list, the role of a group with the accessible name "Project NAME, N teams", where N is the number of its floors that show ("1 team" for one). The frame and the label SHALL be no tab stop, SHALL do nothing on a press, and SHALL cover no desk, floor menu, or other target; only the tooltip of a cut label reacts to the pointer.
- **0114/FR-003** (US1): WHILE the Floors list shows, THE SYSTEM SHALL show in it the same project groups, in the same order, each with its label at the top of the same tinted ground, SHALL show the rows of the other floors plain, and SHALL let the list grow to 320 CSS px before it scrolls (240 today).
- **0114/FR-004** (US2): THE SYSTEM SHALL show under each team floor the caption with, in this order, the floor number, the team, the project label, the number of agents that show on the floor, as today, and, WHILE the floor has a Needs you item, the number of its items, as today and as in the Floors list (0032/FR-004). Under the floor of a team without a project the caption SHALL have no project, and nothing in its place. Under the CEO floor and the No team floor the caption SHALL have the floor's name in place of the team and no project. IF the caption is wider than its floor, THEN THE SYSTEM SHALL cut the team and the project first, each with an ellipsis, SHALL share the free width between them by their lengths, so that the longer name shows more of itself and loses more, and only when no width is left for them SHALL cut the number of agents, SHALL never cut a name of 8 letters or fewer, SHALL keep at least the first 3 letters of each, and SHALL give both in full to assistive technology and in a tooltip. The caption of a team floor SHALL also hold the numbers of 0115/FR-006 for assistive technology only; the caption that the person sees SHALL stay without them. (modified by 0115)
- **0114/FR-005** (US3): WHERE a team floor shows a wall board (0064/FR-007), THE SYSTEM SHALL draw it as a name board: the team on the first line and the project on the second, with no second line for a team without a project. The names SHALL show in the font of the app, never in a font of their own, and SHALL look written with a marker by three things only: an ink color for each line, a line drawn under the team, and a slant of the letters of at most 8 degrees. The letters SHALL have a size of 12 CSS px for the team and 10 CSS px for the project, at every width. A name that is too long SHALL be cut with an ellipsis. In both themes, in the day look and in the night look (0092), the contrast of each ink to the board SHALL be at least 4.5:1.
- **0114/FR-006** (US1): WHEN a change moves a floor to another place (a new, deleted, moved, or renamed team or project), THE SYSTEM SHALL keep keyboard focus on the same desk, on the same row of the Floors list, or on the same floor without a desk (0075/FR-010), SHALL keep a focused desk in view WHILE it was in view before the change, and SHALL say the change in no live region.
- **0114/FR-007** (US3): WHERE the back wall of the team floors holds a cork board (0115/FR-002), or a window strip that a name board may replace (0064/FR-007), THE SYSTEM SHALL draw the back wall of every team floor of that width higher, by the same height, so that its cork board, its name board, and its window strips hang above every head, sign, and focus mark of the back row. The top of each side wall SHALL rise from its front to the top of the back wall at the corner, so that wall meets wall. The lead room with its own window and every place inside the room SHALL stay as they are. WHILE the back wall is higher, the floor sign SHALL end at the lead room and cover no window strip. (modified by 0115)

This change modified 0005/FR-003, 0032/FR-004, 0032/SC-001, and 0032/A9 (final text under Changes 0005 and 0032), 0051/FR-008 in [Office isometric](../office-isometric/SPEC.md), 0064/FR-007, 0064/PB-2, 0064/SC-007, and 0064/A10 in [Office furniture](../office-furniture/SPEC.md), and 0040/FR-001 in [Organization view](../organization-view/SPEC.md).

### Preserved behaviors

- **0114/PB-1:** The project choice and the search show the same agents and floors as before, and a floor keeps the number that it has in the whole building (0005/FR-007). A frame goes with its last floor.
- **0114/PB-2:** The CEO floor stays on top and stays in view under the same conditions (0005/FR-003). The No team floor stays at the bottom with the number 0.
- **0114/PB-3:** The building is one tab stop, and the keys of 0005/FR-008 and Next waiting go through the desks from the top floor down. They only follow the new order of the floors.
- **0114/PB-4:** A floor keeps its furniture when it moves or gets another number (0064/FR-002, 0064/SC-003).
- **0114/PB-5:** The props stay out of the accessibility tree (0064/FR-006, 0064/SC-008). The board is one of them; the caption holds the same facts.
- **0114/PB-6:** The building stores nothing and needs no new data from the server (0032/PB-4).

### User experience

- **Office view, wide:** a softly tinted ground with round corners under each project group, inside the margin that the floors have today, so no floor gets narrower. It lies behind the drawing and changes no color of it. The label is a small header at the top of the ground, at the left. The label is cut with an ellipsis when it is wider than its frame or its list, and its tooltip has the full name.
- **The higher wall:** a team floor with a name board or a cork board gets about 50 CSS px taller. The CEO floor, the No team floor, and a team floor too narrow for both boards keep their height. (modified by 0115)
- **Office view, narrow:** the same frame. No name board. The caption cuts the names. (modified by 0115)
- **Floors list:** the label as a small heading over the rows of its group.
- **States:** one project only: one frame. A team without a project: a plain floor below the last frame, with no label. No project in the office: no frame at all. A search with one hit: one frame with one floor. No team at all: no frame.
- **Keyboard and focus:** nothing new to reach; FR-002 and FR-006.
- **Accessibility:** FR-002. Heading levels stay. The contrast of the label, and of the other texts that stand on the ground, is at least 4.5:1, in both themes. The ground is quiet, since the label and the group name carry the meaning; in a forced-colors mode the frame is a border.

### Success criteria

- **0114/SC-001:** With 3 teams in one project, 1 in a second, and 1 without a project, created in mixed order, the Office view and the Floors list show the same order, the same 2 groups, and below them one plain floor, in 10 of 10 samples; and a reader who gets one still picture of the building and no other word names the project of 4 of 4 teams and the 1 team that has none.
- **0114/SC-002:** After a new team, a deleted team, a team that moves to another project, and a renamed project, the floors have the numbers of 0005/FR-003 without a gap, and the focus is on the same desk (4 of 4).
- **0114/SC-003:** With a team name and a project name of 60 letters each, in a window 360, 700, and 1200 CSS px wide, the caption shows a part of both names and the full number of the Needs you items, on one line (3 of 3).
- **0114/SC-004:** On a computer that has fonts for these scripts, the names "Ödeme ve Şifre", "İğde Bahçesi", a Chinese name, and an Arabic name each show on the board with 0 empty boxes and in the right direction of reading (4 of 4), and the app holds 0 font files more than before.
- **0114/SC-005:** With 30 agents on 10 name boards, 0064/SC-006 holds: 95 percent of the scroll frames take 17 ms or less, an idle scene draws as few frames as before, and the median frame is at most 10 percent above the value without the names. A scroll and a change of an agent's status draw 0 board texts again.
- **0114/SC-006:** An accessibility check of the building and the Floors list finds each project group with its name and 0 board texts, and the number of tab stops is as before.
- **0114/SC-007:** With 1 to 14 agents in a team, at every width where the back wall has room for a cork board and a name board (0115/FR-002), the name board shows on 14 of 14 floors with 0 heads, signs, or focus marks over it, and the desks and the furniture stand where they stood in the room (difference 0 px). (modified by 0115)

### Edge cases

- Two teams were created in the same millisecond: their id decides, in the Office view and in the Organization view alike. Today only the Office view does this.
- Two projects have the same name in other letters: the order of the Organization view holds.
- A team points to a project that no longer exists: it stands as a team without a project.
- A project without a team: no frame. The Organization view shows it.
- An agent works in another project than its team: the floor follows the team. The focus card of the desk names the project of the agent, as today.
- A name holds signs of code, or marks that turn the direction of reading: it shows as plain text, and the other name and the numbers of the caption keep their places.
- The computer has no font for the letters of a name: the board shows what the caption shows, as the app does everywhere.
- The names change while the office shows (a rename): the caption, the label, and the board show the new name together.
- A floor is too narrow for a board, so its back wall holds no window strip of full width: the floor shows its window strip, if the cork board leaves room for one, and the caption holds both names. (modified by 0115)
- A window gets wider or narrower while the office shows: at the width where a board fits, all team floors get the higher wall together, and a focused desk stays in view.
- The check of 0064/FR-005 leaves out the board of one floor. No case is known on the higher wall (SC-007); it stays as a fallback: that floor keeps the higher wall and shows its window strip.
- A focused desk goes away with a deleted team: the rule of today for a desk that is gone holds.
- The group is taller than the window: its label scrolls out of view with the top of the frame, and the caption names the project on each floor.
- The project choice is on one project: its frame shows, and the numbers can have gaps, as today.

### Assumptions

- **0114/A1:** A floor number names a place, not a team. The number is stored nowhere and no agent uses it, so nobody loses a reference when it changes.
- **0114/A2:** The board keeps the place of a window strip, also where that is right of the middle: the middle is often behind the wall of the lead office. A wall with one strip gives it to the board, because at the usual window size, with the agent region open, there is only one; the lead room keeps its own window.
- **0114/A3:** The owner has seen the mockup and accepted it on 2026-12-28. The writing on its boards is a drawing aid; FR-005 says how the writing looks.

### Out of scope

- Moving a floor by hand, and a color for each project.
- The project on the board of the CEO floor and of the No team floor.
- Any change of the Organization view other than the first edge case. Its No project group stays (0040/FR-001).
- A handwriting font, with the app or from the computer.
- A project label that stays in view while its group scrolls.
- Folding a project group.

## Change 0115: A cork board shows the tasks of a team

### Intent

The Office view shows who works, but not how much work a team has. The person has to open the Tasks view and read the assignee of each card. This change hangs a cork board on the back wall of each team floor. Each task of the team is a colored paper note on it, in columns as in the Tasks view, and a team with many tasks has a crowded board.

### Terms

| Term       | Meaning                                                                                                                                                                   |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cork board | The board on the back wall of a team floor that holds one paper note for each task of the team.                                                                           |
| Team task  | A card of the Tasks view whose assignee is the lead or a member of the team.                                                                                              |
| Note       | One small paper on a cork board. It has a color, two lines that stand for writing, and no words.                                                                          |
| Grid       | The places for notes in one column, beside and under each other, with no note over another.                                                                               |
| Crowded    | A column with more notes than its grid has places.                                                                                                                        |
| Loose note | A note of a crowded column beyond the places of the grid.                                                                                                                 |
| Free wall  | The part of the back wall from the start of the wall pieces (past the floor sign and the lead room) to 15 CSS px before the right wall, in CSS px as the wall shows them. |

### User stories

- **US1 (P1): See the work of a team at a glance.** The person looks at a floor and sees how much work waits, runs, is blocked, and is done. _Why first:_ it is the wish itself. _Independent test:_ a reader of one still picture says which of 3 teams has the most work and which has a blocked task.
  - **S1:** Given a team with 5 tasks to do, 3 in work, 1 blocked, and 3 done, when the Office view shows, then its cork board has 12 notes in four columns with 5, 3, 1, and 3 notes.
  - **S2:** Given a team with 14 tasks to do, when the Office view shows, then the first notes of the first column stand in its grid, and only the ones beyond it are pinned at random, over and between the others.
- **US2 (P2): Go from the board to the tasks.** The person presses the board and reads the tasks. _Why second:_ the notes hold no words. _Independent test:_ one press on the board shows the Tasks view.
  - **S1:** Given a cork board, when the person presses it, then the Tasks view shows.
- **US3 (P2): The same facts without seeing the board.** _Why:_ color and place alone would leave out some persons. _Independent test:_ a screen reader says the four numbers of each team floor.
  - **S1:** Given a team floor, when a screen reader reads its caption, then it says "Tasks: 5 to do, 3 doing, 1 blocked, 3 done".

### Requirements

- **0115/FR-001** (US1): THE SYSTEM SHALL show on the cork board of a team floor one note for each team task, except as FR-003 says for done tasks, in four columns in the order To do, Doing, Blocked, Done, each in the order of that column in the Tasks view. A card without an assignee, and a card of an agent that is not the lead or a member of a team, SHALL show on no cork board. The project choice and the search SHALL change no cork board.
- **0115/FR-002** (US1): THE SYSTEM SHALL hang one cork board at the right end of the free wall of each team floor, above every head, sign, and focus mark of the back row, with the same size on every team floor of one width, also WHILE the team has no task. The size SHALL follow the free wall:
  - Less than 90 CSS px: no cork board.
  - From 90 to less than 244.5 CSS px: the cork board alone, as wide as the free wall, at most 187.5 CSS px. The name board of 0114/FR-005 gives way to it, and the caption holds the names (0114/FR-004).
  - From 244.5 CSS px: the name board, 120 CSS px wide as today, and the cork board with a gap of 10.5 CSS px between them. The cork board takes the rest, so it is 114 to 187.5 CSS px wide.
  - Wider: window strips stand in the space that is left, by the rule of 0064/FR-007. So the cork board comes first, the name board second, and the other window strips last.

  The CEO floor and the No team floor SHALL have no cork board.

- **0115/FR-003** (US1): THE SYSTEM SHALL show of the done tasks only the last ones of the Done column that fit into its grid, so that old done tasks fill no board. The numbers of FR-006 count all of them.
- **0115/FR-004** (US1): THE SYSTEM SHALL place the first notes of each column, in the order of the column in the Tasks view, in its grid, each with a turn of at most 4 degrees. WHILE a column is crowded, THE SYSTEM SHALL keep its grid full and in order, and SHALL pin only the loose notes at places that look random, spread over the whole column, over and between the notes of the grid, each with a turn of at most 16 degrees. The turn of every note SHALL come from the id of its card alone, and the place of a loose note from the id of its card and the size of the column alone, so that they are the same in every window of the same width and after every start. A note SHALL lie over the notes that come before it in the column. WHEN a card leaves the grid, the next ones SHALL move up into it. One loose note SHALL hide no other note completely.
- **0115/FR-005** (US1): THE SYSTEM SHALL give the notes of each column their own color: yellow for To do, blue for Doing, red for Blocked, and green for Done, the same in both themes and WHILE a forced-colors mode is on. The column a note hangs in SHALL say the same as its color.
- **0115/FR-006** (US3): THE SYSTEM SHALL say the number of team tasks in each column to assistive technology with the caption of each team floor, also WHERE the floor has no cork board, and SHALL show the same text in the tooltip of the cork board. A change of these numbers SHALL be said in no live region.
- **0115/FR-007** (US2): WHEN the person presses a cork board, THE SYSTEM SHALL show the Tasks view as it was last seen, with its project choice as it is; IF the chosen project holds none of the tasks of that team WHILE the team has some, THEN THE SYSTEM SHALL change the choice to All projects, so that the person sees the tasks on the board, and SHALL say so in one line of the Tasks view, with the names of the project and the team, until the person leaves the view or chooses a project. A desk, a mascot, a plate, or a sign in front of the board SHALL get the press instead, and a secondary click on the board SHALL open the menu of the floor, as on the wall. The cork board SHALL be a shortcut for the pointer only: no tab stop, so that the building stays one (0005/FR-008), and with no role and no name for assistive technology, which reads the numbers once, in the caption (FR-006). "Tasks" in the navigation opens the same view with the keyboard.
- **0115/FR-008** (US1): WHEN a card is made, moved, given to another agent, or deleted, or an agent moves to another team, THE SYSTEM SHALL show it on the cork boards within 2 seconds, as in the Tasks view (0027/FR-009), without motion, also WHILE "reduce motion" is on. The change itself SHALL draw the picture, and SHALL paint again only the cork boards whose notes change: one, or two when the task moves to another team.

This change modified 0051/FR-008 (final text in [Office isometric](../office-isometric/SPEC.md)), 0064/FR-006, 0064/FR-007, 0064/PB-2, 0064/SC-008, and 0064/A10 (final text in [Office furniture](../office-furniture/SPEC.md)), and 0114/FR-004, 0114/FR-007, and 0114/SC-007 (final text under Change 0114).

### Preserved behaviors

- **0115/PB-1:** Every place inside a room, the lead room with its window, the bookshelf, and the room props stay where they are.
- **0115/PB-2:** The name board shows the same names, in the same size, and is painted again for no change of a task (0114/SC-005).
- **0115/PB-3:** The CEO floor and the No team floor look as before.
- **0115/PB-4:** The building asks the server for nothing new. It uses the cards that the window holds for the Tasks view.

### User experience

- **Wide (1440 px window):** name board left, cork board right, both above the heads. The higher wall of 0114 gets about 7 CSS px higher again, so that the focus mark of a desk stays below the cork board. A third window strip gives way to the cork board; in very wide windows the strips move closer together.
- **Narrow (1080 px window):** the cork board hangs in the place of the window beside the lead room, which a head covers today. The wall is higher there, so each team floor gets about 50 CSS px taller.
- **Between (about 1190 to 1260 px, with the agent region open as at the start):** the wall has room for one board only. The cork board shows, and the caption under the floor holds the names.
- **Very narrow (a free wall of less than 90 CSS px):** no cork board and no tooltip. A screen reader still gets the numbers from the caption; the eye finds the tasks of the team in the Tasks view only.
- **States:** before the cards are read, and when they cannot be read: a cork board without notes, and no numbers. No task: a cork board without notes, and "Tasks: 0 to do, 0 doing, 0 blocked, 0 done".
- **Keyboard:** nothing new to reach; "Tasks" in the navigation opens the same view.
- **Colors:** the same cork and paper in the light and the dark theme; at night the board gets darker with the room (0092). A forced-colors mode changes no color of the board.

### Success criteria

- **0115/SC-001:** With teams of 0, 4, 12, and 40 tasks, at window widths 1080, 1440, and 2400 px, in both themes, each cork board shows the notes of FR-001 and FR-003 (24 of 24 boards). In an office that also has a card of a temp, a card without an assignee, and a team with more done tasks than its grid holds, the numbers of each caption are the numbers of cards of the team, the done ones all counted.
- **0115/SC-002:** With 1 to 14 agents in a team, at every width where the board shows, 0 heads, signs, and focus marks stand over it. On both sides of each limit of FR-002 the wall holds the boards that FR-002 names.
- **0115/SC-003:** With 40 tasks on a board, a change of one card moves 0 of the other loose notes, except one that moves up into the grid, and two windows of the same width show the same picture. The loose notes of a column reach into each quarter of the column, with 10 loose notes and with 200 tasks. With 1 loose note in a column, 100 percent of the notes show at least in part; with 5, all notes show at least in part in 98 of 100 columns or more, in a window 1080 px wide or wider.
- **0115/SC-004:** On the reference computer (0051/A8), with 200 cards on 10 cork boards, 10 to do and 10 doing on each: 95 percent of the scroll frames take 17 ms or less, the median frame is at most 10 percent above that of the build before this change with the same office, and a scroll paints 0 boards again. A still office draws at most 12 frames a second, and 0 with "reduce motion" on (0051/SC-009). A change of one card paints only the boards that it touches: 1, or 2 when the card moves to another team. One board with 200 notes shows them all.
- **0115/SC-005:** An accessibility check finds the four numbers once on each team floor, and no cork board, and the number of tab stops is as before.

### Edge cases

- A card whose assignee is a temp, the CEO, or an agent without a team: on no cork board.
- A card of another project than that of the team: on the board of the team of its assignee, because the board shows the work of the team.
- An agent moves to another team: its cards move with it.
- An archived or deleted agent: its cards have no assignee on a team, so they hang nowhere.
- Exactly as many notes as the grid has places: the grid. One more: only that one is loose.
- 200 cards in one column, the most the office keeps (0027): all notes hang inside the column; the loose ones cover many others.
- The width of the window changes: the grid can get more or fewer places, so a note can become loose or move into the grid.
- The card list comes again after a lost connection: the board shows the last known notes until then.

### Assumptions

- **0115/A1:** The Tasks view has no filter for a team, so a press shows it as it is. Setting the project choice would change the other views too, and a team can have cards of more than one project; so the choice changes only when it would hide every task of the team (FR-007).
- **0115/A2:** "The last ones of the Done column" are the newest, because a card that enters a column takes its last place (0027/A4). A rule with days would need a clock and could still crowd the board.
- **0115/A3:** The notes are about 11 by 10 CSS px, so words on them would not be readable.

### Out of scope

- A filter for a team in the Tasks view.
- The titles of the tasks on the notes, and a press on one note.
- A cork board for the CEO, the No team floor, and the cards without an assignee.
- An animation when a note comes or goes.

## Notes from Deviations

- **CEO floor label number (0032, #214).** The label of the CEO floor carries a number one above the highest team floor ("N · CEO office"), so the number changes when teams are added or removed.
- **CEO floor pin height (0032, Deviation 1).** The CEO floor stays in view while the floor area is at least 604 CSS px tall and the CEO floor holds no temp. The first draft said 500. The flat CEO floor of 0032 measured 254 CSS px, 5 px more than the 249 px of the design brief and over the 4 px tolerance of the plan, so the pin was twice the measured height, 508, with the test height 507 under it. The constant is `CEO_PIN_MIN_HEIGHT` in `layout-mode.ts`. 0032/A12 keeps its text: 500 was the estimate that the measurement replaced. The drawn building art of the mockup restyle (a 54 px wall with window panes, a 17 px slab with the floor caption, 34 px plates) made the CEO floor 282 CSS px tall, so the pin is now twice that, 564, and the test height under it 563. The compact CEO floor of the window layout fix has its pinned label on a row of its own, so the floor is 302 CSS px tall, and the pin is now 604, with 603 under it. The 302 CSS px is the height with no temp: temps stand in rows below the CEO's office, so each row makes the floor taller than half of the pin height. The CEO floor with a temp is therefore never pinned and scrolls with the other floors as the top floor. The rule is `isFloorPinned` in `floor-layout.ts`.
- **The search does not move focus (0032, Office view).** The plan of 0005 moved keyboard focus to the first matching desk while the user typed in the search. The shipped Office view does not: typing in the search keeps focus in the search field, because the move took the field away after the first key. The final text is in 0005/FR-007 above.
- **Floors of one project are ordered by team creation time.** The server keeps the creation time of each team (`created_at` in the `hierarchy.tree` answer, see the hierarchy protocol of 0002). Teams that existed before the column took their row order. Until 0114 this time alone gave every floor its number.
- **The places of the small icon (0076/FR-001).** The search of the plan found no place beyond the five that FR-001 lists: the Organization rows (active and archived), the agent region header, the archived header, and both Needs you lists (the view and the short list in the navigation region) all draw the icon through one component, so all of them show the mascot. The Office desk had a branch that drew the 0032 character with no scene; no caller reached it since 0072, and it is unchanged.
- **The faded form (0076/FR-001, FR-002).** "The faded form while the agent is not running or is asleep" is read as the desk draws it: a stopped agent, and so an archived one, shows the faded mascot; an asleep agent shows the closed eyes and the sleep sign without the fade. The small mascot is a still picture made at build time from the solid figure of the desk, so it needs no 3D scene; it carries no laptop, because the figure of the desk has none.
- **Open items of the QA report.** Live "reduce motion" turned off again is now re-read when the window gets focus or shows again, because the platform web view sends no change event; the real-desktop check stays an owner row. The Up and Down walk of the lead office, the word "member" for an agent with no role, and the plain floors against the design are questions for the owner. See the [QA report](../../changes/archive/0031-window-regions/qa-report.md).
- **The kind continue (0081/A1).** An agent cannot ask for a continue: the office lets an agent call start, stop, new task, directive, report, create, and a definition change, and a directive that wakes an agent records `wake`. So no `continue` entry has an agent as actor today, and no signal shows for it. The app still accepts the kind, so a signal shows if the office records one later. No event was added.
- **Reference computer budgets (0081/SC-007).** The frame counts (0 while idle, at most 30 a second while signals run) are checked in the browser tests; the scroll time and memory budgets on the reference computer of 0051/A8 are not measured in this change.

## History

Each line is a change that was folded into this file, with the date its spec was archived. The first split line records the split of the office spec, and the last line records the split of this file.

- 0005-office-scene - 2026-11-23
- 0032-office-building - 2026-12-03
- 0053-pi-agent-kind - 2026-12-13 (the term Character kind only)
- 0072-flat-view-removal-and-error-reports - 2026-12-17 (modified entries of 0005 and 0032 only)
- 0075-office-agent-menu - 2026-12-18 (modified entries of 0005 and 0032 only)
- 0076-agent-mascots - 2026-12-18 (its modified entries of 0051 are in [Office isometric](../office-isometric/SPEC.md))
- 0081-agent-signal - 2026-12-18
- 0098-simple-create-dialogs - 2026-12-23 - modified 0005/FR-003; its own requirements are in [Organization view](../organization-view/SPEC.md)
- 0114-floors-by-project - 2026-12-28
- 0115-cork-board - 2026-12-28
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
- split - 2026-12-14 - split to `specs/living/office-isometric/SPEC.md` (0051 and 0064)
