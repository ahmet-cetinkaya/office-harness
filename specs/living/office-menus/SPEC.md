# Office menus

## Intent

In the Office view a secondary click on a desk, a mascot, or a floor opens the app's own menu: the agent actions of the Organization view on an agent, and the add actions on a floor, with the same menus from the keyboard. The web view's own menu never shows in the Office view. The New agent button of the empty office is an action of the floor menu. The drawing is in [Office isometric](../office-isometric/SPEC.md) and the building in [Office scene](../office-scene/SPEC.md). This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0075-office-agent-menu](../../changes/archive/0075-office-agent-menu/SPEC.md) (its modified entries of 0005, 0032, 0051, 0064, and 0070 are in [Office scene](../office-scene/SPEC.md), [Office isometric](../office-isometric/SPEC.md), and [Office furniture](../office-furniture/SPEC.md))

## How to read this file

- An id such as `0075/FR-003` names the requirement `FR-003` of change 0075.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none. Modified requirements: 0075/FR-003, 0075/FR-007 (the names of the actions only), 0075/SC-008, and 0075/A6, by 0098 ([Organization view](../organization-view/SPEC.md)); each shows its final text.
- Change 0075 modified 0005/FR-008, 0005/PB-1, 0032/FR-004, 0032/PB-1, and 0032/PB-5 in [Office scene](../office-scene/SPEC.md); 0051/PB-2, 0051/A3, 0070/PB-5, and the empty-office entries in [Office isometric](../office-isometric/SPEC.md); and 0064/PB-6 and the two empty-office entries in [Office furniture](../office-furniture/SPEC.md). Each carries its note.

Changes of other capabilities that this file names:

- 0005, 0032: [Office scene](../office-scene/SPEC.md)
- 0051, 0070: [Office isometric](../office-isometric/SPEC.md)
- 0064: [Office furniture](../office-furniture/SPEC.md)
- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0002: [Agent hierarchy and directives](../agent-hierarchy/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)
- 0044: [Agent archive](../agent-archive/SPEC.md)

## Change 0075: Agent and floor menus in the Office view

### Intent

The person who works in the Office view starts, stops, renames, and adds agents from the desk or the floor, with a secondary click or the keyboard, without opening the agent or leaving for the Organization view. The app's menu replaces the default menu of the web view everywhere in the Office view, and the New agent button leaves the floor of the empty office.

### Terms

| Term                            | Meaning                                                                                                                               |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| Desk, plate, floor, Office view | As defined in 0032 and 0051.                                                                                                          |
| Agent menu                      | The menu that opens on an agent in the Office view (FR-001).                                                                          |
| Floor menu                      | The menu that opens on a floor or on empty space of a floor (FR-003).                                                                 |
| Empty office                    | An office with no agent: the CEO floor shows its floor note and no desk (0005, 0064).                                                 |
| Row action menu                 | The menu of 0040/FR-007.                                                                                                              |
| Icon layout                     | The layout of 0033/FR-004 in which the navigation region shows icons and the Floors list is hidden: a window 960 to 1299 CSS px wide. |

### Requirements

- **0075/FR-001** (US1): WHEN the person makes a secondary click on a desk or on the mascot of an agent in the Office view, THE SYSTEM SHALL open the agent menu at the pointer with the actions that the row action menu of 0040/FR-007 offers for an active agent in that state (the CEO included), each with the confirmations that it has there, and SHALL show no default menu of the web view.
- **0075/FR-002** (US1): WHEN the person picks an action of the agent menu, THE SYSTEM SHALL do what the same action does in the Organization view, with the same result, the same record entry with the person as actor, and the same refusal text, and WHEN the person closes the menu without a pick, THE SYSTEM SHALL change nothing.
- **0075/FR-003** (US2): WHEN the person makes a secondary click on a floor, or on a floor's empty space, in the Office view, THE SYSTEM SHALL open the floor menu with the add actions that 0040/FR-004 and 0040/FR-007 give a team row, with the team as the place; WHEN the floor is the CEO's floor, THE SYSTEM SHALL offer New team as the CEO row does, and New agent, From template, and Create CEO WHILE no CEO exists (0040/FR-004); WHEN the floor is the No team floor, THE SYSTEM SHALL offer New agent and From template for its project, as a project row does (the No project floor: New agent only, as the header does), because that floor has no row actions in 0040; THE SYSTEM SHALL offer on every floor menu one add action for an agent, Add member on a team floor and New agent on every other floor, and on a team floor also Add lead WHILE the team has no lead, with the floor's team or project as the place when it has one, and no add action that the matching row or the header of 0040 does not offer; and a secondary click on a plate SHALL open the menu of its desk. (modified by 0098)
- **0075/FR-004** (US3): WHEN a desk has keyboard focus and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the agent menu at the desk, SHALL move focus with Up and Down inside it, run an action on Enter, and close it on Escape; WHEN the menu closes without a pick, THE SYSTEM SHALL return focus to the desk (or leave it where a click elsewhere put it), and after a pick SHALL move focus where the same action puts it in the Organization view (Open: the agent; Rename: the rename field, which opens in a small dialog; Move to: its dialog; Archive and End temp: the next desk).
- **0075/FR-005** (US1): THE SYSTEM SHALL show no default menu of the web view anywhere in the Office view, in any state (the scene, Preparing, and the error of 0051/FR-005), outside of text fields and the places where the person selects text, and SHALL show the app's menu only where FR-001 and FR-003 say.
- **0075/FR-006** (US1): WHEN the agent changes status or leaves the office while its menu is open, THE SYSTEM SHALL update the actions to the new state within 2 seconds, or close the menu and say that the agent is gone, and SHALL never run an action that its new state does not allow.
- **0075/FR-007** (US4): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), THE SYSTEM SHALL show no New agent button on the CEO floor or anywhere else in the scene, also while the office has no agent; WHILE the office has no agent, THE SYSTEM SHALL make the building one tab stop that puts keyboard focus on the CEO floor, so that the Menu key and Shift+F10 open the floor menu there as FR-008 says; and WHEN the person picks New agent, Add lead, or Add member in a floor menu, THE SYSTEM SHALL open the new agent form as the same action of the Organization view does (0040/FR-004, 0040/FR-007), with the place of FR-003, and record the same entries. (modified by 0098)
- **0075/FR-008** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005), WHEN a row of the Floors list has keyboard focus, whatever the floor and whether the office has agents or not, and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the floor menu of that floor at the row, with the same entries that FR-003 and FR-007 give that floor on a secondary click, SHALL move focus with Up and Down inside it, run an entry on Enter, and close it on Escape, and WHEN the menu closes without a pick, THE SYSTEM SHALL return keyboard focus to that row (to the CEO floor where the menu opened from its tab stop of FR-007, and to the floor where it opened from a tab stop of FR-010); and after a pick of an add action, THE SYSTEM SHALL do what FR-007 says.
- **0075/FR-009** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005) and the Floors list is hidden (the icon layout), THE SYSTEM SHALL offer in the agent menu of a desk, by pointer or by keyboard (FR-001, FR-004), after the agent's actions and set apart from them by a separator, the entries of the floor menu of that desk's floor, the same entries that FR-003 and FR-007 give that floor, each with the same result and the same record entry as in the floor menu; WHILE the Floors list shows, THE SYSTEM SHALL leave the agent menu with the agent's actions only.
- **0075/FR-010** (US3): WHILE the Office view shows the scene (not the Preparing text of 0070/FR-005 and not the error of 0051/FR-005) and the Floors list is hidden (the icon layout), THE SYSTEM SHALL keep one tab stop in the scene for each floor that has no desk, with a visible focus mark and the floor's label as its accessible name, extending the tab stop of the empty office in FR-007 to every such floor; WHEN that floor has keyboard focus and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the floor menu of that floor at the floor as FR-008 says for a row, and WHEN the menu closes without a pick, THE SYSTEM SHALL return keyboard focus to that floor; WHILE the Floors list shows, THE SYSTEM SHALL keep the tab stops as FR-007 and 0005/FR-008 give them.

### Preserved behaviors

- **0075/PB-1:** A primary click or Enter on a desk opens the agent as today (0005, 0051/FR-004).
- **0075/PB-2:** The row action menu of the Organization view keeps its actions, groups, and keys (0040/FR-007, 0040/FR-008).
- **0075/PB-3:** The Office view keeps its focus order, plates, keys, Next waiting button, and Floors list, and a primary click or Enter on a row of the Floors list still scrolls to the floor (0005/FR-008, 0051/FR-003, 0032/FR-004).
- **0075/PB-4:** A primary click or Enter on a desk starts, stops, archives, and moves nothing: the menu is the only route from the scene to an agent action (0051/PB-2, as modified by this change).
- **0075/PB-5:** While the scene is Preparing or Unavailable and the office has no agent, the New agent button below the text or the error stays as it is (0051/FR-005, 0070/FR-005); every other way to add an agent (the Organization view, the window's actions, and the keyboard shortcuts of 0036) keeps working (0001/FR-028).

### User experience

- **Flow:** A secondary click opens a small menu at the pointer, with the groups and separators of the row action menu. The same component styling and the danger tone for removal actions apply. The menu opens fully on screen: near an edge it flips so that no action is cut off.
- **States:**
  - Open: actions by the agent's state; disabled actions are not shown, as in the Organization view.
  - Hold or refusal: the action runs and the office's refusal shows as text, as in the Organization view.
  - Agent gone while open: the menu closes and a status line says "The agent is gone" (FR-006).
  - Scene unavailable or Preparing: no agent menu (there is no desk); the floor menu does not show either, also not from a row of the Floors list (FR-008), and the New agent button below the text or the error stays (PB-5).
  - Empty office: the CEO floor and its floor note, no button; the floor menu with New agent, From template, and Create CEO (FR-007).
- **Accessibility:** the floor menu opens from the keyboard on every row of the Floors list (FR-008), and in the icon layout from the desk's agent menu (FR-009) and from the tab stop of a floor with no desk (FR-010), so no floor needs a pointer at any window width; the menu has the role of a menu, its items the role of menu items, each with a visible name; the first item has focus when the keyboard opens it; Escape closes it; the menu does not rely on color. The desk keeps its accessible name (0051/FR-004).

### Success criteria

- **0075/SC-001:** In 10 of 10 secondary clicks on a desk or a mascot, the app's agent menu opens and 0 default menus of the web view show; 10 of 10 menus hold exactly the actions that the Organization row of the same agent holds.
- **0075/SC-002:** In the independent test of US1, Start and Stop each give the same result and the same record entry as in the Organization view (2 of 2).
- **0075/SC-003:** In 5 of 5 secondary clicks on a floor, a floor of a team offers the add actions of a team row, and the No team floor offers only accepted ones.
- **0075/SC-004:** The desk part of the independent test of US3 passes with the keyboard alone, and after Escape focus is on the desk (1 of 1), after a pick it is where FR-004 says (4 of 4 actions: Open, Rename, Archive, Start), and a click elsewhere leaves focus where the click put it (1 of 1).
- **0075/SC-005:** An automated accessibility scan finds 0 serious or critical violations with the agent menu open and with the floor menu open (0033/SC-004 method).
- **0075/SC-006:** In 5 of 5 runs where the agent stops while its menu is open, the menu shows the new actions within 2 seconds and 0 actions run on a stale state.
- **0075/SC-007:** In an empty office with the scene shown, 0 New agent buttons show in the scene (1 of 1 check), the floor menu of the CEO floor offers New agent in 5 of 5 secondary clicks and in 1 of 1 keyboard opens, and picking it opens the new agent form (5 of 5); with the scene Unavailable or Preparing and no agent, 1 of 1 New agent button shows below the text or the error.
- **0075/SC-008:** On each of the floors of an office with a CEO, 2 teams, and the No team floor (4 of 4 floors), the floor menu offers the add action of FR-003 with the right place: Add member on the 2 team floors, with Add lead on one of them that has no lead, and New agent on the CEO floor and the No team floor, and 0 floor menus offer an add action that the matching row or header of the Organization view lacks. (modified by 0098)
- **0075/SC-009:** On each of the floors of an office with a CEO, 2 teams, and the No team floor (4 of 4 rows of the Floors list), the Menu key and Shift+F10 on the row each open the floor menu with the same entries as a secondary click on that floor (8 of 8 opens); in an empty office the same on the CEO floor's row (2 of 2); after Escape focus is on the row (4 of 4), and 0 default menus of the web view show.
- **0075/SC-010:** At a window 1100 CSS px wide with the scene shown, in an office with a CEO, 2 teams (one with no member), and the No team floor: on each desk of 4 sampled desks (one on each floor that has desks) the Menu key and Shift+F10 each open an agent menu that holds the agent's actions, a separator, and the same entries as a secondary click on that desk's floor (8 of 8 opens); the team with no member has 1 tab stop whose Menu key and Shift+F10 each open its floor menu (2 of 2 opens), and after Escape focus is on it (2 of 2); in an empty office the same on the CEO floor (2 of 2); at 1400 CSS px 0 agent menus hold a floor entry (4 of 4 desks).

### Edge cases

| Case                                                                                               | Kind       | Required behavior                                                                                                                                                       |
| -------------------------------------------------------------------------------------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A secondary click on a desk of an archived or deleted agent.                                       | Invalid    | No agent menu; the archived agents show only in the Organization view (0044).                                                                                           |
| A secondary click while a menu is open on another desk.                                            | Concurrent | The first menu closes and the new one opens.                                                                                                                            |
| A secondary click on the header, the Floors list, or a text field.                                 | Boundary   | The header and the Floors list show no menu on a pointer click; a text field keeps the default text menu (FR-005). The keyboard route from a Floors list row is FR-008. |
| The Menu key or Shift+F10 on a row of the Floors list while the scene is Preparing or Unavailable. | Boundary   | No floor menu opens and focus stays on the row (FR-008, PB-5).                                                                                                          |
| The window is resized across 1300 CSS px while a menu is open.                                     | Boundary   | The menu closes, or updates within 2 seconds as FR-006 says, so that it never shows the floor entries of FR-009 in the wide layout or lacks them in the icon layout.    |
| A floor that has no desk in the icon layout.                                                       | Boundary   | It has its own tab stop and floor menu (FR-010); in the wide layout its Floors list row is the route (FR-008).                                                          |
| The window is so small that the menu cannot fit.                                                   | Boundary   | The menu scrolls inside the window and stays reachable (FR-001).                                                                                                        |
| A secondary click on a desk of a temp.                                                             | Boundary   | The actions are those of a temp in the Organization row, End temp included (FR-001).                                                                                    |
| The hold covers the agent.                                                                         | Boundary   | The actions run and the office refuses them with its reason (FR-002).                                                                                                   |
| The person adds the first agent while the scene is Preparing or Unavailable.                       | Boundary   | The New agent button below the text or the error does it (PB-5); no floor menu shows.                                                                                   |
| The first agent is created while the floor menu is open.                                           | Concurrent | The menu closes or updates within 2 seconds as FR-006 says, and the CEO floor shows its desk.                                                                           |
| Two agents' desks overlap in the drawing.                                                          | Boundary   | The menu belongs to the desk that a click would open.                                                                                                                   |

### Assumptions

- **0075/A1:** The menu has the same actions as the Organization row, so the Office view needs no new action rule. Actions that exist only in the window's Organization detail (for example the move dialogs) open the same dialogs.
- **0075/A2:** A secondary click on the empty background of the Office view, outside every floor, shows no menu at all (FR-005).
- **0075/A3:** The Menu key and Shift+F10 are the standard keys for a context menu on the platforms that the app supports; a platform that lacks one uses the other.
- **0075/A4:** "On empty floor or a desk area" in the owner's request means the floor and the space around the desks: a secondary click on a desk keeps the agent menu of FR-001, which has no New agent, because 0040/FR-007 gives an agent row none.
- **0075/A5:** The scene's empty-office button is removed and the buttons of the Preparing and Unavailable states stay, because those states have no floor to click (owner decision, 2026-12-17).
- **0075/A6:** A team floor offers Add member, and Add lead WHILE the team has no lead, and not New agent, because a team row of 0040/FR-007 offers only these; offering both would add an action that the Organization view lacks (0005/PB-2). (modified by 0098)
- **0075/A7:** The floor entries in the agent menu of FR-009 are the floor menu's own entries and add no action: the Organization view lacks no action by this (0005/PB-2), and an entry that the floor menu does not offer is not offered there.

### Out of scope

- New agent actions (the New agent, Add lead, and Add member entries of a floor menu are the existing actions of 0040/FR-004 and 0040/FR-007); copy name, copy id, and other actions that the Organization view does not offer.
- A menu on other views (Board, Temps, Files) and on the status bar.
- Custom menus in the terminal view.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0075-office-agent-menu - 2026-12-18
- 0098-simple-create-dialogs - 2026-12-23 - modified 0075/FR-003, 0075/FR-007, 0075/SC-008, and 0075/A6; its own requirements are in [Organization view](../organization-view/SPEC.md)
