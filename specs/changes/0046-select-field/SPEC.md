---
status: approved
approved_by: ahmet-cetinkaya
approved_at: 2026-12-12
shape: lean
capability: window-accessibility
plan:
supersedes:
---

# 0046: App-styled choice fields

## Intent

Every field of the desktop app where the person picks one option from a list, such as Repeat, Column, Assignee, Kind, Base, and the project choice of the Office header, is a system dropdown today. Its open list looks different on Linux, Windows, and macOS and ignores the app's colors, so it looks out of place, mostly in the dark theme. This change shows these fields and their open lists in the app's own style, with the same labels, keyboard use, screen reader names, and values as today.

## Context

- All these fields come from two shared parts: the choice field with a visible label, used in about 15 views (forms, dialogs, Settings sections), and the project choice of the Office header, whose label is for assistive technology only.
- Many of these fields are in dialogs. A dialog is modal: the content behind it does not take input (0045).
- The focus mark (0033/FR-008), the 12 CSS px text floor (0033/FR-005), the contrast (0033/FR-007), the 24 CSS px target floor, and the keyboard rule (0033/PB-5, 0001/FR-028) apply to these fields as to every control.
- The app's component set already names the shared component library that gives this field; this change adds its choice component and styles it with the app's color tokens.

## Terms

| Term          | Meaning                                                                         |
| ------------- | ------------------------------------------------------------------------------- |
| Choice field  | A field that shows the chosen option and opens a list of options to choose one. |
| Option list   | The list that a choice field opens.                                             |
| Chosen option | The option whose value the field holds.                                         |

## Requirements

- **FR-001** Each choice field of the desktop app shows its chosen option's label, and a down arrow, in the app's style; it opens an option list in the app's style, with a mark on the chosen option. No system dropdown is left in the desktop app.
- **FR-002** A choice field keeps its label: the visible label where it has one, and the label "Project" for assistive technology only on the project choice. A screen reader names it as a combo box with that label and reads the chosen option; the option list reads as a list box of options with their labels, and says which one is chosen.
- **FR-003** A choice field is one tab stop. On the field, Enter, Space, Arrow Down, and Arrow Up open the option list. In the list, Arrow Down and Arrow Up move to the next and previous option, Home and End to the first and last, and typing the first letters of a label moves to that option; Enter or Space chooses the option and closes the list; Escape and Tab close the list with no change. Focus is on the field again after the list closes. A pointer click on the field opens the list, and a click on an option chooses it; a click outside the list closes it with no change.
- **FR-004** A choice gives the field the same value, and runs the same change action, as the system dropdown did for the same option. A field that a message refuses keeps its error mark and keeps that message as its description.
- **FR-005** In a dialog, the option list shows in front of the dialog and the person can use it with the keyboard and the pointer. Escape, and a click outside the list, close only the list; the dialog stays open with its content as it was.
- **FR-006** The option list opens below the field, or above it when there is more room there; it is at least as wide as the field and stays inside the window; it scrolls when it has more options than fit. Its text, colors, contrast, focus mark, and option height follow 0033 in both themes.

## Success criteria

- **SC-001** A test chooses an option in each choice field that the end-to-end tests use, by pointer and by keyboard, and the app gets the same value as before this change.
- **SC-002** A test opens a choice field in a dialog, presses Escape, and the list closes while the dialog stays open with its typed text; a second Escape closes the dialog.
- **SC-003** A test checks the combo box name, the list box, the chosen option's state, and the focus on the field after a choice, for a field with a visible label and for the project choice.
- **SC-004** The views with a choice field, with a list open, have no serious or critical accessibility violation in either theme.
- **SC-005** A search of the desktop app's source finds no system dropdown element.

## Edge cases

- The field's value matches no option, for example a deleted project: the field shows no option label and the list marks no option.
- An option list with one option: it opens and closes as any other list.
- The window is too short for the list: the list fits in the window and scrolls.

## Out of scope

- Search in the option list, a choice of many options, and option groups.
- Choice fields of other apps of this repository.

## Deviations

None.
