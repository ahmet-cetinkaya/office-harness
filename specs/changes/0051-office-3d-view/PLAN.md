---
status: in_progress
spec: specs/changes/0051-office-3d-view/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (approved on his behalf, under his delegation, after an independent review on 2026-12-12; the owner chose three.js on 2026-12-12)
approved_at: 2026-12-12
---

# Plan: Office view in an isometric style (0051)

## Summary

The Office view gets a second look for the same building: Isometric, the new default, drawn with three.js as solid rooms seen from the front and above through a fixed orthographic camera, and scrolled like the Flat building. Desks, plates, and the focus card stay HTML over the drawing, so the keyboard, the screen reader, and the tests work as in Flat. A style control in the header switches between Isometric and Flat, and the choice is stored with the last view. A Next waiting button, and the key N on a desk, move keyboard focus to the desk of the next agent that needs the user. A computer that cannot draw the scene well enough gets the Flat building and a notice with "Try again"; a short speed check at the first show after an install or an update decides, and its result is stored.

**How it is drawn:** three.js 0.187.0, used directly (no wrapper), with one canvas the size of the visible part, drawing only when something changes, and a motion tick of at most 12 frames per second while a visible character moves. The owner chose three.js (OD-1) so that moving characters can be added later; the scene keeps each character separate from its desk for that, and draws none of it now. The research recommended a lighter HTML build; its numbers stay as budgets that T4 measures before any art ([research.md](research.md)).

**What you get:**

- Isometric as the default style, with the same floors, desks, plates, keys, focus card, Floors list, search, and project choice as Flat.
- A style control (Isometric, Flat) in the Office header, stored per computer.
- Next waiting: a header button in both styles and the key N on a desk.
- The fallback to Flat with a notice, "Try again", and a stored speed check result.
- Budgets measured first in a spike and then on the reference computer: 95 percent of scroll frames at 17 ms or less, at most 50 MB more memory than Flat, at most 1 MB added to the app.

**What it will not do:** the spec's Out of scope list: no camera move, no perspective, no camera that follows an agent, no walking characters, no data change from the scene.

**Shape of the work:** 9 tasks, one PR (`feat/0051-office-isometric`), one signed commit per task. **Effort:** L. T1, T4, and T6 get an independent `advisor` review of their diff (stored value shape; the new dependency and the scene core; the default view and its fallback).

## Goal

Every FR, SC, and PB of `specs/changes/0051-office-3d-view/SPEC.md`, proven by unit and e2e tests and by measurements, with CI green, and the change merged into the living spec `specs/office-scene/SPEC.md`.

## Context

Abbreviations: `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`, `B/` = `D/shell/building`. Read at `main` 5ed4a27 on 2026-12-12. Line numbers drift; tasks name the symbol.

- **Building:** `B/building-view.svelte` (header, floor loop, `ondeskkey`, gone-desk focus recovery, `onannounce`), `B/floor.svelte` (floor group, wall pattern, lead office and member grid, pinned CEO floor with `--pinned-height`), `B/desk.svelte` (desk `<button data-agent-id>`, roving `tabindex`, plate, bell sign, focus card, `scroll-mt-(--pinned-height,0px)`), `B/building.ts` (`buildBuilding`), `B/floor-layout.ts` (`floorLayout`, `columnsFor`, `memberRows`, `isCeoPinned`), `B/desk-focus.ts` (`deskKey`, `tabStopDesk`), `B/show-floor.ts` (`showFloor`), `B/motion.ts` (`followMotionSettings`, `trackInView`, `motionTimingOf`), `D/shell/layout-mode.ts` (`CEO_PIN_MIN_HEIGHT`).
- **Characters:** `D/shell/assets/characters/` (SVG per kind, `character-kind.ts`, `character-eyes.ts` with the eyes by status, CSS motion).
- **Last view:** `D/modules/notification/models/last-view.ts`, `D/shell/window-state.ts` (`toLastView`, `restoreWindowState`), `D/shell/window-store.svelte.ts`, `D/shell/last-view-writer.ts`, `D/shell/restore-last-view.ts`, `D/app.svelte` (`isLastViewRestored`). The server keeps `last_view` as text, checks only the documented keys, ignores unknown keys, and limits it to 1,024 bytes.
- **Needs you:** `D/modules/needs-you/models/needs-you.ts` (server order is 0008/FR-003); jump shortcut `Ctrl+Shift+J` / `Cmd+J`; a letter alone is refused as an app shortcut (`core/shortcuts/problems.ts`).
- **App version:** `getVersion` in `D/core/api/tauri-core-client.ts`, `snapshot.state.app_version`.
- **Build:** Vite 8.3.8, Svelte 5.57.3; Tauri 2.12.5 with default features, which embed the frontend compressed with brotli in the binary.
- **e2e:** `E/support/mock-core.ts` (`office.lastView` seeds `last_view`), `E/support/building-fixtures.ts`, the building specs (`office-building*.spec.ts`, `building-motion.spec.ts`, `office-scene.spec.ts`, `floors-list.spec.ts`, `layout-measure.spec.ts`, `needs-you.spec.ts`, `panel.spec.ts`, `window-restore.spec.ts`). CI runs Playwright on Linux only, with Chromium at 1440x900 against the Vite preview.
- **Rules:** desktop `svelte-check`, eslint, prettier, `bun test src`; no vendor logo, mascot, or brand color in character art (0032/FR-001); no vendor, agent, or workflow names in public text; a new dependency is at least 14 days old with an exact version; builds and tests run one at a time.

## Decisions

- **D1 One building model, two looks.** Both styles read the same `Building` from `buildBuilding`, the same Needs you items, and the same desk facts. Flat keeps its components unchanged (PB-1). Isometric is a new component tree under `B/isometric/`: a pure layout (`isometric-layout.ts`), the three.js scene (`scene.ts`, no Svelte), and `isometric-building.svelte`, which holds the canvas and an HTML overlay of desks. The overlay reuses `desk.svelte` with a `style` prop, so the button, the accessible name, the plate, the Needs you signs, the selected mark, and the focus card are the same code in both styles; in Isometric the desk does not draw its SVG character, because the canvas draws it. The keys use the rows of the isometric layout, so `deskKey`, `tabStopDesk`, and the gone-desk recovery work unchanged. A style switch keeps the project choice, the search, the selected agent, and the focused desk (FR-001), because the overlay keeps each `data-agent-id`.
- **D2 Drawing with three.js (owner, OD-1).** `three` 0.187.0 (MIT, published 2026-10-30) and, as a dev dependency for types, `@types/three` 0.187.0 (published 2026-10-30), both exact. No `@threlte/core`: its canvas runs a frame callback on every display frame while mounted (research.md), which D7 forbids. No loaders and no model files: rooms, furniture, and characters are built in code from shared low-poly geometries and flat-color materials, one directional and one ambient light, no shadow maps (a dark flat ellipse under each desk), `antialias: false`, pixel ratio at most 2. One `WebGLRenderer` and one canvas, sized to the visible part of the scroll area and kept in place with `position: sticky`. An `OrthographicCamera` at the fixed angle of the design copy (OD-2), never turned or zoomed. The scene module is loaded with a dynamic `import()`, so the first paint of the app, and Flat users, do not wait for three.js to load.
- **D3 Stored values (data-model.md).** `last_view` gains `office_style` and `scene_check`; the writer always writes both; missing or unknown values read as Isometric and "not checked". Choices made before the restore win over the stored ones (`window-store.svelte.ts`). The style control shows, and the scene and the check start, only after the last view is restored (`isLastViewRestored`).
- **D4 Layout and projection.** `isometricLayout(building, regionWidth)` returns, per floor, the room size, the lead office, the member rows (front to back), and each desk's seat in world units, plus `project(world)`, the affine map from world to overlay CSS px for the fixed camera. One function serves the canvas and the overlay, so a desk button sits on its drawn desk without reading pixels back. World units are chosen so that one unit on the projection plane is one CSS px. Each desk button covers the projected box of its desk and of its character together, so a pointer on the character's head shows the card too (FR-002). Rows further back stand higher on screen; the overlay gives front rows a higher `z-index`, so the front desk takes the pointer (FR-002). A plate's stacking order is: the focused desk, then the hovered desk, then the selected desk, then the front row. Members wrap into more rows, so there is no scroll to the side at 360 CSS px or wider (FR-002).
- **D5 Scroll and the pinned CEO floor.** The overlay is as tall as the projected building and scrolls with the page. A passive scroll listener, coalesced to one call per animation frame, moves the camera to the scroll position and renders once; a still page renders nothing. Native scroll moves the overlay at once while the canvas follows in the next frame, so plates could lag behind their drawn desks during a scroll; T4 measures this lag, and if it shows, the overlay moves inside the sticky layer by the same scroll value in the same frame as the render. When 0005/FR-003 pins the CEO floor, the overlay's CEO floor is sticky as in Flat, and the canvas draws it in a second pass with a fixed camera into the top band (scissor), so one canvas and one context serve both.
- **D6 Moving characters later (owner's reason for OD-1).** A character is a scene object with its own position, kept separate from its desk's seat; today it stands at the seat and moves only in place (D7). The overlay follows the seat, not the character. Walking, paths, or any move away from the desk are out of scope (spec) and get no code now.
- **D7 Light (FR-007, SC-009).** The scene renders only on: a scroll frame, a data change (agent added, removed, status, Needs you, selection), a resize, and a motion tick. The motion tick is one timer of at most 12 per second that runs only while the window is visible, "reduce motion" is off, and at least one character in the visible part moves; otherwise no timer runs and no frame is drawn. A character's pose is a pure function of the time and its agent id (`characterPose`, with the periods and phases of 0032/A11 and `motionTimingOf`), so there is no timer per character. The eyes change at a status change at once. Leaving the Isometric style, or the Office view, disposes every geometry, material, and the renderer, so the context and its memory are freed.
- **D8 Scene state and speed check (FR-005, FR-006).** A state machine in `B/isometric/scene-state.ts`: `preparing`, `available`, `unavailable(reason)`. It reads the stored check only through `currentSceneCheck`. Start: a stored `available` for this app version shows the scene at once; a stored `unavailable` shows Flat with the notice; no stored result runs the check. The check draws the real scene: the canvas covers the Flat building at an opacity of 0.01, `inert`, hidden from assistive technology, without pointer events, so the user sees Flat while the canvas is composited. Each check frame moves the camera one scroll step (to the end of the building, then back), renders, and reads one pixel back with `readPixels`, so the GPU finishes that frame's work inside the frame. `runSpeedCheck(frames, now, drawFrame)` takes the frame source, the clock, and the draw call as arguments, counts frames for at most 2 seconds, and passes with at least 30 frames and a median frame interval of 50 ms or less. A failed context creation is `cannot_start`; a render error is `cannot_start` during a check and a session-only loss after it (`<svelte:boundary>` catches errors while the overlay renders; a drawing runs in a display frame, where no boundary catches it, so the frame callback catches its own error and reports it through `onfailure`); `webglcontextlost` is a session-only loss (FR-005). The web view of Linux hides the renderer name and may ignore `failIfMajorPerformanceCaveat`, so the timing is the only test for software drawing; T8 proves it fails on a slow computer. "Try again" runs the check again; choosing Flat hides the notice.
- **D9 Next waiting (FR-003).** `nextWaiting(order, shownDeskIds, fromDeskId)` in `B/next-waiting.ts`. The header button has the visible and accessible name "Next waiting" (WCAG 2.5.3) and the description "Moves focus to the desk of the next agent that needs you. N on a desk does the same."; the key `n` or `N` on a desk without Ctrl, Alt, or Cmd (`isNextWaitingKey`) does the same. It starts from the desk that has, or last had, focus, moves focus only, and otherwise shows "No agent needs you." or "No agent in the current project choice or search needs you." for 5 seconds and announces it once.
- **D10 Bring into view (FR-004).** `revealDesk(element)`: focus without the browser's own scroll, then `scrollIntoView({ block: "nearest" })`, which honors the desk's scroll margin (sticky header plus pinned CEO floor). Used by the desk keys and Next waiting in both styles; the Floors list keeps `showFloor`. The stacking order of D4 keeps the focused plate on top.
- **D11 Measurements.** T4 measures on the development computer first, as a gate: the bundle delta (raw, gzip, brotli of the new chunks), the release binary delta (computed from the frontend files as the release build embeds them, brotli at quality 9, so that no release binary in use on the computer is replaced), memory with each style after 60 seconds, idle frames in 10 seconds, and scroll frame times with 100 agents. The development computer has no real display for tests, so its frame times come from a private display that draws in software and are a pessimistic trend only. T8 measures SC-007, SC-008, SC-010, and A9 on the reference computer of A8 with the packaged app, on a real display (OD-3, OD-5). Results and the computer's model go in `qa-report.md`.
- **D12 Tests.** Behavior is asserted on the HTML overlay, so most e2e tests need no pixels. Chromium in Playwright gets `--use-angle=swiftshader` and `--enable-unsafe-swiftshader` in `playwright.config.ts`, so WebGL exists in CI (drawn in software); the scene check is seeded `available` (spec A12), and the check's own e2e runs under `page.clock`. One e2e smoke reads back that the canvas drew a non-blank frame. The canvas is clear where nothing is drawn (the view background shows through, T4), so the smoke and the speed check of D8 read pixels inside a room, in the same task as the render, because the drawing buffer is not kept after it.
- **D13 Design copy (OD-2).** T3 made three mockups; the pick (mockup B, seen from the front without its side slant, OD-2) becomes `design/isometric.html` and fixes the room look and the character shapes for T5. A later change to the look is a spec change.
- **D14 Constitution check.** Desktop only; no server, wire, or schema change; one new runtime dependency (`three`, no dependencies of its own) and one dev dependency (`@types/three`), both exact and over 14 days old. `@types/three` 0.187.0 pulls `fflate` ~0.8.3, `meshoptimizer` ~1.1.1, `@dimforge/rapier3d-compat` ~0.12.0, `@tweenjs/tween.js` ~23.1.3, `@types/webxr` >=0.5.17, and `@types/stats.js` (dev only, none bundled); `fflate` ~0.8.3 would resolve to 0.8.4 (2026-12-07, too new), so `overrides` in the root `package.json` pins `fflate` to 0.8.3 (2026-05-16); the package manager reads `overrides` only at the workspace root. The resolved set in `bun.lock` is checked against the same rule and recorded in `qa-report.md`. A small local type file for the used part of three.js was the other choice; it was not taken, because hand-written types drift from the library they describe; the spec and its artifacts are committed in the same PR; public text names no vendor, agent, or workflow; builds and tests run one at a time.
- **D15 Commits.** `per-task`: one local signed commit per task on `feat/0051-office-isometric`, made from the spec branch head. Push and PR need their own go-ahead.
- **D16 How T5 draws the design copy.** Characters are pictures of the 0032 art in the scene, so the kinds and the eyes stay one source (FR-002). At scene start, each kind with each eye form (open looking down, open looking forward, half forward, half aside, closed, cross, the blink, and the faded open look) becomes one cell of one texture: the art without its laptop and with the eyes of `eye-shapes.ts`, which the Flat character also uses, drawn through an image of the SVG into a 2D canvas at twice the size. Each character is one upright picture, one instance of a mesh whose instances choose their cell, so a blink changes one number; a faded character is in a second mesh at the Flat opacity. The sleep sign is its own small picture in the `--fg` color, and it drifts as in Flat. The laptop is drawn on the desk, colored by its state. WebKitGTK 2.54.2 draws an SVG image into a 2D canvas without marking it unsafe and loads that canvas into WebGL 2 (`evidence/t5/webkit-texture-probe.txt`). The rooms are not lit: each box shows its top and its front face (the view has no side slant, so no side face shows) in the top and the front color of its tone. The warm colors of the design copy are new `--iso-*` tokens in both themes; fixed decoration colors (book spines, the picture, the lit screen) are art in `isometric/art/`. No text sits on the wood: the floor note and the caption sit on a sign or on the view background. The floor sign hangs at the top left of the back wall, and the window strips start past it. Rectangles of furniture (window frames, sills, shelves, books, the rug, plank lines) are more boxes from the layout; plants and the picture have one shape each, drawn as instances.

## Scope

In: D1 to D16, the tests named per task, the spike and the reference measurements, the living spec merge, and the archive move at ship.

Out: the spec's Out of scope list (including walking characters); any server or wire change; `@threlte/*` and three.js add-ons, loaders, or post-processing.

## Tasks

### T1 Stored style and check result (D3) (committed)

Files: `D/modules/notification/models/last-view.ts` (+ spec), `D/modules/notification/index.ts`, `D/shell/window-state.ts` (+ spec), `D/shell/window-store.svelte.ts` (setters; a restore keeps a style or a check that came before it), `D/shell/last-view-writer.spec.ts`, `E/panel.spec.ts` (the written `last_view` compared by `toMatchObject`), `docs/ARCHITECTURE.md`.
Tests first: `parseLastView` with each new key present, missing, unknown, malformed (including an empty app version), and with another app version; a later write of another field keeps both keys; the value stays under 1,024 bytes; an old value reads as Isometric and not checked.
Depends on: none.
Done when: `bun test src`, `svelte-check`, eslint, prettier, and `E/panel.spec.ts` pass, and an `advisor` review of the diff has no open blocking finding.

### T2 Style control, Next waiting, and bring into view (D9, D10) (committed)

Files: `B/building-view.svelte` (header: style control shown after the restore, Next waiting button with its description and status text, last focused desk, `revealDesk` for key moves), `B/next-waiting.ts` (+ spec), `B/office-style-control.svelte`, `B/show-floor.ts` (`revealDesk`), `D/app.svelte` (style props and `isLastViewRestored`).
Tests: `nextWaiting` (order, start from the focused and the last focused desk, wrap, one item, a hidden item, no item, all hidden); `isNextWaitingKey` (N in both cases, not with Ctrl, Alt, or Cmd).
Depends on: T1.
Done when: `bun test src`, `svelte-check`, eslint, prettier, and the building, panel, and restore e2e specs pass.

### T3 Design copy (D13)

Files: `specs/changes/0051-office-3d-view/design/` (three mockups now; after the pick, only `isometric.html`, its screenshot, and the README).
Depends on: none.
Done when: the owner's pick is recorded under Owner decisions and the chosen copy is committed.

### T4 Scene core and spike (D2, D4, D5, D7, D11) (committed)

Files: `src/apps/desktop/package.json` (`three` 0.187.0, `@types/three` 0.187.0), the root `package.json` (`overrides` with `fflate` 0.8.3), `bun.lock`, `B/isometric/isometric-layout.ts` (+ spec), `B/isometric/scene.ts` (renderer, camera, rooms, placeholder characters, render on demand, motion tick, dispose), `B/isometric/character-pose.ts` (+ spec), `B/isometric/motion-tick.ts` (+ spec), `B/isometric/scene-colors.ts` (+ spec; the room colors come from the theme tokens of the Flat art, so both themes work), `B/isometric/art/character-colors.ts` (character colors, art that keeps its own colors like `shell/assets/characters`, so `shell/theme/no-raw-colors.spec.ts` lists the folder), `B/isometric/isometric-building.svelte` (canvas and overlay, dynamic import), `B/floor-layout.ts` (`columnsIn` shared), `B/building.ts` and `B/floor.svelte` (the floor note text shared), `B/desk.svelte` (`sceneArt` prop), `B/building-view.svelte` (Isometric when the style is Isometric; Flat otherwise).
Steps: install the dependencies and record the resolved transitive set from `bun.lock` with each publish date; build the scene with placeholder art (one shape per character kind, plain rooms) and measure as D11 says, with 100 agents in 10 teams, plus the lag between the overlay and the canvas during a scroll (D5).
Tests: layout (rows front to back, no side scroll at 360 CSS px, the pinned CEO band, `project` maps a seat to its overlay box, and the box holds the projected bounds of the desk and the character); `characterPose` (periods, per-desk phase, still with motion off); the motion tick stops with motion off, with the window hidden, and with no moving character in view (fake timers).
Depends on: T2.
Done when: the unit tests, `svelte-check`, eslint, prettier pass; the measurements are in `qa-report.md`; each D11 number is within its budget (1 MB installed, 50 MB memory, 0 idle frames with motion off) or the miss is reported before T5 starts, for the owner to decide; and an `advisor` review of the diff has no open blocking finding.

### T5 Isometric look (D4, D6, D13)

Files: `src/apps/desktop/src/styles/tokens.css` (`--iso-*` in both themes), `shell/assets/characters/eye-shapes.ts` (+ spec; the eye forms, shared with `character.svelte`, whose markup stays the same), `shell/assets/characters/character-sources.ts` (the art files by kind, shared with `character.svelte`), `B/isometric/character-atlas.ts` (+ spec; the cells, the eye form per status and kind, the picture of a cell, the texture rectangles), `B/isometric/paint-atlas.ts` (draws the cells into a canvas), `B/isometric/sprite-material.ts` (the material that picks a cell per instance), `B/isometric/room-furniture.ts` (+ spec; where the window strips, the shelf, the picture, the rug, and the plants go), `B/isometric/furniture.ts` (the shapes of the plants and of the hill in the picture), `B/isometric/art/decor-colors.ts`, `B/isometric/art/character-colors.ts` (removed: the pictures carry the colors), `B/isometric/scene.ts`, `B/isometric/scene-colors.ts` (+ spec), `B/isometric/isometric-layout.ts` (furniture, the rug, the laptop, the character picture size), `B/isometric/character-pose.ts` (the drift of the sleep sign), `B/isometric/isometric-building.svelte` (plates, signs, the note and the caption placed per the design copy), `specs/changes/0051-office-3d-view/design/isometric.html` and `isometric.png` (the design copy, D13).
Tests: unit tests for the eyes per status and per kind; the art review of 0032/SC-007 for the new shapes.
Depends on: T3 (pick), T4.
Done when: the unit tests, `svelte-check`, eslint, prettier pass; a screenshot of the e2e fixture with 12 agents matches the design copy by review; and the T4 measurements (D11), taken again with the full art, stay within their budgets, with the new numbers in `qa-report.md`.

### T6 Scene state, fallback, and speed check (D8)

Files: `B/isometric/scene-state.ts` (+ spec), `B/isometric/scene-check.ts` (+ spec), `B/isometric/scene-check-canvas.svelte` (the unseen copy that runs the check over Flat), `B/isometric/load-office-scene.ts` (the scene loader that the building and the check share), `B/isometric/scene.ts` (`readPixel`), `B/isometric/isometric-building.svelte` (reports a failed start, a failed drawing, and a lost context), `B/building-view.svelte` (Preparing text, notice with the reason and "Try again", `<svelte:boundary>` around the scene, Flat in its place), `D/app.svelte` (the app version, and the writer of `scene_check` through `setSceneCheck`), `D/modules/notification/index.ts`.
Tests: the state machine (each start case, pass, fail on count, fail on median, `cannot_start`, a session-only loss, a context loss, "Try again", choosing Flat hides the notice, a check of another app version runs again); the check with a fake frame source, clock, and draw call (one camera step and one pixel read per frame, the copy removed at the end, the median).
Depends on: T4.
Done when: the unit tests, `svelte-check`, eslint, prettier pass, and an `advisor` review of the diff has no open blocking finding.

### T7 e2e and mock (D12; SC-001 to SC-006, SC-009, SC-011)

Files: `playwright.config.ts` (the two Chromium flags), `E/support/mock-core.ts` (default `last_view` with `scene_check: available` for the mock app version, both from one exported constant), `E/support/building-fixtures.ts` (a `style` option), the existing building specs pinned to `office_style: "flat"` (PB-1), new `E/office-isometric.spec.ts` and `E/next-waiting.spec.ts`.
Tests: default Isometric with no stored style, find and open an agent (SC-001); plates equal in both styles for 12 agents (SC-002); Unavailable seeded: Flat and the notice within 2 seconds in 10 tries, "Try again" under `page.clock` shows the scene, Flat chosen then 5 reloads with no notice (SC-003); no stored result under `page.clock` shows the Preparing text over Flat, then the scene, within 2 seconds of fake time (FR-006); a context loss forced with `WEBGL_lose_context` shows Flat and the notice within 2 seconds (FR-005); keyboard reach of 30 desks in Isometric with the plate inside the visible part and unobstructed, Enter, Space (SC-004); 20 status changes give 20 announcements in each style (SC-005); Next waiting over 5 items on 3 floors, the 6th use wraps, 0 opens, 0 items removed, and the "nobody" and "hidden" texts once each, in both styles (SC-006); with "reduce motion" emulated and with the page hidden, 0 WebGL draw calls in 10 seconds, counted by an init script that wraps `drawArrays` and `drawElements` of the WebGL contexts, so the app has no test hook (SC-009, trend); restart and round trip keep style, project choice, search, selected agent, and focused desk (SC-011); the canvas drew a non-blank frame; axe on the header, the notice, and the Isometric overlay; a 360 CSS px wide window with no side scroll and no cut-off control.
Depends on: T2, T5, T6.
Done when: the new and the changed specs pass locally, and the full Playwright suite passes in CI.

### T8 Reference measurements (D11; SC-007, SC-008, SC-010, A9)

Steps: on the reference computer (OD-3), with the packaged app on a real display (OD-5), open an office of 100 agents in 10 teams; record the show time, a 10-second scroll from top to bottom (WebKit timeline), memory of the app's processes after 60 seconds in each style, the release binary size against `main`, and the speed check median and result in three runs: with the graphics driver, with software drawing (`LIBGL_ALWAYS_SOFTWARE=1` and `WEBKIT_DISABLE_DMABUF_RENDERER=1`), and with the processor slowed (`cpulimit`) until frames pass 50 ms.
Depends on: T7.
Done when: `qa-report.md` holds each number with the computer's model; each budget is met or its miss is recorded as a deviation in the spec with the owner's decision; the slowed run fails the check and shows Flat with the reason "draws too slowly"; and if the software run passes, A9 is recorded as a deviation (the check catches a slow scene whatever the cause) and the owner is told.

### T9 Docs and ship step

Files: `specs/office-scene/SPEC.md` (the ADDED entries FR-001 to FR-007, the success criteria, the edge cases, the assumptions, the Out of scope list, the Key entities with the wording fixed: the style choice and the check result are stored in the last view, which is one per desktop app on the machine and kept in the office settings, as 0031 keeps it; and a `## History` line `- 0051-office-3d-view - <date>`; no PRESERVED line carried over), the change spec `status: shipped` with the same Key entities fix, the move of `specs/changes/0051-office-3d-view/` to `specs/changes/archive/`, `README.md` only if it describes the Office view (check first), `docs/ARCHITECTURE.md` (the Isometric scene in the desktop section), `qa-report.md`.
Depends on: T1 to T8 and the final verification below.
Done when: the living spec holds the entries and stays under 400 lines and 30 requirements, the archive path exists, `git grep -n "0051-office-3d-view"` shows no broken path, and the public-text scan (no em dash, no vendor or agent names) is clean.

## QA and evidence

- Each task records its commands and output under `.agents/work/0051-office-3d-view/evidence/`.
- Hands-on check on Linux with the packaged app in a private display: first start shows Isometric; scroll, hover, click, Next waiting, and the keys work; choosing Flat and restarting keeps Flat; a forced Unavailable shows Flat and the notice. Screenshots in the evidence folder.
- The spike numbers of T4 and the reference run of T8.
- Heavy runs go through the floor build slot one at a time.

## Final verification

1. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the Playwright files of T7 locally; the full Playwright suite in CI (Linux).
2. Rust is unchanged; CI runs its gates as usual, including the Tauri build.
3. Every row of the Traceability table has its evidence.
4. The hands-on check, the T4 spike, and the T8 measurements.
5. The ship step (T9), then `/ac:verify`.

## Traceability

| ID     | Tasks          | Evidence                                                                                                                                                              |
| ------ | -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-001 | T1, T2, T7     | `parseLastView` and window state tests; e2e default Isometric, switch, restart (SC-011)                                                                               |
| FR-002 | T4, T5, T7     | layout tests; e2e plates equal in both styles; 360 px no side scroll; plate size and stacking checks; design review                                                   |
| FR-003 | T2, T7         | `nextWaiting` unit tests; e2e Next waiting (SC-006)                                                                                                                   |
| FR-004 | T2, T4, T7     | e2e plate inside the visible part and unobstructed after each move (SC-004, SC-006)                                                                                   |
| FR-005 | T6, T7         | state machine tests; e2e seeded Unavailable (SC-003) and forced context loss                                                                                          |
| FR-006 | T1, T6, T7, T8 | check unit tests (camera step, pixel read, median); stored result tests; e2e Preparing under a fake clock; reference runs with driver, software, and slowed processor |
| FR-007 | T4, T7, T8     | motion tick tests; e2e 0 renders with reduce motion and hidden page (SC-009); spike and reference idle counts                                                         |
| SC-001 | T7             | e2e find and open in Isometric                                                                                                                                        |
| SC-002 | T7             | e2e 12 of 12 plates equal                                                                                                                                             |
| SC-003 | T6, T7         | e2e 10 tries, Try again, 5 reloads                                                                                                                                    |
| SC-004 | T7             | e2e 30 desks by keyboard                                                                                                                                              |
| SC-005 | T7             | e2e 20 announcements per style                                                                                                                                        |
| SC-006 | T2, T7         | unit and e2e Next waiting                                                                                                                                             |
| SC-007 | T4, T8         | spike trend; show time on the reference computer                                                                                                                      |
| SC-008 | T4, T8         | spike trend; scroll frame times on the reference computer                                                                                                             |
| SC-009 | T4, T7, T8     | motion tick tests; e2e draw call count; reference timeline                                                                                                            |
| SC-010 | T4, T8         | spike bundle, binary, and memory deltas; reference memory and binary size                                                                                             |
| SC-011 | T7             | e2e restart and round trip                                                                                                                                            |
| PB-1   | T7             | existing building specs pinned to Flat pass unchanged, plus Next waiting in Flat                                                                                      |
| PB-2   | T2, T7         | Next waiting opens, selects, and removes nothing (SC-006)                                                                                                             |
| PB-3   | T1             | only `office_style` and `scene_check` added to `last_view`; no server change                                                                                          |
| PB-4   | T7             | existing `needs-you.spec.ts`, shortcut, and Agents view specs pass                                                                                                    |
| PB-5   | T7             | e2e first start shows the Office view in Isometric                                                                                                                    |

## Risks

- **Bundle size (review NIT-2).** A minimal three.js scene measured 638 KB minified, 140 KB gzip, 114 KB brotli (research.md). Tauri embeds the frontend with brotli, so the installed delta should sit near the brotli number; T4 measures the real delta against the 1 MB of SC-010 before any art.
- **Linux drawing.** WebGL in the Linux web view can be blank, flicker, or draw in software without an error (research.md); the speed check, the context-loss path, and the fallback cover it, at the cost of the Preparing state at the first show after an install or update.
- **Overlay drift.** If the canvas and the overlay used two layouts, desks would drift from their drawings; D4 gives both one `project` function, and a unit test checks it. During a scroll the canvas may lag the overlay by a frame; T4 measures it and D5 names the fix.
- **Dev dependency weight.** `@types/three` 0.187.0 pulls dev-only packages into `node_modules` (none is bundled); D14 checks their age in `bun.lock`.
- **A failed read of the last view.** A failed `settings.get` reads as "nothing stored" (existing behavior of 0003), and the writer then stores the defaults, so a stored Flat or a failed check is lost for that start. Accepted: a failed read means the server fails, and the next check or choice stores the value again.
- **Art effort.** Low-poly art for six character kinds, desks, and rooms is the largest part of T5; the design pick fixes the look first.

## Owner decisions

- **OD-1 Three.js.** Closed 2026-12-12: the owner keeps three.js (D2), so that moving characters can be added later (D6).
- **OD-2 Design pick.** Closed 2026-12-12: the owner picked mockup B (warm office: wood floor, cream walls, window strips, plants, shelves), with one change to its angle: the view is from the front and above at one fixed tilt, not from the side, and the desks stand in a grid whose column count follows the width and whose rows grow downward as the user scrolls. So no room is slanted to the side; the projection of T4 (front and above, no slant) stays, and FR-002 holds at every width. No requirement changes. B has the most shapes of the three, so T5 shares geometry and instances for repeated parts (plants, shelves, window frames) and measures the T4 numbers again with the B art (D11).
- **OD-3 Reference computer (blocks T8).** Default, may be overturned: a computer of the A8 class (integrated graphics, 8 GB, made in the last five years); the QA report names the model.
- **OD-5 Real display.** Closed 2026-12-12: the owner allows T8 on his display at any time. Limits: the running daemon and the installed app stay as they are, no other process is stopped, the shared release binary is not overwritten (the packaged build comes from this change's own output path), each run is short, and every window that T8 opens is closed.
- **OD-4 Spec approval.** Closed 2026-12-12: the owner's answers set the direction, and the spec was approved on his behalf after an independent review; he may overturn it.
