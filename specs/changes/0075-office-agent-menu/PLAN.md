---
status: draft
spec: specs/changes/0075-office-agent-menu/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Agent and floor menus in the Office view (0075)

## Summary

A secondary click on a desk, its mascot, or its plate opens the agent menu of the Organization row. A secondary click on a floor opens a floor menu with the add actions. The Menu key and Shift+F10 open the same menus from the keyboard. The web view's own menu never shows in the Office view. The New agent button leaves the floors of the scene; the buttons of the Preparing and Unavailable states stay.

**Shape of the work:** 7 tasks, one pull request, one signed commit per task. The first task moves the action runtime of the Organization view into one component that both views mount, so the Office view does not copy 400 lines of dialogs and rules. **Main risk:** the e2e tests and the layout baseline that count the floor's New agent button (about 8 files). **Blockers:** the spec is still `draft` (gate on its pull request); two readings of FR-003 are stated in D5 and D6 for the gate to confirm.

## Goal

FR-001 to FR-007, the MODIFIED entries, PB-1 to PB-5, and SC-001 to SC-008 of the spec hold on the delivered state.

## Start gate

The spec is `approved` and merged (it is in the pull request of the branch `spec/office-ceo-menu-mascots`). `/ac:implement` does not start before that.

## Context (paths found)

All frontend paths are under `src/apps/desktop/`.

- **The action list and its rules:** `src/modules/organization/models/row-actions.ts` (`rowActions(row)`, ids, groups, `agentActionIds`; the Organization `ActionRow` is `{ kind, agent, place, archive }`). Menu component: `modules/organization/components/row-action-menu.svelte` (anchor at an element or at the pointer; first item takes focus; Escape and outside click close it).
- **The action runtime lives inside** `modules/organization/views/organization-view.svelte` (975 lines): `runAction`, `menu`, `placeRequest` with `PlaceDialogs`, `agentQuestion` with `SubtreeActionDialog` (stop and delete), `archiveQuestion` with `ArchiveDialog` and `RestoreDialog`, Start and Wake, and the inline rename (`RenameField`, `renameTarget`). Rename of an agent also exists in the agent region: the Name field of `modules/agent/components/definition-editor.svelte` on the Settings tab.
- **The Office view:** `shell/building/building-view.svelte` (owns `isCreatingAgent` and `AgentFormDialog`; the Preparing and Unavailable branches have their own New agent button), `shell/building/isometric/isometric-building.svelte` (floor groups `role="group"`, desks as `Desk`, a New agent button per floor that is not the No team floor at lines 408 to 424), `shell/building/desk.svelte` (one `<button>` per desk with `onkeydown`, `onclick`, `onfocus`; the canvas has `pointer-events-none`, so the desk button and the floor group are what a click reaches), `shell/building/desk-focus.ts` (`deskKey`, `tabStopDesk`), `shell/building/building.ts` (`Floor { id, kind: ceo | team | no-team, lead, others, note }`, `Desk.tag` CEO, lead, temp).
- **The button's room in the layout:** `shell/building/isometric/isometric-layout.ts` (`NOTE_BUTTON_HEIGHT_PX`, `NOTE_BUTTON_GAP_PX`, `floorNoteBoxOf`, "New agent button that every floor with a note place has"), its spec, and `isometric/layout-baseline.json` with `layout-baseline.spec.ts`.
- **Window wiring:** `app.svelte` mounts `BuildingView` with `onopen` and `onselect`, and the agent region (`actions.open`, `actions.showTab`, `shell/agent-actions.ts`). The agent tab list includes `settings`.
- **Tests that name the floor's button:** `e2e/office-building-art.spec.ts:60-71`, `e2e/office-scene.spec.ts:282-295, 411`, `e2e/office-furniture.spec.ts:581`, `e2e/office-furniture-probe.spec.ts` (4), `e2e/office.spec.ts:96, 131, 398-404`, `e2e/panel.spec.ts` (8), `e2e/office-isometric-only.spec.ts:699-713` (the Preparing and Unavailable buttons: stay). Mock office: `e2e/support/mock-core.ts` (another change edits it now; this plan only reads it, and adds no helper there unless a menu test cannot do without one).
- **Gates:** `bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, `bun run e2e` (full suite through the heavy-run lock, one run at a time); `expectNoSeriousViolations` for the accessibility scan (0033/SC-004 method).

## Decisions

- **D1 (one runtime for both views):** T0 moves the add, stop, archive, restore, start, wake, and move dialogs and the `runAction` switch out of `organization-view.svelte` into `modules/organization/components/row-action-host.svelte`. The host mounts the menu and the dialogs, and exports `openMenu(subject, anchor)` and `run(id, subject)`. A subject is a row of the Organization view, a desk, or a floor. The two things that differ per view come in as props: `onopen(agentId, element)` and `onrename(subject)`. FR-002 (same result, same entry, same refusal text) then holds because the code is the same code. The Organization view's behavior and e2e tests do not change in T0.
- **D2 (the desk's action row):** `deskActionRow(desk, floor)` in `shell/building/desk-actions.ts` builds the `ActionRow` that `rowActions` takes: tag CEO gives place `ceo`, lead gives `lead`, temp gives `temp`, any other desk on a team floor gives `member`, a desk on the No team floor gives `none`; `archive` is null (an archived agent has no desk, so no menu: edge case "archived or deleted"). `rowActions` stays the only list; no new action (spec Out of scope).
- **D3 (Rename in the Office view):** Rename of an agent opens the agent in the agent region on the Settings tab and moves focus to its Name field (the "field in the detail region" of FR-004; the save, the refusal text, and the record entry are those of the Settings editor, which share the office controller's `renameAgent` with the inline rename, so FR-002 holds). Move to, Make lead, and Change lead open the same place dialogs of the host. Open runs `onopen` with the desk element. After Archive or End temp, focus goes to the next desk (`deskKey` order, as a deleted desk does today in `building-view.svelte`).
- **D4 (a menu on a stale agent, FR-006):** the open menu holds the agent id and the host derives the actions from the live office snapshot, so a status change shows the new list within one render (well under 2 seconds). When the agent is no longer in the snapshot, the menu closes and the window's announcer and a status line say "The agent is gone". The action runs through the controller, which refuses a state it does not allow; the host also re-reads the agent's state at the pick and drops an action that the new list does not contain.
- **D5 (floor menu content, FR-003, read literally):** `floorActions(floor, tree, choice)` in `shell/building/floor-actions.ts` returns ids of the shared list:
  - team floor: New member (place: the team), New agent (place: the team's project), From template (place: the team);
  - CEO floor: New team, New agent (place: the project choice, or none); From template and Create CEO only while the office has no CEO;
  - No team floor: New agent and From template for its project, and only New agent when the choice has no project.
  The spec lists New member and also New agent for a team floor, which overlap. The plan follows the text and asks the gate to confirm; dropping New agent from the team floor is a one-line change in `floorActions` and its test.
- **D6 (the place of a floor):** the project of a floor is the team's project on a team floor, and the effective project choice (`effectiveChoice`) on the CEO and No team floors. "Create CEO" is the `new_ceo` request of the Organization header. These rules are a pure function with unit tests, so SC-008 (4 of 4 floors) is checked without a browser.
- **D7 (no default menu, FR-005):** the Office view's root listens for `contextmenu` in the capture phase and calls `preventDefault`, except when the target is a text field (`input`, `textarea`, a content-editable element) or lies inside a non-empty text selection. A desk or a floor then opens its menu in its own handler (the event is already handled once, so the menu and the default menu never both show). The predicate is a pure function with a unit test. It covers the Preparing text, the error, the header, the Floors list, and the space between floors.
- **D8 (keys):** Menu and Shift+F10 on a desk open its menu at the desk, through `deskKey` (a new result `menu`), so the desk's other keys do not change. While the office has no agent, the building is one tab stop (the CEO floor group, `tabindex="0"`, role `group` kept); the same keys there open the floor menu at the floor. With agents, the floors are no tab stops (the desks keep the tab stops of 0051/FR-004).
- **D9 (the floor's button leaves the scene):** T3 deletes the New agent button of the floor and its room in the layout (`NOTE_BUTTON_*` and `floorNoteBoxOf`), so the note box is as high as its text. The layout baseline is regenerated in the same commit, by the script the baseline spec names, and its diff is reviewed: only note boxes and what is placed below them may move. The note keeps its place and text (0064/FR-001, FR-005).
- **D10 (a menu per click):** one menu state in `building-view.svelte`; a new secondary click closes the open menu and opens the new one (edge case "concurrent"); the menu flips at an edge through the existing `DropdownMenu.Content` (the Organization row menu already does).

## Scope

In: the spec's FR-001 to FR-007, the MODIFIED entries (the ship step merges them), PB-1 to PB-5, SC-001 to SC-008. Out: new actions, menus in other views, the terminal's menus (spec Out of scope), the layout of floors, furniture, and mascots.

## Tasks

### T0 One action host for both views (D1)
Create `row-action-host.svelte` and move into it the menu, `PlaceDialogs`, the stop and delete question, the archive and restore questions, Start and Wake, and the `runAction` switch; `organization-view.svelte` mounts it and passes `onopen`, `onrename`. Keep exports in `modules/organization/index.ts`. **Acceptance:** no change in behavior: `bun test src`, `bun run check`, lint, format; the Organization e2e files (`organization.spec.ts`, `organization-criteria.spec.ts`, `organization-inventory.spec.ts`, `organization-questions.spec.ts`, `organization-archived.spec.ts`, `hierarchy.spec.ts`) pass twice; `organization-view.svelte` is at least 300 lines shorter. Commit first; T1 can run in parallel.

### T1 The menu models (D2, D5, D6; SC-001, SC-003, SC-008)
`desk-actions.ts`, `floor-actions.ts`, and the contextmenu predicate of D7 (`menu-guard.ts`), each with a `*.spec.ts`. **Acceptance:** a test builds an Organization tree with `buildOrganization` and shows that for every agent state (running, stopped, asleep, temp, CEO, lead, member, none) `rowActions(deskActionRow(...))` equals `rowActions` of the same agent's row; floors CEO (with and without a CEO), team, No team (with and without a project) return the lists of D5; the guard allows a text field and a selection and nothing else.

### T2 The agent menu on a desk (FR-001, FR-002, FR-004, FR-006; US1, US3; SC-001, SC-002, SC-004, SC-006)
In `desk.svelte` add `oncontextmenu` (the desk button holds the mascot and the plate, so one handler serves FR-001) and a `menu` result in `deskKey`; in `building-view.svelte` hold the menu state, mount the host, route Open, Rename (D3), and focus after a pick or a close (D3, FR-004). Add the stale-state rule of D4. **Acceptance:** unit tests for `deskKey` (Menu, Shift+F10); an e2e file `office-menus.spec.ts` with: 10 of 10 secondary clicks open the app's menu with exactly the Organization row's actions of that agent (SC-001), Start then Stop with the same record entry as the Organization view (SC-002, compared through the mock office's action log), the stop question for an agent with agents below it, Escape returns focus to the desk and a click elsewhere leaves it, Open, Rename, Archive, Start put focus where D3 says (SC-004, 4 of 4), a status change while the menu is open updates it and an agent that leaves closes it with "The agent is gone" and runs no stale action (SC-006, 5 of 5).

### T3 The floor menu and the end of the floor button (FR-003, FR-007; US2, US4; SC-003, SC-007, SC-008)
Add `oncontextmenu` to the floor group (also the sticky CEO wrapper), mount the floor menu in `building-view.svelte` with the New agent form opened by the host's `new_agent` and `new_member` requests (the host's `AgentFormDialog` replaces the view's own `isCreatingAgent` dialog for the scene; the dialog for the Preparing and Unavailable buttons stays). Remove the floor button and its layout room (D9); regenerate the layout baseline. The empty office: the CEO floor group is the one tab stop (D8). **Acceptance:** `isometric-layout.spec.ts` and `layout-baseline.spec.ts` updated and passing; e2e in `office-menus.spec.ts`: no New agent button in the scene with or without agents (SC-007), 5 of 5 secondary clicks and 1 of 1 keyboard open on the empty CEO floor offer New agent, Create CEO, From template and picking New agent opens the form (5 of 5), the Preparing and Unavailable states still show their button (1 of 1), 4 of 4 floors of an office with a CEO, 2 teams, and No team offer New agent with the right place (SC-008), a first agent created while the menu is open closes or updates it.

### T4 No default menu in the Office view (FR-005; SC-001)
Add the capture listener of D7 on the Office view root. **Acceptance:** e2e: a secondary click on the header, the Floors list, the Preparing text, the error, the space between floors, and a desk gives 0 default menus (the event's `defaultPrevented` is read in the page), a text field keeps the default menu, and the 10 of 10 count of SC-001 holds.

### T5 Migrate the tests that count the floor button (D9)
Update the tests listed in Context: `office-building-art` (the empty office adds its first agent through the floor menu), `office-scene` (the tab order loses the New agent stops), `office-furniture` (`tourOf` no longer subtracts the buttons), `office-furniture-probe`, `office` (the focus-return test uses the Organization view's or the menu's New agent), `panel` (only the lines that touch the scene). **Acceptance:** the changed files pass twice; no test names a floor New agent button; the accessibility scan of SC-005 runs with the agent menu open and with the floor menu open (0 serious or critical violations).

### T6 Ship and docs
Merge the MODIFIED entries (0051/PB-2, 0051/A3, 0070/PB-5, the Out of scope line, the two empty-office edge cases, 0070 state Empty, 0064 empty office) into the living specs `office-isometric`, `office-furniture`, and `office-scene`; add the spec's ADDED entries to `office-isometric` (the size limits of the spec contract decide whether a new capability is needed; stop and propose the split if one is). Archive the change directory. Update the user text that names the floor's button (`docs/` pages found by a search for "New agent"). **Acceptance:** the ship checks of the spec contract (links resolve, sizes), public-text scan clean (no names of the office, no card keys, no em or en dash, no arrows).

### T7 Final verification
`/ac:verify` with the criterion table (FR, SC, PB), the gates below, and a hands-on pass in the built app on one real desktop (secondary click on a desk, a floor, the empty floor; keyboard; the three states of the scene) with screenshots.

## Commit strategy

One signed commit per task, Conventional Commits (`refactor(desktop)` for T0, `feat(desktop)` for T2 to T4, `test(desktop)` for T5, `docs` for T6), no attribution lines.

## QA and evidence

Unit tests for every model; the new `office-menus.spec.ts` and every changed e2e file run twice each; the full Playwright suite once through the heavy-run lock (one run at a time); `expectNoSeriousViolations` with both menus open; screenshots of the two menus and of the empty office.

## Final verification

`bun test src scripts`, `bun run check`, `bun run lint`, `bun run format:check`, the full Playwright suite, the public-text scan.

## Rollback

Revert the pull request. No data, setting, or server contract changes (the menu calls the actions that exist).

## Traceability

| Entry | Tasks and evidence |
|---|---|
| FR-001, SC-001 | T1, T2, T4 (unit parity test; 10 of 10 e2e) |
| FR-002, SC-002 | T0 (one runtime), T2 (Start and Stop, same entry) |
| FR-003, SC-003, SC-008 | T1, T3 (floor lists; 5 of 5 and 4 of 4) |
| FR-004, SC-004 | T2, T3 (keys, focus after close and pick) |
| FR-005 | T1 (guard), T4 |
| FR-006, SC-006 | T2 (live list, "The agent is gone") |
| FR-007, SC-007 | T3 (no button, one tab stop, form opens) |
| SC-005 | T5 (accessibility scan with both menus open) |
| MODIFIED entries | T6 (merged into the living specs) |
| PB-1, PB-3 | T2, T3, T5 (click, Enter, focus order, plates, Next waiting, Floors list unchanged) |
| PB-2 | T0 (Organization e2e unchanged) |
| PB-4 | T2 (a primary click and Enter start nothing) |
| PB-5 | T3 (Preparing and Unavailable buttons stay) |

## Risks

- T0 moves a large piece of working code; mitigation: it is its own commit, with no behavior change and the Organization e2e files run twice.
- The layout baseline changes with the button's room; mitigation: D9 limits the allowed diff to note boxes and what lies below them, and the baseline spec fails on any other move.
- A secondary click on a desk must reach the desk and not the floor behind it; mitigation: the desk handler stops the event, and the e2e count of SC-001 covers the desks that overlap in the drawing.
- Focus after Rename depends on the Settings tab mounting before focus moves; mitigation: the host awaits the tab and the field with `tick` and the e2e test of SC-004 covers it.
