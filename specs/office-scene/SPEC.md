# Office scene

## Intent

An optional scene draws the agents as people in an office, beside the same list and terminals. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0005-office-scene](../changes/archive/0005-office-scene/SPEC.md)
- [0032-office-building](../changes/archive/0032-office-building/SPEC.md)
- [0051-office-3d-view](../changes/archive/0051-office-3d-view/SPEC.md)

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: the table below lists them. Each entry under Change 0005 keeps the original id with the final text and a note that names the change that modified it. Change 0032 replaced the picture of the scene, 0031 moved the scene into the window, and 0051 changed 0032/FR-001, 0032/SC-007, and 0005/FR-003 for the Isometric style only.
- Since 0031, the terms "the panel", "the agent list", "the office scene", and "the agent whose terminal is open in the focused window" have new meanings, which the Terms of Change 0031 in [Agent panel](../agent-panel/SPEC.md) give. An older entry that keeps its text is to be read with them.

  | Requirement | Modified by |
  |---|---|
  | 0005/FR-001, 0005/FR-006, 0005/SC-005, 0005/SC-006, 0005/PB-2 | 0031 |
  | 0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009, 0005/SC-001, 0005/SC-002, 0005/SC-003, 0005/SC-004, 0005/SC-007 | 0032 |
  | 0005 Key entities, Desk and Floor | 0032 |
  | 0005 Key entities, Department | removed by 0032 |
  | 0005 Key entities, Last view | 0031 |
  | 0005/A1 (assumption) | replaced by 0032 |
  | 0032/FR-001, 0032/SC-007 (Isometric style only) | 0051 |
  | 0005/FR-003 (Isometric style only) | 0051 |

Changes of other capabilities that this file names:

- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0008: [Needs-you queue](../needs-you-queue/SPEC.md)
- 0020: [Temporary agents](../temporary-agents/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)

## Change 0005: Office scene

### Intent

The owner liked the idea of an office that he can look at, but he disliked walking to an agent to see its result and the slow moves between projects. This change adds an optional second view to the panel: a flat picture of the office in which each agent sits at a desk, each project is a floor, and each team is a department. The picture shows what the panel list shows, and the user opens any agent's terminal from a desk in one step. It adds no way to do work that the panel cannot do. This change covers R7 of `docs/PRD.md`.

### Requirements

- **0005/FR-001** (US1): THE SYSTEM SHALL show the office scene as the Office view, the default middle view, beside the other middle views, and SHALL let the user switch between the Office view and any other middle view with one action each. (modified by 0031)
- **0005/FR-002** (US2): WHILE the Office view shows, THE SYSTEM SHALL show one desk for every agent of the project choice, each with a plate whose line 1 shows the agent's name, followed by "CEO", "lead", or "temp" where it applies, and whose line 2 shows the agent's status as the full status word of 0001/FR-014, never shortened and never by the eyes alone, and SHALL mark the selected agent's desk with a sign that is not color alone. The last output line shows in the focus card and the accessible name (0032/FR-002), in the agent's terminal, and in the Agents view, not on the plate. (modified by 0032)
- **0005/FR-003** (US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 604 CSS px tall and the CEO floor holds no temp, and scrolls with them as the top floor WHILE the floor area is less tall or the CEO floor holds a temp; below it, one team floor per team, numbered from 1 in the order in which the existing teams were created, the newest team at the top, each team floor with the lead's desk alone in a lead office and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role. (modified by 0032; modified by 0051 for the Isometric style only: on every team floor, the lead office is a walled room in the back left corner with a door in its right wall, of one size on every floor: one desk column wide, and as deep as the back row with the lead's plate; the member desks fill the rest of the grid in reading order, beside the room first and then in the rows in front, under the room too, and on a floor one desk column wide all in front of it; the room has its own window on its back wall, centred behind the lead, with the floor sign above it; no window, picture, or shelf on the back wall crosses a wall of the room)
- **0005/FR-004** (US1): WHEN the status or the last output line of an agent changes, THE SYSTEM SHALL update the desk of that agent without a user action.
- **0005/FR-005** (US1): WHEN the user opens a desk, THE SYSTEM SHALL open that agent's live terminal in the same window, with keyboard focus, as 0003/FR-004 does for the agent list.
- **0005/FR-006** (US2): WHEN the user switches from one middle view to another, THE SYSTEM SHALL keep the project choice, the search for an agent by name, and the selected agent with its agent tab. (modified by 0031)
- **0005/FR-007** (US2): WHILE the Office view shows, THE SYSTEM SHALL apply the project choice and the search for an agent by name to the desks, with the same result as in the Agents view, SHALL always show the CEO floor, SHALL say on the CEO floor that the CEO is outside the project choice or the search WHILE the CEO's desk does not match, and SHALL show a team floor or the No team floor only while at least one of its desks matches; and IF no desk matches, THEN THE SYSTEM SHALL say that no agent matches the search and offer an action that clears the search. Typing in the search does not move keyboard focus: focus stays in the search field, and no first-match desk takes it (0032, Notes from Deviations). (modified by 0032)
- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order; SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab. (modified by 0032)
- **0005/FR-009** (US4): WHERE the user's system asks to reduce motion, THE SYSTEM SHALL show the building with no moving or flashing element, each character with the eyes of its status, and the sleep sign still. (modified by 0032)

This change modified: 0003/FR-008. The final text is under 0003/FR-008.

Modified by later changes: 0005/FR-001, FR-006 (by 0031) and 0005/FR-002, FR-003, FR-007, FR-008, FR-009 (by 0032), and 0005/FR-003 for the Isometric style only (by 0051); the entries above carry the final text. Read this section with the meanings of 0031: "the panel" is the window, "the scene" is the Office view.

### Preserved behaviors

- **0005/PB-1:** The scene shows data and starts no action of its own: it does not create, start, stop, or delete agents, and it sends no input to any terminal except through the terminal that the user opens (0001/FR-017).
- **0005/PB-2:** The window is the main interface (`docs/PRD.md` section 4.1, as 0031 amends it). The Agents view keeps every function of the agent list, and the Office view adds no agent function that the Agents view lacks. Both views open an agent and select an agent without opening it (0031/FR-004). (modified by 0031)
- **0005/PB-3:** Every state shows as text, never color alone (0001/FR-014), and every scene action is available from the keyboard (0001/FR-028).
- **0005/PB-4:** Opening or closing the scene starts, stops, or changes no agent. Agents keep running while no desktop app is open (0001/FR-019).
- **0005/PB-5:** office-harness sends no office data outside the user's machine; the scene reads the same data as the panel and stores nothing else (0001/FR-005).
- **0005/PB-6:** The scene writes no CLI configuration file and no project file (0001/FR-021).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Desk | One agent in the scene. | agent name, status, last output line | One per agent. Shows an existing agent; it is not stored. (modified by 0032: see Change 0032, Key entities) |
| Floor | The desks of one project. | project name, agent count | One per project, plus "No project". Not stored. (modified by 0032: a floor is now one team, the CEO floor, or the No team floor) |
| Department | The desks of one team on a floor. | team name | One per team. Exists only where 0002 is present. Not stored. (removed by 0032: the team floor takes its place) |
| Last view (extends 0003) | Where the user left the app. | last middle view (Office or Agents), in addition to the 0003 attributes | One per desktop app on the machine, as in 0003 A4. (modified by 0031: the open view is the last of the Office view and the Agents view that showed) |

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

| Term | Meaning |
|---|---|
| Agent, status, CLI, command | As defined in 0001. |
| Role, team, CEO, team lead, member, parent | As defined in 0002. |
| Needs you, item, latest event, wait time | As defined in 0008. |
| Temp | As defined in 0020. |
| Office view, Agents view, navigation region, agent region, selected agent, open an agent | As defined in 0031. |
| Building | The Office view as this change draws it: the floors stacked from the CEO floor at the top to the No team floor at the bottom. |
| CEO floor | The top floor. It holds the CEO's office with the CEO's desk and, outside that office, the desks of the CEO's temps. While the floor area is tall enough, it stays in view while the other floors scroll (0005/FR-003). |
| Floor area | The part of the Office view under its header that shows the floors. |
| Team floor | The floor of one team (0002/FR-002), labelled with its number and the team's name, for example "2 · mobile". |
| No team floor | The bottom floor, labelled "0 · No team". It holds the desks of agents without a role (0002/PB-1). |
| Lead office | A room on a team floor that holds only the team lead's desk, labelled "lead office". |
| Desk | One agent in the building: a desk with the agent's character behind it and a plate in front of it. |
| Plate | The text of a desk. Line 1 is the agent's name, followed by "CEO", "lead", or "temp" for those agents. Line 2 is the status. |
| Character | The picture of an agent at its desk, with eyes. It is decoration: it carries no fact that the plate and the accessible name do not carry. |
| Character kind | The look of a character. It follows the agent's CLI command: one kind each for `claude`, `codex`, `gemini`, and `opencode`, and one general kind for any other command. |
| Sleep sign | The "z z" beside the character of an `asleep` agent. |
| Needs you signs | The signs on the desk of an agent with a Needs you item: a dashed ring around the plate and a bell beside the character. |
| Focus card | A small card next to a desk that shows while the desk has keyboard focus or the pointer is over it. |
| Reading order | On a floor: the lead office first, then the member desks row by row, each row from left to right. In the building: the CEO floor first, then the floors from top to bottom. |

### Requirements

- **0032/FR-001** (US2): THE SYSTEM SHALL draw each desk's character in the character kind of the agent's CLI command, in original art that uses no logo, mascot, or brand color of a CLI vendor, hidden from assistive technology, with the eyes that the table "Eyes by status" gives for the agent's status; and IF the art of a character kind cannot load, THEN THE SYSTEM SHALL draw a plain placeholder character and leave the plate unchanged. (modified by 0051 for the Isometric style only: the rule that the art uses no logo, mascot, or brand color of a CLI vendor holds for the Flat style; in the Isometric style, 0051/FR-009 and 0051/A15 decide which mascot shows and whether a brand color shows)
- **0032/FR-002** (US2, US3): THE SYSTEM SHALL give each desk an accessible name with the agent's name, role, team, and status, the latest event and the wait time of its Needs you item when it has one, and its last output line, and SHALL show the same facts as text in a focus card while the desk has keyboard focus or the pointer is over it; the focus card SHALL stay while the pointer is over it and SHALL hide on Escape without a move of keyboard focus.
- **0032/FR-003** (US2): WHILE an agent has a Needs you item, THE SYSTEM SHALL show the Needs you signs on its desk.
- **0032/FR-004** (US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text; and WHEN the user activates a row, THE SYSTEM SHALL show the Office view, scroll to that floor, and put keyboard focus on its first desk in reading order.
- **0032/FR-005** (US4): WHILE the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters and the sleep sign, in place, each desk on its own timing, with no flash and with no element that changes more than 3 times per second; SHALL change the eyes at a status change at once, without a transition; and SHALL stop every animation while the window is hidden and on floors outside the visible area.

This change modified 0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009, and the success criteria 0005/SC-001 to 0005/SC-004 and 0005/SC-007. The final text is under Change 0005, with notes. It replaced assumption 0005/A1 (see Assumptions replaced above). The entity Department is removed.

### Preserved behaviors

- **0032/PB-1:** A desk starts no action of its own: a click or Enter opens the agent, Space selects it as Space on a row of the Agents view does (0031/FR-004), and nothing else happens (0005/PB-1).
- **0032/PB-2:** Every status shows as text, never color alone (0001/FR-014, 0005/PB-3), and `asks permission` and `compacting` show in the Agents view and in the details as before (0024/FR-020).
- **0032/PB-3:** A desk shows each change of its agent's status and last output line without a user action (0005/FR-004).
- **0032/PB-4:** The building stores nothing and needs no new data from the server: the character kind comes from the agent's command. The character art comes with the app, and no office data leaves the user's machine (0005/PB-5, 0001/FR-005).
- **0032/PB-5:** The user does not place, move, or rename desks. The layout follows the data (0005 A3).

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Desk (modified) | One agent in the building. | name, role label, status, last output line, Needs you item, character kind | One per agent. Shows an existing agent; it is not stored. |
| Floor (modified) | The desks of one team, the CEO floor, or the No team floor. | number, label, number of Needs you items | One per team, plus the CEO floor and the No team floor. Not stored. It replaces the floor per project of 0005. |
| Lead office (added) | The room of one team lead on its team floor. | the lead's desk | One per team. Not stored. |
| Character kind (added) | The look of an agent's character. | the CLI command it follows | Comes from the agent's command. Not stored. |
| Department (removed) | The desks of one team on a project floor. | | The team floor takes its place. |

### Success criteria

- **0032/SC-001:** With a CEO, 3 teams, 2 agents without a role, and 1 temp, the building shows the CEO floor on top, the 3 team floors numbered by creation order with the newest on top, the No team floor with 2 desks at the bottom, each lead alone in its lead office, the members in the order of the Agents view, and the temp on its parent's floor with "temp", in 100% of 10 samples; after a fourth team is created, the numbers of the first 3 team floors do not change.
- **0032/SC-002:** For each of the 8 statuses of 0001/FR-014, the plate shows the full status word, 8 of 8; with the characters hidden, a user names the status of 8 of 8 desks from the plates; 0 plates show a short form of a status.
- **0032/SC-003:** With 5 agents with items on 3 floors, 5 of 5 desks show the Needs you signs, 5 of 5 accessible names and focus cards say that the agent needs the user with the latest event and the wait time, and the counts of the Floors list equal the items per floor in 100% of 20 samples.
- **0032/SC-004:** With 30 agents and the keyboard alone, the user reaches each of the 30 desks with the keys of 0005/FR-008, opens an agent with Enter, and selects an agent with Space while focus stays on the desk, with 0 pointer actions.
- **0032/SC-005:** While the Office view and the Agents view both have a view tab, 20 status changes give exactly 20 announcements in the live region. On Linux this is verified by the live-region text in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).
- **0032/SC-006:** With "reduce motion" off, a 60-second scan of the building with 30 agents finds 0 flashes, 0 elements that change more than 3 times per second, and no floor on which all desks blink at the same moment; while the window is hidden, and on floors outside the visible area, 0 animations run.
- **0032/SC-007:** 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command show 5 different character kinds; with the art blocked, 5 of 5 show the placeholder character and an unchanged plate; a review of the art finds 0 logos, mascots, or brand colors of a CLI vendor. (modified by 0051 for the Isometric style only: it holds for the Flat style; in the Isometric style, 0051/SC-012 replaces it)
- **0032/SC-008:** With a temp whose parent is the CEO, a project choice that hides the CEO's desk, a floor area of 604 and of 603 CSS px, a CEO floor with and without a temp, and a middle region of 360 CSS px, the building shows the temp on the CEO floor outside the CEO's office, the text that the CEO is outside the project choice (0 texts that the office has no CEO), the CEO floor without a temp in view while the floors scroll at 604 and scrolling with them at 603, the CEO floor with a temp scrolling with them at 604, and the lead office above the member rows on each team floor at 360, in 10 of 10 samples.

**Eyes by status** (read with 0032/FR-001):

| Status (0001/FR-014) | Eyes | Other signs |
|---|---|---|
| `working` | Look down at the laptop and blink. | The laptop screen is lit. |
| `waiting for input` | Wide open, look forward. | None, unless the agent has a Needs you item. |
| `failed` | X shapes. | None. |
| `asleep` | Closed. | The sleep sign. |
| `stopped` | Open, faded, no blink. | The character is faded. |
| `starting` | Half open. | None. |
| `exited` | Closed. | No sleep sign. The laptop is closed. |
| `interrupted` | Half open, look to the side. | None. |

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no agents. | Empty | The CEO floor says that the office has no agents yet and offers the window's action that creates an agent (0001). No other floor shows. |
| The office has no CEO. | Empty | The CEO floor shows with the text that the office has no CEO. |
| The office has a CEO, but the project choice or the search hides the CEO's desk. | Boundary | The CEO floor shows the CEO's office empty, with the text that the CEO is outside the project choice or the search, never the text that the office has no CEO (0005/FR-007). |
| A team has no members. | Empty | Its floor shows the lead office and the text that the team has no members. |
| No agent is without a role. | Empty | The No team floor does not show. |
| No desk matches the search, or the search text is only spaces. | Empty, Invalid | 0005/FR-007. Only spaces count as no search, as in 0005. |
| The lead does not match the search, but a member does. | Boundary | The floor shows, and the lead office shows as an empty labelled room. |
| A team is deleted. | Concurrent | Its floor goes, and the floors above it go down by one number. |
| An agent changes team or role. | Concurrent | Its desk moves to its new floor. When it had keyboard focus, focus stays on it. |
| The agent of the focused desk is deleted, or a temp ends (0020). | Concurrent | Focus moves to the next desk, to the previous desk when none follows, and to the heading of the Office view when no desk is left; the change is announced (as in 0005). |
| A name is too long for the plate. | Boundary | The name is cut with a visible sign. The accessible name and the focus card hold the full name. |
| The agent has no output yet. | Boundary | The focus card says that there is no output yet, never an old line of another agent. |
| 100 or more agents. | Boundary | The floors scroll. The CEO floor stays at the top while the floor area is at least 604 CSS px tall and the CEO floor holds no temp. No text gets smaller (0005/SC-004, 0033). |
| A temp's parent has no role. | Boundary | The temp's desk is on the No team floor. |
| A temp's parent is the CEO. | Boundary | The temp's desk is on the CEO floor, outside the CEO's office, and the CEO floor scrolls with the other floors, whatever the floor area height (0005/FR-003). |
| The middle region is too narrow for the lead office and one member desk side by side, as at 360 CSS px. | Boundary | The lead office stands above the member rows (0005/FR-003). |
| The floor area is less than 604 CSS px tall, as at 200% zoom in a 900 px tall window. | Boundary | The CEO floor scrolls with the other floors as the top floor (0005/FR-003). |
| The user activates the Floors row of a floor that shows no desk, such as a CEO floor without a CEO. | Boundary | The Office view scrolls to that floor, and focus goes to the first desk below it in reading order, or stays on the row when the building shows no desk. |
| The art of a character kind does not load. | Failure | FR-001. |
| The user turns "reduce motion" on or off while the building shows. | Boundary | The building follows the new setting at once. |
| The window is hidden or minimized. | Boundary | Every animation stops (FR-005). |
| The server stops, or rejects the token. | Failure, Unauthorized | The states of 0001 show (0031 PB-5). |

### Assumptions

- **0032/A1:** The building is a fixed picture: the user does not turn, tilt, or zoom a camera. The characters are images made once from 3D models, so the scene looks 3D and stays as light as a flat picture. A first release may use flat placeholder characters and change the art later. Decided when this spec was requested.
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

## Change 0051: Office view in an isometric style

### Intent

The owner wants the Office view to show the building as a solid place: the same building of 0032, drawn as rooms with depth and solid objects, seen straight from the front and from above at one fixed angle. This Isometric style is the default. The user scrolls down through the building, points at an agent to read about it, clicks to open it, and goes with one action to the next agent that needs him. There are no camera moves. The Flat building of 0032 stays as a choice and as the view for a computer that cannot draw the new style. The new style must be light: it must not slow the app or keep the computer busy while nothing changes.

Where a requirement of 0005 or 0032 names "the building", "a desk", "a floor", "the plate", "the character", "the focus card", "the Floors list", or "motion", it holds in both styles. The scene is drawn with three.js. A computer can report a working 3D context and still draw in software, so a failed start alone does not detect a slow scene: FR-006 asks for a speed check as well.

### Terms

| Term | Meaning |
|---|---|
| Style | One of two ways to draw the building in the Office view: Isometric or Flat. |
| Isometric | The building drawn as solid rooms with solid objects: each floor a room with a floor, a back wall, two side walls, its furniture, and its mascots, seen straight from the front and from above at one fixed angle, so that the tops and the fronts of objects show. Each floor is drawn in perspective (see 0051 Notes from Deviations). It is the default style. |
| Flat | The building of 0032, unchanged. |
| Scene | The drawn building in the Isometric style. |
| Unavailable | The state of a computer where the scene cannot be drawn well enough: it cannot start, it was lost while it showed, or it failed the speed check of FR-006. |
| Next waiting | The action that moves keyboard focus to the desk of the next agent that has a Needs you item, in the order of Needs you (0008/FR-003). |
| Solid object | An object of the scene with a volume: it shows its top, its front, and the sides that face the viewer, and one fixed light gives each of those faces its own shade. A flat picture, or a picture that turns to face the viewer, is not a solid object. |
| Mascot | The character of a desk in the Isometric style: a solid figure. Its kind follows the program of the agent's command, as the character kind of 0032/FR-001 does. |
| Kind mascot | The solid form of the 0032 character of a kind: the same body, color, and feature, made with volume. It is original art of office-harness. |
| Provider mascot | The provider's own public mascot or character, made by office-harness itself in its likeness, for a kind whose provider has one. |
| General mascot | The kind mascot of the 0032 general character, the mascot of office-harness for every other program. |

### Requirements

- **0051/FR-001** (US1): THE SYSTEM SHALL show in the header of the Office view, with the project choice and the search, a style control with the two choices Isometric and Flat that shows the current style and works with the keyboard; SHALL store the user's choice on this computer so that it survives a restart; SHALL show the Isometric style while no choice is stored, for a new user and for a user from before this change; and, WHEN the user changes the style, SHALL keep the project choice, the search, the selected agent, and the desk that has keyboard focus.
- **0051/FR-002** (US1): WHILE the Office view shows the Isometric style, THE SYSTEM SHALL show every floor and every desk that the Flat style shows for the same project choice and search, in the same order and with the same labels; SHALL show on each plate the same two lines as 0032 (name and role word on line 1, the full status word on line 2) with text at least 11 CSS px tall on screen; SHALL draw each character as its mascot (FR-009) with the eyes that the table "Eyes by status" of 0032 gives for its status, and the sleep sign, the Needs you signs, and the selected mark as 0032 does; SHALL keep one fixed view, straight from the front and from above at one angle so that the tops and the fronts of objects show, which the user scrolls up and down as he scrolls the Flat building, with no turn, tilt, or zoom of the view and no scroll to the side WHILE the middle region is 360 CSS px wide or wider; SHALL give a pointer hover or click to the desk whose mascot, desk, or plate is in front at that point; and, WHEN plates cover one another, SHALL show on top the plate of the desk that has keyboard focus, else of the desk under the pointer, else of the selected agent's desk, and else of the front desk. (modified by Amendment 1 of 0051: it adds the mascot and the solid view; the rule for the pointer and for the plate order was in the original FR-002)
- **0051/FR-003** (US2): THE SYSTEM SHALL show in the header of the Office view, in both styles, a Next waiting button with a visible name and an accessible name, and SHALL accept the key N while a desk has keyboard focus for the same action; WHEN the user uses Next waiting, THE SYSTEM SHALL take the desk that has keyboard focus, or else the desk that had it last in the building, and SHALL move keyboard focus to the desk of the agent that comes after that desk's agent in the order of Needs you (0008/FR-003), or to the desk of the first agent in that order when that desk's agent has no item or no desk had focus, counting only desks that show and starting again at the first after the last; SHALL show that desk's focus card; and SHALL NOT open or select the agent or remove its item; and IF no desk that shows has a Needs you item, THEN THE SYSTEM SHALL keep the view and the keyboard focus and SHALL say, as visible text and once to screen readers, that no agent needs the user, or, WHILE Needs you has items that the project choice or the search hides, that no agent in the current project choice or search needs the user.
- **0051/FR-004** (US2, US4): WHEN keyboard focus moves to a desk, in either style and by any route (the keys of 0005/FR-008, Next waiting, or a Floors list row), THE SYSTEM SHALL bring the desk into view with its plate unobstructed, not covered by the CEO floor that stays in view (0005/FR-003) and not covered by another plate.
- **0051/FR-005** (US3): IF the scene is Unavailable, THEN THE SYSTEM SHALL show the Flat building in its place within 2 seconds, with a notice that says in plain words that the scene is not available and why (it cannot start on this computer, it was lost, or the computer draws it too slowly), SHALL keep the user's stored style choice, SHALL offer a "Try again" button, and SHALL announce the notice once to screen readers.
- **0051/FR-006** (US3): WHEN the Isometric style is to show for the first time on this computer or for the first time after an update of the app, or WHEN the user presses "Try again", THE SYSTEM SHALL keep the Flat building on screen while it draws the current building in the scene for a check of at most 2 seconds; SHALL show the scene when it has drawn at least 30 frames in that time with a median of 50 ms or less for a frame, and SHALL treat the scene as Unavailable otherwise; and SHALL store the result on this computer and use it until the next check.
- **0051/FR-007** (US5): WHILE the Isometric style shows, THE SYSTEM SHALL draw no frame while nothing changes and no animation runs, SHALL draw no frame while the window is hidden or minimized, and SHALL keep the motion limits of 0032/FR-005 and 0005/FR-009.
- **0051/FR-008** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw every object of the scene (the floors, the walls, the windows, the desks, the chairs, the laptops, the shelves and their books, the plants, the picture, and the mascots) as a solid object, lit by one fixed light so that its top, its front, and its sides show in different shades; and SHALL draw no object as a flat picture or as a picture that turns to face the viewer, except the sleep sign of 0032, the eyes of a mascot on a thin panel on its face, and the marks painted on a solid object.
- **0051/FR-009** (US1): WHILE the Isometric style shows, THE SYSTEM SHALL draw each agent's character as the mascot of its kind: the provider mascot of the kind WHERE A15 allows it, else the kind mascot of the kind, and the general mascot for every other program; SHALL make each mascot itself, in code or in a model file of its own, and SHALL ship no image or model file taken from a provider; SHALL use no logo, wordmark, or icon of a provider on a mascot, and the brand color of a provider only WHERE A15 allows that provider's mascot; SHALL show on each mascot the eyes of the agent's status, the sleep sign, and the faded look as 0032 does; and IF the model of a mascot cannot be made, THEN THE SYSTEM SHALL draw the kind mascot of its kind, or else the general mascot, and leave the plate unchanged.

This change modified 0032/FR-001, 0032/SC-007, and 0005/FR-003 for the Isometric style only. The notes under those entries say how. `FR-002` above is the text that Amendment 1 of 0051 modified; the earlier text is not repeated.

### Preserved behaviors

- **0051/PB-1:** The Flat style keeps every behavior of 0005 and 0032: floors, plates, characters, focus card, Floors list, search, project choice, keys, and motion limits, as they are before this change, plus Next waiting (FR-003) and bring into view (FR-004).
- **0051/PB-2:** A desk starts no action of its own in either style: a click or Enter opens the agent, Space selects it, and nothing else happens (0032/PB-1, 0005/PB-1). Next waiting moves keyboard focus only.
- **0051/PB-3:** The scene stores nothing about agents and needs no new data from the server. The only new stored values are the user's style choice and the result of the speed check, both on this computer, and no office data leaves the user's machine (0032/PB-4, 0001/FR-005).
- **0051/PB-4:** The Agents view, the Needs you list, the jump shortcut (0008/FR-007), the agent region, and the status announcements work as before, with the same status text for the same agent in every view and style (0005/SC-003, 0005/PB-3).
- **0051/PB-5:** The Office view still shows on the first start (0005/FR-001), now in the Isometric style.

### Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Style choice | How the user wants the building drawn. | Isometric or Flat | One per desktop app on the machine. Stored in the last view, which is kept in the office settings, as 0031 keeps it, and survives a restart. |
| Speed check result | Whether this computer draws the scene well enough. | Available or Unavailable, the app version of the check | One per desktop app on the machine. Stored in the last view, with the style choice. |

### Success criteria

- **0051/SC-001:** With 12 agents in 3 teams and no stored style, the Office view shows the Isometric style, and a user finds a named agent's desk and opens its terminal in under 10 seconds.
- **0051/SC-002:** With the same 12 agents, the status words, names, and floor labels that the plates show are equal in the Flat and the Isometric style: 12 of 12 agents, in each style.
- **0051/SC-003:** With the scene set Unavailable (A12), the Office view in the Isometric style shows the Flat building and the notice within 2 seconds in 100 percent of 10 tries, with 0 blank views; "Try again" shows the scene when the scene can draw again; and after the user chooses Flat, the notice shows 0 times in 5 restarts.
- **0051/SC-004:** With the scene set Available (A12), 30 agents, and only the keyboard, a user reaches each of the 30 desks in the Isometric style with the keys of 0005/FR-008, with the plate unobstructed and inside the visible part after each move (30 of 30), opens one agent with Enter, and selects another with Space.
- **0051/SC-005:** In each of the two styles, 20 status changes give exactly 20 announcements in the live region.
- **0051/SC-006:** With 5 Needs you items on 3 floors, 2 of them outside the visible part, 5 uses of Next waiting put keyboard focus on the 5 desks in the order of Needs you, each inside the visible part with its plate unobstructed and its focus card shown, and the 6th use returns to the first, in both styles; the 6 uses open 0 agents and remove 0 items; with 0 items, a use keeps the view and the focus and gives exactly 1 announcement that no agent needs the user.
- **0051/SC-007:** With the scene set Available (A12) and 100 agents in 10 teams, the Isometric style shows in under 2 seconds after the Office view opens, on the reference computer of A8.
- **0051/SC-008:** With 100 agents in 10 teams, during a scroll of the building from top to bottom in 10 seconds, 95 percent of frames take 17 ms or less, on the reference computer of A8.
- **0051/SC-009:** With 30 agents and no change, and with the window visible, the scene draws 0 frames in 10 seconds with "reduce motion" on, and at most 12 frames per second with it off; with the window hidden it draws 0 frames in 10 seconds; and 0032/SC-006 and 0005/SC-007 pass in the Isometric style.
- **0051/SC-010:** With 100 agents in 10 teams, the processes of the desktop app, its web view included, use at most 50 MB more memory with the Isometric style shown than with the Flat style shown, measured after 60 seconds on the reference computer of A8, and the Isometric style adds at most 1 MB to the size of the installed app.
- **0051/SC-011:** After the user chooses Flat and restarts the app, the Office view shows Flat; after a switch from Isometric to Flat and back, the project choice, the search, the selected agent, and the focused desk are the same, in 5 of 5 tries.
- **0051/SC-012:** With 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command, the Isometric style shows 5 different mascots, each the one that FR-009 and A15 give its kind (5 of 5); every face of an object that shows has the shade of its direction, and a still of one floor at 1440 by 900 CSS px shows tops, fronts, and sides in 3 different shades; a review of the scene finds 0 objects drawn as flat pictures other than the sleep sign and the eye panels; and the app holds 0 image or model files taken from a provider. It replaces 0032/SC-007 for the Isometric style.

### Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The office has no agent. | Empty | The empty office of 0005 shows, with the New agent button. The style control and Next waiting do not show, as the project choice and the search do not, until the office has an agent. |
| No desk matches the search. | Empty | The text "No agent matches the search" and the Clear search button, in both styles. |
| 100 or more agents, or one floor with 100 members. | Boundary | The scene shows in under 2 seconds (SC-007) and scrolls smoothly (SC-008); the members wrap into more rows, with no scroll to the side (FR-002). |
| An agent is added, removed, or changes status while the scene shows. | Concurrent | The scene shows the change without a scroll and without a flash (0032/FR-005). |
| The item of the focused desk leaves Needs you, then the user uses Next waiting. | Concurrent | Focus goes to the first agent in the order of Needs you (FR-003). |
| Needs you has items, but the search hides every desk that has one. | Boundary | Next waiting keeps the view and focus and says that no agent in the current project choice or search needs the user (FR-003). |
| Needs you has one item, and its desk has focus. | Boundary | Next waiting keeps focus on that desk; it is both the next and the first. |
| The window is resized, or the zoom of the app is 200 percent. | Boundary | The scene fills the area, the header controls stay reachable, and the plate text keeps its size (FR-002). |
| The window is very narrow, as at 360 CSS px. | Boundary | The header controls wrap, no control is cut off, and the building has no scroll to the side. |
| The scene is lost while it shows. | Failure | FR-005: the Flat building and the notice show; the stored style stays. |
| The speed check fails on a computer that reports a working start. | Failure | FR-005: the Flat building and the notice show with the reason "draws too slowly", at each start, until "Try again" passes or the user chooses Flat. |
| A desk is partly behind another object in the drawing. | Boundary | The pointer reaches the object in front; keyboard use brings the desk into view with its plate unobstructed (FR-004). |
| The style choice that is stored names a style that this version does not know. | Invalid | The Isometric style shows, and the stored value is replaced at the next choice. |
| The user's system asks to reduce motion while the scene shows. | Concurrent | The idle animation stops (0005/FR-009). |
| The provider mascot of a kind is not allowed (A15). | Boundary | The kind mascot shows for that kind, without the provider's brand color (FR-009). |
| The command runs the program through another name, such as a script. | Boundary | The kind follows the name of the program in the command, as in 0032; an unknown name gets the general mascot. |
| The model of a mascot cannot be made. | Failure | The kind mascot shows, or else the general mascot, and the plate does not change (FR-009). |

### Assumptions

- **0051/A1:** The default style is Isometric for every user without a stored choice, new or old (owner, 2026-12-12).
- **0051/A2:** The view is fixed, from the front and above, as 0032/A1 and 0032/A2 say. The scene is drawn live with three.js and a fixed camera. 0032/A1 says that the characters are images made once; that sentence describes the Flat building.
- **0051/A3:** The interactions are: scroll through the building, the focus card on hover and focus, click or Enter to open, Space to select, the keys of 0005/FR-008, the Floors list, and Next waiting. There is no camera move of any kind, and no camera follows an agent, because the agents stay at their desks (owner, 2026-12-12). No interaction changes data.
- **0051/A4:** The Flat style stays for good. It is the guaranteed view for a computer that cannot draw the scene, and the style that the other specs describe. Removing it later is a new change.
- **0051/A5:** The style choice is stored on this computer with the last view, because a different computer may draw the scene better or worse.
- **0051/A6:** The 12 frames per second of SC-009, the 17 ms frame time of SC-008, and the 50 MB and 1 MB budgets of SC-010 are design values for "highly optimized and light" (owner, 2026-12-12).
- **0051/A7:** The 11 CSS px floor for plate text (FR-002) is the least readable size in the Flat style. The plates are HTML over the drawing, so the perspective does not scale them and every plate keeps it.
- **0051/A8:** The reference computer of SC-007, SC-008, and SC-010 is a laptop made in the last five years with integrated graphics and 8 GB of memory (owner, 2026-12-12). The QA report names the model that it used.
- **0051/A9:** A speed check of 50 ms per frame (20 frames per second) catches a scene that a computer draws too slowly, whatever the cause. The web view may report a working start for software drawing, so a check of the start alone is not enough. The result is stored so that the check does not delay every start; an update of the app or "Try again" checks again. If the computer later draws the scene more slowly without a loss, the scene can stutter with no notice until the next check. This is accepted: the user can choose Flat, and the next update of the app checks again.
- **0051/A10:** The scene needs no network and no data from outside the app, and the art and the code come with the app (0032/PB-4).
- **0051/A11:** The key N is free inside the building: 0005/FR-008 uses arrows, Home, End, Page Up, Page Down, Enter, and Space, and an app shortcut (0036) cannot be a letter alone.
- **0051/A12:** Tests can set the scene Available or Unavailable without the speed check of FR-006, because the web views of the test machines draw in software. SC-003, SC-004, SC-005, SC-006, SC-007, and SC-009 run with that setting. SC-008, SC-010, and the speed check itself run only on the reference computer.
- **0051/A13:** Plates of desks in rows behind can be covered by the row in front. This is accepted: FR-002 says which plate stays on top, and keyboard focus always shows its desk's plate unobstructed (FR-004).
- **0051/A14:** Next waiting follows the order of Needs you (0008/FR-003), not the order of the floors, so that it reaches the most urgent item first, as the jump shortcut does. It moves focus but does not open, so that the user sees the desk and its card before he acts; the jump shortcut still opens the top agent at once (0008/FR-007).
- **0051/A15:** A provider mascot, and the brand color of a provider, are the trademark or the character of their provider, and the repository is public. The owner decides for each provider whether office-harness draws its own likeness of that mascot in its brand color, and the decision is recorded here. Decided by the owner, 2026-12-12: he wants recognizable look-alikes and accepts the trademark risk. Each of the kinds `claude`, `codex`, `gemini`, and `opencode` shows its provider mascot, which office-harness builds in code from simple solids in the shape and the colors of a public look of its tool that the owner chose: a blocky orange creature for `claude`, a puffy cloud from lavender to blue for `codex`, a rainbow arch like a letter A without its bar for `gemini`, and a dark tile with a light frame and a dark screen for `opencode`, which stays opaque when faded, with its colors washed toward gray, so that it never looks like glass. Every other program shows the general mascot in a look that the owner chose too: a white robot head with a black visor and two small pointed ears, without arms. No mascot uses a file, logo, wordmark, or icon of a provider. Each of these mascots is one line in the code, so that a later no turns a kind back to its kind mascot.
- **0051/A16:** One fixed light from above and in front and a soft ambient light, with no cast shadows, keep the scene inside the budgets of SC-007 to SC-010; the dark shape under each desk stands in for a shadow.
- **0051/A17:** A mascot shows the status of its agent with the same eyes as the characters of 0032, also where the original character has other eyes, so that a status looks the same in every kind; on a mascot with a dark face the lines of the eyes are white, so that every eye form shows; the plate still shows the status as text (0005/PB-3).

### Out of scope

- Any camera move: turning, tilting, zooming, or moving the view to the side (owner, 2026-12-12).
- A 3D style with a free camera.
- A camera that follows an agent, or a tour of the building.
- Moving an agent, a team, or a floor by dragging, or any change of data from the scene.
- Characters that walk between desks, paths, or any simulation of the office.
- Movement of a mascot other than the breathing, the blink, and the sleep sign of 0032: no walking, waving, or typing.
- Editing the building layout, its furniture, or its colors, and any day and night or weather effect.
- Shadows cast by objects.
- Provider logos, wordmarks, and icons, on a mascot or anywhere in the scene; a provider's brand color unless A15 allows it.
- Sound, virtual reality, and touch gestures (the desktop app has a pointer and a keyboard).
- A second window for the scene, and a scene with more than one project at once.
- Saving a picture or a video of the scene.
- Removing or changing the Flat style (A4).

### Notes from Deviations

- **The lead office is a room in the corner (0051).** In the Isometric style, every team floor has the lead office as a walled room of one size in its back left corner, and the member desks fill the rest of the grid, also under the room. The note under 0005/FR-003 gives the rule.
- **Each floor is drawn in perspective (0051).** The view stays fixed and straight from the front at one angle, and the user does not turn, tilt, zoom, or move it. Each floor is drawn in perspective, as an eye before the middle of its room sees it: the floor and the side walls run toward the back, and a desk or a mascot further back shows smaller, down to three quarters of its size at the back wall. Each floor has its own eye, so the look of a floor does not change while the building scrolls. The desks stand further apart, a row holds fewer desks at a given width, and the building is taller, so that the plates of one row do not cover each other.
- **The reference computer is not of the A8 class (0051).** SC-007, SC-008, and SC-010 were measured on a desktop computer, with the scene also drawn on its integrated graphics, which only approximates the graphics of A8, and once with the processor limited to 25 percent, which only shows that the speed check fails on a slow machine. No A8 laptop was measured: this stays an open item for the owner, and such a laptop could get the Flat building. The measures also predate the solid scene; the QA report of 0051 says which state each number measured.
- **The speed check judges the speed, not the drawing method (0051).** With software drawing forced on the reference desktop, the check passed with a median frame of 16 ms. With the processor limited to 25 percent, the median frame was 110 ms, the check failed, and the view showed Flat with the reason "draws it too slowly".

## Notes from Deviations

- **CEO floor label number (0032, #214).** The label of the CEO floor carries a number one above the highest team floor ("N · CEO office"), so the number changes when teams are added or removed.
- **CEO floor pin height (0032, Deviation 1).** The CEO floor stays in view while the floor area is at least 604 CSS px tall and the CEO floor holds no temp. The first draft said 500. The flat CEO floor of 0032 measured 254 CSS px, 5 px more than the 249 px of the design brief and over the 4 px tolerance of the plan, so the pin was twice the measured height, 508, with the test height 507 under it. The constant is `CEO_PIN_MIN_HEIGHT` in `layout-mode.ts`. 0032/A12 keeps its text: 500 was the estimate that the measurement replaced. The drawn building art of the mockup restyle (a 54 px wall with window panes, a 17 px slab with the floor caption, 34 px plates) made the CEO floor 282 CSS px tall, so the pin is now twice that, 564, and the test height under it 563. The compact CEO floor of the window layout fix has its pinned label on a row of its own, so the floor is 302 CSS px tall, and the pin is now 604, with 603 under it. The 302 CSS px is the height with no temp: temps stand in rows below the CEO's office, so each row makes the floor taller than half of the pin height. The CEO floor with a temp is therefore never pinned and scrolls with the other floors as the top floor. The rule is `isFloorPinned` in `floor-layout.ts`.
- **The search does not move focus (0032, Office view).** The plan of 0005 moved keyboard focus to the first matching desk while the user typed in the search. The shipped Office view does not: typing in the search keeps focus in the search field, because the move took the field away after the first key. The final text is in 0005/FR-007 above.
- **Floors are numbered by team creation time.** The server keeps the creation time of each team (`created_at` in the `hierarchy.tree` answer, see the hierarchy protocol of 0002). Teams that existed before the column took their row order, so their numbers do not change.
- **Open items of the QA report.** Live "reduce motion" turned off again is now re-read when the window gets focus or shows again, because the platform web view sends no change event; the real-desktop check stays an owner row. The Up and Down walk of the lead office, the word "member" for an agent with no role, and the plain floors against the design are questions for the owner. See the [QA report](../changes/archive/0031-window-regions/qa-report.md).

## History

Each line is a change that was folded into this file, with the date its spec was archived. The last line records the split of the office spec.

- 0005-office-scene - 2026-11-23
- 0032-office-building - 2026-12-03
- 0051-office-3d-view - 2026-12-12
- split - 2026-11-28 - from `specs/office/SPEC.md` (capability `office`)
