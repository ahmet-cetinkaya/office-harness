# View tabs

## Intent

The person arranges the view tabs above the middle region of the window: a tab moves by press and hold and drag, or by keys, and the order of the view tabs stays after a restart. This file is the current truth of the part of that capability that has shipped and merged here. Each requirement id has the number of its source change as a prefix, so every id is unique and traceable.

## Sources

Archived change specs merged here:

- [0082-view-tab-reorder](../../changes/archive/0082-view-tab-reorder/SPEC.md)

## How to read this file

- An id such as `0082/FR-004` names the requirement `FR-004` of change 0082.
- A bare id inside a requirement text, such as `FR-001`, names a requirement of the same change as that entry.
- Requirements removed by a later change: none.

Requirements of other capabilities that a change here modified, with their final text there:

| Requirement | Modified by | Final text is under |
|---|---|---|
| 0031/FR-003 | 0082 | [Agent panel](../agent-panel/SPEC.md), Change 0031, Requirements |

Changes of other capabilities that this file names:

- 0003, 0031: [Agent panel](../agent-panel/SPEC.md)
- 0033, 0077: [Window accessibility](../window-accessibility/SPEC.md)
- 0036: [Keyboard shortcuts](../keyboard-shortcuts/SPEC.md)
- 0039: [File browser](../file-browser/SPEC.md)

## Change 0082: Reorder the view tabs by drag

### Intent

The view tabs kept the order of the navigation region, so a person who works with a few views open could not put the ones they use most side by side. The person presses and holds a tab and drags it to a new place in the strip, as in a browser or an editor. A short click still shows the tab, Escape cancels a drag, and the keyboard can move a tab too. The order of the view tabs is kept across restarts.

### Terms

| Term | Meaning |
| --- | --- |
| View tab, file tab, middle view, navigation region, last view | As defined in 0031 and 0039. |
| Tab group | The view tabs form one group and the file tabs form another. A tab moves only inside its own group, and the file tabs stay after the view tabs. |
| Hold | A press of the primary pointer button on a tab that lasts 300 ms or more while the pointer stays within 6 px of where the press started. |
| Drag | The state that starts when a hold completes and ends on release, Escape, or a cancel. |
| Slot | A place between two tabs of the same group, or before the first or after the last tab of the group, where a dragged tab can land. |
| Drop indicator | The mark that shows, during a drag, the slot where the tab lands on release. |
| Tab order | The order of the view tabs that the person set. Before any move it is the navigation order. |

### Requirements

- **0082/FR-001** WHEN the person holds a view tab or a file tab, THE SYSTEM SHALL start a drag of that tab and show the tab as picked up. A press on a close control, a press of another button, or a press that moves more than 6 px before 300 ms SHALL start no drag.
- **0082/FR-002** WHILE a drag runs, THE SYSTEM SHALL show one drop indicator at the slot of the tab's group nearest to the pointer, and SHALL show none while the pointer is outside the strip or over a slot that leaves the order unchanged.
- **0082/FR-003** WHEN the person releases the pointer during a drag while a drop indicator shows, THE SYSTEM SHALL move the tab to that slot, and SHALL keep the shown tab and the open tabs the same.
- **0082/FR-004** IF the person presses Escape during a drag, releases the pointer outside the strip during a drag, or the window loses focus during a drag, THEN THE SYSTEM SHALL end the drag with the order unchanged and SHALL show no other tab.
- **0082/FR-005** WHEN the person presses and releases a tab before the hold completes, or releases a held tab inside the strip while no drop indicator shows, THE SYSTEM SHALL show that tab, as a click does, with the order unchanged.
- **0082/FR-006** WHEN focus is on a view tab or a file tab and the person presses Ctrl+Shift+Left or Ctrl+Shift+Right (Cmd+Shift on macOS), THE SYSTEM SHALL move the tab one slot left or right inside its group, keep focus on it, and announce "<tab name> moved to position <n> of <count>"; at the end of its group the tab does not move and nothing is announced.
- **0082/FR-007** THE SYSTEM SHALL keep the tab order of the view tabs in the last view, and WHEN a middle view gets its view tab, THE SYSTEM SHALL place the tab by the tab order. A stored tab order that is missing or that the app cannot read SHALL mean the navigation order; an unknown view in it SHALL be ignored, and a view that it does not name SHALL go after the named ones in navigation order.
- **0082/FR-008** THE SYSTEM SHALL keep the order of the file tabs for as long as the window keeps the file tabs, and SHALL store nothing about file tabs (0039/FR-004).

### User experience

The person presses a tab and keeps the button down. After 300 ms the tab shows as picked up (a dashed outline in the accent color and a grabbing cursor). As the pointer moves along the strip, a thin vertical bar in the accent color shows in the gap where the tab will land. On release the tab moves there. Escape, or a release away from the strip, puts everything back. The keyboard move gives the same result as a drag and is announced in the window's live region. A drag adds no tab stop and moves no keyboard focus.

### Key entities

| Entity | Represents | Key attributes | Identity and relations |
| --- | --- | --- | --- |
| Last view (extends 0031) | Where the user left the app. | As 0031, plus the tab order (`tab_order`): the middle views in the order the person set. | One per desktop app on the machine, as in 0003 A4. The open view tabs are still not kept. An older app that reads it ignores the tab order and leaves it out at its next store. |

### Success criteria

- **0082/SC-001** A test drags a view tab to another slot by press and hold, and the strip shows the expected order in 4 of 4 drags (to the start, to the end, one slot left, one slot right). A drag of a file tab reorders the file tabs, and no drag puts a file tab before a view tab.
- **0082/SC-002** A test moves a tab, starts the window again from the last view it stored, opens the same views again, and finds the moved order.
- **0082/SC-003** A test presses Escape during a drag and finds the order, the shown tab, and the focus unchanged, and no drop indicator; the same holds for a release outside the strip.
- **0082/SC-004** A test clicks a tab (press and release under 300 ms) and finds the tab shown and the order unchanged, in 3 of 3 clicks.
- **0082/SC-005** A test moves a focused tab with Ctrl+Shift+Left and Ctrl+Shift+Right, finds the order, the focus on the moved tab, and one announcement per move; at the end of a group it finds no move and no announcement.
- **0082/SC-006** Unit tests of the order rule move each tab of a group of 1 to 10 tabs to each slot and find the tab at that slot with the other tabs in their old relative order; a tab order with unknown, repeated, or missing views gives the result FR-007 states.
- **0082/SC-007** An accessibility scan of the window during a drag finds no new violation.

### Edge cases

| Case | Kind | Required behavior |
| --- | --- | --- |
| Only one tab in the group. | Boundary | A hold starts a drag, but no slot changes the order, so no indicator shows; the release shows the tab (FR-005). |
| The strip scrolls because many tabs are open. | Boundary | The drag reaches the slots that show; the keyboard move reaches every slot. |
| The dragged tab closes during the drag. | Failure | The drag ends with no move; the other tabs keep their order. |
| A tab opens during the drag. | Concurrent | The drag goes on; the new tab takes its place by the tab order. |
| The person presses the middle button or the right button during a drag. | Invalid | It is ignored; the drag goes on until release or Escape. |
| The person drags a view tab over the file tabs, or a file tab over the view tabs. | Invalid | The indicator shows at the nearest slot of the tab's own group. |
| A stored tab order is not a list, names a view twice, or names an unknown view. | Invalid | As FR-007. |
| Two windows are open. | Concurrent | Each window reorders its own strip; the last view stores the tab order of the window that wrote last (0003 A4). |
| The person has bound Ctrl+Shift+Left or Right to an app shortcut (0036). | Concurrent | The app shortcut runs, and the tab does not move. |

### Assumptions

- **0082/A1** A hold is 300 ms and 6 px, the usual values for a long press on desktop.
- **0082/A2** The Office tab can move like any other view tab; it only has no close control.
- **0082/A3** A held tab that is released inside the strip without a target shows the tab, so a slow click still works; a release outside the strip is a cancel.
- **0082/A4** Ctrl+Shift+Left and Right apply only while a tab has focus. They are not an app shortcut of 0036.
- **0082/A5** The drag does not scroll the strip by itself at its edges.
- **0082/A6** The tab order is stored for the view tabs only.
- **0082/A7** This change modifies 0031/A3: the navigation rows keep their order, and the person can reorder the view tabs. The final text of 0031/A3 is under [Agent panel](../agent-panel/SPEC.md), Change 0031, Assumptions.

### Out of scope

- Reordering the navigation rows, the agent tabs, or the file browser tabs.
- Moving a tab between windows or out of the window.
- Moving a file tab among the view tabs, or a view tab among the file tabs.
- Scrolling the strip by itself while a drag is at its edge.
- Keeping the open view tabs or the file tabs across a restart.
- Touch-specific behavior.

## History

Each line is a change that was folded into this file, with the date its spec was archived.

- 0082-view-tab-reorder - 2026-12-18 - new capability; modified 0031/FR-003 and 0031/A3
