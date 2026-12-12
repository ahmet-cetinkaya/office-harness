# Window accessibility

## Intent

The window of the desktop app works for a user who uses only the keyboard, a screen reader, a small window, 200% zoom, or the light or dark setting of the system. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0033-window-accessibility](../changes/archive/0033-window-accessibility/SPEC.md)

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0033/FR-004` names the requirement `FR-004` of change 0033.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0033/SC-004, by 0040; its final text is under Change 0033, Success criteria. 0033 modified no requirement of an earlier change.

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0005, 0032: [Office scene](../office-scene/SPEC.md)
- 0027: [Task board](../task-board/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)

## Change 0033: Window accessibility

### Intent

The new window of 0031 and 0032 must work for a user who uses only the keyboard, a screen reader, a small window, 200% zoom, or the light or dark setting of the system. This change states how the keyboard moves between the regions and back from a terminal, how the window reflows when it gets narrow, and which contrast every text and control has in both themes. It takes the place of an accessibility pass on the old layout, which was put off because the layout changes.

### Terms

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

### Requirements

- **0033/FR-001** (US1): THE SYSTEM SHALL order keyboard focus in the window as the navigation region, the view tabs, the header of the middle view, the middle view, the agent region, and the status bar; and WHILE keyboard focus is outside a terminal, WHEN the user presses F6 or Shift+F6, THE SYSTEM SHALL move focus to the next or previous region.
- **0033/FR-002** (US1): WHEN the user presses the focus shortcut in a terminal, THE SYSTEM SHALL move keyboard focus to the origin; IF there is no origin, or the origin no longer shows, THEN THE SYSTEM SHALL move focus to the selected agent's desk or row in the middle view, or, when it has none, to the heading of the middle view.
- **0033/FR-003** (US1): THE SYSTEM SHALL let the user move between the view tabs and between the agent tabs with the Left and Right keys, give each close control of a view tab its own place in the focus order, and, WHEN the user presses Escape in a menu, a popup, or the navigation drawer, close it and move focus to the control that opened it.
- **0033/FR-004** (US2): WHILE the window is 1300 CSS px wide or more, THE SYSTEM SHALL show the three regions; WHILE it is 960 to 1299 CSS px wide, SHALL show the navigation region as icons, each with its accessible name, its label on focus and on hover, and its count as text, and with no short Needs you list (0031/FR-002) and no Floors list (0032/FR-004), which stay reachable from the Needs you view and the Office view; and WHILE it is less than 960 CSS px wide, SHALL show one region at a time, the middle region by default, the agent region in full when the user opens an agent, with a Back action and the focus shortcut that return to the middle region, and the navigation region as a drawer that opens and closes from the keyboard.
- **0033/FR-005** (US2): THE SYSTEM SHALL show the window at every width down to 360 CSS px, 200% zoom included, with no sideways scrolling of the window and no clipped text, except inside a terminal, which keeps its columns; SHALL show no text smaller than 12 CSS px; SHALL lower the number of desks per member row of a team floor as the middle region gets narrower; and SHALL give the board view the full width of the window when one region shows at a time (0027/FR-004).
- **0033/FR-006** (US2): WHILE the three regions show, THE SYSTEM SHALL let the user change the width of the agent region by dragging its separator and by the arrow keys on the separator, which states its value to assistive technology, and SHALL keep each of the middle region and the agent region at least 360 CSS px wide.
- **0033/FR-007** (US3): THE SYSTEM SHALL show a dark theme and a light theme, follow the system's dark or light setting, use the dark theme when the system has no setting, and, in both themes, give normal text a contrast of at least 4.5:1 and large text, the parts of controls, and the plate signs and Needs you signs of 0032 a contrast of at least 3:1 against the color directly behind them.
- **0033/FR-008** (US1, US3): THE SYSTEM SHALL show a focus mark of at least 2 CSS px around the control that has keyboard focus, on every control of the window, with a contrast of at least 3:1 against every surface that it touches, in both themes.

### Preserved behaviors

- **0033/PB-1:** While a terminal has keyboard focus, every key, F6, Shift+F6, the arrow keys, and Escape included, goes to the CLI, except the app shortcuts of 0001/FR-017 as modified by 0008. This change adds no shortcut to that list.
- **0033/PB-2:** The agent shortcuts, the switcher, the jump shortcut, the hold shortcut, and the focus shortcut keep their keys and their actions (0003 A1, 0008, 0007), and the user can still change the focus shortcut (0001 A12).
- **0033/PB-3:** The board view does not scroll sideways at 360 px width or at 200% zoom (0027/FR-004).
- **0033/PB-4:** With "reduce motion" on, nothing moves or flashes (0005/FR-009 as modified by 0032).
- **0033/PB-5:** Every action is available from the keyboard (0001/FR-028), and every status shows as text, never color alone (0001/FR-014).

### Key entities



### Success criteria

- **0033/SC-001:** With the keyboard alone, from the app start, the user reaches each of the 3 regions with F6 and with Shift+F6, 3 of 3 each way, with 0 pointer actions.
- **0033/SC-002:** The focus shortcut puts focus back on the origin in 10 of 10 trials (4 desks, 3 rows of the Agents view, and 3 short Needs you items), and, when the origin no longer shows, on the agent's desk or row or on the heading of the middle view in 3 of 3 trials.
- **0033/SC-003:** In a focused terminal, F6, Shift+F6, the 4 arrow keys, and Escape reach the CLI 7 of 7 times, and the window does 0 actions.
- **0033/SC-004:** At widths of 1440, 1300, 1299, 960, 959, and 360 CSS px, and at 1440 by 900 px with 200% zoom, the window shows 0 sideways scrolling and 0 clipped texts, the user reaches 10 of 10 middle views and the agent region, and 0 texts are smaller than 12 CSS px. (modified by 0040)
- **0033/SC-005:** In each theme, a check of every text, control part, plate sign, Needs you sign, and focus mark against the color directly behind it finds 0 pairs below the thresholds of FR-007 and FR-008.
- **0033/SC-006:** When the system setting changes from dark to light and back while the window shows, the window shows the new theme within 2 seconds, 2 of 2 times.
- **0033/SC-007:** In 10 of 10 tries with the pointer and 10 of 10 with the arrow keys, the agent region width changes, and the middle region and the agent region each stay at least 360 CSS px wide.
- **0033/SC-008:** A screen reader lists the landmarks Navigation, the main region, and Agent, and reaches each of them, 3 of 3. On Linux this is checked with the accessibility tree in an automated test, and a screen reader check stays a residual that the QA report states (0027/SC-003).

### Edge cases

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

### Assumptions

- **0033/A1:** The widths come from a measurement of the design at 12 CSS px text. Two columns of member desks beside the lead office need a middle region of 548 CSS px, so the three regions with the labelled navigation region need 1296 CSS px; 1300 keeps the labels only where the floors still show two member columns. The icon navigation region, the agent region at its default width, the middle region at its minimum, and the gaps need 940 CSS px, so 960 keeps a margin. A different font can change these widths by a few pixels. The plan may move a width by measurement and records the move as a deviation; it does not need a change of this spec.
- **0033/A2:** F6 and Shift+F6 are free in the window outside a terminal. In a terminal they go to the CLI (PB-1).
- **0033/A3:** The minimum width of 360 CSS px for a region and for the window follows the board rule of 0027/FR-004.
- **0033/A4:** The light theme is drawn (Context) and meets FR-007 for the window's own colors. The colors of the terminal in the light theme, its 16 ANSI colors included, are not designed yet: the plan measures them within FR-007. The owner approved the light theme of the design on 2026-11-30 and sees the terminal colors before they ship.
- **0033/A5:** The width of the agent region is not kept across app starts.
- **0033/A6:** The design has no command palette in this change, so no palette key is needed outside the terminal.
- **0033/A7:** The capability of the window grants `core:event:allow-listen` and `core:event:allow-unlisten` without a scope, because Tauri 2 has no per-event scope for them. The webview listens only to the window theme event (`tauri://theme-changed`): the one use of event listening in the webview is `system-theme.ts`, and every other command of the webview uses a channel or a command. The webview also reads the window theme at launch, which needs `core:window:allow-theme`. The Rust test of the capability lists all three permissions, and no `dialog:` or `fs:` permission is granted.

## Notes from Deviations

- **Breakpoints and measured widths (0033/A1).** The widths were measured at 12 CSS px text: a member column is 141 px, the fixed part of a team floor is 266 px, two member columns need 548 px, three regions with labels need 1296 px, and the icon navigation layout needs 940 px. No width moved, so the breakpoints 1300, 960, and 360 stand.
- **Terminal palettes (0033/A4).** The lowest contrast of the 16 ANSI colors is 4.99 in the dark terminal and 4.52 in the light terminal, both at or above 4.5.
- **Open items of the QA report.** The live theme switch within 2 seconds (0033/SC-006), a real 200% zoom, and the light terminal screenshot need the owner's desktop. The Linux screen reader check is a residual (0027/A13), and the macOS and Windows hand rows are waived by the owner (2026-11-28). See the [QA report](../changes/archive/0031-window-regions/qa-report.md).

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0033-window-accessibility - 2026-12-03
