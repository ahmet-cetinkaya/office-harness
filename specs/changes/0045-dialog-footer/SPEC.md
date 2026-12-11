---
status: approved
approved_by: ahmet-cetinkaya
approved_at: 2026-12-11
shape: full
capability: window-accessibility
plan:
supersedes:
---

# 0045: Dialog actions always in view

## Intent

In a long dialog, such as New agent with a temporary agent, Edit card, or a schedule form, the action buttons (Create, Save, Cancel, and others) are at the end of the content, and the user must scroll to reach them. This change keeps the actions of every dialog of the desktop app in a footer that always shows, and only the body between the header and the footer scrolls. The header also gets a Close button with a cross icon at its top right, which does the same as the dialog's Cancel or Close. The keyboard, focus, and screen reader behavior of the dialogs stays as it is today.

## Context

- Every dialog of the desktop app comes from one shared dialog, about 20 in all: forms (New agent, New project, New team, New card and Edit card, schedule forms, template forms), confirmations (stop, delete, worktree delete, new token), notices (export templates, import preview), views (card details, the history of a schedule, which is wide), and the agent switcher.
- Today the whole dialog scrolls when its content is taller than the window, so the title and the actions move out of view.
- No living spec has a dialog requirement yet. The focus mark (0033/FR-008), the window sizes and the 12 CSS px text floor (0033/FR-005), the contrast (0033/FR-007), and the keyboard rule (0033/PB-5, 0001/FR-028) apply to dialogs as they apply to every control of the window.

## Terms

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

## User stories

### US1: Reach the actions without scrolling (Priority: P1)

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

### US2: Close a dialog from its header (Priority: P2)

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

## Requirements

### ADDED

- **FR-001** (US1): THE SYSTEM SHALL show every dialog of the desktop app in three parts, a header with the title and the Close button, a body, and, when the dialog has actions, a footer with all of them, and WHILE the content of the body is taller than the space for it, SHALL scroll only the body and keep the header and the footer in view and in place.
- **FR-002** (US1): THE SYSTEM SHALL show the actions of a dialog in the footer with the same names, order, and availability as before this change, and, WHILE an action is unavailable (for example while a submit is sent), SHALL keep it at its place in the footer and show it as unavailable.
- **FR-003** (US1): WHILE the window is at least 360 CSS px wide and at least 360 CSS px tall, 200% zoom included, THE SYSTEM SHALL show the whole header, every action of the footer, and at least 80 CSS px of the body, and SHALL put actions that do not fit on one line onto more lines, with no sideways scrolling and no clipped text; IF the window is too short for this, THEN THE SYSTEM SHALL scroll the whole dialog as one, so that no control is out of reach.
- **FR-004** (US1): WHILE a wide dialog shows, THE SYSTEM SHALL make the dialog as tall as the window less its margin, show the footer at the bottom of the dialog, and give the body all the height between the header and the footer, so that the panes of the body scroll inside it.
- **FR-005** (US1): WHEN a dialog shows a new failure message after an action, THE SYSTEM SHALL scroll the body so that the whole message is in view.
- **FR-006** (US2): THE SYSTEM SHALL show the Close button at the top right of the header of every dialog, as a button with the accessible name "Close", a target of at least 24 by 24 CSS px, the focus mark of 0033/FR-008, and the contrast of 0033/FR-007, and SHALL put it first in the focus order of the dialog, before the controls of the body and the footer.
- **FR-007** (US2): WHEN the user activates the Close button by a click, by Enter, or by Space, THE SYSTEM SHALL do the dismiss action of the dialog, with the same result as that action: the same requests to the server (none, when the dismiss action sends none), the same values cleared, and the same next state of the window.
- **FR-008** (US2): WHILE the Cancel or the Close action of a dialog is unavailable, THE SYSTEM SHALL show the Close button as unavailable too, and WHILE that action is available, SHALL keep the Close button available.
- **FR-009** (US2): WHEN a dialog opens, THE SYSTEM SHALL move focus to its chosen control, or, when it has none, to the first control of the body, or, when the body has no control, to the first action of the footer, and SHALL NOT move focus to the Close button, unless the dialog has no other control.
- **FR-010** (US1): WHILE the body scrolls and holds no control that takes focus, THE SYSTEM SHALL let the body itself take focus, after the Close button in the focus order, with the dialog title as its accessible name, so that the user can scroll it with the arrow keys, Page Up, Page Down, Home, and End.

### PRESERVED

- **PB-1:** While a dialog shows, Tab and Shift+Tab move focus only between the controls of the dialog, and the window behind the dialog takes no focus and no input. The Close button is one more control in that cycle.
- **PB-2:** Escape closes a dialog with its dismiss action, as Cancel does, and sends the same requests as Cancel.
- **PB-3:** When a dialog closes, by an action, by the Close button, or by Escape, focus goes back to the control that opened it.
- **PB-4:** A dialog with a chosen control starts with focus on it: Cancel in a confirmation that deletes, stops, or replaces something, so that a stray Enter does not confirm; the filter field in the agent switcher; the first item to resume in the resume dialog.
- **PB-5:** Enter in a field of a form dialog submits the form, and Enter in the filter field of the agent switcher opens the first match.
- **PB-6:** The accessible name of a dialog is its title, and a screen reader announces it when the dialog opens.
- **PB-7:** A dialog that asks for a secret value empties its value field when the user saves, cancels, or closes it (0026/FR-018).
- **PB-8:** Every dialog meets 0033/FR-005 (no sideways scrolling, no clipped text, no text smaller than 12 CSS px, at every width down to 360 CSS px and at 200% zoom), 0033/FR-007 (contrast), and 0033/FR-008 (focus mark), and every action of a dialog is available from the keyboard (0033/PB-5).

## User experience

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

## Success criteria

All criteria are checked by automated tests in a browser against the app with a simulated server, except where stated.

- **SC-001:** At a window 1280 by 360 CSS px, in each of the dialogs New agent (with "Temporary agent" checked), New card, a schedule form, and Create from template, 100% of the footer actions are fully inside the window with 0 scrolling, and scrolling the body to its end moves the title and the footer by 0 CSS px.
- **SC-002:** At a window 360 by 360 CSS px, in the same dialogs and in the wide history of a schedule, every action is fully inside the window, the body shows at least 80 CSS px, and the window and the dialog show 0 sideways scrolling and 0 clipped texts.
- **SC-003:** In a long form dialog at 1280 by 360 CSS px, after the simulated server refuses a submit, the whole failure message is inside the visible part of the body, 1 of 1 times, without a user scroll.
- **SC-004:** In 3 dialogs (a form with typed text, a confirmation that deletes, and a notice with only Close), the Close button closes the dialog and sends the same requests as Cancel or Close (0 for each of the 3), 3 of 3 times by a click and 3 of 3 times by Tab to it and Enter.
- **SC-005:** In the same 3 dialogs, Escape closes the dialog and sends 0 requests, and after each close by an action, by the Close button, or by Escape, focus is on the control that opened the dialog, 9 of 9 times.
- **SC-006:** In 5 dialogs (New agent, a confirmation that deletes, the agent switcher, the resume dialog, and a notice), the first focus is on the chosen control or the first body control, and 0 of 5 times on the Close button; Shift+Tab from the first focus goes to the Close button, 5 of 5 times; and 20 presses of Tab from the first focus put focus on 0 controls behind the dialog.
- **SC-007:** In New agent, Enter in the Name field with valid values submits the form once, 1 of 1 times.
- **SC-008:** An automated accessibility check of each dialog of SC-001, SC-004, and SC-006, in the dark and the light theme, finds 0 serious or critical violations, and the Close button has the accessible name "Close" and a focus mark with a contrast of at least 3:1 in both themes.
- **SC-009:** In a notice dialog with a text 3 times taller than its body at 1280 by 360 CSS px, Tab reaches the body, and End scrolls it so that the last line of the text shows, 1 of 1 times.

## Edge cases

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

## Assumptions

- **A1:** The Close button never takes the first focus (FR-009): the first focus stays where it is today, so a user who types at once types in the first field. It comes first in the focus order of the dialog, in the header, so Shift+Tab from the first body control reaches it, and the order follows the reading order: header, body, footer.
- **A2:** The footer holds the actions only. Controls that work inside the body, such as fields, the worktree choice, checkboxes, and row buttons, stay in the body.
- **A3:** The minimum body of 80 CSS px holds one field with its label at 12 CSS px text. The plan may change this value by measurement and record the change as a deviation, as 0033/A1 allows for widths.
- **A4:** The footer keeps today's order and look of the actions: the main action first, then Cancel, at the left, on the existing colors. A line in the existing border color separates it from the body. The Close button shows a cross icon. The owner can change this look without a change of the requirements.
- **A5:** No dialog has an unsaved-changes question today. The Close button adds none; it does what Cancel does, whatever that is.
- **A6:** No dialog disables its Cancel or Close action today, so FR-008 keeps the Close button available in every dialog now; it only fixes the rule for a later dialog.
- **A7:** The dialog keeps its margin of 16 CSS px to the window on each side, as today.

## Out of scope

- New dialogs, new fields, or new actions; a change of the content, names, or order of the actions of a dialog.
- An unsaved-changes question on close.
- Moving, resizing, or stacking dialogs, and new dialog sizes beyond the normal and the wide size.
- Views that are not dialogs: Settings, the middle views, menus, popups, and the navigation drawer (0033/FR-003 covers their Escape).
- A change to the keyboard shortcuts of the app.

## Clarifications

### Session 2026-12-11 (drafted from the owner's direction)

- Q: Do the actions of every dialog stay in view while the body scrolls? → A: Yes. Every dialog of the desktop app has a fixed footer with its actions, and only the body scrolls.
- Q: What does the new Close button in the header do? → A: Exactly what the dialog's Cancel or Close does, with the accessible name "Close", reachable by the keyboard, with the focus mark.

## Deviations
