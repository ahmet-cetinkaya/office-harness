---
status: shipped
shape: full
capability: window-accessibility
plan: specs/changes/archive/0031-window-regions/PLAN.md
supersedes:
---

# 0033: Window accessibility

## Intent

The new window of 0031 and 0032 must work for a user who uses only the keyboard, a screen reader, a small window, 200% zoom, or the light or dark setting of the system. This change states how the keyboard moves between the regions and back from a terminal, how the window reflows when it gets narrow, and which contrast every text and control has in both themes. It takes the place of an accessibility pass on the old layout, which was put off because the layout changes.

## Context

- This is the third of three changes of the new layout: [0031 window regions](../0031-window-regions/SPEC.md), [0032 office building](../0032-office-building/SPEC.md), and 0033 window accessibility. It depends on both.
- This change starts the capability `window-accessibility`, whose living spec is created when this change ships. It has its own capability so that the living spec of `agent-panel` stays under 30 requirements after 0031. It modifies no requirement: it adds rules to the regions of 0031 and to the building of 0032.
- The focus shortcut of 0001 (`Ctrl+Shift+F12` by default, which the user can change, 0001 A12) "moves focus back to the panel" (0001/FR-017). With 0031, the panel is the window. FR-002 states where in the window the focus goes.
- The owner chose the design on 2026-11-28 with a dark theme. A light theme of the same design was drawn and approved by the owner on 2026-11-30, and a check of 34 text and control color pairs in each theme found every pair at WCAG AA. The design is not in this repository; the plan adds a fixed copy (0031 Context). The drawings use text smaller than 12 CSS px in places; the build follows FR-005, not the drawing.
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
|---|---|
| Navigation region, middle region, agent region, status bar, middle view, view tab, agent tab, open an agent, selected agent | As defined in 0031. |
| Building, desk, plate, Needs you signs | As defined in 0032. |
| Region | One of the navigation region, the middle region, and the agent region. |
| Focus shortcut | The app shortcut that moves keyboard focus out of a terminal (0001/FR-017, 0001 A12). |
| Origin | The control from which the user opened the selected agent: a desk, a row of the Agents view, a short Needs you item, or another row. A shortcut has no origin. |
| CSS px | A length in the window's own pixels, after the zoom. A window 1440 px wide at 200% zoom is 720 CSS px wide. |
| Theme | The colors of the window. This change has a dark theme and a light theme. |
| Focus mark | The visible sign around the control that has keyboard focus. |

## User stories

### US1: Move around with the keyboard alone (Priority: P1)

The user moves between the regions, the tabs, and the menus with the keyboard, and gets back from a terminal to the place where the agent was opened.

**Why this priority:** every action must work from the keyboard (0001/FR-028), and three regions make Tab alone slow.

**Independent test:** with the keyboard alone, the user moves from the navigation region to the middle region to the agent region and back with F6 and Shift+F6, opens an agent from a desk, types in its terminal, presses the focus shortcut, and focus is on that desk again. In the terminal, F6 and Escape reach the CLI.

**Scenarios:**

1. Given keyboard focus is outside a terminal, When the user presses F6, Then focus moves to the next region; When the user presses Shift+F6, Then focus moves to the previous region.
2. Given the user opened the agent from a desk, a row, or a short Needs you item, When the user presses the focus shortcut in the terminal, Then focus goes back to that control.
3. Given the user opened the agent with a shortcut, or the origin no longer shows, When the user presses the focus shortcut, Then focus goes to the agent's desk or row in the middle view, or, when it has none, to the heading of the middle view.
4. Given a tab list has focus, When the user presses Left or Right, Then focus moves to the previous or next tab, and the tab's close control is a control of its own.
5. Given a menu or a popup is open, When the user presses Escape, Then it closes, and focus goes back to the control that opened it.
6. Given a terminal has keyboard focus, When the user presses F6, Shift+F6, an arrow key, or Escape, Then the key goes to the CLI, and the window does nothing.

### US2: Use the window when it is narrow or zoomed (Priority: P1)

The user makes the window narrow or zooms to 200%, and the window shows fewer regions at a time but keeps every text, every view, and the selected agent.

**Why this priority:** a laptop screen, a split screen, or 200% zoom must not hide text or functions.

**Independent test:** at 1440 by 900 px with 200% zoom, the window shows one region at a time, with no sideways scrolling and no clipped text. The user opens an agent: the agent region fills the window, and Back returns to the middle view. At 1100 CSS px, the navigation region shows icons with their counts as text.

**Scenarios:**

1. Given the window is 1300 CSS px wide or more, When it shows, Then the three regions show.
2. Given the window is 960 to 1299 CSS px wide, When it shows, Then the navigation region shows icons, each with its accessible name, its label on focus and on hover, and its count as text.
3. Given the window is less than 960 CSS px wide, When it shows, Then one region shows at a time: the middle region by default, and the navigation region as a drawer that opens and closes from the keyboard.
4. Given one region shows at a time, When the user opens an agent, Then the agent region fills the window, and a Back action and the focus shortcut return to the middle region.
5. Given the middle region gets narrower, When the building shows, Then the member rows hold fewer desks, and no text gets smaller than 12 CSS px.
6. Given three regions show, When the user drags the separator of the agent region or presses an arrow key on it, Then the agent region gets wider or narrower, and each of the middle region and the agent region stays at least 360 CSS px wide.

### US3: Read every text in the light or the dark theme (Priority: P2)

**Why this priority:** the dark theme of the design works for most users today; a light theme and checked contrast make the window usable for more users and in bright places.

**Independent test:** with the system set to dark, then to light, the window follows within 2 seconds, and a check of every text and control color against the color behind it finds no pair below the WCAG AA thresholds in either theme.

**Scenarios:**

1. Given the system asks for a dark or a light look, When the window shows, Then it shows that theme; when the system says nothing, the dark theme.
2. Given the system setting changes while the window shows, When 2 seconds pass, Then the window shows the other theme.
3. Given either theme, When any text, control, plate sign, or focus mark shows, Then its contrast against the color directly behind it meets FR-007 and FR-008.

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL order keyboard focus in the window as the navigation region, the view tabs, the header of the middle view, the middle view, the agent region, and the status bar; and WHILE keyboard focus is outside a terminal, WHEN the user presses F6 or Shift+F6, THE SYSTEM SHALL move focus to the next or previous region.
- **FR-002** (US1): WHEN the user presses the focus shortcut in a terminal, THE SYSTEM SHALL move keyboard focus to the origin; IF there is no origin, or the origin no longer shows, THEN THE SYSTEM SHALL move focus to the selected agent's desk or row in the middle view, or, when it has none, to the heading of the middle view.
- **FR-003** (US1): THE SYSTEM SHALL let the user move between the view tabs and between the agent tabs with the Left and Right keys, give each close control of a view tab its own place in the focus order, and, WHEN the user presses Escape in a menu, a popup, or the navigation drawer, close it and move focus to the control that opened it.
- **FR-004** (US2): WHILE the window is 1300 CSS px wide or more, THE SYSTEM SHALL show the three regions; WHILE it is 960 to 1299 CSS px wide, SHALL show the navigation region as icons, each with its accessible name, its label on focus and on hover, and its count as text; and WHILE it is less than 960 CSS px wide, SHALL show one region at a time, the middle region by default, the agent region in full when the user opens an agent, with a Back action and the focus shortcut that return to the middle region, and the navigation region as a drawer that opens and closes from the keyboard.
- **FR-005** (US2): THE SYSTEM SHALL show the window at every width down to 360 CSS px, 200% zoom included, with no sideways scrolling of the window and no clipped text, except inside a terminal, which keeps its columns; SHALL show no text smaller than 12 CSS px; SHALL lower the number of desks per member row of a team floor as the middle region gets narrower; and SHALL give the board view the full width of the window when one region shows at a time (0027/FR-004).
- **FR-006** (US2): WHILE the three regions show, THE SYSTEM SHALL let the user change the width of the agent region by dragging its separator and by the arrow keys on the separator, which states its value to assistive technology, and SHALL keep each of the middle region and the agent region at least 360 CSS px wide.
- **FR-007** (US3): THE SYSTEM SHALL show a dark theme and a light theme, follow the system's dark or light setting, use the dark theme when the system has no setting, and, in both themes, give normal text a contrast of at least 4.5:1 and large text, the parts of controls, and the plate signs and Needs you signs of 0032 a contrast of at least 3:1 against the color directly behind them.
- **FR-008** (US1, US3): THE SYSTEM SHALL show a focus mark of at least 2 CSS px around the control that has keyboard focus, on every control of the window, with a contrast of at least 3:1 against every surface that it touches, in both themes.

### PRESERVED

- **PB-1:** While a terminal has keyboard focus, every key, F6, Shift+F6, the arrow keys, and Escape included, goes to the CLI, except the app shortcuts of 0001/FR-017 as modified by 0008. This change adds no shortcut to that list.
- **PB-2:** The agent shortcuts, the switcher, the jump shortcut, the hold shortcut, and the focus shortcut keep their keys and their actions (0003 A1, 0008, 0007), and the user can still change the focus shortcut (0001 A12).
- **PB-3:** The board view does not scroll sideways at 360 px width or at 200% zoom (0027/FR-004).
- **PB-4:** With "reduce motion" on, nothing moves or flashes (0005/FR-009 as modified by 0032).
- **PB-5:** Every action is available from the keyboard (0001/FR-028), and every status shows as text, never color alone (0001/FR-014).

## User experience

**Flow:** the user works as in 0031 and 0032. A keyboard user moves between regions with F6 and Shift+F6, within a region with Tab and the keys of each control, and back from a terminal with the focus shortcut. When the window gets narrow or the user zooms, the layout changes as FR-004 says, and the user's place, the selected agent, and the middle view stay.

**Layouts:**

| Window width (CSS px) | Layout | Covered by |
|---|---|---|
| 1300 or more | Navigation region, middle region, and agent region side by side. | FR-004 |
| 960 to 1299 | The navigation region as icons with counts as text. | FR-004 |
| Less than 960, 1440 px at 200% zoom included | One region at a time; the navigation region as a drawer; Back from the agent region. | FR-004, FR-005 |

**Visible states:**

| State | What the user sees | Covered by |
|---|---|---|
| Focus in any control | The focus mark. | FR-008 |
| Focus card on a desk | The focus card, which stays while the pointer is over it and hides on Escape (0032/FR-002). | 0032/FR-002 |
| Drawer open | The navigation region over the middle region; Escape closes it. | FR-003, FR-004 |
| Agent region in full | The agent region with Back. | FR-004 |
| Separator focused | The separator with its value stated to assistive technology. | FR-006 |
| Dark or light theme | The theme of the system setting. | FR-007 |

**Accessibility:** this change is the accessibility contract of the new window: WCAG 2.2 AA for contrast (1.4.3, 1.4.11), reflow (1.4.10, at 200% zoom and at 360 CSS px), content on hover or focus (1.4.13), focus visible (2.4.7), and keyboard (2.1.1, 2.1.2). The terminal keeps every key it receives (PB-1); the focus shortcut is the documented way out, so the terminal is not a keyboard trap.

## Success criteria

- **SC-001:** With the keyboard alone, from the app start, the user reaches each of the 3 regions with F6 and with Shift+F6, 3 of 3 each way, with 0 pointer actions.
- **SC-002:** The focus shortcut puts focus back on the origin in 10 of 10 trials (4 desks, 3 rows of the Agents view, and 3 short Needs you items), and, when the origin no longer shows, on the agent's desk or row or on the heading of the middle view in 3 of 3 trials.
- **SC-003:** In a focused terminal, F6, Shift+F6, the 4 arrow keys, and Escape reach the CLI 7 of 7 times, and the window does 0 actions.
- **SC-004:** At widths of 1440, 1300, 1299, 960, 959, and 360 CSS px, and at 1440 by 900 px with 200% zoom, the window shows 0 sideways scrolling and 0 clipped texts, the user reaches 11 of 11 middle views and the agent region, and 0 texts are smaller than 12 CSS px.
- **SC-005:** In each theme, a check of every text, control part, plate sign, Needs you sign, and focus mark against the color directly behind it finds 0 pairs below the thresholds of FR-007 and FR-008.
- **SC-006:** When the system setting changes from dark to light and back while the window shows, the window shows the new theme within 2 seconds, 2 of 2 times.
- **SC-007:** In 10 of 10 tries with the pointer and 10 of 10 with the arrow keys, the agent region width changes, and the middle region and the agent region each stay at least 360 CSS px wide.
- **SC-008:** A screen reader lists the landmarks Navigation, the main region, and Agent, and reaches each of them, 3 of 3. On Linux this is checked with the accessibility tree in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).

## Edge cases

| Case | Kind | Required behavior |
|---|---|---|
| The window gets narrower than 960 CSS px while focus is in a region that stops showing. | Boundary | Focus moves to the heading of the region that shows. The selected agent and the middle view stay. |
| The window gets wider while the agent region shows in full. | Boundary | The three regions show, and focus stays where it was. |
| The user presses the focus shortcut in a terminal while one region shows at a time. | Boundary | The middle region shows, and focus goes as FR-002 says. |
| The user presses Escape in the drawer. | Boundary | The drawer closes, and focus goes to the control that opened it (FR-003). |
| The user drags or keys the separator to its limit. | Boundary | The width stops at the limit, and the separator states its value. |
| The terminal is narrow. | Boundary | The terminal shows fewer columns, and the window does not scroll sideways. |
| The system has no dark or light setting. | Boundary | The dark theme shows (FR-007). |
| The system forces its own colors. | Boundary | The focus mark, the Needs you signs, and the selected mark stay visible, because they are shapes, not colors alone. |
| A desk's focus card would cover the focused desk. | Boundary | The focus card shows beside the desk and never covers the plate of the focused desk. |
| The server stops, or rejects the token. | Failure, Unauthorized | The states of 0001 show (0031 PB-5), and they meet FR-007 and FR-008. |

## Assumptions

- **A1:** The widths come from a measurement of the design at 12 CSS px text. Two columns of member desks beside the lead office need a middle region of 548 CSS px, so the three regions with the labelled navigation region need 1296 CSS px; 1300 keeps the labels only where the floors still show two member columns. The icon navigation region, the agent region at its default width, the middle region at its minimum, and the gaps need 940 CSS px, so 960 keeps a margin. A different font can change these widths by a few pixels. The plan may move a width by measurement and records the move as a deviation; it does not need a change of this spec.
- **A2:** F6 and Shift+F6 are free in the window outside a terminal. In a terminal they go to the CLI (PB-1).
- **A3:** The minimum width of 360 CSS px for a region and for the window follows the board rule of 0027/FR-004.
- **A4:** The light theme is drawn (Context) and meets FR-007 for the window's own colors. The colors of the terminal in the light theme, its 16 ANSI colors included, are not designed yet: the plan measures them within FR-007. The owner approved the light theme of the design on 2026-11-30 and sees the terminal colors before they ship.
- **A5:** The width of the agent region is not kept across app starts.
- **A6:** The design has no command palette in this change, so no palette key is needed outside the terminal.

## Out of scope

- A command palette, and shortcuts that the user changes other than the focus shortcut.
- A high-contrast theme of the app's own, and other languages.
- Reflow inside a terminal: the CLI decides how its output wraps.
- A cost or token view, a meeting room (0004, parked), more than one machine (0006, parked), and scheduled temps.

## Clarifications

### Session 2026-11-30

- Approval: the owner approved this spec on 2026-11-30. The approval covers the intent, not the risky operations that a plan may propose.
- Q: Is accessibility part of the new layout or a later pass? → A: Part of it. This change takes the place of the accessibility pass on the old layout. Decided when this spec was requested.
- Q: Does the window get a light theme? → A: Yes, with the same contrast thresholds as the dark theme (FR-007, A4).

## Deviations
