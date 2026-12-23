---
status: shipped
shape: full
capability: office-scene
plan: specs/changes/archive/0031-window-regions/PLAN.md
supersedes: 0005/FR-002, 0005/FR-003, 0005/FR-007, 0005/FR-008, 0005/FR-009, 0005/SC-001, 0005/SC-002, 0005/SC-003, 0005/SC-004, 0005/SC-007
---

# 0032: Office building

## Intent

The owner wants an office that he can read at a glance: the CEO on top in its own office, each team on its own floor, each team lead alone in a lead office, and the members in rows. Each agent is a small character with eyes that look alive and that repeat its status, while the status itself stays as text on a name plate. This change draws the office scene of 0005 as this building, in the Office view of 0031. It changes what the scene shows and how the user moves in it, not what the user can do.

## Context

- This is the second of three changes of the new layout: [0031 window regions](../0031-window-regions/SPEC.md), 0032 office building, and [0033 window accessibility](../0033-window-accessibility/SPEC.md). It depends on 0031 (the Office view, the navigation region, the agent region, and the selected agent), on 0002 (roles and teams), on 0008 (Needs you), on 0020 (temps), and on 0001 (statuses and CLIs).
- This change extends the capability `office-scene` ([living spec](../../../living/office-scene/SPEC.md)).
- The owner chose the design on 2026-11-28. The design is not in this repository. This spec states its behavior in text, and the plan adds a fixed copy of the design before it builds the visuals.
- This change replaces assumption A1 of 0005 (a flat picture with no moving figures). The building is a fixed picture with depth, seen from the front and above, and the characters move in place. No figure walks, as A1 of 0005 said.
- 0005/PB-3 (every state shows as text, never color alone) stays. The Needs you state of a desk shows as two shapes on the desk, as text in the desk's accessible name and focus card, and as text in the short Needs you list of 0031/FR-002, on the same screen.
- The plate shows only the plain status, as the Office scene does today: `asks permission` and `compacting` show in the Agents view and in the details (0024/FR-020).
- The requirements describe behavior only. The plan decides how to build them.

## Terms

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

## User stories

### US1: See the office as a building and find an agent (Priority: P1)

The user sees the CEO's office on top, one floor per team below it, and a ground floor for agents without a team. Each lead sits alone in a lead office, and the members sit in rows. The Floors list in the navigation region takes the user to any floor.

**Why this priority:** it is the owner's picture of the office, and the reason for this change.

**Independent test:** an office has a CEO, 3 teams created in the order docs, mobile, billing, each with a lead and 3 to 9 members, 2 agents without a role, and 1 temp whose parent is the mobile lead. The building shows from the top: the CEO floor, "3 · billing", "2 · mobile", "1 · docs", and "0 · No team" with 2 desks. Each lead sits alone in its lead office, the members follow the order of the Agents view, and the temp sits on "2 · mobile" with "temp" on its plate. The user finds a named agent and opens its terminal in under 10 seconds.

**Scenarios:**

1. Given teams created in the order A, B, C, When the Office view shows, Then the floors from the top are the CEO floor, "3 · C", "2 · B", "1 · A", and, when an agent has no role, "0 · No team".
2. Given a team, When its floor shows, Then the lead's desk stands alone in the lead office, and the member desks stand in rows in the order of the Agents view.
3. Given a new team D, When it is created, Then the floor "4 · D" shows under the CEO floor, and the numbers of the other floors do not change.
4. Given the floor area is at least 508 CSS px tall and the floors scroll, When the user scrolls, Then the CEO floor stays at the top of the Office view; Given the floor area is less than 508 CSS px tall, When the user scrolls, Then the CEO floor scrolls with the other floors.
5. Given a temp, When the building shows it, Then its desk is on the floor of its parent, with "temp" on its plate, and a temp of the CEO sits on the CEO floor outside the CEO's office.
6. Given the navigation region, When the user activates a row of the Floors list, Then the Office view shows, scrolls to that floor, and puts keyboard focus on its first desk.
7. Given a project choice or a search, When the Office view shows, Then the CEO floor shows, and another floor shows only while at least one of its desks matches; when the CEO's desk does not match, the CEO floor says that the CEO is outside the project choice or the search.
8. Given the middle region is too narrow to hold the lead office and one member desk side by side, When a team floor shows, Then the lead office stands above the member rows.

### US2: Tell each agent's state at a glance, by text (Priority: P1)

The plate gives each agent's name and status as text. The eyes and the Needs you signs repeat the state for a quick look. The focus card and the accessible name give the rest, the last output line included.

**Why this priority:** a building that hides the status would be worse than the list it sits beside. Text first keeps the scene useful for every user.

**Independent test:** 8 agents, one in each status of 0001/FR-014. Each plate shows its full status word, and each character shows the eyes of the table "Eyes by status". With the characters hidden, a user names the status of each of the 8 desks from the plates. An agent with a Needs you item shows the ring and the bell, and its accessible name and focus card say that it needs the user, with the latest event and the wait time.

**Scenarios:**

1. Given an agent in a status, When its desk shows, Then line 2 of the plate shows the full status word, and the eyes have the shape of that status.
2. Given an agent with a Needs you item, When its desk shows, Then the desk shows the Needs you signs, and its accessible name and its focus card say that it needs the user, with the latest event and the wait time.
3. Given a desk, When it gets keyboard focus or the pointer is over it, Then its focus card shows the agent's name, role, team, project, status, the Needs you item when there is one, and the last output line.
4. Given an agent's last output line changes, When 2 seconds pass, Then its focus card and its accessible name show the new line.
5. Given the art of a character kind cannot load, When the desk shows, Then a plain placeholder character shows, and the plate does not change.
6. Given an agent is selected, When its desk shows, Then the desk has the selected mark, which is not color alone.

### US3: Use the building with the keyboard and a screen reader (Priority: P1)

The user moves through the building with the keyboard alone, opens or selects an agent from its desk, and hears each floor, each desk, and each change of status from a screen reader.

**Why this priority:** every action must work from the keyboard (0001/FR-028), and the building is now the default view.

**Independent test:** with 30 agents and the keyboard alone, the user tabs into the building, which puts focus on the selected desk or on the first desk. The arrow keys, Home, End, Page Up, and Page Down reach every desk. Enter opens the agent with focus in its terminal. Space selects the agent and focus stays on the desk. A screen reader names each floor and each desk. Each status change is announced once.

**Scenarios:**

1. Given focus is before the building, When the user presses Tab, Then focus goes to the selected agent's desk, or to the first desk in reading order, and one more Tab leaves the building.
2. Given a desk has focus, When the user presses Left or Right, Then focus moves to the previous or next desk in reading order on the floor.
3. Given a desk has focus, When the user presses Up or Down, Then focus moves to the desk above or below, and from the edge of a floor to the nearest desk of the floor above or below.
4. Given a desk has focus, When the user presses Home or End, Then focus moves to the first or last desk of the floor; When the user presses Page Up or Page Down, Then focus moves to the first desk of the floor above or below.
5. Given a desk has focus, When the user presses Enter, Then the agent opens (0031/FR-004); When the user presses Space, Then the agent becomes the selected agent, and focus stays on the desk.
6. Given an agent's status changes, When the Office view and the Agents view both have a view tab, Then a screen reader announces the change once.

### US4: Calm motion (Priority: P2)

**Why this priority:** the motion makes the office feel alive, which the owner asked for, but the building is useful without it, and the motion must never distract or harm.

**Independent test:** with "reduce motion" off, the characters blink, bob, or breathe in place, each desk on its own timing, with no flash and no change more than 3 times per second. While the window is hidden, nothing moves. With "reduce motion" on, nothing moves, and each character shows the eyes of its status.

**Scenarios:**

1. Given "reduce motion" is off, When the building shows, Then only the characters and the sleep sign move, in place, each desk on its own timing.
2. Given an agent's status changes, When the desk shows the new status, Then the eyes change at once, without a transition.
3. Given the window is hidden, or a floor is outside the visible area, When time passes, Then nothing on it moves.
4. Given "reduce motion" is on, When the building shows, Then nothing moves or flashes, each character shows the eyes of its status, and the sleep sign stands still.

## Requirements

### ADDED

- **FR-001** (US2): THE SYSTEM SHALL draw each desk's character in the character kind of the agent's CLI command, in original art that uses no logo, mascot, or brand color of a CLI vendor, hidden from assistive technology, with the eyes that the table "Eyes by status" gives for the agent's status; and IF the art of a character kind cannot load, THEN THE SYSTEM SHALL draw a plain placeholder character and leave the plate unchanged.
- **FR-002** (US2, US3): THE SYSTEM SHALL give each desk an accessible name with the agent's name, role, team, and status, the latest event and the wait time of its Needs you item when it has one, and its last output line, and SHALL show the same facts as text in a focus card while the desk has keyboard focus or the pointer is over it; the focus card SHALL stay while the pointer is over it and SHALL hide on Escape without a move of keyboard focus.
- **FR-003** (US2): WHILE an agent has a Needs you item, THE SYSTEM SHALL show the Needs you signs on its desk.
- **FR-004** (US1): THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text; and WHEN the user activates a row, THE SYSTEM SHALL show the Office view, scroll to that floor, and put keyboard focus on its first desk in reading order.
- **FR-005** (US4): WHILE the user's system does not ask to reduce motion, THE SYSTEM SHALL move only the characters and the sleep sign, in place, each desk on its own timing, with no flash and with no element that changes more than 3 times per second; SHALL change the eyes at a status change at once, without a transition; and SHALL stop every animation while the window is hidden and on floors outside the visible area.

### MODIFIED

- **0005/FR-002** (US2): WHILE the Office view shows, THE SYSTEM SHALL show one desk for every agent of the project choice, each with a plate whose line 1 shows the agent's name, followed by "CEO", "lead", or "temp" where it applies, and whose line 2 shows the agent's status as the full status word of 0001/FR-014, never shortened and never by the eyes alone, and SHALL mark the selected agent's desk with a sign that is not color alone. The last output line shows in the focus card and the accessible name (0032/FR-002), in the agent's terminal, and in the Agents view, not on the plate.
- **0005/FR-003** (US1): THE SYSTEM SHALL arrange the desks as a building: at the top, the CEO floor with the CEO's desk in its own office, which stays in view while the other floors scroll WHILE the floor area is at least 508 CSS px tall, and scrolls with them as the top floor WHILE the floor area is less tall; below it, one team floor per team, numbered from 1 in the order in which the existing teams were created, the newest team at the top, each team floor with the lead's desk alone in a lead office and the member desks in rows in the order of the Agents view, the lead office beside the member rows, or above them WHILE the middle region is too narrow to hold the lead office and one member desk side by side; each temp's desk on the floor of its parent, the desk of a temp of the CEO on the CEO floor outside the CEO's office; and, at the bottom, the No team floor with the desks of agents without a role.
- **0005/FR-007** (US1): WHILE the Office view shows, THE SYSTEM SHALL apply the project choice and the search for an agent by name to the desks, with the same result as in the Agents view, SHALL always show the CEO floor, SHALL say on the CEO floor that the CEO is outside the project choice or the search WHILE the CEO's desk does not match, and SHALL show a team floor or the No team floor only while at least one of its desks matches; and IF no desk matches, THEN THE SYSTEM SHALL say that no agent matches the search and offer an action that clears the search.
- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order; SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab.
- **0005/FR-009** (US4): WHERE the user's system asks to reduce motion, THE SYSTEM SHALL show the building with no moving or flashing element, each character with the eyes of its status, and the sleep sign still.

### REMOVED

None. The entity Department goes (Key entities): the team floor takes its place.

### PRESERVED

- **PB-1:** A desk starts no action of its own: a click or Enter opens the agent, Space selects it as Space on a row of the Agents view does (0031/FR-004), and nothing else happens (0005/PB-1).
- **PB-2:** Every status shows as text, never color alone (0001/FR-014, 0005/PB-3), and `asks permission` and `compacting` show in the Agents view and in the details as before (0024/FR-020).
- **PB-3:** A desk shows each change of its agent's status and last output line without a user action (0005/FR-004).
- **PB-4:** The building stores nothing and needs no new data from the server: the character kind comes from the agent's command. The character art comes with the app, and no office data leaves the user's machine (0005/PB-5, 0001/FR-005).
- **PB-5:** The user does not place, move, or rename desks. The layout follows the data (0005 A3).

## User experience

**Flow:**

1. The user sees the Office view (0031). The CEO floor is at the top; the team floors and the No team floor scroll below it.
2. The user reads the plates and, for more, moves focus or the pointer to a desk and reads its focus card.
3. The user opens a desk. The agent region shows the agent's terminal (0031/FR-004).
4. The user activates a row of the Floors list to jump to a floor.

**Design:** the owner chose the design on 2026-11-28 (Context). The building is a fixed picture with depth, seen from the front and above. Each floor is a slab with its label, the lead office on the left, and the member rows on the right. In a narrow middle region, the lead office stands above the member rows. The rows stand far enough apart that the plates, the bells, and the sleep signs of two desks never overlap.

**Eyes by status:**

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

**Visible states:**

| State | What the user sees | Covered by |
|---|---|---|
| Loading, server not reachable, not authorized | The states of 0001, before the window regions (0031). | 0031 PB-5 |
| Success | The floors with their desks. | 0005/FR-002, 0005/FR-003 |
| The office has no agents | The CEO floor with the text that the office has no agents yet, and the window's action that creates an agent. | Edge cases |
| The office has no CEO | The CEO floor with the text that the office has no CEO. | Edge cases |
| The CEO does not match the project choice or the search | The CEO floor with the text that the CEO is outside the project choice or the search. | 0005/FR-007 |
| A team has no members | Its floor with the lead office and the text that the team has no members. | Edge cases |
| No desk matches the search | The text that no agent matches, and an action that clears the search. | 0005/FR-007 |
| A desk's status | The full status word on the plate, and the eyes. | 0005/FR-002, FR-001 |
| An agent needs the user | The Needs you signs, and the text in the accessible name and the focus card. | FR-002, FR-003 |
| The selected agent | The selected mark on its desk. | 0005/FR-002 |
| Character art did not load | A plain placeholder character. | FR-001 |
| Many agents | The floors scroll; no text is made smaller to fit (0033). | 0005/SC-004 |

**Accessibility:**

- Each floor is a group named by its label, such as "Floor 2 · mobile". Each desk is a button, and its accessible name follows FR-002.
- The character is hidden from assistive technology. The eyes and the Needs you signs never carry a fact alone.
- The focus card shows on focus as on hover, stays while the pointer is over it, and hides on Escape.
- Each status change is announced once, whatever views have a view tab. Screen readers on Linux do not receive live-region text from the platform web view (0027/SC-003); the same residual applies here.
- Contrast, the focus mark, reflow, and zoom follow 0033.

## Key entities

| Entity | Represents | Key attributes | Identity and relationships |
|---|---|---|---|
| Desk (modified) | One agent in the building. | name, role label, status, last output line, Needs you item, character kind | One per agent. Shows an existing agent; it is not stored. |
| Floor (modified) | The desks of one team, the CEO floor, or the No team floor. | number, label, number of Needs you items | One per team, plus the CEO floor and the No team floor. Not stored. It replaces the floor per project of 0005. |
| Lead office (added) | The room of one team lead on its team floor. | the lead's desk | One per team. Not stored. |
| Character kind (added) | The look of an agent's character. | the CLI command it follows | Comes from the agent's command. Not stored. |
| Department (removed) | The desks of one team on a project floor. | | The team floor takes its place. |

## Success criteria

### ADDED

- **SC-001:** With a CEO, 3 teams, 2 agents without a role, and 1 temp, the building shows the CEO floor on top, the 3 team floors numbered by creation order with the newest on top, the No team floor with 2 desks at the bottom, each lead alone in its lead office, the members in the order of the Agents view, and the temp on its parent's floor with "temp", in 100% of 10 samples; after a fourth team is created, the numbers of the first 3 team floors do not change.
- **SC-002:** For each of the 8 statuses of 0001/FR-014, the plate shows the full status word, 8 of 8; with the characters hidden, a user names the status of 8 of 8 desks from the plates; 0 plates show a short form of a status.
- **SC-003:** With 5 agents with items on 3 floors, 5 of 5 desks show the Needs you signs, 5 of 5 accessible names and focus cards say that the agent needs the user with the latest event and the wait time, and the counts of the Floors list equal the items per floor in 100% of 20 samples.
- **SC-004:** With 30 agents and the keyboard alone, the user reaches each of the 30 desks with the keys of 0005/FR-008, opens an agent with Enter, and selects an agent with Space while focus stays on the desk, with 0 pointer actions.
- **SC-005:** While the Office view and the Agents view both have a view tab, 20 status changes give exactly 20 announcements in the live region. On Linux this is verified by the live-region text in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).
- **SC-006:** With "reduce motion" off, a 60-second scan of the building with 30 agents finds 0 flashes, 0 elements that change more than 3 times per second, and no floor on which all desks blink at the same moment; while the window is hidden, and on floors outside the visible area, 0 animations run.
- **SC-007:** 5 agents with the commands `claude`, `codex`, `gemini`, `opencode`, and another command show 5 different character kinds; with the art blocked, 5 of 5 show the placeholder character and an unchanged plate; a review of the art finds 0 logos, mascots, or brand colors of a CLI vendor.
- **SC-008:** With a temp whose parent is the CEO, a project choice that hides the CEO's desk, a floor area of 508 and of 507 CSS px, and a middle region of 360 CSS px, the building shows the temp on the CEO floor outside the CEO's office, the text that the CEO is outside the project choice (0 texts that the office has no CEO), the CEO floor in view while the floors scroll at 508 and scrolling with them at 507, and the lead office above the member rows on each team floor at 360, in 10 of 10 samples.

### MODIFIED

- **0005/SC-001:** With 12 agents in 3 teams, a user who sees the Agents view switches to the Office view, finds a named agent's desk, and opens its terminal in under 10 seconds.
- **0005/SC-002:** After an agent's status changes, its plate shows the new status, and after its last output line changes, its focus card and its accessible name show the new line, within 2 seconds in 100% of 50 changes of each kind.
- **0005/SC-003:** In the Office view and the Agents view, the same 12 agents show the same status text, on the plate and in the row, and the same last output line, in the focus card and in the row, in 100% of 50 samples.
- **0005/SC-004:** With 100 agents in 10 teams, the Office view shows in under 2 seconds after the user switches to it, and the user finds and opens a named agent's terminal in under 15 seconds.
- **0005/SC-007:** With the system setting "reduce motion" on, a scan of the building while 12 agents change status finds 0 moving or flashing elements, and 12 of 12 characters show the eyes of their status.

## Edge cases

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
| 100 or more agents. | Boundary | The floors scroll. The CEO floor stays at the top while the floor area is at least 508 CSS px tall. No text gets smaller (0005/SC-004, 0033). |
| A temp's parent has no role. | Boundary | The temp's desk is on the No team floor. |
| A temp's parent is the CEO. | Boundary | The temp's desk is on the CEO floor, outside the CEO's office (0005/FR-003). |
| The middle region is too narrow for the lead office and one member desk side by side, as at 360 CSS px. | Boundary | The lead office stands above the member rows (0005/FR-003). |
| The floor area is less than 508 CSS px tall, as at 200% zoom in a 900 px tall window. | Boundary | The CEO floor scrolls with the other floors as the top floor (0005/FR-003). |
| The user activates the Floors row of a floor that shows no desk, such as a CEO floor without a CEO. | Boundary | The Office view scrolls to that floor, and focus goes to the first desk below it in reading order, or stays on the row when the building shows no desk. |
| The art of a character kind does not load. | Failure | FR-001. |
| The user turns "reduce motion" on or off while the building shows. | Boundary | The building follows the new setting at once. |
| The window is hidden or minimized. | Boundary | Every animation stops (FR-005). |
| The server stops, or rejects the token. | Failure, Unauthorized | The states of 0001 show (0031 PB-5). |

## Assumptions

- **A1:** The building is a fixed picture: the user does not turn, tilt, or zoom a camera. The characters are images made once from 3D models, so the scene looks 3D and stays as light as a flat picture. A first release may use flat placeholder characters and change the art later. Decided when this spec was requested.
- **A2:** The view is from the front and above, so that the desks stand in rows that read from left to right, in the same order as the keyboard moves. An angle from the side made labels collide with 30 agents.
- **A3:** One character per CLI, not per agent, so no character picker is needed. The plate gives each agent its identity. `gemini` has its own kind because 0001 supports it.
- **A4:** The characters are original art. The CLI vendors' marks are not used, so no permission is needed and no endorsement is implied.
- **A5:** Agents without a role sit on the No team floor at the bottom, so that the CEO office holds the CEO alone. A temp of the CEO sits on the CEO floor, outside the CEO's office, because a temp sits on the floor of its parent.
- **A6:** All floors are stacked in one scroll area, and the CEO floor is pinned at the top while the floor area is tall enough (A12). The Floors list in the navigation region is the jump list.
- **A7:** The eyes of `starting`, `exited`, and `interrupted` are defaults; the design does not draw them.
- **A8:** At rest, the plate does not say "needs you" in words. The Needs you signs are shapes, the accessible name and the focus card hold the text, and the short Needs you list of 0031 shows the same fact as text on the same screen. A third plate line would push the rows further apart.
- **A9:** The number of a team floor is its place in the order of creation among the existing teams. A new team never changes the other numbers; a deleted team moves the floors above it down by one.
- **A10:** Keyboard focus enters the building at the selected agent's desk, or else at the first desk in reading order, which is the CEO's desk when it shows.
- **A11:** The motion periods of the design (blinks about every 5 seconds, a bob of 2 px every 2 to 4 seconds, a slow breath) are design values. FR-005 bounds them.
- **A12:** The height of 500 CSS px under which the CEO floor stops staying in view is an estimate: about twice the height of the CEO floor in the design. A pinned CEO floor in a short floor area would leave too little room for the other floors. The plan confirms the value by measurement and records a change of it as a deviation.

## Out of scope

- A figure that walks, physics, a camera that moves, turns, or zooms, and real-time 3D.
- Desks that the user places, and a character picker per agent.
- A cost or token view, a meeting room (0004, parked), more than one machine (0006, parked), and scheduled temps.
- Contrast, themes, reflow, and zoom of the building (0033).

## Clarifications

### Session 2026-11-30

- Approval: the owner approved this spec on 2026-11-30. The approval covers the intent, not the risky operations that a plan may propose.
- Q: 2D or 3D? → A: A fixed scene with depth, and characters made once from 3D models (A1). Decided when this spec was requested.
- Q: Which angle? → A: From the front and above (A2).
- Q: One character per CLI or per agent? → A: Per CLI, in original art (A3, A4).
- Q: Where do agents without a team sit? → A: On the floor "0 · No team" at the bottom (A5).
- Q: All floors at once, or one floor at a time? → A: All floors stacked, with the CEO floor pinned (A6).
- Q: How does a desk show that the agent needs the user, without color alone? → A: The Needs you signs, the accessible name, the focus card, and the short Needs you list of 0031 (A8).
- Q: Does the last output line stay on the plate? → A: No. It shows in the focus card and the accessible name, in the terminal, and in the Agents view; 0005/SC-003 measures it there.

## Deviations

1. **CEO floor pin height (0005/FR-003, US1 scenario 4, SC-008, edge cases; A12).** The pin height moved from 500 to 508 CSS px, and the test height under it from 499 to 507. The real CEO floor measures 254 CSS px, 5 px more than the 249 px of the design brief and over the 4 px tolerance of the plan (D21); the pin is twice the measured height. The measurement is in `e2e/layout-measure.spec.ts`, and the constant is `CEO_PIN_MIN_HEIGHT` in `layout-mode.ts`. A12 keeps its text: 500 was the estimate that the measurement replaced.
