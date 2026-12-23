# Folder picker

## Intent

The person fills a folder field of the app by picking the folder in the folder dialog of the operating system, and can still type the path by hand. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0041-folder-picker](../../changes/archive/0041-folder-picker/SPEC.md)

## How to read this file

- An id such as `0003/FR-004` names the requirement `FR-004` of change 0003.
- When a later change modified a requirement, this file keeps one entry under the original id with the final text, and a note names the change that modified it. The earlier text is not repeated.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.
- Modified requirements: none.

Changes of other capabilities that this file names:

- 0001: [Server and terminal](../server-and-terminal/SPEC.md)
- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0009: [Agent and team templates](../agent-templates/SPEC.md)
- 0033: [Window accessibility](../window-accessibility/SPEC.md)

## Change 0041: Choose a folder with the system folder dialog

### Intent

Today the user types every folder path by hand, as an absolute path. This is slow, and a typing error gives a wrong folder or a refused form. This change puts a button beside every folder path field of the desktop app. The button opens the folder dialog of the operating system, and the folder that the user picks fills the field. Typing by hand keeps working, and the window gets no new access to the files of the machine.

### Terms

| Term                           | Meaning                                                                                           |
| ------------------------------ | ------------------------------------------------------------------------------------------------- |
| Window, middle view, agent tab | As defined in 0031.                                                                               |
| Focus mark                     | As defined in 0033.                                                                               |
| Folder field                   | A field of the window in which the user types the absolute path of a folder.                      |
| Choose-folder button           | The button beside a folder field that opens the folder dialog for that field.                     |
| Folder dialog                  | The dialog of the operating system (Linux, Windows, or macOS) in which the user picks one folder. |
| Pick                           | The user selects a folder in the folder dialog and confirms it.                                   |
| Close without a pick           | The user closes or cancels the folder dialog and confirms no folder.                              |
| Dialog failure                 | The folder dialog does not open, or it gives a folder whose path the app cannot show as text.     |

### User stories

#### US1: Fill a folder field from the folder dialog (Priority: P1)

The user creates a project, an agent, a hierarchy agent, a schedule for a temp, or a template agent, and needs a folder path. The user clicks the choose-folder button, picks the folder, and the field shows its absolute path.

**Why this priority:** This is the whole value of the change. Without it, the user still types every path.

**Independent test:** In the new project form, activate the choose-folder button, pick a folder, and see its absolute path in the Folder field. Submit the form, and the project uses that folder.

**Scenarios:**

1. Given the new project form with an empty Folder field, when the user activates the choose-folder button and picks a folder, then the Folder field shows the absolute path of that folder.
2. Given a folder field that holds a typed path, when the user picks another folder, then the field shows the picked path in place of the typed path.
3. Given a folder field that holds a path, when the user closes the folder dialog without a pick, then the field keeps the same value.
4. Given a picked path in a folder field, when the user edits the text by hand, then the field takes the typing as before.
5. Given the new agent form, when the user picks a working folder, then every part of the form that depends on the working folder (for example, the worktree option) updates as it does when the user types the same path.

#### US2: Use the button with the keyboard or a screen reader (Priority: P2)

A user who uses only the keyboard, or a screen reader, finds the button, knows which field it fills, opens the dialog, and comes back to the same place.

**Why this priority:** Every desktop app action must be available from the keyboard (0001/FR-028), and the window must work with a screen reader (0033). The button is new, so it must meet these rules from the start.

**Independent test:** With the keyboard alone, in the new agent form, move from the Working folder field to its button with Tab, open the dialog with Enter, close it, and see keyboard focus on the button with a focus mark. A screen reader names the button "Choose folder for Working folder".

**Scenarios:**

1. Given keyboard focus in a folder field, when the user presses Tab, then keyboard focus moves to the choose-folder button of that field, and the focus mark shows.
2. Given keyboard focus on a choose-folder button, when the user presses Enter or Space, then the folder dialog opens.
3. Given an open folder dialog, when the dialog closes after a pick, after a close without a pick, or after a dialog failure, then keyboard focus is on the choose-folder button that opened it.
4. Given a screen reader, when keyboard focus reaches a choose-folder button, then the screen reader reads "Choose folder for" followed by the label of its field.

#### US3: See why the folder dialog failed (Priority: P3)

The folder dialog fails, for example because the system has no folder dialog. The user sees why, in text, and can still type the path.

**Why this priority:** A failure is rare, but without a reason the user does not know whether the click did anything.

**Independent test:** With a folder dialog that fails, activate the choose-folder button, and see a text reason beside the field. The field keeps its value and still takes typing.

**Scenarios:**

1. Given a folder field that holds a path, when the user activates the choose-folder button and a dialog failure occurs, then the field keeps its value, and a text reason shows beside the field and says that the user can type the path.
2. Given a shown failure reason, when the user picks a folder or edits the field, then the failure reason no longer shows.

### Requirements

- **0041/FR-001** (US1): THE SYSTEM SHALL show a choose-folder button beside every folder field of the window. Today these are the Working folder field of the new agent form, the Folder field of the new project form, the Working folder field of the hierarchy agent form, the working folder field of a temp in the schedule form, and the working folder field of each agent of a template. A folder field that a later change adds gets the button too.
- **0041/FR-002** (US1): WHEN the user activates a choose-folder button, THE SYSTEM SHALL open the folder dialog of the operating system that the app runs on, which lets the user pick one folder.
- **0041/FR-003** (US1): WHEN the user picks a folder, THE SYSTEM SHALL put the absolute path of the picked folder, as the operating system writes it, into the field of that button, in place of its value, and SHALL then treat the field as if the user had typed that path: the same checks, the same error messages, and the same updates of the rest of the form.
- **0041/FR-004** (US1): IF the user closes the folder dialog without a pick, THEN THE SYSTEM SHALL keep the value of the field and show no message.
- **0041/FR-005** (US3): IF a dialog failure occurs, THEN THE SYSTEM SHALL keep the value of the field and show, as text beside the field and announced to assistive technology, a reason that says the folder dialog failed and that the user can type the path; and WHEN the user then picks a folder or edits the field, THE SYSTEM SHALL remove that reason.
- **0041/FR-006** (US2): THE SYSTEM SHALL give each choose-folder button the accessible name "Choose folder for" followed by the visible label of its field, SHALL put the button in the keyboard focus order directly after its field, SHALL open the folder dialog when the user presses Enter or Space on the button, and SHALL show the focus mark of 0033/FR-008 on the button.
- **0041/FR-007** (US2): WHEN a folder dialog that a choose-folder button opened closes, after a pick, a close without a pick, or a dialog failure, THE SYSTEM SHALL put keyboard focus back on that button.
- **0041/FR-008** (US1): WHILE a folder dialog is open, THE SYSTEM SHALL open no second folder dialog when the user activates a choose-folder button again.
- **0041/FR-009** (US1): THE SYSTEM SHALL give the web content of the window no general access to the file system and no access to the system dialogs. The one way for the window to get a folder path from the system SHALL take no path from the window and SHALL answer only one of these: the absolute path of the folder that the user picked, that the user closed the dialog without a pick, or a failure reason.

### Preserved behaviors

- **0041/PB-1:** The user can still type or paste a path by hand into every folder field. Each folder field keeps its checks, its hints, and its error messages: for example, the Folder field of the new project form still asks for an absolute path to a folder that exists, an empty Working folder field still means the project folder, and the schedule form still shows its field errors.
- **0041/PB-2:** The export and the import of template files keep their own file dialogs and their behavior (0009).
- **0041/PB-3:** The window grants no `dialog:` or `fs:` permission (0033/A7), and the existing check of the window permissions still passes.
- **0041/PB-4:** Every action is available from the keyboard (0001/FR-028), and every control shows the focus mark of 0033/FR-008, the new buttons included.

### User experience

**Flow:**

1. The user opens a form that has a folder field (FR-001).
2. The user activates the choose-folder button with a click, Enter, or Space (FR-002, FR-006).
3. The folder dialog of the operating system opens. The form stays as it was while the dialog is open (FR-008).
4. The user picks a folder (FR-003), closes the dialog without a pick (FR-004), or a dialog failure occurs (FR-005).
5. Keyboard focus is on the choose-folder button again (FR-007). The user can edit the field by hand at any time (PB-1).

**States:**

| State                 | What the user sees                                                                        | Covered by             |
| --------------------- | ----------------------------------------------------------------------------------------- | ---------------------- |
| Ready                 | The folder field with its label, hint, and value, and an icon button beside it.           | FR-001, FR-006         |
| Dialog open           | The folder dialog of the system. The field keeps its value until the dialog closes.       | FR-002, FR-008         |
| Success               | The field shows the absolute path of the picked folder. The form checks it as typed text. | FR-003, US1 scenario 5 |
| Closed without a pick | The field keeps its value. No message shows.                                              | FR-004                 |
| Error                 | A text reason beside the field. The field keeps its value and takes typing.               | FR-005                 |
| Empty                 | An empty field with its button. The button works the same way.                            | FR-001, US1 scenario 1 |
| Disabled              | While the field takes no typing, the button takes no activation.                          | Edge cases             |
| Unauthorized          | Not applicable: the forms show only after the window is authorized (0003/PB-5).           | 0003/PB-5              |

**Design:** No fixed design exists. The button is an icon button that matches the secondary buttons of the window, with its name as a title on hover (A4).

**Accessibility:** The accessible name, the focus order, Enter and Space, the focus mark, and the return of focus are in FR-006 and FR-007. The failure reason is text and is announced (FR-005). The button meets the contrast rule of 0033/FR-007 in both themes.

### Success criteria

- **0041/SC-001:** In each of the 5 folder fields of FR-001, with a folder dialog that answers a set folder path, one activation of the choose-folder button puts that exact path into the field, and a submit of the form sends that path, 5 of 5 fields.
- **0041/SC-002:** In each of the 5 folder fields, with a folder dialog that answers "closed without a pick", the field keeps its value, both when it is empty and when it holds a typed path, and no message shows, 10 of 10 trials.
- **0041/SC-003:** In each of the 5 folder fields, with a folder dialog that answers a failure, a text reason shows beside the field within 1 second, and the field keeps its value, 5 of 5; one following pick or edit removes the reason, 5 of 5.
- **0041/SC-004:** With the keyboard alone, in each of the 5 folder fields, one Tab from the field reaches its choose-folder button, Enter opens the folder dialog, Space opens the folder dialog, and after the dialog closes keyboard focus is on the button with the focus mark showing, 5 of 5 fields with 0 pointer actions.
- **0041/SC-005:** In each of the 5 forms, an automated accessibility check finds 0 serious and 0 critical violations, and each choose-folder button has the accessible name "Choose folder for" followed by the label of its field, 5 of 5.
- **0041/SC-006:** The check of the window permissions finds 0 `dialog:` permissions and 0 `fs:` permissions.
- **0041/SC-007:** On Linux, with the real folder dialog, a person picks a folder and sees its absolute path in the field in under 15 seconds, 3 of 3 trials. The same hand trial on Windows and on macOS is a row of the QA report.

### Edge cases

| Case                                                                                          | Kind         | Required behavior                                                                                                                                 |
| --------------------------------------------------------------------------------------------- | ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| The field is empty when the user activates the button.                                        | Empty        | The dialog opens. A pick fills the field; a close without a pick leaves it empty (FR-003, FR-004).                                                |
| The field holds a path that is not absolute, or a folder that does not exist.                 | Invalid      | The dialog opens as usual. A pick replaces the value; a close without a pick keeps it, and the field's own check still says what is wrong (PB-1). |
| The user picks a folder whose path has spaces or characters other than ASCII.                 | Boundary     | The field shows the exact path, with no quotes and no escapes added (FR-003).                                                                     |
| The user picks a folder whose path the app cannot show as text.                               | Failure      | A dialog failure: the field keeps its value, and the reason says to type the path (FR-005).                                                       |
| The system has no folder dialog, or the dialog does not open.                                 | Failure      | A dialog failure (FR-005).                                                                                                                        |
| The user activates the button again while the dialog is open.                                 | Concurrent   | No second dialog opens (FR-008).                                                                                                                  |
| The form closes, or the window shows another view, while the dialog is open.                  | Concurrent   | When the dialog closes, the answer changes no field and shows no message.                                                                         |
| The template has many agents, each with its own working folder field.                         | Boundary     | Each field has its own button, and a pick fills only the field of the button that opened the dialog (FR-001, FR-003).                             |
| The field takes no typing (for example, while the form submits).                              | Boundary     | The button takes no activation either and says so to assistive technology.                                                                        |
| Web content in the window asks for a folder path from the system and gives a path of its own. | Unauthorized | The request takes no path, so the system reads, lists, or opens no folder that the window names (FR-009).                                         |

### Assumptions

- **0041/A1:** The folder dialog opens at the default place that the operating system chooses, not at the folder that the field holds. To open it at the field's folder, the window would have to give a path to the system, which FR-009 does not allow.
- **0041/A2:** The dialog lets the user pick one folder. It does not create a git repository or check that the folder is one; the existing checks of each field do that (PB-1).
- **0041/A3:** A picked path replaces the value of the field in full. It is not added to the typed text.
- **0041/A4:** The button shows an icon, not a text label, to keep each form row short. Its accessible name is its label, and the same name shows as the button's title on hover.
- **0041/A5:** The reason of a dialog failure comes from the app, not from the system dialog, so it is the same short text on Linux, Windows, and macOS.
- **0041/A6:** A parallel change adds a working folder field to the Settings agent tab. FR-001 applies to that field, so it gets a choose-folder button that behaves as this spec says.

### Out of scope

- A file picker. No field of the window takes a file path; the export and the import of template files already have their own file dialogs (PB-2).
- A list of recent folders, or a field that completes a path as the user types.
- A check that the picked folder exists or is a git repository beyond the checks that each field has today.
- A change to a field label, hint, or error message.
- Drag and drop of a folder onto a field.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0041-folder-picker - 2026-12-17 - new capability; 0041 named `agent-panel`, which was at its size limit
