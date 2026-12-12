# 0044 design

The fixed design of the Archived group, the archived agent, and the three questions of the archive (plan T10). It extends the design of the Organization view ([0040 design](../archive/0040-organization-screen/design.md)) and uses only what that design uses: the tokens of `styles/tokens.css` through the utilities of `styles/app.css`, the type size `text-ui`, the tree row, the row action menu, and the dialogs of today. It adds no colour token. Every mark that carries meaning is also text or a shape, never colour alone. "Archived" is a word on every row and every name that the person hears.

## Tree

### Archived group row

The Archived group is the last item at level 1 of the Organization tree, after the No project group (0040/FR-001 as 0044 modifies it). It shows only while it holds rows (FR-005).

| Part | Design |
|---|---|
| Row | The anatomy of the No project and No team group rows of 0040: `min-h-7 rounded-md pr-2 text-ui text-fg hover:bg-s2`, one flex line, no second line, no menu sign. |
| First line | Expand sign ("▸" collapsed, "▾" expanded, `w-3 text-mut`, `aria-hidden`), the name "Archived" in `text-mut` (no icon, no `font-medium`), the number of archived agents of the project choice in `text-mut` as text, for example "3 agents" (`whitespace-nowrap`). The number is text, never a badge. |
| State | Collapsed in a new window. It opens on Enter, Space, or a click, and while a search shows a match inside it. The person's own choice wins until the search text changes. |
| Tree item | `role="treeitem"`, `aria-level="1"`, `aria-expanded`, the accessible name "Archived, 3 agents". It has no menu, and Shift+F10 does nothing on it. |

### Archived agent row

A row under the Archived group, at level 2. Rows sort by name, ignoring case.

| Part | Design |
|---|---|
| First line | Guides, character, status glyph of status "stopped" in the muted tone, name (`font-mono font-medium`), "lead" or "CEO" in `text-mut` where the last role was one, the status text "archived" (the word replaces "stopped"; the glyph is `aria-hidden`), menu sign. |
| Place text | After the status text, in `text-mut`, truncating before the name does: the last place and own project, for example "was in Team web, project: shop" or "was in No team". The word "was" shows that it is not a current place. |
| Archive date | `text-mut`, `whitespace-nowrap`, "archived 12 Dec 2026", in the date form that the action record shows. |
| Second line | The last output line alone, `text-mut`, `truncate`, indented as in 0040. No task line, no age, no hold mark, no Needs you mark, and no "asks permission" or "compacting" note. An archived agent has none of them. |
| Tree item | `aria-level="2"`, `aria-selected` as for any row. Accessible name: the name, "archived", the last place, the archive date (0040/FR-008 with "archived" as the status). |
| Row action menu | Open, Restore, and Delete permanently, in this order, with a `border-hair` separator before Delete permanently. Delete permanently is `text-bad`. No Start, Wake, Stop, Rename, Move to, Make lead, Change lead, or Archive (FR-005). |
| Delete key | Opens the question of Delete permanently, as the Delete key of 0040 opens the remove question of the row. |

The selected mark, the focus mark, and the hover fill are those of 0040. A project row, a team row, and the status bar do not count archived rows.

### Search and filter

A search text that an archived name holds shows the group expanded and the matching rows only. The status filter Running and Needs you hides the group. "No agent matches the search or the filter" of 0040 shows when the group is hidden and nothing else matches.

## Agent region of an archived agent

The region of 0031 with these changes, so that nothing in it offers a start or an input.

### Header

The header of today with the name, the status text "archived" (with the stopped glyph, `aria-hidden`), and the place text of the row. No Start, Wake, Stop, or New task. A line under the name in `text-mut` says "Archived 12 Dec 2026 by the person. Everything is kept. Restore to use it again." (FR-005). The word "Archived" also leads the accessible name of the region.

### Details tab

The sections of today, read only, in this order:

1. **Archive:** a two-column list (`grid grid-cols-[auto_1fr] gap-x-3 gap-y-2`): Archived (time and actor), Last place (text, as the row shows it), Set (the number of agents archived with it, as text).
2. **Action record:** the list of today, with the entries "Archived" and "Restored".
3. **Sessions:** the list of today with the sessions of the agent. No Continue button shows, and a note in `text-mut` says "Sessions of an archived agent cannot be continued. Restore the agent first.".
4. **Actions** (`flex flex-wrap gap-2`): Restore (`Button`, `variant="secondary"`) and Delete permanently (`variant="outline-danger"`) last. No Start, Wake, Stop, Save as template, Rename, or Edit.

The additions, definition, and task fields show as text, without their editors.

### Terminal tab

The terminal of today with the last stored output and `disableStdin: true`. A line above it in `text-mut` says "Archived. The last stored output shows. The terminal takes no input." The terminal has no keyboard trap beyond today's rule: Escape and the tab keys of 0033 leave it.

### Another window archives the agent

WHILE the agent is open, the region turns into this region at once, keeps the open tab, and the live region announces "web-2 was archived." Focus stays where it is, unless it was on a control that is gone (Stop, Start, Wake); then it goes to the region heading.

## Questions

All questions use the dialogs of today. The first focus is on the safe answer (Cancel), as the `ConfirmDialog` does, so a stray Enter does not confirm. Each dialog has a title, a body, a confirm button, and Cancel. Escape cancels.

### Archive question

- Title: "Archive web-lead?" (the name of the agent).
- Body, in separate paragraphs (`text-mut`), each only where it applies:
  1. "web-lead and 4 agents below it go to the archive, 5 agents in all." (with no agent below: "web-lead goes to the archive.")
  2. "2 temps below them end: tmp-a, tmp-b." Each name shows. A temp is ended, not archived.
  3. "The team web goes to the archive with its lead." (a lead).
  4. "The archived agents stop. They keep their sessions, files, memory, record, and secret grants. You can restore them." No worktree question.
  5. For the CEO: the total names every lead, member, and team below it, and "Agents without a role stay active."
- Buttons: Archive (`variant="primary"`, not the danger tone, because the action can be undone) and Cancel.
- While the request runs, the Archive button is `disabled` with the text "Archiving" and the dialog stays open.
- Announcement on success: "web-lead and 4 agents were archived." (the live region of the window).

### Archive refused

| Case | Design |
|---|---|
| A stop failed | The dialog stays open. Above the buttons, `<p role="alert" class="text-bad">` says "web-lead was not archived because web-2 did not stop. Nothing changed." Each agent whose stop failed shows by name. Archive stays and sends the request again. |
| The set changed | The body is replaced by the question of the current agents, `role="status"` announces "The agents changed. The question shows the current ones.", and the Archive button waits for a new press. |
| A temp, or an agent that is gone | The dialog closes. The office notice (`FailureMessage`) shows the reason, in the place where the Agents view shows it. |

### Restore question

- Title: "Restore web-lead?".
- Body, each part only where it applies:
  1. "web-lead and 4 agents of its archive come back, 5 agents in all. They come back stopped."
  2. "The team web comes back with its lead."
  3. A list of the agents that do not come back to their last place, each as "web-2: no team, because its lead is not active." The reason texts are the three of the contract (`lead_not_active`, `team_gone`, `role_taken`).
  4. "Schedules that the archive switched off stay off. Holds stay on."
- Buttons: Restore (`variant="primary"`) and Cancel.
- Result: the dialog closes, and the live region says "web-lead and 4 agents were restored." followed by one sentence per agent that came back without its last place, for example "web-2 is now an agent without a role in No team, because its lead is not active." The same sentences show as a list in the office notice until the person closes it.
- Refused: with an active CEO, the dialog stays and shows `<p role="alert" class="text-bad">` "The office already has a CEO." Nothing changes. A changed set shows as for the archive question.

### Permanent delete questions

- The question is the `SubtreeActionDialog` of today, kind `delete`, for an archived agent: title "Delete web-lead permanently?", the count of the agents of its archive set below it, the names, and the text "This removes the agents, their sessions, office additions, and secret grants. This cannot be undone. The action record keeps the entries." An archived team shows as "The team web is removed with its lead."
- The worktree question is the dialog of today (0010/FR-005), with the added sentence "This cannot be undone." in its body.
- The confirm button is "Delete permanently" in the danger tone (`variant="danger"`). Cancel has the first focus.
- Announcement on success: "web-lead and 4 agents were deleted." Focus moves as the next section says.

## Focus and announcements

- After an archive or a permanent delete takes the focused row out of its list, focus goes to the row that `nextFocusKey` gives (0040/FR-008): the next row, else the previous, else the parent row. When the Archived group gets its first row, the group stays collapsed and focus stays on the nearest active row.
- After a restore, focus goes to the restored agent's row when it is visible, else to the Archived group row.
- Each result is one sentence in the live region of the window. Refusals are `role="alert"` inside the dialog. No result depends on colour: "archived" is text, the group number is text, and the danger tone only adds to the word "Delete permanently".

## Other views

- **Board:** a card whose assignee is archived keeps the link and shows the name with the text "(archived)": "Assigned to: web-2 (archived)" for assistive technology, and "web-2 (archived)" in the short line. The assignee choice of the card form lists active agents only.
- **Action record:** the kinds "archive" and "restore" read "Archived" and "Restored", with the detail text of the contract under the label "Detail".
- **Every other view:** the Office view, the Agents view, the Needs you view, the status bar, the agent shortcuts, and the switcher never show an archived agent (FR-002).

## States

One entry per row of the spec's Visible states table.

| State | Design |
|---|---|
| Archive question | The dialog of "Archive question": the agent, the count below it, the total, the temps that end, the team that goes with a lead, and that the archived agents can be restored. |
| Archive refused | The dialog stays for a failed stop and for a changed set, with the texts of "Archive refused". A temp or a missing agent closes the dialog and shows the office notice. |
| No archived agent | The Archived group does not show. The tree, the counts, and the filter are those of 0040. No empty group, no placeholder text. |
| Archived group | The group row of "Archived group row": last at level 1, collapsed, the number as text, expanded by the person or by a search match, hidden under the filters Running and Needs you. |
| Archived agent open | The region of "Agent region of an archived agent": Details and Terminal tabs, read only, with Restore and Delete permanently (the latter in the danger tone). |
| Restore question and result | The dialog of "Restore question", with the agents and the team that come back and one line for each agent that comes back without its last place; the result as a live region sentence and the office notice. |
| Restore refused | `role="alert"` text in the dialog with the reason, for example that the office has a CEO. Nothing changes. |
| Permanent delete questions | The `SubtreeActionDialog` and the worktree dialog of "Permanent delete questions", with the text "This cannot be undone." and the danger confirm button. |
| Loading, server not reachable, not authorized | The states of 0001 and the loading and failure text of the 0040 design, unchanged. A request that was sent before shows its failure as the office notice, and nothing changes. |

## Narrow layout

At the one-region width of 0033 (below 960 CSS px) the 0040 rules apply to the new rows:

- The Archived group row keeps its name and number on one line.
- An archived agent row shows the name, "archived", and the date on the first line, the place text moves to the second line before the last output line, and both truncate to one line. The name truncates last.
- The archived agent region shows with Back, as any agent region. The Details actions wrap under the list, Restore first.
- The dialogs use the width rules of the dialog footer (0045). No sideways scrolling at 360 CSS px and at 200% zoom (0033/SC-004).
