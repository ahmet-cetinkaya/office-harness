---
status: completed
spec: specs/changes/archive/0075-office-agent-menu/SPEC.md
commits: per-task
approved_by: owner (independent code review PASS at 0c5b5d2)
approved_at: 2026-12-18
---

# Plan: Agent and floor menus in the Office view (0075)

## Summary

A secondary click on a desk, its mascot, or its plate opens the agent menu of the Organization row. A secondary click on a floor opens a floor menu with the add actions. The Menu key and Shift+F10 open the same menus from the keyboard. The web view's own menu never shows in the Office view. The New agent button leaves the floors of the scene; the buttons of the Preparing and Unavailable states stay.

**Shape of the work:** 7 tasks (T0 to T6), one pull request, one signed commit per task, each commit green on its own. The first task moves the action runtime of the Organization view into one component that both views mount, so the Office view does not copy 400 lines of dialogs and rules. **Main risk:** the e2e tests and the layout baseline that count the floor's New agent button (6 files), which T3 migrates in the commit that removes the button. **Blockers:** the spec is still `draft` (gate on its pull request) and needs the two amendments of the section "Spec amendments" below.

## Goal

FR-001 to FR-007, the MODIFIED entries, PB-1 to PB-5, and SC-001 to SC-008 of the spec hold on the delivered state.

## Start gate

The spec is `approved` and merged (it is in the pull request of the branch `spec/office-ceo-menu-mascots`). `/ac:implement` does not start before that.

## Context (paths found)

All frontend paths are under `src/apps/desktop/`.

- **The action list and its rules:** `src/modules/organization/models/row-actions.ts` (`rowActions(row)`, ids, groups, `agentActionIds`; the Organization `ActionRow` is `{ kind, agent, place, archive }`). Menu component: `modules/organization/components/row-action-menu.svelte` (anchor at an element or at the pointer; first item takes focus; Escape and outside click close it).
- **The action runtime lives inside** `modules/organization/views/organization-view.svelte` (975 lines): `runAction`, `menu`, `placeRequest` with `PlaceDialogs`, `agentQuestion` with `SubtreeActionDialog` (stop and delete), `archiveQuestion` with `ArchiveDialog` and `RestoreDialog`, Start and Wake, and the inline rename (`RenameField`, `renameTarget`). The inline rename goes `rename-target.ts` to `controller.renameAgent` to `agent-service.ts` `renameAgent` (`agent.update` with `expected_name`, so a rename in another window answers a conflict). The Name field of `definition-editor.svelte` on the Settings tab saves through `updateAgent` (`agent.update` with the changed fields and no `expected_name`): the same wire kind, but not the same fields or refusal path.
- **The Office view:** `shell/building/building-view.svelte` (owns `isCreatingAgent` and `AgentFormDialog`; the Preparing and Unavailable branches have their own New agent button), `shell/building/isometric/isometric-building.svelte` (floor groups `role="group"`, desks as `Desk`, a New agent button per floor that is not the No team floor at lines 408 to 424), `shell/building/desk.svelte` (one `<button>` per desk with `onkeydown`, `onclick`, `onfocus`; the canvas has `pointer-events-none`, so the desk button and the floor group are what a click reaches), `shell/building/desk-focus.ts` (`deskKey`, `tabStopDesk`), `shell/building/building.ts` (`Floor { id, kind: ceo | team | no-team, lead, others, note }`, `Desk.tag` CEO, lead, temp).
- **The button's room in the layout:** `shell/building/isometric/isometric-layout.ts` (`NOTE_BUTTON_HEIGHT_PX`, `NOTE_BUTTON_GAP_PX`, `floorNoteBoxOf`, "New agent button that every floor with a note place has"), its spec, and `isometric/layout-baseline.json` with `layout-baseline.spec.ts`.
- **Window wiring:** `app.svelte` mounts `BuildingView` with `onopen` and `onselect`, and the agent region (`actions.open`, `actions.showTab`, `shell/agent-actions.ts`). The agent tab list includes `settings`.
- **Tests that name the floor's button** (the gate checked the others: they open the Organization view or the agent region first): `e2e/office-building-art.spec.ts:60-71`, `e2e/office-scene.spec.ts:282-295` and the comment at 411, `e2e/office-furniture.spec.ts:581-590`, `e2e/office-furniture-probe.spec.ts:472-492`, `isometric-layout.spec.ts` (826, 1081-1095), and `layout-baseline.json`; `e2e/office-isometric-only.spec.ts:699-717` (the Preparing and Unavailable buttons) stays. Mock office: `e2e/support/mock-core.ts` (another change edits it now; this plan only reads it, and adds no helper there unless a menu test cannot do without one).
- **Gates:** `bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, `bun run e2e` (full suite through the heavy-run lock, one run at a time); `expectNoSeriousViolations` for the accessibility scan (0033/SC-004 method).

## Decisions

- **D1 (one runtime for both views):** T0 moves the add, stop, archive, restore, start, wake, and move dialogs and the `runAction` switch out of `organization-view.svelte` into `modules/organization/components/row-action-host.svelte`. The host mounts the menu and the dialogs, and exports `openMenu(subject, anchor)` and `run(id, subject)`. A subject is a row of the Organization view, a desk, or a floor. The two things that differ per view come in as props: `onopen(agentId, element)` and `onrename(subject)`. FR-002 (same result, same entry, same refusal text) then holds because the code is the same code. The Organization view's behavior and e2e tests do not change in T0.
- **D2 (the desk's action row):** `deskActionRow(desk, floor)` in `shell/building/desk-actions.ts` builds the `ActionRow` that `rowActions` takes: tag CEO gives place `ceo`, lead gives `lead`, temp gives `temp`, any other desk on a team floor gives `member`, a desk on the No team floor gives `none`; `archive` is null (an archived agent has no desk, so no menu: edge case "archived or deleted"). `rowActions` stays the only list; no new action (spec Out of scope).
- **D3 (Rename in the Office view):** Rename of an agent opens a small dialog "Rename agent" that holds the existing `RenameField` and saves through `renameTarget` (the path of the inline rename), so the wire fields (`agent_id`, `name`, `expected_name`), the refusal text, and the record entry are those of the Organization row (FR-002). The Settings tab is not used (the gate found it saves by another path). Focus returns to the desk when the dialog closes (Enter saves, Escape keeps the old name). Move to, Make lead, and Change lead open the same place dialogs of the host. Open runs `onopen` with the desk element. After Archive or End temp, focus goes to the next desk (`deskKey` order, as a deleted desk does today in `building-view.svelte`). FR-004 says the rename field "shows in the detail region"; the plan uses a dialog (FR-004 allows "field or dialog") and asks for the spec wording to follow (Spec amendments).
- **D4 (a menu on a stale agent, FR-006):** the open menu holds the agent id and the host derives the actions from the live office snapshot, so a status change shows the new list within one render (well under 2 seconds). When the agent is no longer in the snapshot, the menu closes and the window's announcer and a status line say "The agent is gone". The action runs through the controller, which refuses a state it does not allow; the host also re-reads the agent's state at the pick and drops an action that the new list does not contain.
- **D5 (floor menu content, FR-003, read literally):** `floorActions(floor, tree, choice)` in `shell/building/floor-actions.ts` returns ids of the shared list:
  - team floor: New member (place: the team), New agent (place: the team's project), From template (place: the team);
  - CEO floor: New team, New agent (place: the project choice, or none); From template and Create CEO only while the office has no CEO;
  - No team floor: New agent and From template for its project, and only New agent when the choice has no project.
  The spec lists New member and also New agent for a team floor, which overlap. The plan follows the text and asks the gate to confirm; dropping New agent from the team floor is a one-line change in `floorActions` and its test.
- **D6 (the place of a floor):** the project of a floor is the team's project on a team floor, and the effective project choice (`effectiveChoice`) on the CEO and No team floors. "Create CEO" is the `new_ceo` request of the Organization header. These rules are a pure function with unit tests, so SC-008 (4 of 4 floors) is checked without a browser.
- **D7 (no default menu, FR-005):** the Office view's root listens for `contextmenu` in the capture phase and calls `preventDefault`, except when the target is a text field (`input`, `textarea`, a content-editable element) or lies inside a non-empty text selection. A desk or a floor opens its menu in its own handler, which also calls `preventDefault` itself (so T2 and T3 meet FR-005 before T4 adds the view-wide listener); the menu and the default menu never both show. The predicate is a pure function with a unit test. It covers the Preparing text, the error, the header, the Floors list, and the space between floors.
- **D8 (keys):** Menu and Shift+F10 on a desk open its menu at the desk, through `deskKey` (a new result `menu`), so the desk's other keys do not change. While the office has no agent, the building is one tab stop (the CEO floor group, `tabindex="0"`, role `group` kept); the same keys there open the floor menu at the floor. With agents, the floors are no tab stops (the desks keep the tab stops of 0051/FR-004).
- **D9 (the floor's button leaves the scene):** T3 deletes the New agent button of the floor and its room in the layout (`NOTE_BUTTON_*` and `floorNoteBoxOf`), so the note box is as high as its text. The layout baseline is regenerated in the same commit, by the script the baseline spec names, and its diff is reviewed: only note boxes and what is placed below them may move. The note keeps its place and text (0064/FR-001, FR-005).
- **D10 (a menu per click):** one menu state in `building-view.svelte`; a new secondary click closes the open menu and opens the new one (edge case "concurrent"); the menu flips at an edge through the existing `DropdownMenu.Content` (the Organization row menu already does), and when it cannot fit it scrolls inside the window (FR-001, edge case "The window is so small").

## Scope

In: the spec's FR-001 to FR-007, the MODIFIED entries (the ship step merges them), PB-1 to PB-5, SC-001 to SC-008. Out: new actions, menus in other views, the terminal's menus (spec Out of scope), the layout of floors, furniture, and mascots.

## Tasks

### T0 One action host for both views (D1)
Create `row-action-host.svelte` and move into it the menu, `PlaceDialogs`, the stop and delete question, the archive and restore questions, Start and Wake, and the `runAction` switch; `organization-view.svelte` mounts it and passes `onopen`, `onrename`. Keep exports in `modules/organization/index.ts`. **Acceptance:** no change in behavior: `bun test src`, `bun run check`, lint, format; the Organization e2e files (`organization.spec.ts`, `organization-criteria.spec.ts`, `organization-inventory.spec.ts`, `organization-questions.spec.ts`, `organization-archived.spec.ts`, `hierarchy.spec.ts`) pass twice; `organization-view.svelte` is at least 300 lines shorter. Commit first; T1 can run in parallel.

### T1 The menu models (D2, D5, D6; SC-001, SC-003, SC-008)
`desk-actions.ts`, `floor-actions.ts`, and the contextmenu predicate of D7 (`menu-guard.ts`), each with a `*.spec.ts`. **Acceptance:** a test builds an Organization tree with `buildOrganization` and shows that for every agent state (running, stopped, asleep, temp, CEO, lead, member, none) `rowActions(deskActionRow(...))` equals `rowActions` of the same agent's row; floors CEO (with and without a CEO), team, No team (with and without a project) return the lists of D5; the guard allows a text field and a selection and nothing else.

### T2 The agent menu on a desk (FR-001, FR-002, FR-004, FR-006; US1, US3; SC-001, SC-002, SC-004, SC-005, SC-006)
In `desk.svelte` add `oncontextmenu` (the desk button holds the plate and the reserved scene-art box where the mascot is drawn, so one handler serves FR-001; the handler calls `preventDefault`) and a `menu` result in `deskKey`; in `building-view.svelte` hold the menu state, mount the host, route Open, Rename (D3, with the `RenameField` dialog), and focus after a pick or a close (FR-004). Add the stale-state rule of D4. **Acceptance:** unit tests for `deskKey` (Menu, Shift+F10); `office-menus.spec.ts` with:
- 10 of 10 secondary clicks open the app's menu with exactly the Organization row's actions of that agent (SC-001), clicking the mascot position, the plate, and a desk whose art box overlaps another desk's (edge case "Two agents' desks overlap"); in each case the menu belongs to the desk that a left click at the same point opens; the page's `contextmenu` event is `defaultPrevented`;
- Start then Stop give the same record entry as the Organization view (SC-002, compared through the mock office's action log), and the stop question shows for an agent with agents below it;
- Rename from the Office menu and from the Organization row send the same `send_request` kind and fields (`agent.update` with `name` and `expected_name`) and show the same refusal text for a taken name (FR-002); a hold refusal text shows the same way;
- Escape returns focus to the desk and a click elsewhere leaves it where the click put it; Open, Rename, Archive, Start put focus where FR-004 says (SC-004, 4 of 4);
- a secondary click on desk B while the menu of desk A is open closes A and opens B (edge case "Concurrent");
- a status change while the menu is open updates it, and an agent that leaves closes it with "The agent is gone" and runs no stale action (SC-006, 5 of 5);
- at 360 by 360 pixels the menu stays reachable (scrolls inside the window);
- `expectNoSeriousViolations` with the agent menu open (SC-005).

### T3 The floor menu, the end of the floor button, and the tests that named it (FR-003, FR-007; US2, US4; SC-003, SC-005, SC-007, SC-008; D9)
Add `oncontextmenu` (with `preventDefault`) to the floor group (also the sticky CEO wrapper) and mount the floor menu in `building-view.svelte`; the host's `new_agent`, `new_member`, `from_template`, `new_team`, and `new_ceo` requests open the forms (the host's dialogs replace the view's own `isCreatingAgent` dialog for the scene; the dialog for the Preparing and Unavailable buttons stays). Remove the floor button and its layout room (D9) and regenerate the layout baseline. The empty office: the CEO floor group is the one tab stop (D8). In the same commit, migrate every test that names the floor button, so that the commit is green: `e2e/office-building-art.spec.ts:60-71` (the empty office adds its first agent through the floor menu), `e2e/office-scene.spec.ts:282-295` and the comment at 411 (the tab order loses the New agent stops), `e2e/office-furniture.spec.ts:581-590` (`tourOf` no longer subtracts the buttons), `e2e/office-furniture-probe.spec.ts:472-492`, `isometric-layout.spec.ts` (826, 1081-1095), and `layout-baseline.json` with its spec. `e2e/office-isometric-only.spec.ts:699-717` (Preparing and Unavailable) stays as it is. **Acceptance:** the changed unit and e2e files pass twice; `office-menus.spec.ts` adds:
- no New agent button in the scene, with or without agents (SC-007);
- 5 of 5 secondary clicks on a team floor give New member, New agent, From template with the team as place, and 5 of 5 on the No team floor give the accepted actions (New agent and From template for its project, only New agent without a project) (SC-003);
- on the empty CEO floor 5 of 5 secondary clicks and 1 of 1 keyboard open (Menu key, Shift+F10) offer New agent, From template, Create CEO, and picking New agent opens the form (5 of 5); with the scene Unavailable or Preparing and no agent, 1 of 1 New agent button shows below the text or the error;
- 4 of 4 floors of an office with a CEO, 2 teams, and No team offer New agent with the right place (SC-008);
- a first agent created while the floor menu is open closes or updates it;
- `expectNoSeriousViolations` with the floor menu open (SC-005).

### T4 No default menu in the Office view (FR-005; SC-001)
Add the capture listener of D7 on the Office view root. **Acceptance:** e2e: a secondary click on the header, the Floors list, the Preparing text, the error, the space between floors, and outside every floor gives 0 default menus (the event's `defaultPrevented` is read in the page) and no app menu; a text field keeps the default menu; the 10 of 10 count of SC-001 still holds.

### T5 Ship and docs
Merge the MODIFIED entries (0051/PB-2, 0051/A3, 0070/PB-5, the Out of scope line, the two empty-office edge cases, 0070 state Empty, 0064 empty office, and the two entries of the Spec amendments below, 0005/FR-008 and 0051/FR-004) into the living specs `office-isometric`, `office-furniture`, and `office-scene`; add the spec's ADDED entries to `office-isometric` (the size limits of the spec contract decide whether a new capability is needed; stop and propose the split if one is). Archive the change directory. Update the user text that names the floor's button (a search of `docs/` for "New agent"). **Acceptance:** the ship checks of the spec contract (links resolve, sizes), public-text scan clean (no names of the office, no card keys, no em or en dash, no arrows).

### T6 Final verification
`/ac:verify` with the criterion table (FR, SC, PB), the gates below, and a hands-on pass in the built app on one real desktop (secondary click on a desk, a floor, the empty floor; keyboard; the three states of the scene) with screenshots.

## Spec amendments

The gate on the spec pull request applies these before approval (the plan assumes them):

- **0005/FR-008 and 0051/FR-004:** add a MODIFIED entry: while the office has no agent, the building is one tab stop that puts focus on the CEO floor (FR-007 of this change); with agents, the tab stop is the selected or first desk as before. Today `office-scene` says "one tab stop on the selected or first desk".
- **FR-004, Rename:** read "Rename opens the rename field in a small dialog" in place of "their field or dialog, which shows in the detail region of 0040/FR-005 for Rename", because the detail region of an agent saves through another path (D3).

## Commit strategy

One signed commit per task, Conventional Commits (`refactor(desktop)` for T0, `feat(desktop)` for T1 to T4, `docs` for T5); every commit passes the unit tests and the e2e files it touches, no attribution lines.

## QA and evidence

Unit tests for every model; the new `office-menus.spec.ts` and every changed e2e file run twice each; the full Playwright suite once through the heavy-run lock (one run at a time); `expectNoSeriousViolations` with each menu open, in the task that adds it; screenshots of the two menus and of the empty office.

## Final verification

`bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, the full Playwright suite, the public-text scan.

## Rollback

Revert the pull request. No data, setting, or server contract changes (the menu calls the actions that exist).

## Traceability

| Entry | Tasks and evidence |
|---|---|
| FR-001, SC-001 | T1, T2, T4 (unit parity test; 10 of 10 e2e) |
| FR-002, SC-002 | T0 (one runtime), T2 (Start and Stop, same entry) |
| FR-003, SC-003, SC-008 | T1 (lists), T3 (5 of 5 team floor and No team floor; 4 of 4 floors) |
| FR-004, SC-004 | T2, T3 (keys, focus after close and pick) |
| FR-005 | T1 (guard), T4 |
| FR-006, SC-006 | T2 (live list, "The agent is gone") |
| FR-007, SC-007 | T3 (no button, one tab stop, form opens, Preparing and Unavailable buttons stay) |
| SC-005 | T2 (agent menu), T3 (floor menu) |
| MODIFIED entries and the two amendments | T5 (merged into the living specs) |
| PB-1, PB-3 | T2, T3 (click, Enter, focus order, plates, Next waiting, Floors list unchanged; the migrated e2e files) |
| PB-2 | T0 (Organization e2e unchanged) |
| PB-4 | T2 (a primary click and Enter start nothing) |
| PB-5 | T3 (Preparing and Unavailable buttons stay) |

## Risks

- T0 moves a large piece of working code; mitigation: it is its own commit, with no behavior change and the Organization e2e files run twice.
- The layout baseline changes with the button's room; mitigation: D9 limits the allowed diff to note boxes and what lies below them, and the baseline spec fails on any other move.
- A secondary click on a desk must reach the desk and not the floor behind it; mitigation: the desk handler stops the event, and the e2e count of SC-001 covers the desks that overlap in the drawing.
- Focus after Rename depends on the Settings tab mounting before focus moves; mitigation: the host awaits the tab and the field with `tick` and the e2e test of SC-004 covers it.
