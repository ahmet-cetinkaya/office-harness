---
status: completed
spec: specs/changes/archive/0104-task-panel/SPEC.md
commits: per-task
approved_by: independent review, on the owner's behalf
approved_at: 2026-12-23
---

# Plan: The task page as a panel at the right of the board (0104)

## Summary

The card dialog becomes a panel at the right of the window (a full page below 900 px). Typed text moves into a store outside the components, so that no way out of a card loses it. The description saves itself when focus leaves it. Comments show their last 3, the activity its newest 5. No server or data change.

## Goal

The spec beside this plan, on branch `feat/task-page-panel`, stacked on `fix/board-column-width`.

## Context

- Design: [design.md](design.md).
- `modules/board/components/card-page.svelte` holds the whole page today, in `shared/ui/dialog.svelte`; `views/board-view.svelte` opens it.
- `shell/window.svelte` owns the regions; `shell/layout-mode.ts` the widths; `shell/window-state.ts` `terminalAgentId` the "terminal is seen" rule.
- A lost connection replaces the whole window content (`app.svelte`).
- The board e2e files find the page as a dialog about 60 times.

## Decisions

- D1: The panel is a window region, not part of the board view. Why: it takes the place of the agent region.
- D2: Unsaved text lives in a store, not in components (design.md).
- D3: One `leave` rule serves every way out of a card.
- D4: The Rust side holds the window while text is unsaved, through three own commands (design.md). No new built-in permission. Why: a page listener for the close request would block every close, so a hung page would trap the window (security review).
- D5: One PR. Phased delivery was considered: a panel without the unsaved-text rules would lose text, so the parts do not ship apart.
- Constitution check: there is no instruction file at the root; `docs/ARCHITECTURE.md` and `src/boundaries.spec.ts` hold the module rules, and D1 keeps them.

## Scope

In: the desktop webview, three own commands of the desktop shell with their capability lines, `dragDropEnabled: false` in `tauri.conf.json`, e2e tests, the living specs `task-page`, `task-board`, `window-accessibility`, `agent-panel`.
Out: the server, the wire between app and server, the database, the New card dialog, and the Out of scope list of the spec.

## Tasks

Each task starts with its failing test and ends with `bun test src scripts`, `bun run check`, `bun run lint`, and `prettier --check .` clean, and one signed commit.

### T1 Draft store and leave rule (D2, D3; FR-008 to FR-012 logic)

`state/card-page-state.ts` with spec; `isConflict` on `UpdateOutcome`.
Accept: unit tests cover: untouched description sends nothing; leave saves then goes on; each failure (no answer, rule, conflict) keeps the text and sets the question; "Save and close" offered only for title and description without a refusal; the last chosen card wins while a save is on its way; drafts survive unsubscribe and subscribe; an agent edits the description, the person changes the status, and the description save is refused; the person changes the status with the description untouched by others, and the save is kept; a title refused for a change by another is not sent on focus loss or leave; a description save that waits behind a move of this window does not take the answered version when an agent changed the description.
Depends: none.

### T2 Panel region (D1; FR-001, FR-002, 0033/FR-004, 0031 term)

Region in the window, width and 900 px rule, agent region hidden, `terminalAgentId` returns null while the card page shows. The existing page content moves into the region without `Dialog`.
Accept: e2e at 1920, 1299, 960, 959, 900, 899, 760, 360 px gives the widths of SC-001 with no sideways scroll of the window; 10 rounds keep the agent tab and a typed setting (SC-002); SC-014 as a unit test.
Depends: T1.

### T3 Top bar, title, properties, order (0090/FR-003, FR-013)

Split the page into the components of design.md; Delete moves into the menu; the footer and "Change title" go.
Accept: SC-003 of 0090 as modified; title saves on Enter and on leaving, Escape restores; `bun run check` clean.
Depends: T2.

### T4 Writing in place and the question (FR-008, FR-009, FR-010, FR-011)

Description editor without an Edit step, save on leave and Ctrl+Enter, conflict choices, the question, and the store wired to view change, agent opening (FR-003), and connection loss.
Accept: e2e for SC-005, SC-006, SC-007, and the view-change and connection half of SC-008; every control of the description group cancels `pointerdown`; on the built app, "Undo changes" clicked with the pointer sends nothing (run with T5's app check).
Depends: T3.

### T5 Closing the app window (D4; FR-010)

The close decision as a pure Rust function with unit tests, the window event handler, the three commands with their capability lines, the event, and the page side with a fake in the e2e mock.
Accept: Rust tests: nothing unsaved closes, also with a silent page; unsaved text stops the first close, and a second one after 3 seconds without a confirmation closes; a confirmed question keeps the window open; a page that confirms once and then stays silent does not hold the window; several requests within 3 seconds and one after them close it. The question and the listener mount in `app.svelte`. e2e: a close with each of the 4 kinds of unsaved text asks (SC-008), also from the Office view and with the connection lost, and a save with no answer keeps the question usable. On the real desktop app a close with nothing unsaved ends the window and one with unsaved text asks. A quit that skips the close request (for example Cmd+Q on macOS) is checked and, if it loses text, written as a deviation, not hidden.
Depends: T4.

### T6 Comments, activity, attachments (0090/FR-007, FR-009, FR-010)

Last 3 and "Show N earlier"; field that grows; actions on hover, focus, and `(hover: none)`; newest 5 activity entries on one line with "Show more"; attachment chips.
Accept: SC-004; an e2e with touch emulation reaches the comment actions; a new comment of an agent hides none; an older comment with an unsaved change still shows after the card is shown again.
Depends: T3.

### T7 Keys, focus, board, drops (FR-004, FR-005, FR-006, FR-007, FR-012, FR-013, 0090/FR-016, 0033/FR-001)

Mark the open card, focus rules, region order, Escape order, one announcer, agent changes in place, file and card drops, `dragDropEnabled: false` with the window-wide file drop guard.
Accept: SC-003, SC-009, SC-010, SC-011, SC-012, SC-013; on the built app, a real file dropped on the panel is attached, and one dropped beside it changes nothing. This fixes a promise of 0090 (FR-010, drop to attach) that the app did not keep, and the QA report says so. If a real file drag cannot be driven, the report says so and the check goes to the hands-on list of the owner.
Depends: T4, T6.

### T8 Old tests, living specs, review (ship step)

The board e2e files use a `cardPage(page, title)` helper for the region; no assertion is dropped without its replacement. Living specs folded, `docs/ARCHITECTURE.md` updated if it names the card dialog, screenshots of both forms in both themes checked against the approved mockup, QA report. `task-page` holds 16 requirements today (its other four lines with an id are deviation notes); the fold adds 13, so 29, within the limit of 30. The fold stays under 400 lines. If it passes either limit, split first: a new capability `task-writing` takes 0090/FR-004, FR-005, FR-006, FR-013, FR-014, FR-015 and 0104/FR-008 to FR-011.
Accept: the touched e2e files pass on port 4173, and the full Playwright run of CI has no failure that the base branch does not have.
Depends: T1 to T7.

## Verification

`bun test src scripts`, `bun run check`, `bun run lint`, `prettier --check .`, full Playwright in CI (locally only the touched files), and one run of the built desktop app (`nix develop`, debug build) for T4 (Undo changes), T5, and file drop.

## Risks

- The close request cannot be proven in the browser tests; T5 needs the real app. If it cannot run, the row is reported as not run.
- Focus and save-on-leave interact: a focus move by the app (menu, dialog, announcer) must stay inside the group or be skipped by the save rule. T4 covers menu and confirmation.
- The e2e rewrite could weaken old checks; the review should compare the assertions.

## Traceability

| Criterion | Tasks |
| --- | --- |
| FR-001, FR-002, SC-001, SC-002, SC-014, US1/S1 to S5, 0033/FR-004, 0033/FR-005, 0031 term, 0090/A4 | T2 |
| FR-003, US1/S6 | T4 |
| FR-004, FR-005, FR-006, FR-007, 0090/FR-001, 0090/FR-016, 0027/FR-005, 0033/FR-001, SC-003, SC-009 to SC-011, US4/S1 to S7 | T7 |
| FR-008, FR-009, FR-010, FR-011, SC-005 to SC-008, US3/S1 to S9 | T1, T4, T5 |
| FR-012, FR-013, SC-012, SC-013, US5/S1 to S4, 0029/FR-004 | T1, T7 |
| 0029/FR-005, term Saw | T1, T4 |
| 0090/FR-003, FR-013, SC-003 | T3 |
| 0090/FR-007, FR-009, FR-010, SC-008, SC-004, US2/S1 to S5 | T6 |
| PB-1, PB-2, PB-3, PB-4 | T1, T4 (existing tests keep them) |
| PB-5, PB-6, PB-7, PB-8, PB-9 | T8 full run |

## Deviations

None yet.
