---
status: completed
spec: specs/changes/0082-view-tab-reorder/SPEC.md
commits: per-task
approved_by: orchestrator dispatch (implement while the spec gate runs; spec changes are forwarded)
approved_at: 2026-12-18
---

# Plan: Reorder the view tabs by drag (0082)

## Summary

The person presses and holds a tab of the "Open views" strip and drags it to a new slot; a thin accent bar marks the slot, Escape or a release outside the strip cancels, and a short click still shows the tab. Ctrl+Shift+Left and Right (Cmd+Shift on macOS) move a focused tab and announce its new position. The window state gets a full tab order of the middle views, kept in the stored last view as `tab_order`, so a view opened after a restart takes its place by that order; file tabs reorder for the session only. The drag uses the platform pointer events (no new dependency; the repo has no drag library). No server change: `last_view` is a JSON text that the server keeps as it is, under its 1 KiB limit.

**Effort:** Short. **Main risk:** pointer capture and the click that follows a drag differ between web views; the component suppresses that click and shows the tab itself, so the result does not depend on the engine. **Decisions made on the owner's behalf:** the hold values (300 ms, 6 px), the keys, and that the Office tab can move (spec A1 to A4).

## Goal

FR-001 to FR-008, MODIFIED 0031/FR-003, PB-1 to PB-5, and SC-001 to SC-007 hold on the delivered state.

## Context (paths found)

All paths are under `src/apps/desktop/`.

- **Strip:** `src/shell/view-tabs.svelte` renders `<ul aria-label="Open views">` with one `<li>` per view tab, then one per file tab; the tab is a `<button data-view-tab>`, the close control a second button. Keyboard: `moveBetweenTabs` with `focus/tab-keys.ts` `tabIndexAfterKey`. Middle click: `focus/middle-click.ts` (0077).
- **State:** `src/shell/window-state.ts` (`WindowState.openTabs` kept by `inNavigationOrder`, `fileTabs` in open order; `openView`, `openFileTab`, `closeView`, `restoreWindowState`, `toLastView`), wrapped by `src/shell/window-store.svelte.ts` (`restore` keeps the user's tabs when they switched before the stored view arrived).
- **Stored view:** `src/modules/notification/models/last-view.ts` (`LastView`, `parseLastView`). `src/app.svelte` writes `toLastView(...)` through `shell/last-view-writer.ts` whenever its JSON changes. The mock server refuses a `last_view` over 1 KiB (`e2e/support/mock-core.ts`).
- **Wiring:** `src/shell/window.svelte` renders `ViewTabs` and has `onannounce` (the live announcer).
- **Other tab strips:** `shell/agent-region/agent-tabs.svelte` (Agent parts) and `modules/files/components/file-browser.svelte`: fixed sets, not changed (spec PB-5).
- **Tests:** unit `bun test src`; e2e `e2e/` with `support/window-fixtures.ts` (`openWindow`, `lastWrittenView`, `expectNoViolations`), `support/navigation.ts` (`openView`), restart pattern of `e2e/window-restore.spec.ts` (new page opened with `lastView: stored`).

## Decisions

- **D1 (tab order in state):** `WindowState.tabOrder` holds every middle view once, starting in navigation order. `openTabs` is always `tabOrder` filtered to the open views, so opening a view places it by the order (FR-007, MODIFIED 0031/FR-003).
- **D2 (pure order rules, new `src/shell/tab-order.ts`):** `moveToSlot(items, from, slot)` (slot is a gap index 0..n; a slot of `from` or `from + 1` changes nothing), `isChangingSlot`, `slotAtPointer(centers, x)`, `tabMoveStep(event)` (Ctrl or Cmd with Shift and Left or Right gives -1 or 1), `normalizeTabOrder(stored)` (known views in stored order, first of a repeat, then the missing ones in navigation order), and `placeInTabOrder(order, openTabsAfterMove, view)` (puts the moved view just before the next open tab, or just after the previous one).
- **D3 (stored value):** `LastView.tab_order: string[] | null`; `parseLastView` keeps an array of strings and gives null for anything else. The shell normalizes it (the notification module cannot import the shell's view names: `src/boundaries.spec.ts`).
- **D4 (drag in the component):** pointer events on the tab button: a press of the primary button starts a 300 ms timer; a move over 6 px before it ends drops the timer (a normal press). When the timer ends the drag starts: pointer capture on the button, `data-dragging` on the tab (a dashed accent outline and a grabbing cursor; a lower opacity failed the text contrast check). Moves compute the slot from the centers of the group's tabs; outside the strip's box no slot. The indicator is an absolutely placed 2 px `bg-pri` bar in the strip's wrapper, so the tabs do not shift. Release: a changing slot moves the tab; inside the strip with no slot shows the tab (FR-005); outside the strip cancels. Escape (window keydown in capture phase, stopped), window `blur`, `pointercancel`, and `lostpointercapture` cancel. The click that follows the end of a drag (a drop or a cancel) is suppressed: the flag is set when the drag ends and cleared by a timer after the release, or on the next press or key.
- **D5 (keyboard):** `moveBetweenTabs` checks `tabMoveStep` first: it moves the tab one slot, focuses it again after the update (by its new index), and announces "<name> moved to position <n> of <count>" through `onannounce`. At the group end nothing happens.
- **D6 (store and restore):** `restoreWindowState` sets `tabOrder` from the stored value before it opens the stored view. `windowStore.restore` keeps the user's `tabOrder` only when the user moved a tab before the stored view arrived, and orders the kept `openTabs` by the resulting order.
- **Constitution check:** no CLAUDE.md in the repo; rules applied: module boundaries (`src/boundaries.spec.ts`), colors from tokens only (`shell/theme/no-raw-colors.spec.ts`), SPDX headers, public-text rules (no em dash, no office names).

## Scope

In: the spec's requirements. Out: the spec's Out of scope list; any server change.

## Tasks

### T1 Order rules and stored tab order (D1, D2, D3, D6; FR-007, FR-008, MODIFIED 0031/FR-003)

Files: `src/shell/tab-order.ts` + `tab-order.spec.ts` (new), `src/shell/window-state.ts` + spec, `src/shell/window-store.svelte.ts`, `src/modules/notification/models/last-view.ts` + spec. **Acceptance:** unit tests of SC-006 pass (every from and slot for 1 to 10 tabs; unknown, repeated, missing, and non-list stored values); `moveViewTab` and `moveFileTab` keep the shown tab; `toLastView` writes `tab_order`; a stored order places a later opened view.

### T2 Drag and keyboard move in the strip (D4, D5; FR-001 to FR-006)

Files: `src/shell/view-tabs.svelte`, `src/shell/window.svelte`. **Acceptance:** `bun run check`, lint, and prettier clean; in the browser preview a hold and drag moves a tab and a click shows it.

### T3 End-to-end tests (SC-001 to SC-005, SC-007; PB-1, PB-2)

File: `e2e/view-tab-reorder.spec.ts` (new). Drags with `page.mouse` (down, wait 400 ms, move in steps, up). **Acceptance:** the file passes twice; with the existing `window-regions`, `file-view`, `view-tabs-hold`, `window-restore`, and `window-accessibility` files green.

### T4 Ship: living spec and changelog

Merge the change into a new living spec `specs/living/view-tabs/SPEC.md` (the window-accessibility and agent-panel living specs would pass the size limits), point 0031/A3 and the 0031/FR-003 text in `specs/living/agent-panel/SPEC.md` to this change, set `status: shipped`, move the directory to `specs/changes/archive/`, and add an Added line to `CHANGELOG.md` under Unreleased. **Acceptance:** links resolve; no em or en dash; prettier clean on the changelog.

### T5 Final verification

`bun test src`, `bun run check`, `bun run lint`, `bun run format:check`, and the full Playwright suite once through the heavy-run lock. **Acceptance:** all green, counts reported.

## Dependencies

T1, then T2, then T3, then T4 and T5. No parallel group (one write surface).

## Commit strategy

One signed commit per task: `feat(desktop): keep a tab order for the view tabs (0082)` (T1), `feat(desktop): reorder the view tabs by drag and by keyboard (0082)` (T2), `test(desktop): cover the view tab reorder end to end (0082)` (T3), `docs(spec): ship the view tab reorder (0082)` (T4). Stage files by name only.

## QA and evidence

Unit tests per module; the new e2e file twice; the related e2e files once after T2; the full suite in T5. A hand check in the browser preview in a scratch home, screenshots outside the repo.

## Final verification

T5's gates on the delivered head, then the ship step (T4).

## Rollback

Revert the commits. A stored `tab_order` is ignored by an older app (its parser drops unknown fields), so no data step is needed.

## Traceability

| ID | Task | Evidence |
| --- | --- | --- |
| FR-001 | T2 | e2e drag tests (hold then move), short click test |
| FR-002 | T2 | e2e: indicator visible during drag, absent outside the strip |
| FR-003 | T2 | e2e: order after drop, shown tab unchanged |
| FR-004 | T2 | e2e: Escape and release outside cancel |
| FR-005 | T2 | e2e: short click and own-slot release show the tab |
| FR-006 | T2 | e2e: Ctrl+Shift+Left/Right, focus, announcement |
| FR-007 | T1 | unit `tab-order.spec.ts`, `window-state.spec.ts`; e2e restart test |
| FR-008 | T1 | unit `window-state.spec.ts`; e2e file tab drag |
| 0031/FR-003 | T1 | unit `window-state.spec.ts` (open by order) |
| US1/S1 to S5 | T2, T3 | e2e |
| US2/S1, S2 | T1, T3 | e2e restart test; unit parse tests |
| US3/S1, S2 | T2, T3 | e2e keyboard test |
| PB-1 | T2 | e2e Left/Right focus test, existing `window-accessibility` |
| PB-2 | T2 | existing middle click tests in `window-regions` |
| PB-3 | T1 | existing `window-restore`; unit restore test |
| PB-4 | T2 | e2e: navigation rows keep their order after a move |
| PB-5 | T2 | no change to those files; existing agent tab tests |
| SC-001 to SC-005, SC-007 | T3 | `e2e/view-tab-reorder.spec.ts` |
| SC-006 | T1 | `src/shell/tab-order.spec.ts` |
