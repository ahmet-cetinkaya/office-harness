---
status: draft
shape: full
capability: office-isometric
supersedes:
approved_by:
approved_at:
---

# 0075: Agent menu in the Office view

## Intent

In the Organization view a secondary click on an agent row opens a menu of agent actions (0040/FR-007). In the Office view the same click on a desk, a mascot, or a floor opens the default menu of the web view, with entries such as Back, Reload, and Inspect, none of which belongs to the office. The person who works in the Office view has to open the agent first, or switch to the Organization view, to start, stop, or rename it. This change replaces that default menu in the Office view with the app's own menu: agent actions on an agent, add actions on a floor, and no default menu anywhere in the Office view.

## Context

- Observed in the code on `main`: a desk is one button that opens the agent on a click (`src/apps/desktop/src/shell/building/desk.svelte`); the Office view has no handler for the secondary click, so the web view's own menu shows. The Organization row has one (`src/apps/desktop/src/modules/organization/components/organization-row.svelte`, the row action menu of 0040/FR-007).
- The action list, its groups, its confirmations, and its rules by agent state are 0040/FR-007. This change reuses that list and adds no new agent action.
- The Office view shows the Isometric scene only (0070, 0072). A desk keeps a plate (0032) and a key (0051/FR-004) in the page above the drawn scene; the mascot is part of the drawing.
- Keyboard use of the Office view is 0005/FR-008 and 0051/FR-004; this change adds keys for the menu.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Desk, plate, floor, Office view | As defined in 0032 and 0051. |
| Agent menu | The menu that opens on an agent in the Office view (FR-001). |
| Floor menu | The menu that opens on a floor or on empty space of a floor (FR-003). |
| Row action menu | The menu of 0040/FR-007. |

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

**Independent test:** With the keyboard only, the person moves focus to a desk, opens the agent menu, picks an action, and the menu closes with focus back on the desk.

1. Given keyboard focus on a desk, When the person presses the Menu key or Shift+F10, Then the agent menu opens at the desk.
2. Given an open menu, When the person presses Up, Down, Enter, or Escape, Then the focus moves, the action runs, or the menu closes, and focus returns to the desk.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person makes a secondary click on a desk or on the mascot of an agent in the Office view, THE SYSTEM SHALL open the agent menu at the pointer with the actions that the row action menu of 0040/FR-007 offers for an active agent in that state (the CEO included), each with the confirmations that it has there, and SHALL show no default menu of the web view.
- **FR-002** (US1): WHEN the person picks an action of the agent menu, THE SYSTEM SHALL do what the same action does in the Organization view, with the same result, the same record entry with the person as actor, and the same refusal text, and WHEN the person closes the menu without a pick, THE SYSTEM SHALL change nothing.
- **FR-003** (US2): WHEN the person makes a secondary click on a floor, or on a floor's empty space, in the Office view, THE SYSTEM SHALL open the floor menu with the add actions that 0040/FR-004 and 0040/FR-007 give a team row, with the team as the place; WHEN the floor is the CEO's floor, THE SYSTEM SHALL offer New team as the CEO row does; WHEN the floor is the No team floor, THE SYSTEM SHALL offer New agent and From template for its project (the No project floor: New agent only), because that floor has no row actions in 0040; and a secondary click on a plate SHALL open the menu of its desk.
- **FR-004** (US3): WHEN a desk has keyboard focus and the person presses the Menu key or Shift+F10, THE SYSTEM SHALL open the agent menu at the desk, SHALL move focus with Up and Down inside it, run an action on Enter, and close it on Escape; WHEN the menu closes without a pick, THE SYSTEM SHALL return focus to the desk (or leave it where a click elsewhere put it), and after a pick SHALL move focus where the same action puts it in the Organization view (Open: the agent; Rename and Move to: their field or dialog, which shows in the detail region of 0040/FR-005 for Rename; Archive and End temp: the next desk).
- **FR-005** (US1): THE SYSTEM SHALL show no default menu of the web view anywhere in the Office view, in any state (the scene, Preparing, and the error of 0051/FR-005), outside of text fields and the places where the person selects text, and SHALL show the app's menu only where FR-001 and FR-003 say.
- **FR-006** (US1): WHEN the agent changes status or leaves the office while its menu is open, THE SYSTEM SHALL update the actions to the new state within 2 seconds, or close the menu and say that the agent is gone, and SHALL never run an action that its new state does not allow.

### PRESERVED

- **PB-1:** A primary click or Enter on a desk opens the agent as today (0005, 0051/FR-004).
- **PB-2:** The row action menu of the Organization view keeps its actions, groups, and keys (0040/FR-007, 0040/FR-008).
- **PB-3:** The Office view keeps its focus order, plates, keys, Next waiting button, and Floors list (0005/FR-008, 0051/FR-003, 0032/FR-004).
- **PB-4:** A primary click or Enter on a desk starts, stops, archives, and moves nothing: the menu is the only route from the scene to an agent action (0051/PB-2, as modified by this change).

## User experience

- **Flow:** A secondary click opens a small menu at the pointer, with the groups and separators of the row action menu. The same component styling and the danger tone for removal actions apply. The menu opens fully on screen: near an edge it flips so that no action is cut off.
- **States:**
  - Open: actions by the agent's state; disabled actions are not shown, as in the Organization view.
  - Hold or refusal: the action runs and the office's refusal shows as text, as in the Organization view.
  - Agent gone while open: the menu closes and a status line says "The agent is gone" (FR-006).
  - Scene unavailable or Preparing: no agent menu (there is no desk); the floor menu does not show either.
- **Accessibility:** the menu has the role of a menu, its items the role of menu items, each with a visible name; the first item has focus when the keyboard opens it; Escape closes it; the menu does not rely on color. The desk keeps its accessible name (0051/FR-004).

## Success criteria

- **SC-001:** In 10 of 10 secondary clicks on a desk or a mascot, the app's agent menu opens and 0 default menus of the web view show; 10 of 10 menus hold exactly the actions that the Organization row of the same agent holds.
- **SC-002:** In the independent test of US1, Start and Stop each give the same result and the same record entry as in the Organization view (2 of 2).
- **SC-003:** In 5 of 5 secondary clicks on a floor, a floor of a team offers the add actions of a team row, and the No team floor offers only accepted ones.
- **SC-004:** The independent test of US3 passes with the keyboard alone, and after Escape focus is on the desk (1 of 1), after a pick it is where FR-004 says (4 of 4 actions: Open, Rename, Archive, Start), and a click elsewhere leaves focus where the click put it (1 of 1).
- **SC-005:** An automated accessibility scan finds 0 serious or critical violations with the agent menu open and with the floor menu open (0033/SC-004 method).
- **SC-006:** In 5 of 5 runs where the agent stops while its menu is open, the menu shows the new actions within 2 seconds and 0 actions run on a stale state.

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| A secondary click on a desk of an archived or deleted agent. | Invalid | No agent menu; the archived agents show only in the Organization view (0044). |
| A secondary click while a menu is open on another desk. | Concurrent | The first menu closes and the new one opens. |
| A secondary click on the header, the Floors list, or a text field. | Boundary | The header and the Floors list show no menu; a text field keeps the default text menu (FR-005). |
| The window is so small that the menu cannot fit. | Boundary | The menu scrolls inside the window and stays reachable (FR-001). |
| A secondary click on a desk of a temp. | Boundary | The actions are those of a temp in the Organization row, End temp included (FR-001). |
| The hold covers the agent. | Boundary | The actions run and the office refuses them with its reason (FR-002). |
| Two agents' desks overlap in the drawing. | Boundary | The menu belongs to the desk that a click would open. |

## Assumptions

- **A1:** The menu has the same actions as the Organization row, so the Office view needs no new action rule. Actions that exist only in the window's Organization detail (for example the move dialogs) open the same dialogs.
- **A2:** A secondary click on the empty background of the Office view, outside every floor, shows no menu at all (FR-005).
- **A3:** The Menu key and Shift+F10 are the standard keys for a context menu on the platforms that the app supports; a platform that lacks one uses the other.

## Out of scope

- New agent actions; copy name, copy id, and other actions that the Organization view does not offer.
- A menu on other views (Board, Temps, Files) and on the status bar.
- Custom menus in the terminal view.

## Clarifications

- Deferred: MODIFIED blocks with the full revised text of 0051/PB-2, 0051/A3, 0070/PB-5, and the Out of scope line "any change of data from the scene" of the office-isometric living spec, which today say that nothing in the scene changes data; to be written before approval, and the owner confirms that the scene may start actions through its menu.

## Deviations

None.
