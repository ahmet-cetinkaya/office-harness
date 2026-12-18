# Office scene

## Intent

An optional scene draws the agents as people in an office, beside the same list and terminals. This file is the current truth of the part of that capability that has shipped and merged here: the building of 0005 and 0032, and the mascots of 0076 in the small icons of the agents. Its drawing, the scene of 0051 and 0070 (the only drawing since 0072), is in [Office isometric](../office-isometric/SPEC.md), and the furniture of 0064 in [Office furniture](../office-furniture/SPEC.md). Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0005-office-scene](../changes/archive/0005-office-scene/SPEC.md)
- [0032-office-building](../changes/archive/0032-office-building/SPEC.md)
- [0053-pi-agent-kind](../changes/archive/0053-pi-agent-kind/SPEC.md) (modifies the term Character kind of 0032 only; its other entries are in [Server and terminal](../server-and-terminal/SPEC.md))
- [0072-flat-view-removal-and-error-reports](../changes/archive/0072-flat-view-removal-and-error-reports/SPEC.md) (modifies entries of 0005 and 0032 only; its other entries are in [Office isometric](../office-isometric/SPEC.md), [Office furniture](../office-furniture/SPEC.md), [Server and terminal](../server-and-terminal/SPEC.md), and [Issue reporting](../issue-reporting/SPEC.md))
- [0075-office-agent-menu](../changes/archive/0075-office-agent-menu/SPEC.md) (modifies entries of 0005 and 0032 only; its other entries are in [Office menus](../office-menus/SPEC.md))
- [0076-agent-mascots](../changes/archive/0076-agent-mascots/SPEC.md) (its modified entries of 0051 are in [Office isometric](../office-isometric/SPEC.md))

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: the table below lists them. Each entry under Change 0005 keeps the original id with the final text and a note that names the change that modified it. Change 0032 replaced the picture of the scene, and 0031 moved the scene into the window. Change 0051 changed 0032/FR-001, 0032/SC-007, and 0005/FR-003 for the Isometric style only; those rows are in [Office isometric](../office-isometric/SPEC.md). Change 0072 removed the Flat building and modified the entries that its row of the table lists, change 0075 modified the entries of its row, and change 0076 modified the entries of the last row; each carries its note.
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
- **0005/FR-003** (US1; 0072/US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 604 CSS px tall and the CEO floor holds no temp, and scrolls with them as the top floor WHILE the floor area is less tall or the CEO floor holds a temp; below it, one team floor per team, numbered from 1 in the order in which the existing teams were created, the newest team at the top, each team floor with the lead's desk alone in a lead office and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role. (modified by 0032; modified by 0051 and 0072: the rule that follows holds in the scene, which is the only drawing of the building; on every team floor, the lead office is a walled room in the back left corner with a door in its right wall, of one size on every floor: one desk column wide, and as deep as the back row with the lead's plate; the member desks fill the rest of the grid in reading order, beside the room first and then in the rows in front, under the room too, and on a floor one desk column wide all in front of it; the room has its own window on its back wall, centred behind the lead, with the floor sign above it; no window, picture, or shelf on the back wall crosses a wall of the room)
- **0005/FR-004** (US1): WHEN the status or the last output line of an agent changes, THE SYSTEM SHALL update the desk of that agent without a user action.
- **0005/FR-005** (US1): WHEN the user opens a desk, THE SYSTEM SHALL open that agent's live terminal in the same window, with keyboard focus, as 0003/FR-004 does for the agent list.
- **0005/FR-006** (US2): WHEN the user switches from one middle view to another, THE SYSTEM SHALL keep the project choice, the search for an agent by name, and the selected agent with its agent tab. (modified by 0031)
- **0005/FR-007** (US2; 0072/US1): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL apply the project choice and the search for an agent by name to the desks, with the same result as in the Agents view, SHALL always show the CEO floor, SHALL say on the CEO floor that the CEO is outside the project choice or the search WHILE the CEO's desk does not match, and SHALL show a team floor or the No team floor only while at least one of its desks matches; and IF no desk matches, THEN THE SYSTEM SHALL say that no agent matches the search and offer an action that clears the search, also while the error of 0051/FR-005 shows. Typing in the search does not move keyboard focus: focus stays in the search field, and no first-match desk takes it (0032, Notes from Deviations). (modified by 0032 and 0072: "WHILE the Office view shows" reads "WHILE the Office view shows the scene (not ...)", and ", also while the error of 0051/FR-005 shows" is added)
- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order, and, WHILE the office has no agent, on the CEO floor (0075/FR-007); SHALL open the floor menu of a floor from the Menu key or Shift+F10 on that floor's row of the Floors list (0075/FR-008), and, WHILE the Floors list is hidden in the icon layout, from the agent menu of a desk (0075/FR-009) and from the tab stop of a floor that has no desk (0075/FR-010); SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab. (modified by 0032, 0075: the floor menu routes and the tab stop of a floor with no desk are added)
- **0005/FR-009** (US4): WHERE the user's system asks to reduce motion, THE SYSTEM SHALL show the building with no moving or flashing element, each character with the eyes of its status, and the sleep sign still. (modified by 0032)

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
- **0032/FR-004** (US1; 0072/US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text, also WHILE the Preparing text or the error shows (the rows and their counts follow the office, not the drawing); and WHEN the user activates a row, THE SYSTEM SHALL show the Office view and, WHILE the scene shows, scroll to that floor and put keyboard focus on its first desk in reading order, or, WHILE the Preparing text or the error shows, keep keyboard focus on the row and announce the Preparing text (0070/FR-005) or the error text once, also when the activation itself makes the Office view show the error (0072/FR-001); and WHILE the scene shows, WHEN the user presses the Menu key or Shift+F10 on a row, THE SYSTEM SHALL open the floor menu of that floor (0075/FR-008), which leaves the activation of the row as it is. (modified by 0072: the clauses about the Preparing text and the error are added; modified by 0075: the floor menu key is added)
- **0032/FR-005** (US4): WHILE the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters and the sleep sign, in place, each desk on its own timing, with no flash and with no element that changes more than 3 times per second; SHALL change the eyes at a status change at once, without a transition; and SHALL stop every animation while the window is hidden and on floors outside the visible area.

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

- **0032/SC-001:** With a CEO, 3 teams, 2 agents without a role, and 1 temp, the building shows the CEO floor on top, the 3 team floors numbered by creation order with the newest on top, the No team floor with 2 desks at the bottom, each lead alone in its lead office, the members in the order of the Agents view, and the temp on its parent's floor with "temp", in 100% of 10 samples; after a fourth team is created, the numbers of the first 3 team floors do not change.
- **0032/SC-002:** For each of the 8 statuses of 0001/FR-014, the plate shows the full status word, 8 of 8; with the characters hidden, a user names the status of 8 of 8 desks from the plates; 0 plates show a short form of a status.
- **0032/SC-003:** With 5 agents with items on 3 floors, 5 of 5 desks show the Needs you signs, 5 of 5 accessible names and focus cards say that the agent needs the user with the latest event and the wait time, and the counts of the Floors list equal the items per floor in 100% of 20 samples.
- **0032/SC-004:** With 30 agents and the keyboard alone, the user reaches each of the 30 desks with the keys of 0005/FR-008, opens an agent with Enter, and selects an agent with Space while focus stays on the desk, with 0 pointer actions.
- **0032/SC-005:** While the Office view and the Agents view both have a view tab, 20 status changes give exactly 20 announcements in the live region. On Linux this is verified by the live-region text in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).
- **0032/SC-006:** With "reduce motion" off, a 60-second scan of the building with 30 agents finds 0 flashes, 0 elements that change more than 3 times per second, and no floor on which all desks blink at the same moment; while the window is hidden, and on floors outside the visible area, 0 animations run.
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
- **0032/A9:** The number of a team floor is its place in the order of creation among the existing teams. A new team never changes the other numbers; a deleted team moves the floors above it down by one.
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

## Notes from Deviations

- **CEO floor label number (0032, #214).** The label of the CEO floor carries a number one above the highest team floor ("N · CEO office"), so the number changes when teams are added or removed.
- **CEO floor pin height (0032, Deviation 1).** The CEO floor stays in view while the floor area is at least 604 CSS px tall and the CEO floor holds no temp. The first draft said 500. The flat CEO floor of 0032 measured 254 CSS px, 5 px more than the 249 px of the design brief and over the 4 px tolerance of the plan, so the pin was twice the measured height, 508, with the test height 507 under it. The constant is `CEO_PIN_MIN_HEIGHT` in `layout-mode.ts`. 0032/A12 keeps its text: 500 was the estimate that the measurement replaced. The drawn building art of the mockup restyle (a 54 px wall with window panes, a 17 px slab with the floor caption, 34 px plates) made the CEO floor 282 CSS px tall, so the pin is now twice that, 564, and the test height under it 563. The compact CEO floor of the window layout fix has its pinned label on a row of its own, so the floor is 302 CSS px tall, and the pin is now 604, with 603 under it. The 302 CSS px is the height with no temp: temps stand in rows below the CEO's office, so each row makes the floor taller than half of the pin height. The CEO floor with a temp is therefore never pinned and scrolls with the other floors as the top floor. The rule is `isFloorPinned` in `floor-layout.ts`.
- **The search does not move focus (0032, Office view).** The plan of 0005 moved keyboard focus to the first matching desk while the user typed in the search. The shipped Office view does not: typing in the search keeps focus in the search field, because the move took the field away after the first key. The final text is in 0005/FR-007 above.
- **Floors are numbered by team creation time.** The server keeps the creation time of each team (`created_at` in the `hierarchy.tree` answer, see the hierarchy protocol of 0002). Teams that existed before the column took their row order, so their numbers do not change.
- **The places of the small icon (0076/FR-001).** The search of the plan found no place beyond the five that FR-001 lists: the Organization rows (active and archived), the agent region header, the archived header, and both Needs you lists (the view and the short list in the navigation region) all draw the icon through one component, so all of them show the mascot. The Office desk had a branch that drew the 0032 character with no scene; no caller reached it since 0072, and it is unchanged.
- **The faded form (0076/FR-001, FR-002).** "The faded form while the agent is not running or is asleep" is read as the desk draws it: a stopped agent, and so an archived one, shows the faded mascot; an asleep agent shows the closed eyes and the sleep sign without the fade. The small mascot is a still picture made at build time from the solid figure of the desk, so it needs no 3D scene; it carries no laptop, because the figure of the desk has none.
- **Open items of the QA report.** Live "reduce motion" turned off again is now re-read when the window gets focus or shows again, because the platform web view sends no change event; the real-desktop check stays an owner row. The Up and Down walk of the lead office, the word "member" for an agent with no role, and the plain floors against the design are questions for the owner. See the [QA report](../changes/archive/0031-window-regions/qa-report.md).

## History

Each line is a change that was folded into this file, with the date its spec was archived. The first split line records the split of the office spec, and the last line records the split of this file.

- 0005-office-scene - 2026-11-23
- 0032-office-building - 2026-12-03
- 0053-pi-agent-kind - 2026-12-13 (the term Character kind only)
- 0072-flat-view-removal-and-error-reports - 2026-12-17 (modified entries of 0005 and 0032 only)
- 0075-office-agent-menu - 2026-12-18 (modified entries of 0005 and 0032 only)
- 0076-agent-mascots - 2026-12-18 (its modified entries of 0051 are in [Office isometric](../office-isometric/SPEC.md))
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
- split - 2026-12-14 - split to `specs/office-isometric/SPEC.md` (0051 and 0064)
