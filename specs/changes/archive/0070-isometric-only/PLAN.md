---
status: completed
spec: specs/changes/archive/0070-isometric-only/SPEC.md
commits: per-task
approved_by: owner (approval confirmed on his behalf after the plan review passed at 24d9844)
approved_at: 2026-12-14T13:44:49Z
---

# Plan: The Isometric office is the only office view (0070)

## Summary

The Office view loses its style control. The app always aims for the Isometric building; the Flat building shows only as the fallback, and only together with a notice that gives the reason ("cannot start", "too slow", or "lost") and a "Try again" button. While the app reads the stored check result and its version, and while the speed check runs, the view shows only the text "Preparing the 3D office.", for at most 10 seconds; after that the scene counts as "cannot start", the reason is stored, and the app logs which step was still waiting, so a false timeout can be told apart (review note N2). A style value that an earlier version stored is ignored and dropped at the next store.

**How it is built:** one pure function decides what the Office view shows (`preparing`, `scene`, or `fallback`), so the Flat building can render only in the `fallback` branch, which always holds the notice. The style choice leaves the last view, the window store, and the header. The Preparing state keeps the hidden check canvas at the size of the visible view, so the speed check measures the same work as today. A test setting lets e2e tests hold the check for a set time and end it with a set result.

**What you get:** one office view, clear notices with a next step, a bounded Preparing state, and the e2e tests moved to reach the Flat building only through the Unavailable setting.

**What it will not do:** the spec's Out of scope list: no automatic return to the scene, no way to hide the notice or force Flat, no new reason, and no change to the scene, its mascots, its props, or the Flat building's look.

**Shape of the work:** 7 tasks, one pull request, one signed commit per task. **Effort:** Medium. **Main risk:** the e2e migration. 32 calls in 6 files reach Flat through a stored Flat choice, and 3 more files loop over the two styles. With the notice above the floors, the tests that measure places or count announcements need care (D8). The second risk is the Preparing state hiding the building: the check canvas must stay composited at full size (PB-2, D3).

**Decisions made on the owner's behalf (he may overturn them):** OD-1 to OD-4 under Decisions. **Blocker:** none.

**Plan review 1 (2026-12-14).** CHANGES NEEDED at 29bf589: the limit's timer could run during the office load and store a false "cannot start" (B1, fixed in D1, D4, D5, and a T5 test), and three Done when checks of T3 and T4 needed e2e files that only T5 writes (B2, fixed: T2 to T4 end on unit tests, the static checks, and a recorded manual run). The non-blocking notes N1 to N7 are folded into D5, D8, OD-2, T5, T6, and Risks.

## Goal

Every FR, SC, and PB of `specs/changes/0070-isometric-only/SPEC.md`, and every modified 0051 entry it lists, proven by unit tests, e2e tests, and a hands-on check of the packaged app, with CI green; then the change merged into the living specs at ship time.

## Start gate

Run on a new branch `feat/0070-isometric-only` from `main` after the pull request of 0064 phase 2 (#287) is merged. That merge splits `office-scene` into `office-scene` and `office-isometric` (SPEC A7), so the ship step of T7 merges into the split specs, and no e2e file is changed by two branches at once. Carry the spec commits of `spec/0070-isometric-only` (the spec, its checklist, `data-model.md`, and this plan) onto the new branch first, unchanged, with `git cherry-pick`. If #287 changed a symbol named here, read it again; tasks name symbols, not line numbers.

## Context

Abbreviations: `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`, `B/` = `D/shell/building`, `I/` = `B/isometric`. Read at `main` dcb2b7c on 2026-12-14.

- **Style control.** `B/office-style-control.svelte` (the radio group "Style"), rendered in the header of `B/building-view.svelte` once the last view is restored. The one gate for the scene is `isIsometricChosen` in `building-view.svelte` (`isLastViewRestored && officeStyle === "isometric" && appVersion !== null`); `isIsometric`, `isCheckingScene`, and `sceneNotice` derive from it, and the root has `data-office-style`. No keyboard shortcut, command palette entry, settings row, or menu item names the style (searched `D/core/shortcuts/` and `D/`).
- **Window state.** `D/shell/window-store.svelte.ts` (`setOfficeStyle`, `hasOwnStyle`; `hasOwnSceneCheck` keeps a check set in this session over the restored one), `D/shell/window-state.ts` (default, `restoreWindowState`, `toLastView`), re-exports in `D/modules/notification/index.ts`. `D/app.svelte` passes `officeStyle`, `onOfficeStyle`, `isLastViewRestored`, `sceneCheck`, `appVersion`, `onSceneCheck`, and `bind:sceneState` to the view. `UNKNOWN_APP_VERSION` is `""` when the version read fails.
- **Last view.** `D/modules/notification/models/last-view.ts`: `OFFICE_STYLES`, `DEFAULT_OFFICE_STYLE`, the `office_style` field, `parseLastView` (reads `office_style`, unknown means Isometric), `parseSceneCheck`, `currentSceneCheck`. Writer `D/shell/last-view-writer.ts`; reader `D/modules/notification/services/last-view-service.ts`. The server stores the text as opaque and ignores unknown keys (`data-model.md`).
- **Scene state.** `I/scene-state.ts`: `SceneState` (`preparing`, `available`, `unavailable` with a reason), `sceneStateAtStart`, `nextSceneState`; `cannot_start` and `too_slow` are stored, `lost` is not; `start-failed` always stores `cannot_start`; `draw-failed` stores it only while checking.
- **Speed check.** `I/scene-check.ts` (`runSpeedCheck`: 30 frames, median 50 ms, 2 s from the first frame, at most 2 s wait for the first frame, else too slow). `I/scene-check-canvas.svelte` draws the current building in a canvas at `opacity-[0.01]` inside `absolute inset-0 overflow-clip`, sized to the visible view (`buildingWidth` by `checkViewHeight`); `loadOfficeScene(target)` has no time limit, so a hang leaves the Preparing state on screen for good today. Today the Flat floors render under the canvas during the check.
- **First frame.** `I/first-frame-watch.ts` (`FIRST_FRAME_LIMIT_MS` 2000) and `I/isometric-building.svelte` report `start-failed` when a shown scene draws no first frame in 2 s, which stores `cannot_start`. SPEC FR-007 is this behavior; it needs tests, not code.
- **Notice and Preparing.** `building-view.svelte`: `SCENE_NOTICES` (the old texts), the notice block with "Try again" (`tryAgain` sends `try-again` and focuses the `h1`), the Preparing text `Preparing the scene.` in a `role="status"` span, the notice announced once per show by an `$effect` through `onannounce`, and `restoreFocusToSameDesk` keyed on `isIsometric`. "No agent matches the search." renders above the notice.
- **Floors list and Next waiting.** `goToNextWaiting` in `building-view.svelte`; the Floors list calls `showOfficeFloor` in `D/shell/window.svelte`, which opens the Office view and calls `showFloor` (`B/show-floor.ts`); with no floor element, `showFloor` returns and focus stays.
- **Logging.** The desktop client has no log module, no log plugin, and no log endpoint. Scene errors go to `console.warn` (`building-view.svelte`, "office-harness could not draw the isometric office:").
- **Tests.** Unit: `last-view.spec.ts`, `window-state.spec.ts`, `last-view-writer.spec.ts`, `scene-state.spec.ts`, `scene-check.spec.ts`, `first-frame-watch.spec.ts`. e2e: `E/office-isometric.spec.ts` (style clicks, `FLAT_WRITTEN`, the check tests with `pauseClock` and `runClockUntil`), `E/support/building-fixtures.ts` (`openFlatWindow` stores `office_style: "flat"`; 32 calls in `building-motion`, `layout-measure`, `office-building-art`, `office-building-timed`, `office-building-use`, `office-building`), `E/floors-list.spec.ts` and `E/next-waiting.spec.ts` (loops over both styles), `E/support/mock-core.ts` (`storedOfficeView(style, sceneCheck)`, `checkedAvailable`, `appVersion` option, `plugin:app|version`), `E/support/isometric-fixtures.ts` (`loseSceneContext`, `setPageHidden`, `stopDisplayFrames`, `pauseClock`, `runClockUntil`, `recordLiveTexts`). CI runs Playwright on Linux with software drawing.
- **Docs.** `docs/ARCHITECTURE.md` describes `office_style` with the last view and the style choice with the scene.
- **Written beside the spec:** `data-model.md` (the last view loses its style field). No `research.md` (no external question) and no `contracts/` (no interface that others use; the test setting of D6 is internal to the desktop tests).

## Decisions

### Constitution Check

The repository has no project instruction file at its root and no contribution guide. The rules that earlier plans follow hold here: the desktop gates are `bun test src`, `svelte-check`, eslint, and prettier from `src/apps/desktop`; each new file has the SPDX header; public text has no em dash, no vendor, office, or agent names; builds and full test suites run one at a time. Nothing in this plan conflicts with them.

- **D1 One function decides what the Office view shows (0051/FR-001, FR-004, FR-005).** `I/scene-state.ts` gets `officeShowOf({ isLastViewRestored, appVersion, sceneState }): "preparing" | "scene" | "fallback"`. It returns `fallback` for `unavailable` first, because the limit of D5 can end the Preparing state before the last view or the version is read; else `preparing` while the last view is not restored, the version is not read (`appVersion === null`), or `sceneState` is null or `preparing`; and `scene` for `available` (found in T3). `building-view.svelte` replaces `isIsometricChosen`, `isIsometric`, `isCheckingScene`, and the notice gate with this one value. The value matters only where the view renders a building, that is while `office.phase` is `ready`; while the office loads or failed to load, the view shows its states of 0001 and 0031 as today, with no Preparing text, no notice, no timer, and no announcement of either (SPEC States, "Office not loaded"). The Flat floors render only in the `fallback` branch, and that branch always renders the notice, so FR-004 holds by construction. An unknown version (`""`) counts as read: the check runs at each start and its result is never read again (0051/FR-006).
- **D2 The last view drops the style (FR-001, SC-002, PB-4).** Remove `OfficeStyle`, `OFFICE_STYLES`, `DEFAULT_OFFICE_STYLE`, and the `office_style` field from `last-view.ts`, its re-exports, `window-state.ts`, and `window-store.svelte.ts` (`setOfficeStyle`, `hasOwnStyle`). The parser already ignores keys it does not read, so a stored value of any type is ignored, and `toLastView` no longer writes it. No server change (`data-model.md`).
- **D3 The Preparing view keeps the check honest (FR-005, PB-2).** In the `preparing` branch no floor renders: the view shows the Preparing text, the New agent button below it while the office has no agent, and the same building container as today, which holds the check canvas. During that branch the container gets a minimum height of `checkViewHeight`, so the clip holds the canvas at its full size, the canvas keeps `opacity-[0.01]` and is never `hidden` or `display: none`, and the page composites it as today. The check still draws at `buildingWidth` by `checkViewHeight`, the size of the visible view. So the scroll area may grow by the view's padding and the Preparing line while the Preparing state shows; it goes back to the building's own height when the state ends. The e2e test "the check canvas adds nothing to the height of the scroll area" is rewritten for this (T5).
- **D4 One way to announce (FR-005, 0051/FR-005, SC-004).** The notice and the Preparing text both go through the window's one live region (`onannounce`), once per show, from an `$effect` on the shown text, as the notice does today; the effect runs only while `office.phase` is `ready` and the notice or the Preparing block renders (D1). The visible Preparing text loses its `role="status"`, so nothing is said twice. A show is: the Office view opens in that state, or the state starts (after a loss, after "Try again", at the end of a check). A change of the search, the project choice, keyboard focus, or the window's visibility does not change the shown text, so it is not a show.
- **D5 The 10 second limit and its log (FR-005, 0051/FR-006, N2).** One timer in `building-view.svelte` (`PREPARING_LIMIT_MS = 10_000`) runs only while all three hold: `office.phase` is `ready`, the Preparing block renders, and the page is visible. A slow or failed office load therefore never starts it, so it can never store "cannot start" for a reason outside the scene (review B1). It stops when any of the three ends or the view unmounts, and starts again from 0 when all three hold again: when the Preparing block renders again, and when the page becomes visible again. A hidden window draws no frames, so its check cannot progress and its time is not counted as shown (OD-1). The check canvas also starts a new check when the page shows again (as today), and each new check canvas reports `onstage("loading")` first, so `checkStage` starts again from `loading`. The callback reads the current state when it fires, not the state at its start. When the timer fires:
  1. `preparingCauseOf({ isLastViewRestored, appVersion, checkStage })` in `I/scene-state.ts` names the step that was still waiting: `"the stored last view"`, `"the app version"`, `"the scene load"`, or `"the speed check"`. `checkStage` (`"loading"` until `loadOfficeScene` settles, then `"checking"`) comes from a new `onstage` callback of `scene-check-canvas.svelte`.
  2. The view logs `console.warn("office-harness stopped preparing the 3D office after 10 s and stored that it cannot start; still waiting for:", cause)`. This goes where every scene error of the client goes today, because the client has no log file or log endpoint; a log facility is a new change (OD-2). The cause and the words "after 10 s" tell a false timeout (a slow load or a slow version read) apart from a scene that failed.
  3. A new event `preparing-timed-out` of `nextSceneState` moves `preparing` to `unavailable` with `cannot_start` and the stored outcome `cannot_start`. When `sceneState` is still null (the office is ready, but the last view or the version is not read yet), the view sets it to `unavailable` `cannot_start` the same way. `onSceneCheck` stores the result only when `appVersion` is not null; the window store keeps a check set in this session over the restored one (`hasOwnSceneCheck`), so a last view read that ends late does not undo it. While the version is unknown, nothing that a later start reads is stored (0051/FR-006).
  4. The check canvas unmounts with the branch, so a late result of the stopped check is dropped (`isStopped`).
- **D6 The test setting (0051/A12 as modified, SPEC A8).** Tests already set Available or Unavailable with a reason through a stored `scene_check` of the mock app version, and "lost" through `loseSceneContext`. This plan adds two things. First, a window global `__OFFICE_SCENE_CHECK__?: { holdMs: number; report: "check-passed" | "check-too-slow" | "start-failed" }`, read once by `scene-check-canvas.svelte`. When it is set, the canvas mounts at its size as usual, skips `loadOfficeScene` and `runSpeedCheck`, reports `onstage("checking")` at once (the hold stands for the check), waits `holdMs` on `window.setTimeout`, and then reports `report`. It follows `__OFFICE_SCENE_PROPS__`: tests set it before the page loads, and nothing in the app writes it. Second, a mock option `appVersionFailure` that makes `plugin:app|version` throw. Without the global, the real check runs unchanged (PB-2).
- **D7 The texts live in one place (FR-002, SC-004, SPEC A5).** `I/scene-state.ts` exports `SCENE_NOTICES: Record<UnavailableReason, string>` with the three texts of the table "Notice by reason", verbatim, and `PREPARING_TEXT = "Preparing the 3D office."`. The view reads them from there, so a unit test can check each notice for at most 25 words and the same next step words as the spec.
- **D8 The e2e tests reach Flat only through the Unavailable setting (SPEC A8, PB-1).** `openFlatWindow` keeps its name and its callers, and stores a `scene_check` of `unavailable` `cannot_start` for the mock app version instead of `office_style: "flat"`, so the fallback shows at once with no check. `storedOfficeView` loses its style parameter (`storedOfficeView(sceneCheck = checkedAvailable())`) and gets an option `legacyStyle?: unknown` that writes `office_style` as an earlier version did, for the FR-001 tests. The tests that loop over the two styles (`floors-list`, `next-waiting`, `office-isometric`) loop over the scene and the fallback. The notice adds one block above the top floor: a test that measures places reads them from the building, not from the top of the page; a test that counts announcements in the fallback leaves out the notice's one announcement (0051/SC-005 as modified). The Preparing state now shows briefly at every start, also with a stored Available result, while the last view and the version are read (FR-005), so a test that counts announcements after a start also leaves out the one "Preparing the 3D office." announcement (review N4). No test is deleted to make the suite pass, except the ones whose behavior the spec removes (the style choice tests, 0051/SC-011, and the "after the user chooses Flat" case of 0051/SC-003).
- **D9 Focus across the three shows (FR-006, 0051/FR-005).** `restoreFocusToSameDesk` and the `$effect.pre` that reads `deskHadFocus` key on the result of `officeShowOf`, not on `isIsometric`, so every change between `scene`, `preparing`, and `fallback` runs them: after a loss, focus goes back to the same agent's desk in the Flat building; the Preparing state has no desk, so focus that was on the heading stays there. "Try again" still focuses the heading. The project choice, the search, and the selected agent live in the window store and the panel store, which no show changes.
- **D10 Next waiting and the Floors list during Preparing (FR-005).** In `building-view.svelte`, `goToNextWaiting` (the header button and N on a desk) announces `PREPARING_TEXT` and moves no focus while the view shows `preparing`. `window.svelte` gets one new prop, `announcePreparing: (() => void) | null`, which `app.svelte` sets to a function that announces `PREPARING_TEXT` while `officeShowOf(...)` is `preparing`, and to null otherwise. `showOfficeFloor` calls it, instead of `showFloor`, only when the Office view was already shown before the click. When the click opens the Office view, the Preparing state shows and is announced by D4, so the text is not said twice.
- **D11 Single pull request, commits per task.** About 15 source files and 9 e2e files change; the change is one behavior and reviewable as one pull request. One signed local commit per task (OD-4).

### Owner decisions taken on his behalf (OD-n)

- **OD-1** The 10 second limit counts only while the page is visible, and starts again at each show. A window that is minimized at the first start after an update does not store "cannot start". The spec says "has shown for 10 seconds"; a hidden window shows nothing.
- **OD-2** The cause of a timeout (N2) is logged with `console.warn`, where the scene errors of 0051 go, and is not stored or shown. A log file for the desktop client is a new change. In a release build the console is readable only through the web inspector; T6 records whether the release build opens it, so the owner knows whether the log helps in the field (review N6).
- **OD-3** The test setting of D6 is a window global, like the props switch of 0064/A14, and not a build flag, so the e2e suite runs on the same build as the app.
- **OD-4** `commits: per-task`, one pull request (D11).

## Scope

In: the style control and the stored style removed; the Preparing state with its limit, log, and announcement; the notice texts; the fallback rules; focus across shows; Next waiting and the Floors list during Preparing; the test setting; the e2e migration; `docs/ARCHITECTURE.md`; the ship step.

Out: everything in the spec's Out of scope; a log facility (OD-2); any change to `I/scene.ts`, `I/scene-check.ts`, the first frame watch, the props, the mascots, or the Flat building's look (PB-3); a Rust change (`data-model.md`).

## Tasks

### T1 Remove the style choice (0051/FR-001, FR-001, SC-002, PB-4)

Files: `D/modules/notification/models/last-view.ts` (+ spec), `D/modules/notification/index.ts`, `D/shell/window-state.ts` (+ spec), `D/shell/window-store.svelte.ts`, `D/shell/last-view-writer.spec.ts`, `D/app.svelte`, `B/building-view.svelte` (props and the header only), delete `B/office-style-control.svelte`.
Steps: D2. In `building-view.svelte`, drop the `officeStyle` and `onOfficeStyle` props, the control, and `data-office-style`; the scene gate becomes `isLastViewRestored && appVersion !== null` until T2 replaces it with D1.
Tests first: `parseLastView` with `office_style` set to `"flat"`, `"isometric"`, `"3d"`, `1`, `{}`, and missing gives equal `LastView` values with no style field; `toLastView` output has no `office_style` key; a restored window state with a legacy value equals one without it.
Done when: the unit tests pass; `svelte-check`, eslint, and prettier are clean; `git grep -n "office_style\|OfficeStyle\|officeStyle\|office-style-control" src/apps/desktop/src` shows only the legacy-value tests.

### T2 The three shows: Preparing, scene, fallback (FR-002, FR-004, FR-005 first clauses, FR-006, 0051/FR-005, PB-2)

Files: `I/scene-state.ts` (+ spec: `officeShowOf`, `SCENE_NOTICES`, `PREPARING_TEXT`), `B/building-view.svelte`.
Steps: D1, D3, D4, D7, D9, and the Next waiting part of D10. The notice block keeps its place (under the header, below "No agent matches the search.", above the top floor) and its look, with the new texts.
Tests first: `officeShowOf` for each input combination (not restored, version null, version `""`, `sceneState` null, preparing, available, unavailable for each reason); each notice has at most 25 words and names the flat office and a next step; `PREPARING_TEXT` is the spec text.
Depends on: T1.
Done when: the unit tests pass; the checks of T1 are clean; a manual run shows the Preparing text with no floor, then the scene. A manual run in T2 to T4 means the preview build driven by a scratch Playwright file that installs the mock core of `E/support/` and sets the global of D6 where needed; the file stays under `.agents/work/0070-isometric-only/`, is not committed, and its output goes to the evidence folder. Committed e2e evidence belongs to T5 only (review B2).

### T3 The Preparing limit, its log, and the test setting (FR-005 limit, 0051/FR-006, 0051/A12, N2)

Files: `I/scene-state.ts` (+ spec: `preparing-timed-out`, `preparingCauseOf`), `I/scene-check-canvas.svelte` (`onstage`, the global of D6), `B/building-view.svelte` (the timer of D5), `E/support/mock-core.ts` (`appVersionFailure`), `E/support/isometric-fixtures.ts` (a helper that sets the global before the page loads).
Steps: D5, D6.
Tests first: `nextSceneState(preparing, "preparing-timed-out")` gives `unavailable` `cannot_start` with the stored outcome; the event does nothing in `available` and `unavailable`; `preparingCauseOf` gives each of the four causes in order (last view first, then version, then load, then check).
Depends on: T2.
Done when: the unit tests pass; `svelte-check`, eslint, and prettier are clean; a manual run (T2) with the global set to a hold of 12 s shows the Flat building and the "cannot start" notice at 10 s of the Preparing state, and the warning names `the speed check`; a manual run with the office list held 12 s (`agentListDelayMs`) shows the loading state of the office, no Preparing text, no notice, and stores nothing.

### T4 The Floors list during Preparing (FR-005)

Files: `D/shell/window.svelte` (`announcePreparing`), `D/app.svelte`.
Steps: D10, the Floors list part.
Depends on: T2.
Done when: `svelte-check`, eslint, and prettier are clean; a manual run (T2) with the global holding the check shows that a Floors list row keeps focus and announces the Preparing text once while the Office view shows, and that a row clicked from another view opens the Office view with one announcement.

### T5 e2e: migrate and add (SC-001 to SC-006; 0051/SC-001, SC-003, SC-005; PB-1, PB-2, PB-4, PB-5)

Files: `E/support/building-fixtures.ts`, `E/support/mock-core.ts`, `E/support/isometric-fixtures.ts` (`StoredOfficeStyle`, `styleChoice`, `openStyledWindow`), `E/building-motion.spec.ts`, `E/layout-measure.spec.ts`, `E/office-building-art.spec.ts`, `E/office-building-timed.spec.ts`, `E/office-building-use.spec.ts`, `E/office-building.spec.ts`, `E/floors-list.spec.ts`, `E/next-waiting.spec.ts`, `E/office-isometric.spec.ts`, new `E/office-isometric-only.spec.ts`.
Steps: first, on the branch head, run `git grep -n "openFlatWindow\|openStyledWindow\|styleChoice\|storedOfficeView\|office_style" src/apps/desktop/e2e` again (the counts above are from dcb2b7c) and add every file it finds to this task (review N7). D8. `openStyledWindow` gives way to a helper that opens the scene or the fallback. Every check test of `office-isometric.spec.ts` that loads the real scene moves to the global of D6 or runs on the paused clock, so the load time of a CI runner never reaches the limit of D5; one real-path smoke test stays, on the paused clock (review N1). Remove the style tests of `office-isometric.spec.ts` (`styleChoice`, `FLAT_WRITTEN`, the 0051/SC-011 tests, the "after the user chooses Flat" test) and update its Preparing text and notice texts. Its Preparing tests expect 0 desks while the Preparing text shows; the test "a desk with focus keeps it when the check passes and the scene shows" goes, because the Preparing state has no desk to focus (FR-006 keeps the loss case, tested in SC-006). New tests in `office-isometric-only.spec.ts`, each the count the spec names:

- SC-001: for each of 5 stored states (Flat, Isometric, an unknown word, a number, none), with 12 agents in 3 teams and the scene set Available: the Isometric building shows; 0 controls named Isometric, Flat, or Style in the header, Settings, the keyboard shortcuts list, and every menu of the app (the app has no command palette, `git grep` evidence in the QA report); the restored project choice, selected agent, and agent tab equal the stored ones; then find a named agent's desk and open its terminal in under 10 s (0051/SC-001).
- SC-002: start with a stored Flat value, cause one store, read the stored text: no `office_style`, 5 of 5.
- SC-003: 20 starts and 20 returns from other views with the scene Available: 0 Flat floors, counted by an init script that records every insertion of a Flat floor element across the 40 changes, so a brief Flat render is seen too (review N5). With the check held 3 s and ended Available, 10 of 10 starts with no stored result: the Preparing text, 0 desks, until the scene shows, announced exactly once; 5 of 5 with `appVersionFailure`. With the check held 12 s: the "cannot start" notice at 10 s and not at 9.9 s of the Preparing state (fake clock), the reason stored, 5 of 5. With a stored Available result and no display frames: the "cannot start" notice within 2.5 s, stored, 5 of 5 (FR-007).
- 0051/SC-003: for each reason, 10 tries, the Flat building and the notice within 2 s, 0 blank views; "Try again" shows the scene when the check passes, 3 of 3.
- SC-004: each notice is announced exactly once per show, 10 of 10 shows (open with the fallback, a loss, a failed "Try again"); a change of the search, the project choice, focus, or the window visibility adds 0 announcements.
- SC-005: with a stored "too slow", the notice at 5 of 5 restarts with 0 controls that hide it; after a passing "Try again", 0 notices in 5 restarts; after a failing one, the notice of the new reason, 5 of 5.
- SC-006: 30 agents, a focused desk, a search, a selected agent; a loss leaves focus on the same agent's desk in the Flat building and the search and selection unchanged, 10 of 10; a passing "Try again" leaves the search and selection unchanged, 10 of 10.
- 0051/SC-005: 20 status changes give 20 status announcements in the scene and in the fallback, the notice's one announcement not counted.
- Office not loaded (review B1): with the office list held 12 s (`agentListDelayMs`), and with a failed office load left for 12 s, the loading or failure state of the office shows, with no Preparing text, no notice, no announcement of either, and no `scene_check` written; once the office loads, the Preparing state and then the scene show.
- FR-005 edges: Next waiting and a Floors list row during Preparing keep focus and announce the Preparing text once; the empty office shows the Preparing text and the New agent button, then the notice above the empty office when Unavailable; "No agent matches the search." shows above the notice.
- PB-2: during Preparing the check canvas's size equals the visible view's, it is not clipped (its clip box equals its own box), and its computed opacity is 0.01, not hidden; the scroll area returns to the building's height after the Preparing state.
- PB-5 and accessibility: "Try again" works with Enter and Space, shows a focus mark, and moves focus to the heading; the notice and the Preparing text wrap at a middle region of 360 CSS px and at 200 percent zoom with "Try again" in view and no scroll to the side.

Depends on: T3, T4.
Done when: every changed and new file passes locally twice on a private port; the full Playwright suite passes in CI.

### T6 Docs and hands-on check (SPEC A10; QA)

Files: `docs/ARCHITECTURE.md` (the last view without `office_style`; the Office view's three shows, the Preparing limit and its log, the test setting of D6), `specs/changes/0070-isometric-only/qa-report.md`.
Steps: build the release app through the floor build slot; run it with a scratch HOME and data folder only, never the real office database: (1) a stored last view with `office_style: "flat"` from the current release: the Preparing text once, then the scene, and the next stored view has no `office_style`; (2) software drawing (`LIBGL_ALWAYS_SOFTWARE=1`): the notice of the reason this computer gives, "Try again", and a restart with the notice again; (3) a lost context through the web inspector, if the build allows it: the "lost" notice and focus on the same desk; (4) whether the release build opens the web inspector at all, and so whether the warning of D5 can be read in the field (OD-2, review N6); record the answer in the QA report. Screenshots and logs to the evidence folder. Ask a reviewer who has not read the spec to read the three notices and name what happened and the next step (SC-004 reading part); record the answers.
Depends on: T5.
Done when: the QA report holds each check with its evidence, and `git grep -n "office_style" docs/` shows only the line that says it is ignored.

### T7 Final verification and ship step

Files: `specs/living/office-isometric/SPEC.md` (the 0051 deltas, or `specs/living/office-scene/SPEC.md` if the split of 0064 did not ship; SPEC A7), `specs/living/agent-panel/SPEC.md` (the two Last view rows), the change's `capability:` field and its links (to `office-isometric` when the split shipped), the archive move of `specs/changes/0070-isometric-only/`.
Steps: the final verification below; then the ship step: set `status: shipped`; merge the MODIFIED and REMOVED entries into the living specs, add the rows of this change to their header lists and their tables of modified requirements; merge the two Last view rows into `specs/living/agent-panel/SPEC.md`; move the change folder under `specs/changes/archive/`; then `git grep -n "0070-isometric-only"` and `git grep -n "office_style"` under `specs/` and `docs/` show only links that resolve and text that says the value is ignored; then `/ac:verify`.
Depends on: T6.
Done when: `/ac:verify` reports READY; both living specs stay within the size limit of the spec contract (a living spec already past it follows the contract's oversized rule); the public-text scan is clean.

## Commit strategy

One signed local commit per task, staged by path, with the message style of the repository:

| Task | Files staged                                                                                                                                                            | Message                                                           |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| Plan | `specs/changes/0070-isometric-only/PLAN.md`, `data-model.md`                                                                                                            | `docs(spec): plan the Isometric only office view (0070)`          |
| T1   | `last-view*`, `notification/index.ts`, `window-state*`, `window-store.svelte.ts`, `last-view-writer.spec.ts`, `app.svelte`, `building-view.svelte`, the deleted control | `feat(desktop): remove the style choice of the Office view`       |
| T2   | `I/scene-state*`, `B/building-view.svelte`                                                                                                                              | `feat(desktop): show the flat office only with a notice`          |
| T3   | `I/scene-state*`, `I/scene-check-canvas.svelte`, `B/building-view.svelte`, `E/support/mock-core.ts`, `E/support/isometric-fixtures.ts`                                  | `feat(desktop): limit the time the 3D office prepares`            |
| T4   | `D/shell/window.svelte`, `D/app.svelte`                                                                                                                                 | `feat(desktop): say the office is preparing from the Floors list` |
| T5   | the e2e files of T5, with `E/support/isometric-fixtures.ts` and every file the grep of T5 adds                                                                          | `test(desktop): reach the flat office only through the fallback`  |
| T6   | `docs/ARCHITECTURE.md`, `qa-report.md`                                                                                                                                  | `docs(desktop): describe the Office view without a style choice`  |
| T7   | the living specs, the change spec, the archive move                                                                                                                     | `docs(specs): merge 0070 into the living specs`                   |

## QA and evidence

- Each task records its commands and output under `.agents/work/0070-isometric-only/evidence/`.
- Builds, `bun test src`, and Playwright runs go through the floor build slot one at a time, with a private preview port and a temporary Playwright config that is deleted after the run.
- The hands-on check of T6 uses a scratch HOME and data folder; it never reads or writes the owner's office database, CLI configs, or `.env` files, and never closes or disturbs the owner's windows.
- The speed check limits are unchanged; their reference-computer numbers stay those of 0051 (PB-2). This change adds no budget to measure.

## Final verification

1. Desktop: `bun test src`, `svelte-check`, eslint, prettier; the e2e files of T5 locally; the full Playwright suite in CI on Linux.
2. Rust is unchanged; CI runs its gates as usual, including the Tauri build.
3. `git grep -n "office_style\|OfficeStyle\|officeStyle\|data-office-style\|styleChoice" src/apps/desktop` shows only the legacy-value unit tests and the `legacyStyle` fixture.
4. Every row of the Traceability table has its evidence.
5. The hands-on check and the reviewer reading of T6.
6. The ship step (T7), then `/ac:verify`.

## Rollback

- `git revert -m 1 <merge commit>` through its own pull request brings the style control and the Flat choice back. Stored last views of this version have no `office_style`, which the reverted code reads as Isometric; no data is lost (`data-model.md`).
- Reverting also reverts T7: the living spec merge and the archive move, so `specs/changes/0070-isometric-only/` is back as an approved, unshipped change.
- After a revert, `bun test src`, `svelte-check`, and the e2e files of 0051 pass as on the head before the change.

## Traceability

| Criterion                                | Tasks          | Evidence                                                                                                             |
| ---------------------------------------- | -------------- | -------------------------------------------------------------------------------------------------------------------- |
| FR-001 (legacy style value ignored)      | T1, T5         | `last-view.spec.ts`, `window-state.spec.ts`; e2e SC-001, SC-002                                                      |
| FR-002 (notice text by reason)           | T2, T5         | `scene-state.spec.ts` texts; e2e 0051/SC-003 per reason                                                              |
| FR-003 (stored reason, no hide)          | T2, T5         | e2e SC-005                                                                                                           |
| FR-004 (Flat only with the notice)       | T2, T5         | `officeShowOf` tests; e2e SC-003 (0 Flat floors with the scene Available), every fallback test sees the notice       |
| FR-005 (Preparing state and its limit)   | T2, T3, T4, T5 | `scene-state.spec.ts` (`preparing-timed-out`, `preparingCauseOf`); e2e SC-003, FR-005 edges, Office not loaded, PB-2 |
| FR-006 (keep choice, search, focus)      | T2, T5         | e2e SC-006                                                                                                           |
| FR-007 (no first frame of a shown scene) | T5             | e2e SC-003 last clause (existing code, `first-frame-watch.spec.ts`)                                                  |
| SC-001                                   | T1, T5         | e2e SC-001; `git grep` for a command palette in the QA report                                                        |
| SC-002                                   | T1, T5         | e2e SC-002                                                                                                           |
| SC-003                                   | T2, T3, T5     | e2e SC-003                                                                                                           |
| SC-004                                   | T2, T5, T6     | word count unit test; e2e announcements; reviewer reading in the QA report                                           |
| SC-005                                   | T2, T3, T5     | e2e SC-005                                                                                                           |
| SC-006                                   | T2, T5         | e2e SC-006                                                                                                           |
| PB-1 (Flat fallback keeps 0005 and 0032) | T5             | the 6 migrated Flat e2e files, `floors-list`, `next-waiting` pass through the fallback                               |
| PB-2 (speed check unchanged)             | T2, T3, T5     | `scene-check.spec.ts` unchanged and passing; e2e PB-2 canvas size, clip, opacity                                     |
| PB-3 (scene unchanged)                   | all            | no diff under `I/` except `scene-state*` and `scene-check-canvas.svelte`; the Isometric and furniture e2e files pass |
| PB-4 (last view restore)                 | T1, T5         | `window-state.spec.ts`; e2e SC-001 restore part                                                                      |
| PB-5 (keys, text status, no desk action) | T5             | e2e PB-5 and accessibility; the existing desk key e2e files pass in both shows                                       |
| 0051/FR-001 (modified)                   | T1, T5         | as FR-001 and SC-001                                                                                                 |
| 0051/FR-005 (modified)                   | T2, T5         | e2e 0051/SC-003, SC-004                                                                                              |
| 0051/FR-006 (modified)                   | T2, T3, T5     | e2e SC-003; `scene-check.spec.ts`                                                                                    |
| 0051/SC-001, SC-003, SC-005 (modified)   | T5             | e2e tests of the same names                                                                                          |
| 0051/PB-1, PB-3 (modified)               | T1, T5         | as PB-1; `data-model.md` and the T1 `git grep`                                                                       |
| 0051/A12 (modified)                      | T3             | the global of D6 and `appVersionFailure`, used by e2e SC-003 and SC-005                                              |
| 0051/SC-011, Style choice, A5 (removed)  | T1, T5         | the style tests deleted; no style in the last view                                                                   |
| 0003 and 0031 Last view rows (modified)  | T1, T7         | `last-view.spec.ts`; the agent-panel living spec at ship                                                             |
| N2 (log the cause of a timeout)          | T3, T6         | `preparingCauseOf` tests; the warning text in the T3 manual run; the web inspector answer of T6                      |

Tasks without a criterion: none.

## Risks

- **e2e places and counts (D8).** The notice moves the floors down. Mitigation: T5 reads places from the building, counts without the notice, and runs each changed file twice locally before CI.
- **A slow CI start reaching 10 s.** Today some check tests of `office-isometric.spec.ts` use the real scene load, and one runs on the real clock; with the limit of D5, a CI load near 10 s would end in "cannot start". T5 moves every check test to the global of D6 or to the paused clock, on which the limit's timer does not run by itself, and keeps one real-path smoke test on the paused clock (review N1). A slow user computer can still store "cannot start" once; the notice offers "Try again", and the log names the cause (N2).
- **Preparing with no building.** If the check canvas were clipped or hidden, the check would measure less work than the real scene. Mitigation: D3 and the PB-2 e2e test.
