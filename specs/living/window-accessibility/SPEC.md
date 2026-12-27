# Window accessibility

## Intent

The window of the desktop app works for a user who uses only the keyboard, a screen reader, a small window, 200% zoom, or the light or dark setting of the system. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0033-window-accessibility](../../changes/archive/0033-window-accessibility/SPEC.md)
- [0045-dialog-footer](../../changes/archive/0045-dialog-footer/SPEC.md)
- [0046-select-field](../../changes/archive/0046-select-field/SPEC.md)

0031, 0032, and 0033 shipped together; their QA report is [qa-report.md](../../changes/archive/0031-window-regions/qa-report.md).

## How to read this file

- An id such as `0033/FR-004` names the requirement `FR-004` of change 0033.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: 0033/SC-004, by 0040 and 0049; its final text is under Change 0033, Success criteria. 0033/FR-007, by 0083; its final text is under Change 0033, Requirements. 0033/FR-005, 0033/PB-3, and again 0033/SC-004, by a layout fix of the task board after 0090 shipped. 0033/FR-001, FR-004, and FR-005, by 0104. 0033/FR-004 again, by 0107. 0033, 0045, 0046, and 0077 modified no requirement of an earlier change.

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0005, 0032: [Office scene](../office-scene/SPEC.md)
- 0027: [Task board](../task-board/SPEC.md)
- 0090, 0104: [Task page](../task-page/SPEC.md)
- 0040: [Organization view](../organization-view/SPEC.md)
- 0026: [Secrets that reach running agents](../agent-secrets/SPEC.md)
- 0049: [Settings and About](../settings-and-about/SPEC.md)
- 0083: [App appearance](../app-appearance/SPEC.md)
- 0107: [Needs-you queue](../needs-you-queue/SPEC.md)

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

- **0033/FR-001** (US4): THE SYSTEM SHALL order keyboard focus in the window as the navigation region, the view tabs, the header of the middle view, the middle view, the card page WHILE it shows beside the board (0104/FR-001), the agent region WHILE it shows, and the status bar; and WHILE keyboard focus is outside a terminal, WHEN the user presses F6 or Shift+F6, THE SYSTEM SHALL move focus to the next or previous region that shows, the card page included. (modified by 0104)
- **0033/FR-002** (US1): WHEN the user presses the focus shortcut in a terminal, THE SYSTEM SHALL move keyboard focus to the origin; IF there is no origin, or the origin no longer shows, THEN THE SYSTEM SHALL move focus to the selected agent's desk or row in the middle view, or, when it has none, to the heading of the middle view.
- **0033/FR-003** (US1): THE SYSTEM SHALL let the user move between the view tabs and between the agent tabs with the Left and Right keys, give each close control of a view tab its own place in the focus order, and, WHEN the user presses Escape in a menu, a popup, or the navigation drawer, close it and move focus to the control that opened it.
- **0033/FR-004** (US1): WHILE the window is 1300 CSS px wide or more, THE SYSTEM SHALL show the three regions, where the detail of the Needs you view takes the place of the agent region as 0107/FR-009 says, here and at every smaller width; WHILE it is 960 to 1299 CSS px wide, SHALL show the navigation region as icons, each with its accessible name, its label on focus and on hover, and its count as text, and with no short Needs you list (0031/FR-002) and no Floors list (0032/FR-004), which stay reachable from the Needs you view and the Office view; and WHILE it is less than 960 CSS px wide, SHALL show one region at a time, the middle region by default, the agent region in full when the user opens an agent, or the detail in full when the user shows an item of the Needs you view, each with a Back action and the focus shortcut that return to the middle region, and the navigation region as a drawer that opens and closes from the keyboard; EXCEPT that WHILE the card page shows, the agent region does not show at any width and the card page takes its place, inside the middle region from 900 to 959 CSS px (0104/FR-001), and below 900 CSS px the card page takes the place of the middle region, the view tabs, and the navigation (0104/FR-002). (modified by 0104, 0107)
- **0033/FR-005** (US1): THE SYSTEM SHALL show the window at every width down to 360 CSS px, 200% zoom included, with no sideways scrolling of the window and no clipped text, except inside a terminal, which keeps its columns, inside the board area, which scrolls to its columns (0027/FR-004), and except an activity entry that ends in a cut mark and shows in full after "Show more" (0090/FR-009); SHALL show no text smaller than 12 CSS px; SHALL lower the number of desks per member row of a team floor as the middle region gets narrower; and SHALL give the board view the full width of the window when one region shows at a time and no card page shows beside the board (0027/FR-004). (modified by 0104)
- **0033/FR-006** (US2): WHILE the three regions show, THE SYSTEM SHALL let the user change the width of the agent region by dragging its separator and by the arrow keys on the separator, which states its value to assistive technology, and SHALL keep each of the middle region and the agent region at least 360 CSS px wide.
- **0033/FR-007** (US3): THE SYSTEM SHALL show a dark theme and a light theme; SHALL show the theme that the person picked in Settings (0083/FR-005), or, for "Match system", follow the system's dark or light setting and use the dark theme when the system has no setting; and, in both themes, give normal text a contrast of at least 4.5:1 and large text, the parts of controls, and the plate signs and Needs you signs of 0032 a contrast of at least 3:1 against the color directly behind them. (modified by 0083)
- **0033/FR-008** (US1, US3): THE SYSTEM SHALL show a focus mark of at least 2 CSS px around the control that has keyboard focus, on every control of the window, with a contrast of at least 3:1 against every surface that it touches, in both themes.

### Preserved behaviors

- **0033/PB-1:** While a terminal has keyboard focus, every key, F6, Shift+F6, the arrow keys, and Escape included, goes to the CLI, except the app shortcuts of 0001/FR-017 as modified by 0008. This change adds no shortcut to that list.
- **0033/PB-2:** The agent shortcuts, the switcher, the jump shortcut, the hold shortcut, and the focus shortcut keep their keys and their actions (0003 A1, 0008, 0007), and the user can still change the focus shortcut (0001 A12).
- **0033/PB-3:** At 360 px width and at 200% zoom the page of the board view does not scroll sideways; only the board area scrolls to its columns (0027/FR-004). (modified by a layout fix of the task board)
- **0033/PB-4:** With "reduce motion" on, nothing moves or flashes (0005/FR-009 as modified by 0032).
- **0033/PB-5:** Every action is available from the keyboard (0001/FR-028), and every status shows as text, never color alone (0001/FR-014).

### Key entities

### Success criteria

- **0033/SC-001:** With the keyboard alone, from the app start, the user reaches each of the 3 regions with F6 and with Shift+F6, 3 of 3 each way, with 0 pointer actions.
- **0033/SC-002:** The focus shortcut puts focus back on the origin in 10 of 10 trials (4 desks, 3 rows of the Agents view, and 3 short Needs you items), and, when the origin no longer shows, on the agent's desk or row or on the heading of the middle view in 3 of 3 trials.
- **0033/SC-003:** In a focused terminal, F6, Shift+F6, the 4 arrow keys, and Escape reach the CLI 7 of 7 times, and the window does 0 actions.
- **0033/SC-004:** At widths of 1440, 1300, 1299, 960, 959, and 360 CSS px, and at 1440 by 900 px with 200% zoom, the window shows 0 sideways scrolling and 0 clipped texts (a column past the edge of the board area is reached by scrolling that area, and counts as neither), the user reaches 10 of 10 middle views and the agent region, and 0 texts are smaller than 12 CSS px. (modified by 0040, 0049, and a layout fix of the task board)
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
- **Open items of the QA report.** The live theme switch within 2 seconds (0033/SC-006), a real 200% zoom, and the light terminal screenshot need the owner's desktop. The Linux screen reader check is a residual (0027/A13), and the macOS and Windows hand rows are waived by the owner (2026-11-28). See the [QA report](../../changes/archive/0031-window-regions/qa-report.md).

## Change 0045: Dialog actions always in view

### Intent

In a long dialog, such as New agent with a temporary agent, Edit card, or a schedule form, the action buttons (Create, Save, Cancel, and others) are at the end of the content, and the user must scroll to reach them. This change keeps the actions of every dialog of the desktop app in a footer that always shows, and only the body between the header and the footer scrolls. The header also gets a Close button with a cross icon at its top right, which does the same as the dialog's Cancel or Close. The keyboard, focus, and screen reader behavior of the dialogs stays as it is today.

### Context

- Every dialog of the desktop app comes from one shared dialog, about 20 in all: forms (New agent, New project, New team, New card and Edit card, schedule forms, template forms), confirmations (stop, delete, worktree delete, new token), notices (export templates, import preview), views (card details, the history of a schedule, which is wide), and the agent switcher.
- Today the whole dialog scrolls when its content is taller than the window, so the title and the actions move out of view.
- No living spec has a dialog requirement yet. The focus mark (0033/FR-008), the window sizes and the 12 CSS px text floor (0033/FR-005), the contrast (0033/FR-007), and the keyboard rule (0033/PB-5, 0001/FR-028) apply to dialogs as they apply to every control of the window.

### Terms

| Term           | Meaning                                                                                                                                                                                                                                                              |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Header         | The top part of a dialog. It holds the title and the Close button.                                                                                                                                                                                                   |
| Body           | The part of a dialog between the header and the footer. It holds the fields, texts, lists, and panes.                                                                                                                                                                |
| Footer         | The bottom part of a dialog. It holds the actions.                                                                                                                                                                                                                   |
| Action         | A button that submits, confirms, or ends the dialog, such as Create agent, Save, Confirm, Cancel, Close, or "Cancel and keep everything". A control that works inside the body, such as a field, a checkbox, an option of a list, or a row button, is not an action. |
| Close button   | The button with a cross icon in the header, with the accessible name "Close".                                                                                                                                                                                        |
| Dismiss action | What the dialog's Cancel action does; in a dialog with no Cancel, what its Close action does; in a dialog with neither, what Escape does.                                                                                                                            |
| Chosen control | The control that a dialog names to take focus when it opens, for example Cancel in a confirmation that deletes or stops something, or the filter field of the agent switcher.                                                                                        |
| Wide dialog    | A dialog that holds a working view and takes the full height of the window, such as the history of a schedule.                                                                                                                                                       |
| CSS px         | As defined in 0033.                                                                                                                                                                                                                                                  |

### User stories

#### US1: Reach the actions without scrolling (Priority: P1)

The user fills a long form in a dialog and creates or saves it without scrolling to find the button.

**Why this priority:** this is the problem the owner reported. A hidden Create or Save button slows every long form, and at a short window it hides the way out of the dialog. This slice alone fixes it.

**Independent test:** at a window 1280 CSS px wide and 360 CSS px tall, open New agent and check "Temporary agent". Create agent and Cancel show inside the window; scroll the body to its end; the title and both actions stay in the same place.

**Scenarios:**

1. Given a dialog whose content is taller than the space in the window, When it opens, Then its title and every action show, and the body scrolls on its own.
2. Given a dialog whose content fits, When it opens, Then it shows its content, and nothing scrolls.
3. Given a form dialog with a field that has focus, When the user presses Enter, Then the form submits, as today.
4. Given a form dialog with a long body, When the server refuses the submit, Then the failure message shows in the visible part of the body, and the screen reader announces it as today.
5. Given a form dialog while it sends its submit, When the submit action is unavailable, Then the action stays in the footer at the same place and shows as unavailable.
6. Given a wide dialog, When it opens, Then it takes the full height of the window, its actions show at the bottom, and its body fills the space between the header and the footer.
7. Given a window 360 CSS px wide, When a dialog with three or more actions opens, Then the actions go onto more than one line, and nothing scrolls sideways or is cut off.

#### US2: Close a dialog from its header (Priority: P2)

The user closes any dialog with the Close button at its top right, by the pointer or by the keyboard, and gets the same result as with Cancel.

**Why this priority:** a top-right close is the usual place where people look for the way out of a dialog, but Cancel and Escape already close every dialog, so this adds a shorter way, not a missing one.

**Independent test:** open New agent, type a name, and press the Close button. The dialog closes, no agent is created, the server gets 0 requests, and focus is on the button that opened the dialog. Do it again by Tab to the Close button and Enter.

**Scenarios:**

1. Given any dialog, When the user clicks the Close button, Then the dialog does its dismiss action, exactly as when the user activates Cancel.
2. Given any dialog, When the user moves focus to the Close button with Tab or Shift+Tab and presses Enter or Space, Then the dialog does its dismiss action.
3. Given a notice or a view dialog with a Close action and no Cancel, When the user activates the Close button, Then the dialog closes as with its Close action.
4. Given the agent switcher, which has no action, When the user activates the Close button, Then the switcher closes as with Escape.
5. Given a dialog opens, When it gets focus, Then focus is on its chosen control or its first body control, never on the Close button.
6. Given a dialog that asks for a secret value, When the user closes it with the Close button, Then the value field is empty, as with Cancel (0026/FR-018).

### Requirements

- **0045/FR-001** (US1): THE SYSTEM SHALL show every dialog of the desktop app in three parts, a header with the title and the Close button, a body, and, when the dialog has actions, a footer with all of them, and WHILE the content of the body is taller than the space for it, SHALL scroll only the body and keep the header and the footer in view and in place.
- **0045/FR-002** (US1): THE SYSTEM SHALL show the actions of a dialog in the footer with the same names, order, and availability as before this change, and, WHILE an action is unavailable (for example while a submit is sent), SHALL keep it at its place in the footer and show it as unavailable.
- **0045/FR-003** (US1): WHILE the window is at least 360 CSS px wide and at least 360 CSS px tall, 200% zoom included, THE SYSTEM SHALL show the whole header, every action of the footer, and at least 80 CSS px of the body, and SHALL put actions that do not fit on one line onto more lines, with no sideways scrolling and no clipped text; IF the window is too short for this, THEN THE SYSTEM SHALL scroll the whole dialog as one, so that no control is out of reach.
- **0045/FR-004** (US1): WHILE a wide dialog shows, THE SYSTEM SHALL make the dialog as tall as the window less its margin, show the footer at the bottom of the dialog, and give the body all the height between the header and the footer, so that the panes of the body scroll inside it.
- **0045/FR-005** (US1): WHEN a dialog shows a new failure message after an action, THE SYSTEM SHALL scroll the body so that the whole message is in view.
- **0045/FR-006** (US2): THE SYSTEM SHALL show the Close button at the top right of the header of every dialog, as a button with the accessible name "Close", a target of at least 24 by 24 CSS px, the focus mark of 0033/FR-008, and the contrast of 0033/FR-007, and SHALL put it first in the focus order of the dialog, before the controls of the body and the footer.
- **0045/FR-007** (US2): WHEN the user activates the Close button by a click, by Enter, or by Space, THE SYSTEM SHALL do the dismiss action of the dialog, with the same result as that action: the same requests to the server (none, when the dismiss action sends none), the same values cleared, and the same next state of the window.
- **0045/FR-008** (US2): WHILE the Cancel or the Close action of a dialog is unavailable, THE SYSTEM SHALL show the Close button as unavailable too, and WHILE that action is available, SHALL keep the Close button available.
- **0045/FR-009** (US2): WHEN a dialog opens, THE SYSTEM SHALL move focus to its chosen control, or, when it has none, to the first control of the body, or, when the body has no control, to the first action of the footer, and SHALL NOT move focus to the Close button, unless the dialog has no other control.
- **0045/FR-010** (US1): WHILE the body scrolls and holds no control that takes focus, THE SYSTEM SHALL let the body itself take focus, after the Close button in the focus order, with the dialog title as its accessible name, so that the user can scroll it with the arrow keys, Page Up, Page Down, Home, and End.

### Preserved behaviors

- **0045/PB-1:** While a dialog shows, Tab and Shift+Tab move focus only between the controls of the dialog, and the window behind the dialog takes no focus and no input. The Close button is one more control in that cycle.
- **0045/PB-2:** Escape closes a dialog with its dismiss action, as Cancel does, and sends the same requests as Cancel.
- **0045/PB-3:** When a dialog closes, by an action, by the Close button, or by Escape, focus goes back to the control that opened it.
- **0045/PB-4:** A dialog with a chosen control starts with focus on it: Cancel in a confirmation that deletes, stops, or replaces something, so that a stray Enter does not confirm; the filter field in the agent switcher; the first item to resume in the resume dialog.
- **0045/PB-5:** Enter in a field of a form dialog submits the form, and Enter in the filter field of the agent switcher opens the first match.
- **0045/PB-6:** The accessible name of a dialog is its title, and a screen reader announces it when the dialog opens.
- **0045/PB-7:** A dialog that asks for a secret value empties its value field when the user saves, cancels, or closes it (0026/FR-018).
- **0045/PB-8:** Every dialog meets 0033/FR-005 (no sideways scrolling, no clipped text, no text smaller than 12 CSS px, at every width down to 360 CSS px and at 200% zoom), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark), and every action of a dialog is available from the keyboard (0033/PB-5).

### User experience

**Flow.** The user opens a dialog from its control. Focus goes to the chosen control or the first body control. The user works in the body; the body scrolls when the content is long, and the title and the actions stay in view. The user ends the dialog with an action in the footer, the Close button, or Escape. Focus goes back to the control that opened the dialog.

**Layout.** The header shows the title at the left and the Close button at the top right. The title can wrap onto more lines; the Close button stays at the top right. The footer shows the actions in today's order and look. A line in the existing border color separates the body from the footer, so that the user sees that the body continues under it.

**States.**

| State                                        | What shows                                                                              | Covered by                 |
| -------------------------------------------- | --------------------------------------------------------------------------------------- | -------------------------- |
| Content fits                                 | The three parts, and no scrolling.                                                      | US1 scenario 2, FR-001     |
| Content overflows                            | The body scrolls; the header and the footer stay in place.                              | US1 scenario 1, FR-001     |
| Action unavailable (busy or not allowed yet) | The action shows as unavailable at its place in the footer.                             | US1 scenario 5, FR-002     |
| Close action unavailable                     | The Close button shows as unavailable too.                                              | FR-008                     |
| Long body with no control                    | The body takes focus and scrolls by the keyboard.                                       | FR-010, Edge cases         |
| Failure                                      | The failure message shows in view in the body and is announced.                         | US1 scenario 4, FR-005     |
| Wide dialog                                  | The dialog takes the window height; the body fills it between header and footer.        | US1 scenario 6, FR-004     |
| Narrow or short window                       | The actions wrap; at least 80 CSS px of body show; below that the whole dialog scrolls. | US1 scenario 7, FR-003     |
| No action (agent switcher)                   | No footer shows; the Close button still shows.                                          | US2 scenario 4, Edge cases |

Empty, loading, and unauthorized states belong to the content of each dialog and do not change.

**Design.** There is no fixed design for this change. The Close button shows a cross icon (A4).

**Accessibility.** The Close button is a button named "Close", reachable by Tab, activated by Enter and Space, with the focus mark of 0033/FR-008. It never takes the first focus (FR-009). The body, when it scrolls, can be scrolled by the keyboard: focus on a control inside it scrolls that control into view, and a body with no control takes focus itself (FR-010). The dialog keeps its accessible name from its title (PB-6), and the failure message keeps its announcement.

### Success criteria

All criteria are checked by automated tests in a browser against the app with a simulated server, except where stated.

- **0045/SC-001:** At a window 1280 by 360 CSS px, in each of the dialogs New agent (with "Temporary agent" checked), New card, a schedule form, and Create from template, 100% of the footer actions are fully inside the window with 0 scrolling, and scrolling the body to its end moves the title and the footer by 0 CSS px.
- **0045/SC-002:** At a window 360 by 360 CSS px, in the same dialogs and in the wide history of a schedule, every action is fully inside the window, the body shows at least 80 CSS px, and the window and the dialog show 0 sideways scrolling and 0 clipped texts.
- **0045/SC-003:** In a long form dialog at 1280 by 360 CSS px, after the simulated server refuses a submit, the whole failure message is inside the visible part of the body, 1 of 1 times, without a user scroll.
- **0045/SC-004:** In 3 dialogs (a form with typed text, a confirmation that deletes, and a notice with only Close), the Close button closes the dialog and sends the same requests as Cancel or Close (0 for each of the 3), 3 of 3 times by a click and 3 of 3 times by Tab to it and Enter.
- **0045/SC-005:** In the same 3 dialogs, Escape closes the dialog and sends 0 requests, and after each close by an action, by the Close button, or by Escape, focus is on the control that opened the dialog, 9 of 9 times.
- **0045/SC-006:** In 5 dialogs (New agent, a confirmation that deletes, the agent switcher, the resume dialog, and a notice), the first focus is on the chosen control or the first body control, and 0 of 5 times on the Close button; Shift+Tab from the first focus goes to the Close button, 5 of 5 times; and 20 presses of Tab from the first focus put focus on 0 controls behind the dialog.
- **0045/SC-007:** In New agent, Enter in the Name field with valid values submits the form once, 1 of 1 times.
- **0045/SC-008:** An automated accessibility check of each dialog of SC-001, SC-004, and SC-006, in the dark and the light theme, finds 0 serious or critical violations, and the Close button has the accessible name "Close" and a focus mark with a contrast of at least 3:1 in both themes.
- **0045/SC-009:** In a notice dialog with a text 3 times taller than its body at 1280 by 360 CSS px, Tab reaches the body, and End scrolls it so that the last line of the text shows, 1 of 1 times.

### Edge cases

| Case                                                                                                                          | Kind                  | Required behavior                                                                                                                                                       |
| ----------------------------------------------------------------------------------------------------------------------------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A notice or a view dialog has Close and no Cancel.                                                                            | Boundary              | The Close button does what its Close action does (FR-007).                                                                                                              |
| The agent switcher has no action.                                                                                             | Empty                 | No footer shows. The Close button closes the switcher as Escape does. The list of matches keeps its own scrolling.                                                      |
| A dialog has only one action.                                                                                                 | Boundary              | The footer shows that one action. The Close button is still in the header.                                                                                              |
| The actions change with the state: a submit is busy, or a field is not valid yet.                                             | Boundary              | The action stays in the footer at its place and shows as unavailable (FR-002). Cancel and the Close button stay available unless Cancel itself is unavailable (FR-008). |
| A dialog has two stages, such as the worktree question and then the confirmation, or a template that loads and then its form. | Boundary              | The footer shows the actions of the stage that shows; the Close button does the dismiss action of that stage.                                                           |
| The window is 360 CSS px tall, or 720 by 450 CSS px at 200% zoom.                                                             | Boundary              | The header, all actions, and at least 80 CSS px of body show (FR-003).                                                                                                  |
| The window is shorter than 360 CSS px, or a long title wraps so far that the body has less than 80 CSS px.                    | Boundary              | The whole dialog scrolls as one, and every control stays reachable (FR-003).                                                                                            |
| The window gets shorter or narrower while a dialog shows.                                                                     | Boundary              | The dialog fits the new size at once; focus and typed values stay.                                                                                                      |
| The content of the body grows while it shows, such as the Objective field appearing when "Temporary agent" is checked.        | Boundary              | The body starts to scroll; the header and the footer stay in place, and focus stays where it was.                                                                       |
| Focus moves by Tab to a body control that is out of view.                                                                     | Boundary              | The body scrolls so that the control shows, and the footer does not cover it.                                                                                           |
| The user activates the Close button while a submit is sent.                                                                   | Concurrent            | The dialog does the same as Cancel at that moment.                                                                                                                      |
| The user presses Enter or Space twice on the Close button.                                                                    | Invalid               | The dismiss action runs once.                                                                                                                                           |
| A notice has a long text, no body control, and a body that scrolls.                                                           | Boundary              | The body takes focus by Tab and scrolls by the keyboard (FR-010).                                                                                                       |
| The server stops, or rejects the token, while a dialog shows.                                                                 | Failure, Unauthorized | The dialog does what it does today; the Close button and Escape still close it.                                                                                         |

### Assumptions

- **0045/A1:** The Close button never takes the first focus (FR-009): the first focus stays where it is today, so a user who types at once types in the first field. It comes first in the focus order of the dialog, in the header, so Shift+Tab from the first body control reaches it, and the order follows the reading order: header, body, footer.
- **0045/A2:** The footer holds the actions only. Controls that work inside the body, such as fields, the worktree choice, checkboxes, and row buttons, stay in the body.
- **0045/A3:** The minimum body of 80 CSS px holds one field with its label at 12 CSS px text. The plan may change this value by measurement and record the change as a deviation, as 0033/A1 allows for widths.
- **0045/A4:** The footer keeps today's order and look of the actions: the main action first, then Cancel, at the left, on the existing colors. A line in the existing border color separates it from the body. The Close button shows a cross icon. The owner can change this look without a change of the requirements.
- **0045/A5:** No dialog has an unsaved-changes question today. The Close button adds none; it does what Cancel does, whatever that is.
- **0045/A6:** No dialog disables its Cancel or Close action today, so FR-008 keeps the Close button available in every dialog now; it only fixes the rule for a later dialog.
- **0045/A7:** The dialog keeps its margin of 16 CSS px to the window on each side, as today.

### Out of scope

- New dialogs, new fields, or new actions; a change of the content, names, or order of the actions of a dialog.
- An unsaved-changes question on close.
- Moving, resizing, or stacking dialogs, and new dialog sizes beyond the normal and the wide size.
- Views that are not dialogs: Settings, the middle views, menus, popups, and the navigation drawer (0033/FR-003 covers their Escape).
- A change to the keyboard shortcuts of the app.

### Clarifications

#### Session 2026-12-11 (drafted from the owner's direction)

- Q: Do the actions of every dialog stay in view while the body scrolls? → A: Yes. Every dialog of the desktop app has a fixed footer with its actions, and only the body scrolls.
- Q: What does the new Close button in the header do? → A: Exactly what the dialog's Cancel or Close does, with the accessible name "Close", reachable by the keyboard, with the focus mark.

### Notes from Deviations

- **Close button when Cancel is unavailable (0045/FR-008).** The shared dialog has no unavailable state for its Close button: the button is always available. The rule holds only because no dialog disables its Cancel or Close action today (0045/A6). A later dialog that disables Cancel needs a new option of the shared dialog first.
- **First focus (0045/FR-009).** The dialog finds the first control of the body with one selector for focusable elements. The selector does not skip a control that is hidden, and it does not match a `contenteditable` element or a `summary` element. A body whose first control is one of these gets a different first focus than FR-009 names. The dialog also watches only its body and the first child of the body for a size change, so a change in a later child does not recompute the footer room of FR-005.
- **Extra sentence in two dialogs of 0049.** The "Delete S?" and "Reset the store?" dialogs of the Secrets card end their body with "Press Escape to cancel.", which 0049/FR-006 and 0049/FR-007 do not name. It repeats what the Close button and Escape do (0045/PB-2).

## Change 0046: App-styled choice fields

### Intent

Every field of the desktop app where the person picks one option from a list, such as Repeat, Column, Assignee, Kind, Base, and the project choice of the Office header, is a system dropdown today. Its open list looks different on Linux, Windows, and macOS and ignores the app's colors, so it looks out of place, mostly in the dark theme. This change shows these fields and their open lists in the app's own style, with the same labels, keyboard use, screen reader names, and values as today.

### Context

- All these fields come from two shared parts: the choice field with a visible label, used in about 15 views (forms, dialogs, Settings sections), and the project choice of the Office header, whose label is for assistive technology only.
- Many of these fields are in dialogs. A dialog is modal: the content behind it does not take input (0045).
- The focus mark (0033/FR-008), the 12 CSS px text floor (0033/FR-005), the contrast (0033/FR-007), the 24 CSS px target floor, and the keyboard rule (0033/PB-5, 0001/FR-028) apply to these fields as to every control.
- The app's component set already names the shared component library that gives this field; this change adds its choice component and styles it with the app's color tokens.

### Terms

| Term          | Meaning                                                                         |
| ------------- | ------------------------------------------------------------------------------- |
| Choice field  | A field that shows the chosen option and opens a list of options to choose one. |
| Option list   | The list that a choice field opens.                                             |
| Chosen option | The option whose value the field holds.                                         |

### Requirements

- **0046/FR-001** Each choice field of the desktop app shows its chosen option's label, and a down arrow, in the app's style; it opens an option list in the app's style, with a mark on the chosen option. No system dropdown is left in the desktop app.
- **0046/FR-002** A choice field keeps its label: the visible label where it has one, and the label "Project" for assistive technology only on the project choice. A screen reader names it as a combo box with that label and reads the chosen option; the option list reads as a list box of options with their labels, and says which one is chosen.
- **0046/FR-003** A choice field is one tab stop. On the field, Enter, Space, Arrow Down, and Arrow Up open the option list. In the list, Arrow Down and Arrow Up move to the next and previous option, Home and End to the first and last, and typing the first letters of a label moves to that option; Enter or Space chooses the option and closes the list; Escape and Tab close the list with no change. Focus is on the field again after the list closes. A pointer click on the field opens the list, and a click on an option chooses it; a click outside the list closes it with no change.
- **0046/FR-004** A choice gives the field the same value, and runs the same change action, as the system dropdown did for the same option. A field that a message refuses keeps its error mark and keeps that message as its description.
- **0046/FR-005** In a dialog, the option list shows in front of the dialog and the person can use it with the keyboard and the pointer. Escape, and a click outside the list, close only the list; the dialog stays open with its content as it was.
- **0046/FR-006** The option list opens below the field, or above it when there is more room there; it is at least as wide as the field and stays inside the window; it scrolls when it has more options than fit. Its text, colors, contrast, focus mark, and option height follow 0033 in both themes.

### Success criteria

- **0046/SC-001** A test chooses an option in each choice field that the end-to-end tests use, by pointer and by keyboard, and the app gets the same value as before this change.
- **0046/SC-002** A test opens a choice field in a dialog, presses Escape, and the list closes while the dialog stays open with its typed text; a second Escape closes the dialog.
- **0046/SC-003** A test checks the combo box name, the list box, the chosen option's state, and the focus on the field after a choice, for a field with a visible label and for the project choice.
- **0046/SC-004** The views with a choice field, with a list open, have no serious or critical accessibility violation in either theme.
- **0046/SC-005** A search of the desktop app's source finds no system dropdown element.

### Edge cases

- The field's value matches no option, for example a deleted project: the field shows no option label and the list marks no option.
- An option list with one option: it opens and closes as any other list.
- The window is too short for the list: the list fits in the window and scrolls.

### Out of scope

- Search in the option list, a choice of many options, and option groups.
- Choice fields of other apps of this repository.

### Notes from Deviations

None.

## Change 0077: Middle click closes a view tab

### Intent

A middle click on a tab is the usual way to close it in a browser or an editor. This change gives every closable view tab that shortcut, as one more way next to the close control, which stays. The keyboard path is the close control (0033/FR-003).

### Requirements

- **0077/FR-001** WHEN the user clicks the middle mouse button on a view tab, including a file tab, THE SYSTEM SHALL do what that tab's close control does, with the same result and the same focus afterward (0039/A7). The view tab strip is the only tab strip that closes tabs; the agent tabs have no close control and are not changed.
- **0077/FR-002** WHEN the user clicks the middle mouse button on the Office tab, which has no close control, THE SYSTEM SHALL do nothing.
- **0077/FR-003** WHEN the user presses the middle mouse button on a view tab, THE SYSTEM SHALL block the default action of the press, so that no primary selection paste and no autoscroll starts on the tab.

### Success criteria

- **0077/SC-001** A test clicks the middle button on a view tab that is not shown, on the shown tab, and on a file tab, and each closes as with its close control; the same click on the Office tab changes nothing.
- **0077/SC-002** A test presses the middle button on a view tab and finds the default action of the press blocked, and finds it not blocked for the left button.

### Out of scope

- A confirm step: no close control of a view tab asks first, so the middle click asks nothing either.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0033-window-accessibility - 2026-12-03
- 0045-dialog-footer - 2026-12-17
- 0046-select-field - 2026-12-17
- 0077-middle-click-close-tab - 2026-12-18
- 0083-theme-palettes-and-mode - 2026-12-20 - modified 0033/FR-007; the change itself is folded into [App appearance](../app-appearance/SPEC.md)
- 0104-task-panel - 2026-12-23 - modified 0033/FR-001, FR-004, and FR-005; its new entries are in [Task page](../task-page/SPEC.md)
- 0107-needs-you-documents - 2026-12-27 - modified 0033/FR-004; its own requirements are in the [Needs-you queue](../needs-you-queue/SPEC.md)
