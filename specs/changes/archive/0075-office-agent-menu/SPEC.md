---
status: shipped
shape: full
capability: office-menus
supersedes:
approved_by: owner (independent spec review PASS, #326 3742ada)
approved_at: 2026-12-18
---

# 0075: Agent and floor menus in the Office view

## Intent

In the Organization view a secondary click on an agent row opens a menu of agent actions (0040/FR-007). In the Office view the same click on a desk, a mascot, or a floor opens the default menu of the web view, with entries such as Back, Reload, and Inspect, none of which belongs to the office. The person who works in the Office view has to open the agent first, or switch to the Organization view, to start, stop, or rename it. This change replaces that default menu in the Office view with the app's own menu: agent actions on an agent, add actions on a floor, and no default menu anywhere in the Office view. The same menu replaces the New agent button that stands on the floor of an empty office: adding an agent becomes an action of the floor menu.

## Context

- Observed in the code on `main`: a desk is one button that opens the agent on a click (`src/apps/desktop/src/shell/building/desk.svelte`); the Office view has no handler for the secondary click, so the web view's own menu shows. The Organization row has one (`src/apps/desktop/src/modules/organization/components/organization-row.svelte`, the row action menu of 0040/FR-007).
- The action list, its groups, its confirmations, and its rules by agent state are 0040/FR-007. This change reuses that list and adds no new agent action.
- Today an office with no agent shows its CEO floor with a New agent button on it (0005, 0064). With the floor menu that button is a second route to the same action; the owner asked to remove it from the scene. While the scene is Preparing or Unavailable it has no floor, so the button below the text or the error stays (0051/FR-005, 0070/FR-005).
- The scene may start, stop, archive, and add through this menu. Today the living specs say that nothing in the scene changes data (0005/PB-1, 0051/PB-2, 0051/A3, 0070/PB-5, and the Out of scope list of the Office isometric spec); the MODIFIED blocks below change that, and the owner decided it (Clarifications).
- The Office view shows the Isometric scene only (0070, 0072). A desk keeps a plate (0032) and a key (0051/FR-004) in the page above the drawn scene; the mascot is part of the drawing.
- Keyboard use of the Office view is 0005/FR-008 and 0051/FR-004; this change adds keys for the menu, the tab stop of the empty office, and a keyboard route to the floor menu from every row of the Floors list (MODIFIED 0005/FR-008, 0032/FR-004), and, while the Floors list is hidden in the icon layout (0033/FR-004, a window 960 to 1299 CSS px wide), a keyboard route from the desk and from the floor itself (FR-009, FR-010).
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Desk, plate, floor, Office view | As defined in 0032 and 0051. |
| Agent menu | The menu that opens on an agent in the Office view (FR-001). |
| Floor menu | The menu that opens on a floor or on empty space of a floor (FR-003). |
| Empty office | An office with no agent: the CEO floor shows its floor note and no desk (0005, 0064). |
| Row action menu | The menu of 0040/FR-007. |
| Icon layout | The layout of 0033/FR-004 in which the navigation region shows icons and the Floors list is hidden: a window 960 to 1299 CSS px wide. |

## User stories

### US1: The person acts on an agent from the Office view (Priority: P1)

**Why this priority:** It is the owner's request, and the actions of a running office (start, stop, open) are the ones needed most while watching the office.

**Independent test:** The person secondary-clicks a desk of a stopped agent in the Office view, picks Start, and the agent starts; then secondary-clicks it again, picks Stop, and the agent stops.

1. Given the Office view with a desk, When the person secondary-clicks the desk or its mascot, Then the agent menu opens at the pointer with the actions of 0040/FR-007 for that agent in its state.
2. Given an open agent menu, When the person picks Open, Then the agent opens as a click on the desk opens it.
3. Given an agent that runs, When the person picks Stop, Then the question of 0002/FR-007 shows where the agent has agents below it, as in the Organization view.
4. Given an open menu, When the person presses Escape or clicks elsewhere, Then the menu closes and nothing changes.

### US2: The person adds agents from a floor (Priority: P2)

**Why this priority:** It saves the trip to the Organization view for the most common add action.

**Independent test:** The person secondary-clicks the floor of a team and picks New member; the new agent form opens with that team as the place.

1. Given a floor of a team, When the person secondary-clicks it, Then the floor menu shows New member and From template with the team filled in, as 0040/FR-004 says for a team row.
2. Given the No team floor, When the person secondary-clicks it, Then the floor menu shows only the actions that the office accepts at that place.

### US3: The menu works without a pointer (Priority: P2)

**Why this priority:** The window must stay usable with the keyboard alone (0033).

**Independent test:** With the keyboard only, the person moves focus to a desk, opens the agent menu, picks an action, and the menu closes with focus back on the desk; then moves focus to a row of the Floors list, opens the floor menu, closes it with Escape, and focus is on that row; then narrows the window to 1100 CSS px, opens the agent menu of a desk, and picks an entry of its floor.

1. Given keyboard focus on a desk, When the person presses the Menu key or Shift+F10, Then the agent menu opens at the desk.
2. Given an open menu, When the person presses Up, Down, Enter, or Escape, Then the focus moves, the action runs, or the menu closes, and focus returns to the desk.
3. Given an office with agents and the scene shown, When the person moves keyboard focus to the row of any floor in the Floors list and presses the Menu key or Shift+F10, Then the floor menu of that floor opens with the entries that a secondary click on that floor gives, and when the person closes it with Escape, Then focus is on that row.
4. Given an empty office with the scene shown, When the person does the same on the CEO floor's row, Then the floor menu opens with New agent, From template, and Create CEO, and focus returns to that row when it closes.
5. Given the icon layout (the Floors list is hidden) with the scene shown and a desk in focus, When the person presses the Menu key or Shift+F10, Then the agent menu opens with the actions of that agent, then a separator, then the entries of the floor menu of the desk's floor, and picking one of them does what it does in the floor menu.
6. Given the icon layout with the scene shown and a floor that has no desk (a team with no member, or the CEO floor of an empty office), When the person moves keyboard focus to that floor and presses the Menu key or Shift+F10, Then the floor menu of that floor opens with the entries that a secondary click on it gives, and when the person closes it with Escape, Then focus is on that floor.
7. Given the wide layout (a window 1300 CSS px wide or more), When the person opens the agent menu of a desk, Then it holds the actions of that agent only, as FR-001 says.

### US4: The first agent is added from the floor (Priority: P2)

**Why this priority:** It replaces the button that the scene loses, so the empty office keeps a route to its first agent.

**Independent test:** In an office with no agent, the person sees no New agent button on the floor, secondary-clicks the CEO floor, picks New agent, and the new agent form opens.

1. Given an empty office with the scene shown, When the person looks at the CEO floor, Then no New agent button shows on it and the floor note says that the office has no agents.
2. Given that floor, When the person secondary-clicks it, or focuses the building and presses the Menu key or Shift+F10, Then the floor menu opens with New agent, From template, and Create CEO.
3. Given the open floor menu, When the person picks New agent, Then the new agent form opens as the Organization view's New agent opens it.
4. Given an office with agents, When the person secondary-clicks empty space on any floor or the space around its desks, Then the floor menu offers the add action of that floor with the floor as the place: New member on a team floor, New agent on the other floors.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person makes a secondary click on a desk or on the mascot of an agent in the Office view, THE SYSTEM SHALL open the agent menu at the pointer with the actions that the row action menu of 0040/FR-007 offers for an active agent in that state (the CEO included), each with the confirmations that it has there, and SHALL show no default menu of the web view.
- **FR-002** (US1): WHEN the person picks an action of the agent menu, THE SYSTEM SHALL do what the same action does in the Organization view, with the same result, the same record entry with the person as actor, and the same refusal text, and WHEN the person closes the menu without a pick, THE SYSTEM SHALL change nothing.
- **FR-003** (US2): WHEN the person makes a secondary click on a floor, or on a floor's empty space, in the Office view, THE SYSTEM SHALL open the floor menu with the add actions that 0040/FR-004 and 0040/FR-007 give a team row, with the team as the place; WHEN the floor is the CEO's floor, THE SYSTEM SHALL offer New team as the CEO row does, and New agent, From template, and Create CEO WHILE no CEO exists (0040/FR-004); WHEN the floor is the No team floor, THE SYSTEM SHALL offer New agent and From template for its project, as a project row does (the No project floor: New agent only, as the header does), because that floor has no row actions in 0040; THE SYSTEM SHALL offer on every floor menu one add action for an agent, New member on a team floor and New agent on every other floor, with the floor's team or project as the place when it has one, and no add action that the matching row or the header of 0040 does not offer; and a secondary click on a plate SHALL open the menu of its desk.
- **FR-004** (US3): WHEN a desk has keyboard focus and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the agent menu at the desk, SHALL move focus with Up and Down inside it, run an action on Enter, and close it on Escape; WHEN the menu closes without a pick, THE SYSTEM SHALL return focus to the desk (or leave it where a click elsewhere put it), and after a pick SHALL move focus where the same action puts it in the Organization view (Open: the agent; Rename: the rename field, which opens in a small dialog; Move to: its dialog; Archive and End temp: the next desk).
- **FR-005** (US1): THE SYSTEM SHALL show no default menu of the web view anywhere in the Office view, in any state (the scene, Preparing, and the error of 0051/FR-005), outside of text fields and the places where the person selects text, and SHALL show the app's menu only where FR-001 and FR-003 say.
- **FR-006** (US1): WHEN the agent changes status or leaves the office while its menu is open, THE SYSTEM SHALL update the actions to the new state within 2 seconds, or close the menu and say that the agent is gone, and SHALL never run an action that its new state does not allow.
- **FR-007** (US4): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL show no New agent button on the CEO floor or anywhere else in the scene, also while the office has no agent; WHILE the office has no agent, THE SYSTEM SHALL make the building one tab stop that puts keyboard focus on the CEO floor, so that the Menu key and Shift+F10 open the floor menu there as FR-008 says; and WHEN the person picks New agent or New member in a floor menu, THE SYSTEM SHALL open the new agent form as the same action of the Organization view does (0040/FR-004, 0040/FR-007), with the place of FR-003, and record the same entries.
- **FR-008** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), WHEN a row of the Floors list has keyboard focus, whatever the floor and whether the office has agents or not, and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the floor menu of that floor at the row, with the same entries that FR-003 and FR-007 give that floor on a secondary click, SHALL move focus with Up and Down inside it, run an entry on Enter, and close it on Escape, and WHEN the menu closes without a pick, THE SYSTEM SHALL return keyboard focus to that row (to the CEO floor where the menu opened from its tab stop of FR-007, and to the floor where it opened from a tab stop of FR-010); and after a pick of an add action, THE SYSTEM SHALL do what FR-007 says.
- **FR-009** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005) and the Floors list is hidden (the icon layout), THE SYSTEM SHALL offer in the agent menu of a desk, by pointer or by keyboard (FR-001, FR-004), after the agent's actions and set apart from them by a separator, the entries of the floor menu of that desk's floor, the same entries that FR-003 and FR-007 give that floor, each with the same result and the same record entry as in the floor menu; WHILE the Floors list shows, THE SYSTEM SHALL leave the agent menu with the agent's actions only.
- **FR-010** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005) and the Floors list is hidden (the icon layout), THE SYSTEM SHALL keep one tab stop in the scene for each floor that has no desk, with a visible focus mark and the floor's label as its accessible name, extending the tab stop of the empty office in FR-007 to every such floor; WHEN that floor has keyboard focus and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the floor menu of that floor at the floor as FR-008 says for a row, and WHEN the menu closes without a pick, THE SYSTEM SHALL return keyboard focus to that floor; WHILE the Floors list shows, THE SYSTEM SHALL keep the tab stops as FR-007 and 0005/FR-008 give them.

### MODIFIED

- **0005/PB-1:** The scene shows data and starts no action of its own: a primary click, Enter, or Space on it does not create, start, stop, archive, or delete agents, and it sends no input to any terminal except through the terminal that the user opens (0001/FR-017). The agent menu and the floor menu of 0075 may start, stop, wake, archive, and add agents, each only after the person picks the action, and each does what the same action of the Organization view does. (modified by 0075)
- **0005/FR-008** (US3): THE SYSTEM SHALL make every scene action available from the keyboard; SHALL make the building one tab stop that puts keyboard focus on the selected agent's desk, or else on the first desk in reading order, and, WHILE the office has no agent, on the CEO floor (0075/FR-007); SHALL open the floor menu of a floor from the Menu key or Shift+F10 on that floor's row of the Floors list (0075/FR-008), and, WHILE the Floors list is hidden in the icon layout, from the agent menu of a desk (0075/FR-009) and from the tab stop of a floor that has no desk (0075/FR-010); SHALL move focus with Left and Right to the previous and next desk in reading order on the floor, with Up and Down to the desk above or below and from the edge of a floor to the nearest desk of the floor above or below, with Home and End to the first and last desk of the floor, and with Page Up and Page Down to the first desk of the floor above and below; SHALL open the agent on Enter (0031/FR-004) and select it on Space with focus kept on the desk (0031/FR-004); SHALL show a visible focus mark; SHALL expose each floor as a group named by its label; and SHALL announce each change of an agent's status once to screen readers, whatever views have a view tab. (modified by 0032, 0075: the floor menu routes and the tab stop of a floor with no desk are added)
- **0032/FR-004** (US1; 0072/US1): WHILE the navigation region shows its rows with labels (not in the icon layout of 0033/FR-004), THE SYSTEM SHALL show in the navigation region, under the views, a Floors list with one row for each floor that shows, from top to bottom, each with the floor's label and its number of Needs you items as text, also WHILE the Preparing text or the error shows (the rows and their counts follow the office, not the drawing); and WHEN the user activates a row, THE SYSTEM SHALL show the Office view and, WHILE the scene shows, scroll to that floor and put keyboard focus on its first desk in reading order, or, WHILE the Preparing text or the error shows, keep keyboard focus on the row and announce the Preparing text (0070/FR-005) or the error text once, also when the activation itself makes the Office view show the error (0072/FR-001); and WHILE the scene shows, WHEN the user presses the Menu key or Shift+F10 on a row, THE SYSTEM SHALL open the floor menu of that floor (0075/FR-008), which leaves the activation of the row as it is. (modified by 0072: the clauses about the Preparing text and the error are added; modified by 0075: the floor menu key is added)
- **0032/PB-5:** The user does not place, move, or rename desks. The layout follows the data (0005 A3). (modified by 0075: the agent menu of a desk offers Rename and Move to, which change the agent and not the place of the desk; the layout still follows the data, and the user still does not place or drag a desk)
- **0051/PB-2:** A primary click or Enter on a desk starts no action of its own: it opens the agent, Space selects it, and nothing else happens (0032/PB-1, 0005/PB-1). Next waiting moves keyboard focus only. The agent menu and the floor menu of 0075 are the only route from the scene to an action that starts, stops, wakes, archives, adds, or moves an agent, and each runs only after the person picks it. (modified by 0072: "in either style" is removed; modified by 0075: the menus are added)
- **0032/PB-1:** A primary click or Enter on a desk starts no action of its own: it opens the agent, Space selects it as Space on a row of the Agents view does (0031/FR-004), and nothing else happens (0005/PB-1). The agent menu and the floor menu of 0075 are the only route from the scene to an action that starts, stops, wakes, archives, adds, or moves an agent, and each runs only after the person picks it. (modified by 0075: "a click" reads "a primary click" and the menus are added, as in 0051/PB-2)
- **0064/PB-6:** A primary click or Enter on a desk starts no action of its own (0032/PB-1 and 0051/PB-2, as modified by 0075), and a prop starts none. The agent menu and the floor menu of 0075 are the only route from the scene to an action that starts, stops, wakes, archives, adds, or moves an agent, and each runs only after the person picks it. (modified by 0075: "A desk" reads "A primary click or Enter on a desk" and the menus are added, as in 0051/PB-2)
- **0051/A3:** The interactions are: scroll through the building, the focus card on hover and focus, click or Enter to open, Space to select, the keys of 0005/FR-008, the Floors list, Next waiting, and the agent menu and the floor menu of 0075 with their keys. There is no camera move of any kind, and no camera follows an agent, because the agents stay at their desks (owner, 2026-12-12). No interaction changes data, except an action that the person picks in the agent menu or the floor menu, which does what the same action does in the Organization view (owner, 2026-12-17). (modified by 0075)
- **0070/PB-5:** A desk starts no action of its own (0051/PB-2, as modified by 0075); every status shows as text, never by color or eyes alone (0005/PB-3); every action of the Office view works from the keyboard (0005/FR-008, 0001/FR-028), the menus of 0075 included. (modified by 0075)
- **Office isometric, Out of scope, fourth line (no ID):** "Moving an agent, a team, or a floor by dragging, and any change of data from the scene other than an action that the person picks in the agent menu or the floor menu (0075)."
- **0005, Edge cases, "The office has no agents" (no ID; living spec Office scene, Change 0005):** Empty. "The CEO floor says that the office has no agents yet and shows no button; the person adds the first agent from the floor menu of 0075 or from the window's own actions (0001, 0040/FR-004). No other floor shows."
- **0051, Edge cases, "The office has no agent" (no ID):** Empty. "The empty office of 0005 shows, with no New agent button on its floor (0075/FR-007). Next waiting does not show, as the project choice and the search do not, until the office has an agent. WHILE the scene is Unavailable, the error and "Try again" show with the New agent button below them; during the Preparing state, the Preparing text and the New agent button show (0070/FR-005)."
- **0070, User experience, state "Empty" (no ID):** "The empty office of 0005 without a New agent button on its floor (0075/FR-007); while the scene is Unavailable, the error and "Try again" with the New agent button below them."
- **0064, User experience, state "Empty office" (no ID; living spec Office furniture):** `| Empty office | The CEO floor with its props and the floor note that the office has no agents, which no prop covers. | FR-001, FR-005 |` (modified by 0075: the floor carries no New agent action)
- **0064, Edge cases, "The office has no agent." (no ID; living spec Office furniture):** `| The office has no agent. | Empty | The CEO floor shows its room props where they fit; no prop covers the floor note (FR-001, FR-005). |` (modified by 0075)

### PRESERVED

- **PB-1:** A primary click or Enter on a desk opens the agent as today (0005, 0051/FR-004).
- **PB-2:** The row action menu of the Organization view keeps its actions, groups, and keys (0040/FR-007, 0040/FR-008).
- **PB-3:** The Office view keeps its focus order, plates, keys, Next waiting button, and Floors list, and a primary click or Enter on a row of the Floors list still scrolls to the floor (0005/FR-008, 0051/FR-003, 0032/FR-004).
- **PB-4:** A primary click or Enter on a desk starts, stops, archives, and moves nothing: the menu is the only route from the scene to an agent action (0051/PB-2, as modified by this change).
- **PB-5:** While the scene is Preparing or Unavailable and the office has no agent, the New agent button below the text or the error stays as it is (0051/FR-005, 0070/FR-005); every other way to add an agent (the Organization view, the window's actions, and the keyboard shortcuts of 0036) keeps working (0001/FR-028).

## User experience

- **Flow:** A secondary click opens a small menu at the pointer, with the groups and separators of the row action menu. The same component styling and the danger tone for removal actions apply. The menu opens fully on screen: near an edge it flips so that no action is cut off.
- **States:**
  - Open: actions by the agent's state; disabled actions are not shown, as in the Organization view.
  - Hold or refusal: the action runs and the office's refusal shows as text, as in the Organization view.
  - Agent gone while open: the menu closes and a status line says "The agent is gone" (FR-006).
  - Scene unavailable or Preparing: no agent menu (there is no desk); the floor menu does not show either, also not from a row of the Floors list (FR-008), and the New agent button below the text or the error stays (PB-5).
  - Empty office: the CEO floor and its floor note, no button; the floor menu with New agent, From template, and Create CEO (FR-007).
- **Accessibility:** the floor menu opens from the keyboard on every row of the Floors list (FR-008), and in the icon layout from the desk's agent menu (FR-009) and from the tab stop of a floor with no desk (FR-010), so no floor needs a pointer at any window width; the menu has the role of a menu, its items the role of menu items, each with a visible name; the first item has focus when the keyboard opens it; Escape closes it; the menu does not rely on color. The desk keeps its accessible name (0051/FR-004).

## Success criteria

- **SC-001:** In 10 of 10 secondary clicks on a desk or a mascot, the app's agent menu opens and 0 default menus of the web view show; 10 of 10 menus hold exactly the actions that the Organization row of the same agent holds.
- **SC-002:** In the independent test of US1, Start and Stop each give the same result and the same record entry as in the Organization view (2 of 2).
- **SC-003:** In 5 of 5 secondary clicks on a floor, a floor of a team offers the add actions of a team row, and the No team floor offers only accepted ones.
- **SC-004:** The desk part of the independent test of US3 passes with the keyboard alone, and after Escape focus is on the desk (1 of 1), after a pick it is where FR-004 says (4 of 4 actions: Open, Rename, Archive, Start), and a click elsewhere leaves focus where the click put it (1 of 1).
- **SC-005:** An automated accessibility scan finds 0 serious or critical violations with the agent menu open and with the floor menu open (0033/SC-004 method).
- **SC-006:** In 5 of 5 runs where the agent stops while its menu is open, the menu shows the new actions within 2 seconds and 0 actions run on a stale state.
- **SC-007:** In an empty office with the scene shown, 0 New agent buttons show in the scene (1 of 1 check), the floor menu of the CEO floor offers New agent in 5 of 5 secondary clicks and in 1 of 1 keyboard opens, and picking it opens the new agent form (5 of 5); with the scene Unavailable or Preparing and no agent, 1 of 1 New agent button shows below the text or the error.
- **SC-008:** On each of the floors of an office with a CEO, 2 teams, and the No team floor (4 of 4 floors), the floor menu offers the add action of FR-003 with the right place: New member on the 2 team floors and New agent on the CEO floor and the No team floor, and 0 floor menus offer an add action that the matching row or header of the Organization view lacks.
- **SC-009:** On each of the floors of an office with a CEO, 2 teams, and the No team floor (4 of 4 rows of the Floors list), the Menu key and Shift+F10 on the row each open the floor menu with the same entries as a secondary click on that floor (8 of 8 opens); in an empty office the same on the CEO floor's row (2 of 2); after Escape focus is on the row (4 of 4), and 0 default menus of the web view show.
- **SC-010:** At a window 1100 CSS px wide with the scene shown, in an office with a CEO, 2 teams (one with no member), and the No team floor: on each desk of 4 sampled desks (one on each floor that has desks) the Menu key and Shift+F10 each open an agent menu that holds the agent's actions, a separator, and the same entries as a secondary click on that desk's floor (8 of 8 opens); the team with no member has 1 tab stop whose Menu key and Shift+F10 each open its floor menu (2 of 2 opens), and after Escape focus is on it (2 of 2); in an empty office the same on the CEO floor (2 of 2); at 1400 CSS px 0 agent menus hold a floor entry (4 of 4 desks).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A secondary click on a desk of an archived or deleted agent. | Invalid | No agent menu; the archived agents show only in the Organization view (0044). |
| A secondary click while a menu is open on another desk. | Concurrent | The first menu closes and the new one opens. |
| A secondary click on the header, the Floors list, or a text field. | Boundary | The header and the Floors list show no menu on a pointer click; a text field keeps the default text menu (FR-005). The keyboard route from a Floors list row is FR-008. |
| The Menu key or Shift+F10 on a row of the Floors list while the scene is Preparing or Unavailable. | Boundary | No floor menu opens and focus stays on the row (FR-008, PB-5). |
| The window is resized across 1300 CSS px while a menu is open. | Boundary | The menu closes, or updates within 2 seconds as FR-006 says, so that it never shows the floor entries of FR-009 in the wide layout or lacks them in the icon layout. |
| A floor that has no desk in the icon layout. | Boundary | It has its own tab stop and floor menu (FR-010); in the wide layout its Floors list row is the route (FR-008). |
| The window is so small that the menu cannot fit. | Boundary | The menu scrolls inside the window and stays reachable (FR-001). |
| A secondary click on a desk of a temp. | Boundary | The actions are those of a temp in the Organization row, End temp included (FR-001). |
| The hold covers the agent. | Boundary | The actions run and the office refuses them with its reason (FR-002). |
| The person adds the first agent while the scene is Preparing or Unavailable. | Boundary | The New agent button below the text or the error does it (PB-5); no floor menu shows. |
| The first agent is created while the floor menu is open. | Concurrent | The menu closes or updates within 2 seconds as FR-006 says, and the CEO floor shows its desk. |
| Two agents' desks overlap in the drawing. | Boundary | The menu belongs to the desk that a click would open. |

## Assumptions

- **A1:** The menu has the same actions as the Organization row, so the Office view needs no new action rule. Actions that exist only in the window's Organization detail (for example the move dialogs) open the same dialogs.
- **A2:** A secondary click on the empty background of the Office view, outside every floor, shows no menu at all (FR-005).
- **A3:** The Menu key and Shift+F10 are the standard keys for a context menu on the platforms that the app supports; a platform that lacks one uses the other.
- **A4:** "On empty floor or a desk area" in the owner's request means the floor and the space around the desks: a secondary click on a desk keeps the agent menu of FR-001, which has no New agent, because 0040/FR-007 gives an agent row none.
- **A5:** The scene's empty-office button is removed and the buttons of the Preparing and Unavailable states stay, because those states have no floor to click (owner decision, 2026-12-17).
- **A6:** A team floor offers New member and not New agent, because a team row of 0040/FR-007 offers New member only; offering both would add an action that the Organization view lacks (0005/PB-2).
- **A7:** The floor entries in the agent menu of FR-009 are the floor menu's own entries and add no action: the Organization view lacks no action by this (0005/PB-2), and an entry that the floor menu does not offer is not offered there.

## Out of scope

- New agent actions (the New agent and New member entries of a floor menu are the existing actions of 0040/FR-004 and 0040/FR-007); copy name, copy id, and other actions that the Organization view does not offer.
- A menu on other views (Board, Temps, Files) and on the status bar.
- Custom menus in the terminal view.

## Clarifications

- Q: May the scene start, stop, and archive agents through the menu, which today's "no interaction changes data" rule forbids? Answer: yes, the owner asked for agent actions in the Office view's menu, so the rule changes for the menu only; a primary click or Enter still changes nothing (MODIFIED 0051/PB-2, 0051/A3, 0070/PB-5, and the Out of scope line). Decided on the owner's behalf, owner may overturn.
- Q: Does the New agent button stay on the floor of the empty office? Answer: no, it is removed from the scene and New agent is an action of the floor menu; the buttons of the Preparing and Unavailable states stay because they have no floor (FR-007, A5). Owner decision, 2026-12-17.
- Q: Which add action does a team floor offer? Answer: New member, as the team row does, and not New agent (FR-003, A6). Owner decision on review, 2026-12-18.
- Q: Which living spec holds the entries of this change? Answer: the new capability Office menus (`specs/living/office-menus/SPEC.md`), because merging them into Office isometric would have passed its 400-line limit; the `capability` field was changed from `office-isometric` to `office-menus` at ship, and the modified entries stay in Office isometric, Office scene, and Office furniture. Decided at ship, 2026-12-18.

## Deviations

None.
