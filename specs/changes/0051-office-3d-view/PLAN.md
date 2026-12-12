---
status: draft
spec: specs/changes/0051-office-3d-view/SPEC.md
commits: per-task
---

# Plan: Office view in an isometric style (0051)

## Summary

The Office view gets a second look for the same building: Isometric, the new default, drawn as solid rooms seen from the front and above, and scrolled like the Flat building. A style control in the header switches between Isometric and Flat, and the choice is stored with the last view. A Next waiting button, and the key N on a desk, move keyboard focus to the desk of the next agent that needs the user, in the order of Needs you. A computer that cannot draw the Isometric style well enough gets the Flat building and a notice with "Try again"; a short speed check at the first show after an install or an update decides, and its result is stored.

**Recommendation on how to draw: no three.js.** The view never turns, so no behavior needs a 3D engine. The Isometric style reuses the existing HTML building (real buttons, SVG characters made once, CSS motion that already stops when idle or hidden) with new isometric art. A minimal three.js scene measured 638 KB minified (140 KB gzip, 114 KB brotli), needs a WebGL context that the Linux web view can draw in software without telling the app, and still needs the HTML layer for the keyboard and the screen reader. Evidence: [research.md](research.md). The owner named three.js, so implementation waits for his word (OD-1). If he keeps three.js, D2-A replaces D2 and only T4 and T5 change.

**What you get:**

- Isometric as the default style, with the same floors, desks, plates, keys, focus card, Floors list, search, and project choice as Flat.
- A style control (Isometric, Flat) in the Office header, stored per computer.
- Next waiting: a header button in both styles and the key N on a desk.
- The fallback to Flat with a notice, "Try again", and a stored speed check result.
- Budgets measured on the reference computer: 95 percent of scroll frames at 17 ms or less, at most 50 MB more memory than Flat, at most 1 MB added to the app.

**What it will not do:** the spec's Out of scope list: no camera move, no 3D style with perspective, no camera that follows an agent, no data change from the scene.

**Shape of the work:** 8 tasks, one PR (`feat/0051-office-isometric`), one signed commit per task. **Effort:** M (L if the owner keeps three.js). T1 and T5 get an independent `advisor` review of their diff (stored value shape; the default view and its fallback).

## Goal

Every FR, SC, and PB of `specs/changes/0051-office-3d-view/SPEC.md`, proven by unit and e2e tests and by measurements on the reference computer, with CI green on Linux, macOS, and Windows, and the change merged into the living spec `specs/office-scene/SPEC.md`.

## Context

Abbreviations: `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`, `B/` = `D/shell/building`. Read at `main` 5ed4a27 on 2026-12-12. Line numbers drift; tasks name the symbol.

- **Building:** `B/building-view.svelte` (header with `h1`, `ProjectSwitcher`, `AgentSearch`, rendered only while the office has agents; floor loop; `ondeskkey`; gone-desk focus recovery; `onannounce` prop), `B/floor.svelte` (floor group, wall SVG pattern, lead office and member grid, pinned CEO floor), `B/desk.svelte` (desk `<button data-agent-id>`, roving `tabindex`, plate, bell sign, focus card, `scroll-mt-(--pinned-height,0px)`), `B/desk-art.svelte`, `B/plant.svelte`, `B/floors-list.svelte`, `B/building.ts` (`buildBuilding`), `B/floor-layout.ts` (`isCeoPinned`), `B/desk-focus.ts` (`deskKey`, `tabStopDesk`, `deskGoneAnnouncement`), `B/show-floor.ts` (`showFloor`), `B/motion.ts` (`followMotionSettings`, `trackInView`, `motionTimingOf`), `D/shell/layout-mode.ts` (`CEO_PIN_MIN_HEIGHT`).
- **Characters:** `D/shell/assets/characters/character.svelte` (SVG art from `import.meta.glob("./*.svg", { query: "?raw" })`, eye overlay, CSS keyframes gated by `body:not(.motion-off) [data-in-view="true"]`), `character-kind.ts`, `character-eyes.ts`, `eye-anchors.ts`, six SVG files.
- **Last view:** `D/modules/notification/models/last-view.ts` (`LastView`, `parseLastView`), `D/shell/last-view-writer.ts` (throttled writer), `D/shell/restore-last-view.ts`, wiring in `D/app.svelte`. The server keeps `last_view` as text, checks only the documented keys, ignores unknown keys, and limits it to 1,024 bytes (`holds_the_documented_shape`, `LAST_VIEW_MAX_BYTES` in `src/modules/agent/domain/src/value_objects/settings.rs`).
- **Needs you:** `D/modules/needs-you/models/needs-you.ts` (`readItems`, server order is 0008/FR-003), `state/needs-you-controller.ts` (`takeTop`), the building gets a `NeedsYouSnapshot` prop. Jump shortcut: `core/shortcuts/actions.ts` (`jump`, `Ctrl+Shift+J`, `Cmd+J`); a letter alone is refused as an app shortcut (`core/shortcuts/problems.ts`).
- **Announcements:** `D/shared/ui/announcer.svelte` (polite live region), reached from the building through `onannounce`.
- **App version:** `getVersion` in `D/core/api/tauri-core-client.ts`, `snapshot.state.app_version`.
- **e2e:** `E/support/mock-core.ts` (`office.lastView` seeds `settings.get` for `last_view`; `settings.set` refuses a value over 1 KiB), `E/support/building-fixtures.ts`, building specs `office-building.spec.ts`, `office-building-use.spec.ts`, `office-building-timed.spec.ts`, `office-building-art.spec.ts`, `building-motion.spec.ts`, `office-scene.spec.ts`, `office.spec.ts`, `floors-list.spec.ts`, `layout-measure.spec.ts`, `needs-you.spec.ts`. Playwright runs Chromium at 1440x900 against the Vite preview.
- **Rules:** desktop `svelte-check`, eslint, prettier, `bun test src`; no vendor logo, mascot, or brand color in character art (0032/FR-001); no vendor, agent, or workflow names in public text; archived specs are not edited; builds and tests one at a time.

## Decisions

- **D1 One building, two looks.** `style: "isometric" | "flat"` is a prop of `building-view.svelte` that passes to `floor.svelte`, `desk.svelte`, `desk-art.svelte`, and `character.svelte`. The same components, keys, focus card, Floors list, and floor model serve both styles, so FR-002's "same floors, desks, order, labels" holds by construction and a style switch keeps the project choice, the search, the selected agent, and the focused desk (FR-001): the desk buttons keep their `data-agent-id`, and focus is put back on the same id after the switch.
- **D2 How to draw (recommended, OD-1).** Isometric is HTML, CSS, and SVG art made once, seen from the front and above without perspective: each floor is a room with a floor plane, a back wall, and its desks in rows; rows further back stand higher and are drawn first, so the front row covers them and takes the pointer (FR-002). No new dependency. No `backdrop-filter`; `will-change` only on elements that animate; no script per scroll frame. Plates stay HTML text of at least 11 CSS px (FR-002); a plate's stacking order is: the focused desk, then the hovered desk, then the selected desk, then the front row (CSS `z-index` from state).
- **D2-A If the owner keeps three.js.** `three` 0.187.0 and `@threlte/core` 8.7.0 (both over 14 days old on 2026-12-12; `@threlte/extras` is not used, as it pulls text, camera, and physics packages the view does not need). One canvas the size of the visible part, an `OrthographicCamera` that follows the scroll position, drawing on demand plus a loop of at most 12 frames per second while a character moves, and the same HTML desks and plates over the canvas, kept in step on each scroll frame. `webglcontextlost` makes the scene Unavailable (`lost`). T4 and T5 change; T4 starts with a measured spike (scroll frames, memory, and the bundle delta against SC-008 and SC-010) before any art.
- **D3 Stored values (data-model.md).** `last_view` gains `office_style` and `scene_check`; the writer always writes both; missing or unknown values read as Isometric and "not checked". The style is known before the Office view first draws: the building waits for the restored last view, which the app already reads at start, so the user never sees one style replaced by the other at start (except the Preparing state of FR-006).
- **D4 Scene state.** A small state machine in `B/scene-state.ts`: `preparing`, `available`, `unavailable(reason)`. Start: a stored `available` for this app version shows the scene at once; a stored `unavailable` shows Flat with the notice; no stored result runs the check. The check (FR-006) must make the web view paint the scene on every frame, because a hidden or fully covered building may not be painted at all, and then `requestAnimationFrame` runs at the display rate on any computer. So the check puts the Isometric copy over the Flat building in the scene area at an opacity of 0.01, `inert`, hidden from assistive technology, and without pointer events: the user still sees Flat, but the copy is painted. Each check frame scrolls the copy's own scroll area by one step (to its end, then back), so each frame paints a new part of the building with its idle motion running, not a cached picture. `runSpeedCheck(frames, now)` takes the frame source and the clock as arguments (by default `requestAnimationFrame` and `performance.now`), counts frames for at most 2 seconds, and passes with at least 30 frames and a median frame interval of 50 ms or less. The copy is removed after the check. A render failure of the Isometric building, caught by `<svelte:boundary>`, is `cannot_start` during a check and a session-only loss after it (FR-005). "Try again" runs the check again. Choosing Flat hides the notice (US3 scenario 4).
- **D5 Next waiting (FR-003).** A pure function `nextWaiting(order, shownDeskIds, fromDeskId)` in `B/next-waiting.ts` returns the next desk id or a "none" reason (`nobody` or `hidden`). `building-view.svelte` remembers the desk that last had keyboard focus (`focusin` on desks). The header button (text "Next waiting", accessible name "Go to the next agent that needs you") and `deskKey` for `n` and `N` without modifiers call it; the result focuses the desk (focus shows its card) or shows a status text beside the button for 5 seconds and announces it once through `onannounce`: "No agent needs you." or "No agent in the current project choice or search needs you." The action never opens, selects, or dismisses.
- **D6 Bring into view (FR-004).** One helper `revealDesk(element)` used after every keyboard focus move (keys, Next waiting, Floors list): `scrollIntoView({ block: "nearest" })` with the pinned CEO floor height as scroll margin (the existing `scroll-mt` rule), and the plate stacking order of D2 so no plate covers the focused plate.
- **D7 Light (FR-007, SC-009).** No `requestAnimationFrame` loop outside the check of D4. The motion of 0032/FR-005 and 0005/FR-009 stays CSS, gated as today by `motion-off` and `data-in-view`, so the scene draws nothing while still with "reduce motion" on, and nothing while hidden.
- **D8 Design copy (OD-2).** Before T4 builds art, T3 makes two or three static mockups of the Isometric style (HTML and SVG, original art, 12 agents in 3 teams), the owner picks one, and the chosen copy is committed as `design/isometric.html` beside the spec. A later change to the look is a spec change.
- **D9 Measurements (OD-3).** SC-007, SC-008, SC-010, and the 50 ms value of A9 are measured on the reference computer of A8 with the packaged app: frame times from a WebKit timeline recording while scrolling a building of 100 agents in 10 teams; memory as the sum of the app's processes (resident set) with each style after 60 seconds; app size as the difference of the built frontend between `main` and the branch. Results and the model of the computer go in `qa-report.md`. CI and the private Xvfb runs give only trend numbers, because they draw in software.
- **D10 Constitution check.** Desktop only; no server, wire, or schema change; no new dependency under D2; the spec and its artifacts are committed in the same PR; public text names no vendor, agent, or workflow; builds and tests run one at a time in the floor slot.
- **D11 Commits.** `per-task`: approval of this plan authorizes one local signed commit per task on `feat/0051-office-isometric`, made from the spec branch head. Push and PR need their own go-ahead.

## Scope

In: D1 to D11, the tests named per task, the measurements, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list; any server or wire change; three.js unless the owner keeps it (OD-1).

## Tasks

### T1 Stored style and check result (D3)

Files: `D/modules/notification/models/last-view.ts` (`office_style`, `scene_check`, parse rules), `D/shell/last-view-writer.ts`, `D/shell/restore-last-view.ts`, `D/app.svelte` wiring, `docs/ARCHITECTURE.md` (the last view line).
Tests first: `parseLastView` with each new key present, missing, unknown, malformed, and with another app version; a write of another field keeps both keys; the value with both keys stays under 1,024 bytes; an old value without them reads as Isometric and not checked.
Depends on: none.
Done when: `bun test src`, `svelte-check`, eslint, prettier pass, and an `advisor` review of the diff has no open blocking finding.

### T2 Style control, Next waiting, and bring into view (D1, D5, D6)

Files: `B/building-view.svelte` (header: style control as a two-choice radio group named "Style", Next waiting button and status text, last focused desk, focus kept across a switch), `B/next-waiting.ts` (new), `B/desk-focus.ts` (`n` key), a `revealDesk` helper used by `deskKey` moves, `showFloor`, and Next waiting.
Tests: unit tests for `nextWaiting` (order of Needs you, start from the focused desk and from the last focused desk, wrap, one item, an item whose desk is hidden, no item, all items hidden); `deskKey` maps `n` and `N` only without modifiers; the style switch keeps focus on the same `data-agent-id`.
Depends on: T1.
Done when: `bun test src`, `svelte-check`, eslint, prettier pass.

### T3 Design copy (D8)

Files: `specs/changes/0051-office-3d-view/design/` (mockups, then only the chosen `isometric.html` and its screenshot).
Steps: two or three mockups of 12 agents in 3 teams, with plates, Needs you signs, a selected desk, a focused desk with its card, and the Preparing and Unavailable states; the owner picks one (OD-2).
Depends on: none (runs beside T1 and T2).
Done when: the owner's pick is recorded under Owner decisions and the chosen copy is committed.

### T4 Isometric look (D2, D7)

Files: `B/floor.svelte`, `B/desk.svelte`, `B/desk-art.svelte`, `B/plant.svelte` (style branches and CSS), `D/shell/assets/characters/` (isometric art for the six character kinds and the placeholder, original, no vendor marks; `character.svelte` picks art by style), plate stacking order.
Tests: unit tests for any new layout function (row order front to back); the art review of 0032/SC-007 for the new files.
Depends on: T2, T3, and OD-1.
Done when: `bun test src`, `svelte-check`, eslint, prettier pass, and a screenshot of the e2e fixture with 12 agents matches the design copy by review.

### T5 Scene state, fallback, and speed check (D4)

Files: `B/scene-state.ts` (new), `B/scene-check.ts` (new: frame counting and median), `B/building-view.svelte` (Preparing text, notice with reason and "Try again", `<svelte:boundary>` around the Isometric building, Flat in its place), the writer of `scene_check`.
Tests: unit tests for the state machine (each start case, pass, fail on count, fail on median, `cannot_start`, a session-only loss, "Try again", choosing Flat hides the notice) and for the median with a fake clock and fake frames; with a fake frame source, the check scrolls the copy one step per frame and removes it at the end.
Depends on: T1, T4.
Done when: `bun test src`, `svelte-check`, eslint, prettier pass, and an `advisor` review of the diff has no open blocking finding.

### T6 e2e and mock (SC-001 to SC-006, SC-009, SC-011)

Files: `E/support/mock-core.ts` (default `last_view` gains `scene_check: available` for the mock app version, so no e2e run depends on the speed of a software web view, spec A12; the mock app version and the seeded `scene_check.app_version` come from one exported constant, so a version change cannot send every run down the Preparing path), `E/support/building-fixtures.ts` (a `style` option), the existing building specs pinned to `office_style: "flat"` (PB-1), new `E/office-isometric.spec.ts` and `E/next-waiting.spec.ts`.
Tests: default Isometric with no stored style, find and open an agent (SC-001); plates equal in both styles for 12 agents (SC-002); Unavailable seeded: Flat and the notice within 2 seconds in 10 tries, "Try again" with Playwright's clock installed (`page.clock`, which fakes `requestAnimationFrame` and `performance`), so the check sees regular frames and passes without depending on the speed of the CI runner, and shows the scene, Flat chosen then 5 reloads with no notice (SC-003); no stored result, with the same clock, shows the Preparing text over Flat, then the scene, within 2 seconds of fake time (FR-006); the real check runs only in T7; keyboard reach of 30 desks in Isometric with the plate inside the visible part and unobstructed, Enter, Space (SC-004); 20 status changes give 20 announcements in each style (SC-005); Next waiting over 5 items on 3 floors, the 6th use wraps, 0 opens, 0 items removed, and the "nobody" and "hidden" texts once each (SC-006); with "reduce motion" emulated, 0 animations running on characters, and 0 with the page hidden (SC-009, trend only); restart and round trip keep style, project choice, search, selected agent, and focused desk (SC-011); axe on the header, the notice, and the Isometric building; a 360 CSS px wide window with no side scroll and no cut-off control (edge case).
Depends on: T2, T4, T5.
Done when: the new and the changed specs pass locally, and the full Playwright suite passes in CI.

### T7 Measurements on the reference computer (D9; SC-007, SC-008, SC-010, A9)

Steps: build the packaged app; on the reference computer (OD-3) open an office of 100 agents in 10 teams; record show time, a 10-second scroll from top to bottom, memory after 60 seconds in each style, and the speed check median and result in three runs: with the graphics driver, with software drawing (`LIBGL_ALWAYS_SOFTWARE=1` and `WEBKIT_DISABLE_DMABUF_RENDERER=1`), and with the processor slowed (`cpulimit`) until frames pass 50 ms; compare the built frontend size with `main`.
Depends on: T6.
Done when: `qa-report.md` holds each number with the computer's model, and each budget is met or its miss is recorded as a deviation in the spec with the owner's decision. The slowed run must fail the check and show Flat with the reason "draws too slowly". If the software run passes because the HTML build is fast enough without a driver, A9 ("catches a scene drawn in software") is recorded as a deviation: the check catches a slow scene whatever the cause, which the slowed run proves, and the owner is told.

### T8 Docs and ship step

Files: `specs/office-scene/SPEC.md` (the ADDED entries FR-001 to FR-007, the Key entities with the wording fixed (the style choice and the check result are stored in the last view, which is one per desktop app on the machine and kept in the office settings, as 0031 keeps it, not "not stored in the office"), the success criteria, the edge cases, the assumptions, the Out of scope list, the style choice and speed check result entities, and a `## History` line `- 0051-office-3d-view - <date>`; no PRESERVED line carried over), the change spec `status: shipped`, the move of `specs/changes/0051-office-3d-view/` to `specs/changes/archive/`, `README.md` only if it describes the Office view (check first), `qa-report.md`.
Depends on: T1 to T7 and the final verification below.
Done when: the living spec holds the entries and stays under 400 lines and 30 requirements, the archive path exists, `git grep -n "0051-office-3d-view"` shows no broken path, and the public-text scan (no em dash, no vendor or agent names) is clean.

## QA and evidence

- Each task records its commands and output under `.agents/work/0051-office-3d-view/evidence/`.
- Hands-on check on Linux with the packaged app in a private display: first start shows Isometric; scroll, hover, click, Next waiting, and the keys work; choosing Flat and restarting keeps Flat; a forced Unavailable shows Flat and the notice. Screenshots in the evidence folder.
- The reference computer run of T7.
- Heavy runs go through the floor build slot one at a time.

## Final verification

1. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the Playwright files of T6 locally; the full suite in CI on Linux, macOS, and Windows.
2. Rust is unchanged; CI runs its gates as usual.
3. Every row of the Traceability table has its evidence.
4. The hands-on check and the T7 measurements.
5. The ship step (T8), then `/ac:verify`.

## Traceability

| ID     | Tasks          | Evidence                                                                                                                                                             |
| ------ | -------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-001 | T1, T2, T6     | `parseLastView` and writer tests; e2e default Isometric, switch, restart (SC-011)                                                                                    |
| FR-002 | T2, T4, T6     | e2e plates equal in both styles; 360 px no side scroll; plate size and stacking checks; design review                                                                |
| FR-003 | T2, T6         | `nextWaiting` unit tests; e2e Next waiting (SC-006)                                                                                                                  |
| FR-004 | T2, T6         | e2e plate inside the visible part and unobstructed after each move (SC-004, SC-006)                                                                                  |
| FR-005 | T5, T6         | state machine tests; e2e seeded Unavailable (SC-003)                                                                                                                 |
| FR-006 | T1, T5, T6, T7 | check, scroll step, and median unit tests; stored result tests; e2e Preparing with a fake clock; reference computer runs with driver, software, and slowed processor |
| FR-007 | T4, T6, T7     | e2e reduce motion and hidden page (SC-009); timeline recording shows no idle frames                                                                                  |
| SC-001 | T6             | e2e find and open in Isometric                                                                                                                                       |
| SC-002 | T6             | e2e 12 of 12 plates equal                                                                                                                                            |
| SC-003 | T5, T6         | e2e 10 tries, Try again, 5 reloads                                                                                                                                   |
| SC-004 | T6             | e2e 30 desks by keyboard                                                                                                                                             |
| SC-005 | T6             | e2e 20 announcements per style                                                                                                                                       |
| SC-006 | T2, T6         | unit and e2e Next waiting                                                                                                                                            |
| SC-007 | T7             | show time on the reference computer                                                                                                                                  |
| SC-008 | T7             | scroll frame times on the reference computer                                                                                                                         |
| SC-009 | T6, T7         | e2e trend; timeline recording on the reference computer                                                                                                              |
| SC-010 | T7             | memory per style and frontend size difference                                                                                                                        |
| SC-011 | T6             | e2e restart and round trip                                                                                                                                           |
| PB-1   | T6             | existing building specs pinned to Flat pass unchanged, plus Next waiting in Flat                                                                                     |
| PB-2   | T2, T6         | Next waiting opens, selects, and removes nothing (SC-006)                                                                                                            |
| PB-3   | T1             | only `office_style` and `scene_check` added to `last_view`; no server change                                                                                         |
| PB-4   | T6             | existing `needs-you.spec.ts`, shortcut, and Agents view specs pass                                                                                                   |
| PB-5   | T6             | e2e first start shows the Office view in Isometric                                                                                                                   |

## Risks

- **Bundle size (review NIT-2).** Under D2 no library is added; the art and CSS are measured in T7. Under D2-A, three.js alone measured 638 KB minified, 140 KB gzip, 114 KB brotli in a minimal scene (research.md); T4 measures the real delta first, against the 1 MB of SC-010.
- **Linux drawing (D2-A only).** WebGL in the Linux web view can be blank, flicker, or draw in software without an error (research.md); the speed check and the fallback cover it, at the cost of the Preparing state at the first show.
- **Art effort.** Isometric art for six character kinds, desks, and rooms is the largest part of T4; T3 fixes the look first so the art is made once.

## Owner decisions

- **OD-1 Three.js or not (blocks T4 and T5).** The plan recommends against three.js (research.md). Open: the owner decides; implementation starts only after his word.
- **OD-2 Design pick (blocks T4).** Open: the owner picks one of the T3 mockups. If his answer "should be similar to this" pointed at a reference, T3 follows it.
- **OD-3 Reference computer (blocks T7).** The owner accepted "a laptop of the last five years with integrated graphics and 8 GB" (spec A8). Open: which physical computer runs T7.
- **OD-4 Spec approval.** Closed 2026-12-12: the owner's answers set the direction, and the spec was approved on his behalf after an independent review; he may overturn it.
