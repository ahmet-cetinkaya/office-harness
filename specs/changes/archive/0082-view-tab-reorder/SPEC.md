---
status: shipped
shape: full
capability: view-tabs
supersedes:
approved_by:
approved_at:
---

# 0082: Reorder the view tabs by drag

## Intent

The view tabs above the middle region always keep the order of the navigation region, so a person who works with a few views open cannot put the ones they use most side by side. This change lets the person press and hold a tab and drag it to a new place in the strip, as in a browser or an editor. A short click still shows the tab, Escape cancels a drag, and the keyboard can move a tab too. The order of the view tabs is kept across restarts, like the other state of the window that the app stores.

## Context

- The window has one strip of view tabs above the middle region ("Open views", 0031/FR-003): one tab per open middle view, then the file tabs of 0039 in the order they opened (0039/FR-003). Every tab except Office has a close control; a middle click closes a tab (0077). Left, Right, Home, and End move focus between the tabs (0033/FR-003).
- The window has two other tab strips. The agent tabs (Terminal, Details, Settings, Files) are a fixed set in a fixed order (0031). The file browser of the Files agent tab has its own tabs (0039). Neither has tabs that the person opens or closes, so this change does not touch them.
- Today the view tabs always follow the navigation order, and 0031/A3 says the person cannot reorder them. This change replaces that assumption.
- The app stores one "last view" per desktop app (0003 A4, 0031 Key entities): the project choice, the selected agent, the agent tab, the last of Office and Organization, and the scene check. The open view tabs are not kept (0031/A4): a new start shows the Office tab and, when the last view was Organization, its tab. File tabs are never kept (0039/FR-004).
- The requirements describe behavior only. The plan decides how to build them.

## Terms

| Term | Meaning |
| --- | --- |
| View tab, file tab, middle view, navigation region, last view | As defined in 0031 and 0039. |
| Tab group | The view tabs form one group and the file tabs form another. A tab moves only inside its own group, and the file tabs stay after the view tabs. |
| Hold | A press of the primary pointer button on a tab that lasts 300 ms or more while the pointer stays within 6 px of where the press started. |
| Drag | The state that starts when a hold completes and ends on release, Escape, or a cancel. |
| Slot | A place between two tabs of the same group, or before the first or after the last tab of the group, where a dragged tab can land. |
| Drop indicator | The mark that shows, during a drag, the slot where the tab lands on release. |
| Tab order | The order of the view tabs that the person set. Before any move it is the navigation order. |

## User stories

### US1: The person drags a tab to a new place (Priority: P1)

Why this priority: it is the behavior the owner asked for, and it is useful alone without persistence or the keyboard.

Independent test: open four views, press and hold one tab, drag it over another slot, release, and read the new order of the strip.

- **S1** Given the tabs Office, Organization, Tasks, Settings, When the person holds Settings and drags it to the slot between Office and Organization and releases, Then the tabs read Office, Settings, Organization, Tasks.
- **S2** Given a drag is running, When the pointer is over a slot that changes the order, Then a drop indicator shows at that slot and nowhere else.
- **S3** Given a drag is running, When the person presses Escape, Then the drag ends, the drop indicator goes, and the order and the shown tab are as before the press.
- **S4** Given the tab Tasks is not shown, When the person presses and releases it in less than 300 ms, Then Tasks shows and the order is unchanged.
- **S5** Given two file tabs are open, When the person drags the second file tab before the first, Then the file tabs swap and stay after the view tabs.

### US2: The order survives a restart (Priority: P2)

Why this priority: the owner decided that the order is kept like the other stored window state; without it the person sets the order again after each start.

Independent test: move a tab, close and start the app, open the same views again, and read the order.

- **S1** Given the person moved Settings before Tasks and closed the app, When the app starts and the person opens Tasks and Settings, Then Settings shows before Tasks.
- **S2** Given a stored last view from an earlier version, which has no tab order, When the app starts, Then the view tabs follow the navigation order.

### US3: The keyboard moves a tab (Priority: P2)

Why this priority: a person who does not use a pointer must be able to do the same thing (accessibility).

Independent test: focus a view tab, press the move keys, and read the order, the focus, and the announcement.

- **S1** Given focus is on the Tasks tab, second of three view tabs, When the person presses Ctrl+Shift+Right, Then Tasks becomes the third tab, focus stays on it, and assistive technology hears "Tasks moved to position 3 of 3".
- **S2** Given focus is on the last tab of its group, When the person presses Ctrl+Shift+Right, Then nothing moves and nothing is announced.

## Requirements

### ADDED

- **FR-001** (US1): WHEN the person holds a view tab or a file tab, THE SYSTEM SHALL start a drag of that tab and show the tab as picked up. A press on a close control, a press of another button, or a press that moves more than 6 px before 300 ms SHALL start no drag.
- **FR-002** (US1): WHILE a drag runs, THE SYSTEM SHALL show one drop indicator at the slot of the tab's group nearest to the pointer, and SHALL show none while the pointer is outside the strip or over a slot that leaves the order unchanged.
- **FR-003** (US1): WHEN the person releases the pointer during a drag while a drop indicator shows, THE SYSTEM SHALL move the tab to that slot, and SHALL keep the shown tab and the open tabs the same.
- **FR-004** (US1): IF the person presses Escape during a drag, releases the pointer outside the strip during a drag, or the window loses focus during a drag, THEN THE SYSTEM SHALL end the drag with the order unchanged and SHALL show no other tab.
- **FR-005** (US1): WHEN the person presses and releases a tab before the hold completes, or releases a held tab inside the strip while no drop indicator shows, THE SYSTEM SHALL show that tab, as a click does today, with the order unchanged.
- **FR-006** (US3): WHEN focus is on a view tab or a file tab and the person presses Ctrl+Shift+Left or Ctrl+Shift+Right (Cmd+Shift on macOS), THE SYSTEM SHALL move the tab one slot left or right inside its group, keep focus on it, and announce "<tab name> moved to position <n> of <count>"; at the end of its group the tab does not move and nothing is announced.
- **FR-007** (US2): THE SYSTEM SHALL keep the tab order of the view tabs in the last view, and WHEN a middle view gets its view tab, THE SYSTEM SHALL place the tab by the tab order. A stored tab order that is missing or that the app cannot read SHALL mean the navigation order; an unknown view in it SHALL be ignored, and a view that it does not name SHALL go after the named ones in navigation order.
- **FR-008** (US1): THE SYSTEM SHALL keep the order of the file tabs for as long as the window keeps the file tabs, and SHALL store nothing about file tabs (0039/FR-004).

### MODIFIED

- **0031/FR-003** (US2): WHEN the user shows a middle view, THE SYSTEM SHALL show a view tab for it above the middle region, keep the view tabs in the tab order (0082/FR-007), which is the order of the navigation region until the user moves a tab, give every view tab except Office a close control, show above the middle view its name, the project switcher of 0003/FR-005 for the Office, Agents, and Tasks views (the board filter of 0029), and the search for an agent by name for the Office and Agents views; and WHEN the user closes the view tab of the middle view that shows, THE SYSTEM SHALL show the Office view.

### PRESERVED

- **PB-1** Left, Right, Home, and End without a modifier still move focus between the tabs, and each close control keeps its own place in the focus order (0033/FR-003).
- **PB-2** A middle click on a tab still closes it as its close control does, and the Office tab still ignores it and has no close control (0077/FR-001, FR-002; 0031/FR-003).
- **PB-3** The open view tabs are still not kept: a new start shows the Office tab and, when the last view was Organization, its tab (0031/A4). No file tab opens at start (0039/FR-004).
- **PB-4** The navigation region keeps its fixed order; moving a tab does not move a navigation row.
- **PB-5** The agent tabs and the file browser tabs keep their fixed order and their behavior.

## User experience

Flow: the person presses a tab and keeps the button down. After 300 ms the tab shows as picked up and the pointer shows a grabbing cursor. As the pointer moves along the strip, a thin vertical bar in the accent color shows in the gap where the tab will land. On release the tab moves there. Escape, or a release away from the strip, puts everything back.

States:

| State | What shows | Covered by |
| --- | --- | --- |
| Idle | The strip as today. | PB-1, PB-2 |
| Pressed, hold not complete | Nothing new; the tab looks pressed as any button. | FR-001, FR-005 |
| Dragging, no target | The tab shows as picked up; no drop indicator. | FR-001, FR-002 |
| Dragging, target | The tab shows as picked up; one drop indicator. | FR-002 |
| Dropped | The new order; the indicator and the picked-up look are gone. | FR-003 |
| Cancelled | The old order; the indicator and the picked-up look are gone. | FR-004 |

There is no loading, empty, error, or unauthorized state: the strip always has the Office tab, and a move is local to the window.

Design: no fixed design exists. The picked-up look and the indicator use the existing tokens of the app (the accent and the muted text); no new visual style.

Accessibility:

- The keyboard move of FR-006 gives the same result as a drag, and the announcement uses the window's existing live region.
- The picked-up look does not rely on color alone (the tab gets a dashed outline), keeps the text contrast of the tab, and the drop indicator is at least 2 px wide with 3:1 contrast against the strip.
- A drag adds no tab stop and moves no keyboard focus.

## Key entities

| Entity | Represents | Key attributes | Identity and relations |
| --- | --- | --- | --- |
| Last view (modified, extends 0031) | Where the user left the app. | As 0031, plus the tab order: the middle views in the order the person set. | One per desktop app on the machine, as in 0003 A4. The open view tabs are still not kept. An older app that reads it ignores the tab order and leaves it out at its next store. |

## Success criteria

- **SC-001** A test drags a view tab to another slot by press and hold, and the strip shows the expected order in 4 of 4 drags (to the start, to the end, one slot left, one slot right). A drag of a file tab reorders the file tabs, and no drag puts a file tab before a view tab.
- **SC-002** A test moves a tab, starts the window again from the last view it stored, opens the same views again, and finds the moved order.
- **SC-003** A test presses Escape during a drag and finds the order, the shown tab, and the focus unchanged, and no drop indicator; the same holds for a release outside the strip.
- **SC-004** A test clicks a tab (press and release under 300 ms) and finds the tab shown and the order unchanged, in 3 of 3 clicks.
- **SC-005** A test moves a focused tab with Ctrl+Shift+Left and Ctrl+Shift+Right, finds the order, the focus on the moved tab, and one announcement per move; at the end of a group it finds no move and no announcement.
- **SC-006** Unit tests of the order rule move each tab of a group of 1 to 10 tabs to each slot and find the tab at that slot with the other tabs in their old relative order; a tab order with unknown, repeated, or missing views gives the result FR-007 states.
- **SC-007** An accessibility scan of the window during a drag finds no new violation.

## Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| Only one tab in the group. | Boundary | A hold starts a drag, but no slot changes the order, so no indicator shows; the release shows the tab (FR-005). |
| The strip scrolls because many tabs are open. | Boundary | The drag reaches the slots that show; the keyboard move reaches every slot. |
| The dragged tab closes during the drag (for example, its agent is gone). | Failure | The drag ends with no move; the other tabs keep their order. |
| A tab opens during the drag. | Concurrent | The drag goes on; the new tab takes its place by the tab order. |
| The person presses the middle button or the right button during a drag. | Invalid | It is ignored; the drag goes on until release or Escape. |
| The person drags a view tab over the file tabs, or a file tab over the view tabs. | Invalid | The indicator shows at the nearest slot of the tab's own group (FR-002), so a view tab lands after the last view tab and a file tab before the first file tab. |
| A stored tab order is not a list, names a view twice, or names an unknown view. | Invalid | As FR-007: unknown names are ignored, the first of a repeated name counts, a value that is not a list means navigation order. |
| Two windows are open. | Concurrent | Each window reorders its own strip; the last view stores the tab order of the window that wrote last (0003 A4). |
| The person has bound Ctrl+Shift+Left or Right to an app shortcut (0036). | Concurrent | The app shortcut runs, as every app shortcut does anywhere in the window, and the tab does not move. |
| The reduce motion setting is on. | Boundary | Nothing changes: the move shows no animation in any case. |

## Assumptions

- **A1** A hold is 300 ms and 6 px, the usual values for a long press on desktop; a drag needs the hold, so a quick press and move never reorders by mistake.
- **A2** The Office tab can move like any other view tab; it only has no close control.
- **A3** A held tab that is released inside the strip without a target shows the tab (FR-005), so a slow click still works; a release outside the strip is a cancel (FR-004).
- **A4** Ctrl+Shift+Left and Right move the focused tab. The keys apply only while a tab has focus, so they take nothing from a terminal or a text field. They are not an app shortcut of 0036 and do not show in its table.
- **A5** The drag does not scroll the strip by itself at its edges; the scroll buttons and the keyboard move cover tabs out of sight.
- **A6** The tab order is stored for the view tabs only; file tabs are never stored (0039/FR-004).
- **A7** This change modifies 0031/A3: the navigation rows keep their order, and the person can reorder the view tabs. The final text of 0031/A3 is in the agent panel spec.

## Out of scope

- Reordering the navigation rows, the agent tabs, or the file browser tabs.
- Moving a tab between windows or out of the window.
- Moving a file tab among the view tabs, or a view tab among the file tabs.
- Scrolling the strip by itself while a drag is at its edge.
- Keeping the open view tabs or the file tabs across a restart.
- Touch screens: the press and hold works with any pointer, but no touch-specific behavior is specified.

## Clarifications

### Session 2026-12-18

- Q: Which tab control does the owner mean? → A: The view tab strip above the middle region; the agent tabs and the file browser tabs are fixed sets and stay as they are.
- Q: How is the order kept across restarts when the open view tabs are not kept? → A: The tab order is stored in the last view; a view placed later takes its place by that order.

## Deviations

- 2026-12-18: the spec named `window-accessibility` as its capability, but that living spec would pass the 400-line and 30-requirement limits of the spec contract. The change ships to a new capability, [View tabs](../../../living/view-tabs/SPEC.md). No requirement changed. Decided by the implementer under the size rule; the review gate can move it.
