# 0040 design

The fixed design of the Organization view (plan D16). It uses only the existing tokens of `styles/tokens.css` (through the utilities of `styles/app.css`), the type size `text-ui`, and the current tree row (`modules/hierarchy/components/tree-row.svelte`) and Agents view (`modules/panel/views/panel-view.svelte`) as the base. It adds no colour token. Every mark that carries meaning is also text or a shape, never colour alone.

## Middle region

### Header

- One bar of height `h-10`, `border-b border-hair px-3`, as the Agents view header today.
- Left: the heading "Organization" (`h1`, `data-view-heading`, `tabindex="-1"`), the class of the other view headings.
- Right, in this order, each `Button size="compact"`: New project (`variant="secondary"`), Resume interrupted with its count (shown only while 0013/FR-001 offers it), From template (`variant="secondary"`), Create CEO (`variant="secondary"`, shown only while no CEO exists), New team (`variant="secondary"`), New agent (primary). The bar wraps (`flex-wrap`) and never scrolls sideways.

### Controls row

- Under the header, `flex flex-wrap items-end gap-3 p-3`: the project switcher, the search (the search of the Agents view, the label "Search by name"), and the status filter.
- **Status filter:** a `role="group"` with the label "Status filter" and three toggle buttons, All, Running, and Needs you. Each button text is the choice and its count, for example "Running 9". The pressed button has `aria-pressed="true"`, the `bg-s2` fill, and a 2 px bar on its bottom edge (`shadow-[inset_0_-2px_0_var(--acc)]`, the `pressed` prop of `Button`); the fill is not the only sign, as the bar is a shape and the pressed state is in the name for assistive technology. The group uses `Button size="compact" variant="secondary"` and sits on one line at widths of 360 px and up.
- The sweep status and the office notice show under the controls row, as the Agents view shows them today.

### Tree

- One `role="tree"` with the label "Organization", one tab stop (roving `tabindex`), `flex flex-col`, inside the middle region scroll.
- **Level indent:** one guide per level above the row, as in the current tree row: a `ml-2 w-2 border-l border-hair` span, `aria-hidden`. The rows never narrow with depth; the guides take the width.
- **Expand sign:** a `w-3 text-mut` span with "▾" (expanded) or "▸" (collapsed), `aria-hidden`; `aria-expanded` carries the state.

### Row anatomy

Every row: `min-h-7`, `rounded-md`, `pr-2`, `text-ui text-fg`, `hover:bg-s2`. The first line is one flex line that truncates its texts and never wraps the counts or marks under the name.

| Row kind | First line, left to right | Second line |
|---|---|---|
| CEO | guides, expand sign, character, status glyph, name (`font-mono font-medium`), "CEO" (`text-mut`), status text, notes, hold mark, Needs you mark, menu sign | task line and its age, then the last output line |
| Project | guides, expand sign, folder icon (`aria-hidden`, `text-mut`), name (`font-medium`), counts (`text-mut`), menu sign | none |
| No project, No team group | guides, expand sign, name in `text-mut` (no icon), count of agents (`text-mut`) | none |
| Team | guides, expand sign, team icon (`aria-hidden`, `text-mut`), name (`font-medium`), counts (`text-mut`), menu sign | none |
| Lead, member, agent without a role | guides, expand sign (only with temps below), character, status glyph, name (`font-mono font-medium`), "lead" for a lead (`text-mut`), own project when it differs from the place (`text-mut`, "project: docs"), status text, notes, hold mark, Needs you mark, menu sign | as the CEO row |
| Temp | as an agent row, with "temp" (`text-mut`) after the name | as the CEO row |

- **Status:** the status glyph (`statusGlyphPath`, tone from `statusToneClass`) and the status text of `listStatusText`. The glyph is `aria-hidden`; the text is always shown.
- **Notes:** `asks permission` and `compacting` as `text-mut` text after the status (0024/FR-020).
- **Hold mark:** "On hold" (`font-medium`) while the agent is on hold; "held by <name>" (`text-mut`) while an ancestor's hold covers it.
- **Needs you mark:** the text "needs you" in `text-bad` with `font-medium`. It is a word, not a dot, so it does not depend on colour.
- **Counts:** "6 agents, 4 running, 1 needs you"; a zero part is left out except the agents count ("2 agents"). `text-mut`, `whitespace-nowrap`.
- **Second line:** `text-mut`, `truncate`, indented to start under the name (the guides of the row, then `pl-8` for the expand sign, character, and glyph). The task line and its age come first ("task: fix the cart (5 min)"), then the last output line after `ml-2`; with no task text, the last output line alone. With neither, no second line shows.
- **Menu sign:** the last item of the first line, `ml-auto`, a "⋯" in `text-mut`, `aria-hidden="true"`, `tabindex="-1"`, shown on `hover` and on the focused or selected row (`opacity-0 group-hover:opacity-100`, and full opacity on the focused and selected row). It is for the pointer only and is not a control inside the tree item (FR-007).

### Focus and selected marks

- **Focus:** the focused row has `outline-2 outline-foc outline-offset-[-2px]`, the focus ring of the app. The outline is a shape around the row.
- **Selected:** the selected row has `bg-s2`, a 2 px bar on its left edge (`shadow-[inset_2px_0_0_var(--acc)]`), and `aria-selected="true"`. The bar is a shape, so the mark is not colour alone (FR-003). A row that is focused and selected shows both.

### Row action menu

- The menu of D13 (one `dropdown-menu` from the menu sign, Shift+F10, the Menu key, and a secondary click, which opens it at the pointer), restyled to `bg-card`, `border border-line`, `rounded-md`, `text-ui`, items `min-h-7 px-2`, the active item `bg-s2`.
- Groups, divided by a `border-hair` separator: open and run actions (Open, Start or Wake, Stop or End temp); place actions (Rename, Move to, Make lead, Change lead); add actions (New team, New agent, New member, From template); remove actions (Delete, which becomes Archive when 0044 ships, Delete team, Delete project) last, in `text-bad`, with the word as the only sign needed.
- Escape closes the menu and returns focus to the row.

## Detail region

Shown in the agent region while a project or a team is the selected item. It follows `layout.md` "Team selected".

- Heading (`h2`, `tabindex="-1"`): "Team web" or "Project shop".
- A two-column list (`grid grid-cols-[auto_1fr_auto] gap-x-3 gap-y-2 p-3`): the label (`text-mut`), the value, and the action as a `Button size="compact" variant="secondary"`.
  - Team: Name with Rename, Project with Move to, Lead with its status glyph and text and Change lead, Agents with the counts.
  - Project: Name with Rename, Folder as read-only text (`font-mono`, `truncate`, the full path in `title`), Agents with the counts, Teams as a list of team names.
- Under the list, `flex flex-wrap gap-2 p-3`: New member or New team and New agent, then From template, all `variant="secondary"`, and the delete action last as `variant="outline-danger"`.

## States

One entry per row of the spec's Visible states table.

| State | Design |
|---|---|
| Loading, server not reachable, not authorized | The states of 0001, before the regions, as today. No change. |
| Loading the tree, or the load failed | Under the controls row: `<p role="status" class="text-mut">Loading the office.</p>`; on failure, `FailureMessage` with "The office did not load." and the reason, then Try again (`variant="secondary"`). The same markup as the Agents view. |
| Empty office | A `section` with the heading "The office is empty", the `text-mut` text of the Agents view, and the buttons Create the first agent (primary), New project, and Create CEO (`variant="secondary"`). The tree does not show. |
| Empty project | The project row with its counts ("0 agents") and no rows below it, no expand sign. Its detail shows the counts and the New team and New agent buttons. |
| Tree with rows | The rows of "Row anatomy". |
| Filter or search with no match | Under the controls row, in place of the tree: `<p class="text-mut">No agent matches the search or the filter.</p>` and one `Button size="compact" variant="secondary"` "Show all agents" that clears the search and sets the filter to All. |
| Agent selected | The agent region of 0031, no change. The agent row has the selected mark. |
| Project or team selected | The detail region above. The project or team row has the selected mark. |
| Rename field open, or refused | In the row: the name text becomes an `input` with the class of `shared/ui/field-class.ts` at the row's height (`h-6`, `font-mono` for an agent, `text-ui`) with the label "New name for <name>", the rest of the first line stays. In the detail region: the value becomes the same input with Save and Cancel. A refusal shows under the field as `text-bad` text with the reason, linked with `aria-describedby` and announced; a newer name from another window shows there as "Now named <name>". |
| Move choice open, done, or refused | A dialog (the app `Dialog`) with the heading "Move <name> to", a `role="listbox"` of targets, each as "Team api, parent api-lead" or "No team, no parent", and Move and Cancel. Done: the dialog closes, focus goes to the moved row, and the live region says the result, with the hold: "web-2 moved to Team api. It keeps a hold of its own." or "... It is now held by api-lead.". Refused: the dialog stays, the reason shows above the list in `text-bad`, and the list shows the current targets. |
| Lead choice open, empty, or refused | A dialog with the heading "New lead for Team web", a `role="listbox"` of members and agents without a role, each with its status text, and a `role="radiogroup"` "The old lead" with "Stays in the team as a member" (default) and "Leaves the team". Empty: the list is replaced by `text-mut` text "No agent can take the lead: the team has no member and the project has no agent without a role." and only Close shows. Done and refused as the move choice, with the holds that the result names. |
| Confirm questions | The `ConfirmDialog` of today, with the question text of FR-007 (the number of agents that lose their team, or the agents that a stop or archive affects). When the agents changed, the dialog text changes to the new question and the confirm button waits for a new press. |
| Office notice and sweep status | `SweepStatus` and the office notice `FailureMessage` under the controls row, as the Agents view shows them today. |

## Narrow layout

At the one-region width of 0033 (below 960 CSS px), `layout.md` "One-region layout" applies:

- The middle region shows the header (the heading and a `⋯` "More actions" button that holds the add actions), the controls row (the project switcher, search, and filter wrap to two lines when they must), and the tree.
- The second line of a row truncates to one line; the counts stay on the first line and the name truncates first.
- Enter or a click on an agent row shows the agent region with Back. Space or a click on a project or team row shows the detail region with Back, and focus moves to its heading. Back returns focus to the row.
- No sideways scrolling at 360 CSS px and at 200% zoom (0033/SC-004).
