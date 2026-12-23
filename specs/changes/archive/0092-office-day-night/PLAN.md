---
status: completed
spec: specs/changes/archive/0092-office-day-night/SPEC.md
commits: per-task
approved_by: ahmet-cetinkaya (on the owner's behalf; the plan passed an independent review before the build; the owner may overturn it)
approved_at: 2026-12-20
---

# Plan: A day look and a night look for the Office view (0092)

## Summary

The Office scene gets a day look and a night look that follow the local clock, a one-hour change in 60 one-minute steps at dawn and dusk, lamps that switch on at 18:30 and off at 06:30, and an "Office light" card in Settings, Appearance ("Follow the time of day", "Always day", "Always night").

**What you get:**

- A pure look model: the phase and the step of a local time, and the look for the Office light choice and a forced-colors mode (`office-look.ts`).
- The look in the scene with no new draw call: one light strength for the whole scene, the sky color on the window panes, and one new material for the lamp shades that glows while the lamps are lit.
- A minute watch that asks for a frame only when the look changes, so the idle scene keeps 0 frames and dusk adds 60 frames in one hour.
- An `office-light` module beside the theme choice: model, service, Settings card, saved per OS user in the webview storage.
- A test observable for the drawn look, `data-office-look` and `data-office-lamps` on the building element, which is not in the accessibility tree (review note N2).
- A contrast test for 2 themes x 124 looks over every contrast item, and e2e tests for SC-001 to SC-006.

**Why this approach:** the scene already lights every lit part with one ambient light and one direct light, so a night look is one strength factor on those two lights. The factor scales every lit color the same way, so the back wall, the floor, and every mascot keep the same night to day ratio (FR-002) and the top, front, and sides keep their order (FR-005). The sky and the lamps are the only colors that change on their own. The watch reads the clock once a minute and draws only on a change, which meets 0051/SC-009 as modified.

**What it will not do:** the spec's Out of scope list. No sun, moon, stars, weather, shadows, light pools, new props, theme change by time, or free hours.

**Shape of the work:** 9 tasks, one PR. **Effort:** Medium.

**Main risk:** contrast in the light theme. A darker scene lowers the contrast of dark text and marks that lie over it (the floor caption, the Needs you ring, the signal). T2 measures every item in every step and fixes a failing item by the ink rule of D6 before any scene code lands.

**Decisions taken for the owner:** D2 night light share 0.5, D4 sky colors, D5 lamp glow, D6 ink rule, D10 e2e default "Always day". The owner reviews the stills of T9 (A9) before the PR leaves draft.

## Goal

Every FR, SC, and PB of `specs/changes/active/0092-office-day-night/SPEC.md`, proven by unit tests, e2e tests, and the owner's review of the stills, with CI green on Linux, macOS, and Windows, and the change merged into its living specs.

## Context

Abbreviations: `D/` = `src/apps/desktop/src`, `I/` = `D/shell/building/isometric`, `E/` = `src/apps/desktop/e2e`. Read on 2026-12-20 at `5d85e84` (base `912dde0` plus the specs layout migration).

- **Scene and light:** `I/scene.ts` `createOfficeScene` builds one `Scene` with `lightsOf()` (`:192-199`): an `AmbientLight` at `AMBIENT_LIGHT_SHARE * PI` and a `DirectionalLight` at `DIRECT_LIGHT_SHARE * PI` from `LIGHT_DIRECTION` (`I/light.ts`). Lit materials are `MeshLambertMaterial`: `material` (boxes), `glassMaterial`, `propMaterial` (vertex colors, all props), `mascotMaterial`, `fadedMascotMaterial` (`:221-243`), each passed to `seeInFloorView`. Eyes and the sleep sign use the unlit `spriteMaterial` (`I/sprite-material.ts`); the sleep sign is tinted with `colors["sleep-sign"]` (`--fg`) in `paint()` (`:509-518`).
- **Colors:** `I/scene-colors.ts` maps each `TokenTone` to a theme token (`pane` -> `--pane`, `wall` -> `--iso-wall`, `floor` -> `--iso-floor`, `desk` -> `--desk-t`, `laptop` -> `--lap-k`, `sleep-sign` -> `--fg`, ...) and adds the fixed `DECOR_COLORS` (`I/art/decor-colors.ts`, `paper`, `screen-lit`, ...). `sceneColorsOf(getComputedStyle(canvas))` reads them. Tokens live in `D/styles/tokens.css`: dark values in `:root` (`:17-78`), light values in `:root[data-theme="light"]` (`:86-145`). `paint()` sets each box instance color from `colors[box.tone]` and tints the round props by `ROUND_PROP_TONES` (`I/furniture.ts:139-145`: `lamp-shade` -> `paper`, `desk-lamp-shade` -> `laptop`, `lamp-base` -> `laptop`).
- **Props:** `placeProps` makes one instanced mesh per `PropKind` with `propMaterial` (`scene.ts:313-331`); the floor lamp shade and the desk lamp shade are their own kinds (`lamp-shade`, `desk-lamp-shade`), so they are already separate meshes.
- **Render loop:** `I/isometric-building.svelte`. Draw on demand: `requestFrame()` puts one `requestAnimationFrame(drawFrame)`; `drawFrame` returns while `document.hidden`; `drawScene` calls `scene.draw` and sets the motion tick (`createMotionTick`, `I/motion-tick.ts`, at most 12 frames per second). Frames are asked by the content key effect, a `MutationObserver` on `data-theme` and `data-icon-color` (calls `setColors`), the view key, scroll, resize, density, the reduced-motion query, focus, and `visibilitychange` (draws once on show). The canvas is `aria-hidden="true"`; the root `div[data-isometric-building]` has no role.
- **Clocks for tests:** `TickClock` (`I/motion-tick.ts:9-13`) and `fakeClock()` (`I/fake-clock.ts`).
- **Theme choice (pattern for the Office light):** `D/modules/theme-choice/` with `models/theme-choice.ts` (choices, default, key `office-harness.theme`, `readSavedThemeChoice`, `saveThemeChoice`), `services/theme-choice-service.ts` (a store, `startThemeChoice()`, `pickThemeChoice()`), `components/theme-choice-section.svelte` (native radios in a `radiogroup`, save failed text), `index.ts`. `D/main.ts:19` calls `startThemeChoice()` before the mount. `D/shared/browser-storage` gives the storage.
- **Settings:** `D/modules/panel/views/settings-view.svelte`: the Appearance heading (`:46-50`, description "Light or dark, and the colors of the app icon and the window."), then `<ThemeChoiceSection />` and `<IconColorSection />` (`:122-123`). `E/icon-color.spec.ts` asserts the description text.
- **Contrast:** `D/shared/contrast.ts` (`relativeLuminance`, `contrastRatio`). `D/shell/theme/contrast.spec.ts` and `I/signal-contrast.spec.ts` read `tokens.css` as text with the `DARK_BLOCK` and `LIGHT_BLOCK` patterns. `I/signal-color.ts` `signalColorOf(accent, floor)` mixes the accent toward white or black until 3:1 against the floor token; its hex helpers `channelsOf`, `hexOf`, `mixed` are private.
- **Overlay contrast items:** `D/shell/building/desk.svelte`: plate `bg-plate border-plate-line text-fg` or selected `bg-pri text-pri-ink`, the Needs you ring `outline-acc outline-dashed` outside the plate, the Needs you badge `bg-acc`; floor sign `bg-sign border-sign-line`; floor note `bg-sign text-mut`; floor caption `text-mut` and `text-fg` with no background (`isometric-building.svelte` floor snippet); the sleep sign; the signal of 0081 (`I/signal-layer.svelte`, `signalColorOf`).
- **Unit tests:** `bun test src scripts` (`bun:test`, `*.spec.ts` beside the code). No unit test builds the WebGL scene.
- **e2e:** Playwright, Chromium with SwiftShader WebGL (`playwright.config.ts`). `E/support/window-fixtures.ts` `openWindow` calls `installMockCore` (`E/support/mock-core.ts:766` has its `addInitScript`). `E/office-isometric.spec.ts` counts drawn frames with no app hook (`countDrawnFrames`, `framesDrawnIn`, `:146-192`), keeps drawings (`keepDrawings`), reads pixels, uses `page.clock`; `E/support/isometric-fixtures.ts` has `setPageHidden`, `pauseClock`, `runClockUntil`. CI runs in UTC, so the real clock is in the night phase from 19:00 to 06:00 UTC.
- **Living specs:** `specs/living/office-isometric/SPEC.md` (0051, 0070, 0072; its 0051 Out of scope names "any day and night or weather effect"), `specs/living/settings-and-about/SPEC.md` (0049/FR-001). `docs/ARCHITECTURE.md:524-556` lists the desktop modules.
- **Gates:** in `src/apps/desktop`: `bun test src scripts`, `bun run check` (svelte-check), `bun run lint`, prettier, `bun run e2e`; commit text checked with `scripts/check-commit-msg.sh` once it is on the base (it is not at `912dde0`), else by hand: conventional prefix, no em dash, no trailer. Heavy runs one at a time.

No design artifact is written: the change has no data model, no request, and no external contract (the saved value is a webview storage entry, as for the theme choice).

## Decisions

- **D1 Look model.** `I/office-look.ts` exports `phaseAt(time: Date): { phase: "dawn" | "day" | "dusk" | "night"; minute: number }` from `getHours()` and `getMinutes()` of the local time, and `officeLookOf({ time, officeLight, isForcedColors }): OfficeLook` with `OfficeLook = { step: number; areLampsLit: boolean }`. `step` counts toward night: 0 is the day look, 60 the night look. Dusk minute m gives `step = m + 1`, lamps lit from m = 30. Dawn minute m gives `step = 59 - m`, lamps lit while m < 30. So 18:59 and 19:00 give the same look (60, lit), and 06:59 and 07:00 give (0, unlit) (Terms, Step). Forced colors give (0, unlit); "Always day" (0, unlit); "Always night" (60, lit). `lookKeyOf(look)` is `"day"`, `"night"`, or `"step-<n>"`, plus the lamp state, and is the only change test.
- **D2 Night light.** One `NIGHT_LIGHT_SHARE = 0.55` in `I/light.ts` (0.5 in the first build; raised by the owner review so the night is less dark). The scene multiplies both light strengths by `lightShareOf(step) = 1 - (1 - NIGHT_LIGHT_SHARE) * step / 60`. Lambert shading is linear in the light, so the rendered linear color of every lit part scales by the same factor: back wall and floor at 50 percent of their day luminance (FR-002 asks at most 60), each mascot at the same ratio as the back wall (FR-002 asks at least), and the top, front, and side shades keep their order (FR-005). T2 may lower the value to no less than 0.35 if a contrast item needs it; it may not go above 0.6.
- **D3 Where the look enters the scene.** `OfficeScene.setLook(look)` sets the two light strengths, the pane instance colors, and the lamp glow, and the view calls it before `draw` when `lookKeyOf` changed. The `SceneFrame` and `draw` stay as they are, so the speed check (`scene-check-canvas.svelte`) draws the day look with no change.
- **D4 Sky (replaced by D15 after the owner review of 2026-12-20).** The panes take a sky color instead of `--pane` while `step > 0`: `skyColorOf(colors, step)` mixes in sRGB from `--pane` (day) to `--iso-sky-dusk` at step 30, then to `--iso-sky-night` at step 60. The panes stay in the lit box material, so the light share also dims them. New tokens: dark theme `--iso-sky-dusk: #5a3f3a`, `--iso-sky-night: #121a2c`; light theme `--iso-sky-dusk: #e3b48f`, `--iso-sky-night: #26324f`. Starting values; T2 may change them within A6 (warm at dawn and dusk, dark blue at night).
- **D5 Lamps.** A new `lampShadeMaterial` (Lambert, vertex colors, in `litMaterials`) for the `lamp-shade` and `desk-lamp-shade` meshes. Lit means `emissive` = `--iso-lamp-glow` (dark `#ffc66b`, light `#ffb347`) at `LAMP_GLOW_INTENSITY = 0.6`; unlit means black emissive, which is today's look. The glow adds the same light to each face, so the faces keep different shades as long as no channel reaches 255; T2 checks that each lit face is brighter than the same face by day and below 255 in every channel. No new mesh and no new draw call: the shades already have their own meshes.
- **D6 Ink rule for contrast items.** The day look of the scene stays as today. An overlay or in-scene item that fails FR-005 in some look and step gets one new ink per theme, used in every look, so no ink changes with the time: the nearest color of the same hue that passes against every Behind color of all 124 looks (the mixing of `signalColorOf`, moved to `D/shared/color-mix.ts`). If no ink of that hue passes, the item gets the `bg-sign` backing that the floor note already has. Each change is a token in `tokens.css` and a row of the contrast test. For the signal, `signalColorOf` takes the day and the night floor and returns the mix that passes against both, and the test covers the steps between.
- **D7 Minute watch.** `I/look-watch.ts` `createLookWatch(clock: LookClock, onminute: () => void)` with `LookClock = TickClock & { localTime(): Date }`. While the window shows and the Office light is "Follow the time of day", it holds one timer to the start of the next local minute (`60_000 - seconds * 1000 - ms`, plus 50 ms so the minute has turned), calls `onminute`, and sets the next one. `onminute` computes the look and calls `requestFrame()` only when its key differs from the drawn key. A timer does not draw, so 0051/SC-009 and SC-003 count only real changes. After sleep the late timer fires at once; after a clock or time zone change the next timer reads the new local time; both within 1 minute (FR-006).
- **D8 Look at draw time.** `drawScene` computes the look from `new Date()`, the Office light, and `matchMedia("(forced-colors: active)")`, calls `setLook` when the key changed, draws, then writes the drawn key to the root element. A window that shows again draws one frame with the current look and never a missed step (FR-006, SC-004).
- **D9 Test observable (review note N2).** The root `div[data-isometric-building]` gets `data-office-look` (`day`, `night`, or `step-<n>`) and `data-office-lamps` (`lit` or `unlit`), written after each successful draw. A `data-*` attribute on an element with no role adds nothing to the accessibility tree, and no live region announces it (PB-2). e2e and the owner's QA read it; no product code reads it.
- **D10 e2e default "Always day".** `installMockCore` gets `officeLight?: "follow" | "day" | "night" | null`, default `"day"`, and its init script writes the saved value only when the key is empty. Every existing pixel, still, and frame test then keeps the day look whatever the CI clock says. The 0092 tests pass `null` (nothing saved, so "Follow the time of day") or a value, and pin the time with `page.clock` and `timezoneId: "UTC"`.
- **D11 Office light module.** `D/modules/office-light/`, the shape of `theme-choice`: `models/office-light.ts` (`OfficeLight = "follow" | "day" | "night"`, `OFFICE_LIGHT_CHOICES` with the labels of FR-007, `DEFAULT_OFFICE_LIGHT = "follow"`, key `office-harness.office-light`, JSON `{"officeLight": ...}`, `readSavedOfficeLight`, `saveOfficeLight`), `services/office-light-service.ts` (a readable store with `choice` and `isSaveFailed`, `startOfficeLight()`, `pickOfficeLight()`), `components/office-light-section.svelte`, `index.ts`. The shell imports only `index.ts` (ARCHITECTURE rule 1). A new module and not a second card in `theme-choice`, because the Office light is not a theme (PB-6).
- **D12 Card text.** Title "Office light", summary "The light of the office: by the time of day, or always day or night.", save failed text from FR-008, radio group named by the heading.
- **D13 One PR.** About 9 tasks in one desktop area; the spec kept one change. No phases.
- **D14 Commits per task**, as the repository's other plans; messages in Commit strategy.
- **D15 Sky picture (replaced by D19 after the owner review of 2026-12-22).** `I/sky-picture.ts` paints a small canvas with 2D calls: a vertical gradient from `SKY_COLORS` (fixed art colors in `I/art/sky-colors.ts`, the same in both themes: day zenith and horizon blues, a dusk pair, a night pair), light clouds (soft white ellipses that fade out toward step 30), and stars (a fixed list of points from a seeded sequence, so every redraw is the same picture; they fade in from step 30 to step 60 and are full at night). The scene draws every `pane` box with a `skyMaterial`: a Lambert material with black color and the canvas as `emissiveMap` at full emissive, so the light share of the look does not dim the sky and the pane shows the picture itself. The canvas is painted again, and the texture marked for upload, only when `setLook` gets another step, so there is no work between looks. No twinkle: the picture is still, which holds under reduced motion. The tokens `--iso-sky-dusk` and `--iso-sky-night` and the tones `sky-dusk` and `sky-night` of D4 are removed; `--pane` stays for the plates.
- **D16 Light pools (FR-010).** A pool is an additive, depth-tested, depth-write-free quad with a radial gradient texture and the `--iso-lamp-glow` color, one instanced mesh with one draw call, hidden while the lamps are unlit (so the day look draws what it drew before). `I/light-pools.ts` `lightPoolsOf(content)` makes the list from the scene content and nothing else: for each `lamp-shade` prop a floor pool and a back wall pool, for each `desk-lamp-shade` prop a desk top pool, and for each desk top slab (the `desk` box with the top thickness) one ceiling spot: a pool on the desk top, a pool on the floor in front of it, and, when the desk is within `WALL_REACH` of the back wall, a pool on the wall behind it. A pool sits `POOL_LIFT` over its surface, so the objects that stand on it hide it by depth. Each pool adds `POOL_STRENGTH = 0.2` of the encoded glow color at its middle (the graphics chip blends in sRGB), scaled by `poolShareOf(step)`, which grows with the dark from 0.5 at the lamp switch to 1 at night, so lamps that switch on in a bright dusk do not wash out the floor; at most 2 pools stack at a point, so the contrast test uses `MAX_STACKED_POOLS * POOL_STRENGTH * poolShareOf(step)` as the brightest pool. The ceiling spot's floor pool lies well in front of the desk, below its plate, where the floor shows; the sleep sign gets a dark rim in the atlas (D18) because it can lie over a window. The night light share is raised from 0.5 to 0.55 (D2) so the rooms are less dark; the back wall and the floor still show 55 percent of their day luminance. No prop is added and no model is drawn for a ceiling spot (PB-1).
- **D17 Dark ring ink (FR-012).** `--acc-ring` in the dark block is `#fff0cc`, a pale amber of the hue of the light theme's `#452800` (about 40 degrees); the light block keeps `#452800`. Chosen as the lightest of the amber family that still reads as the accent; the contrast against the dark day floor, the dark night floor, and the brightest pool is in the test and in the PR text.
- **D18 Contrast sets.** The Behind set of every look gains every ground and wall color under the brightest pool (`pooledColorOf`) while the lamps are lit. The window panes lie above the plates, the rings, and the focus mark, so they stay out of that set; the sleep sign, which can lie over a pane, is drawn white with a black rim in the atlas (no theme ink), and its contrast is that of white against its rim.
- **D19 Quiet sky (owner review 2026-12-22; FR-009, FR-011, SC-007).** The sky is one flat color per theme and look, from the tokens `--iso-sky-day` and `--iso-sky-night` (light theme `#b3bfc8` and `#5d6985`, dark theme `#48627a` and `#1e2533`), mixed linearly by the step, so it follows the back wall of its theme. `I/sky-picture.ts` paints three window pictures, one below the other, on one canvas: at most one cloud of three ellipses in the day cloud color of the theme, `--iso-sky-cloud` (light `#d6dde2`, 1.37:1 against its sky; dark `#5e758a`, 1.33:1; the test asks for at least 1.3:1), gone by step 30; one picture has none and 3 to 5 stars of 2 by 2 pixels (35 percent toward white, from step 30). `I/sky-material.ts` gives each pane instance its column and its window picture, so a window shows one picture across its panes and neighbors differ; the material is unlit (`MeshBasicMaterial`) and the texture has no mipmaps, which would average the stars away. The canvas is painted on a step change and on a theme change only. No new mesh and no new draw call.
- **Constitution Check.** No conflict with the project instructions: desktop code only, module boundaries kept (D11), tokens stay the one source of colors (D4, D5, D6), no new dependency, no data leaves the machine (PB-8), no em dash and no ticket keys in commit text.
- **Deferred lines of the spec:** none.

### Open decisions (the owner may overturn any; none blocks the plan)

1. D2 night share 0.5 (spec allows up to 0.6). Recommendation: keep 0.5; a darker night costs contrast in the light theme.
2. D6 an ink change for a failing item applies in the day look too. Recommendation: keep it; a time-dependent ink would be a second moving part and a mid-step flip that the steps are meant to avoid.
3. D10 existing e2e run in "Always day". Recommendation: keep; otherwise every pixel test fails on night CI runs.

## Scope

**In:** the look model, the minute watch, the scene look (light, sky, lamps), tokens, the ink rule changes that T2 finds, the Office light module and card, the Settings description, `main.ts` start, the e2e default, unit and e2e tests, `docs/ARCHITECTURE.md` module list, the living spec merge.

**Out:** the spec's Out of scope list; any change to the theme choice, the icon palettes, the mascot art, the arrangement of props; a refactor of `theme-choice` storage helpers to share with `office-light` (noted for later, not needed).

## Tasks

### T1 Look model (D1; FR-001, FR-003, FR-004 phase side)

Files: `I/office-look.ts`, `I/office-look.spec.ts`. Depends on: T3 (the `OfficeLight` type from `modules/office-light`).

- `phaseAt`, `officeLookOf`, `lookKeyOf` as D1.

Acceptance:

- For each of the 1440 minutes of a day under "Follow": 07:00 to 17:59 give step 0 unlit; 19:00 to 05:59 step 60 lit; 18:00 step 1, 18:29 step 30 unlit, 18:30 step 31 lit, 18:59 step 60 lit; 06:00 step 59 lit, 06:29 step 30 lit, 06:30 step 29 unlit, 06:59 step 0 unlit.
- Exactly 60 distinct keys change from 17:55 to 19:05 minute by minute, and 0 change from 19:00 to 19:05 (SC-003 model).
- "Always day" and "Always night" give the same look at all 1440 minutes; forced colors give the day look under each of the 3 choices.

### T2 Look colors and the contrast test (D2, D4, D5, D6; FR-002, FR-005, US2, SC-002)

Files: `I/light.ts` (`NIGHT_LIGHT_SHARE`, `lightShareOf`), `I/office-look-colors.ts` (`skyColorOf`, `litColorOf(hex, faceShade, lightShare)`: sRGB decode, times shade and share, encode; and `glowColorOf`), `I/office-look-colors.spec.ts`, `D/styles/tokens.css` (sky and glow tokens in both blocks, ink tokens D6 needs), `D/shared/color-mix.ts` (moved helpers) and `I/signal-color.ts` (uses them, takes the day and night floor), `I/signal-contrast.spec.ts` (new signature), `I/scene-colors.ts` (tones `sky-dusk`, `sky-night`, `lamp-glow`), and the overlay files whose ink changes. Depends on: T1.

- The test reads `tokens.css` as the existing contrast tests do. For each theme and each of the 124 looks (12:00, 23:00, every minute of 18:00 to 18:59 and 06:00 to 06:59) it builds the Behind set: every room tone, the sky, and the lit or unlit lamp shades, at the top, front, left, and right face shades of `light.ts` and the look's light share. An item whose Behind set is narrower (for example the floor caption never lies on the sky) names its set and the reason in the test.
- Contrast items and their inks: plate text on `--plate` and on `--pri` (own background), the floor sign and floor note text on `--sign`, the floor caption (`--mut`, `--fg`), the Needs you ring and badge (`--acc`), the focus mark (its token, read in `desk.svelte`), the sleep sign (`--fg` sprite), the signal (`signalColorOf`).

Acceptance:

- Every text item at least 4.5:1 and every other item at least 3:1 against every Behind color in 2 x 124 combinations, with D6 changes where needed and each change listed in the PR text.
- Back wall and floor at 23:00 at most 0.6 of their 12:00 luminance in both themes; each mascot base color's 23:00 to 12:00 ratio at least the back wall's (equal under D2).
- Desk top, front, and side at 23:00 give 3 different 8-bit colors in both themes (SC-002); each lit lamp face brighter than by day and below 255 in every channel.
- `signal-contrast.spec.ts` and `shell/theme/contrast.spec.ts` pass.

### T3 Office light module and Settings card (D11, D12; FR-007, FR-008, US3, PB-6, PB-8)

Files: `D/modules/office-light/{models/office-light.ts, models/office-light.spec.ts, services/office-light-service.ts, components/office-light-section.svelte, index.ts}`, `D/main.ts` (`startOfficeLight()` after `startThemeChoice()`), `D/modules/panel/views/settings-view.svelte` (card after Theme; Appearance description "Light or dark, the light of the office, and the colors of the app icon and the window."), `E/icon-color.spec.ts` (description text). Depends on: none.

Acceptance:

- Model tests: missing, empty, unparsable, non-object, and unknown values read as "follow"; a valid value reads back; a throwing storage reads "follow" and saves `false`.
- The card shows 3 native radios in a `radiogroup` named "Office light", one Tab stop, arrows move the choice, "Follow the time of day" checked with nothing saved; a refused save shows "Could not save the office light. It applies until you close the app." and keeps the pick.
- The theme choice's value and its storage entry do not change on any Office light pick.

### T4 Scene applies the look (D2 to D5; FR-002, FR-003 drawing side, FR-004, PB-4)

Files: `I/scene.ts` (`setLook`, light strengths, pane colors through `skyColorOf`, `lampShadeMaterial` for the two shade kinds, `paint()` keeps the look), `I/furniture.ts` only if the shade kinds need a flag. Depends on: T2.

Acceptance:

- `setLook` with the day look leaves every light, color, and material as before (the day look is today's scene: existing e2e pixel and still tests pass unchanged).
- Light direction unchanged, no shadow map, no new mesh per draw; the number of draw calls per frame is the same as before (checked in T6 with the frame counter's draw call count).
- `setColors` after `setLook` keeps the look (a theme change keeps the phase, FR-004).
- The `screen-lit` tone still goes only to the laptops of working agents (0089/FR-007); the look changes no tone choice of a box.

### T5 Look watch and the view wiring (D7, D8, D9; FR-001, FR-003, FR-006, PB-2, PB-3, 0051/SC-009)

Files: `I/look-watch.ts`, `I/look-watch.spec.ts`, `I/isometric-building.svelte`. Depends on: T1, T3, T4.

- The view subscribes to the Office light store and to `matchMedia("(forced-colors: active)")` `change`; each calls `requestFrame()` (FR-001 forced colors within 1 second, FR-008 within 1 second). The watch starts on show under "Follow", stops on hide, on another choice, and on destroy. `drawScene` follows D8 and writes D9's attributes.

Acceptance:

- Watch tests with `fakeClock` and a settable local time: from 17:55:00 to 19:05:00 the watch calls back once per minute at the minute start plus 50 ms; a jump of the local time by 3 hours (clock set or zone change) gives a callback within 60 s; a late timer (sleep) fires once at resume and sets the next one from the new time; no timer while stopped.
- With reduced motion on, a change of the reduced-motion setting during dusk does not add or drop a step (PB-3).

### T6 e2e default and the look tests (D9, D10; SC-001, SC-003, SC-004, SC-005, SC-006, 0051/SC-009)

Files: `E/support/mock-core.ts` (`officeLight` option), `E/office-day-night.spec.ts` (new), `E/office-isometric.spec.ts` only if a helper is exported for reuse (`countDrawnFrames`, `keepDrawings` move to `E/support/isometric-fixtures.ts`). Depends on: T5.

- All 0092 tests: `test.use({ timezoneId: "UTC" })`, `page.clock.install({ time })`, `officeLight: null` unless the test picks.
- SC-001: for each theme at 12:00 and 23:00 (`keepDrawings`), read the back wall and floor pixels of one team floor with a floor lamp and a desk lamp; 23:00 luminance at most 0.6 of 12:00; `data-office-look` is `day` / `night` and `data-office-lamps` `unlit` / `lit`; inside the art box of the desk with a desk lamp and of the floor with a floor lamp, some pixels are brighter at 23:00 than at 12:00 (only a lit shade can be), and none inside a desk without a lamp. Save the 4 stills as test attachments for the owner (A9).
- SC-003: reduced motion, 30 agents, from 17:55 to 19:05 in 70 steps of `page.clock.fastForward(60_000)` plus one display frame: exactly 60 drawn frames, one per minute from 18:00 to 18:59, `data-office-lamps` turns `lit` at 18:30, `data-office-look` is `night` at 18:59, 0 frames from 17:55 to 17:59 and from 19:00 to 19:05.
- SC-004: at 12:00 hide the page (`setPageHidden`), move the clock to 23:00, show it: the first drawn frame has `night`, and a recorder of every `data-office-look` value saw no `step-*`.
- SC-005: at 12:00 pick "Always night" in Settings, `data-office-look` is `night` within 1 s, reload, still `night` and the radio still checked, pick "Follow the time of day", `day` within 1 s; the Theme radios unchanged.
- SC-006: 3 teams; every floor's `data-furniture` and every desk's props key at 12:00 equal those at 23:00 (PB-1).
- Forced colors: `page.emulateMedia({ forcedColors: "active" })` at 23:00 under "Always night" gives `day` within 1 s, and `none` gives `night` again within 1 s.
- Accessibility: the accessibility snapshot of the Office view at 12:00 equals the one at 23:00 (PB-2).

Acceptance: the new spec passes 3 runs in a row; the full e2e suite passes with the D10 default.

### T7 Hidden window, wake, and draw budget on the real surface (FR-006, PB-7, 0051/SC-009 modified)

Files: none in product code; evidence in the PR text. Depends on: T6.

- In the desktop app on Linux, with a scratch data folder: set "Follow", set the system clock to 17:59 and watch the steps start; minimize across 18:30 and restore (current look, no catch-up); suspend the machine across a phase change if possible, else change the time zone (look within 1 minute); turn on high contrast where the OS has it (Windows CI runner screenshots or a hands-on Windows run if one is available; otherwise recorded as not run).
- Run the existing 0051/SC-007 to SC-010 and 0064/SC-006 speed tests at 23:00 (PB-7).

Acceptance: each step recorded with a screenshot or a log line; a step that could not run is recorded as not run, never as a pass.

### T8 Architecture doc (structure change)

Files: `docs/ARCHITECTURE.md` (the desktop `modules/` list gains `office-light/`, with "the Office light choice of the Settings view"). Depends on: T3.

Acceptance: the module list names `office-light/`; no other section changes.

### T9 Owner stills, living specs, ship (A9; ship step)

Files: `specs/living/office-isometric/SPEC.md`, `specs/living/settings-and-about/SPEC.md`, `specs/changes/active/0092-office-day-night/` (moves to `specs/changes/archive/`), `SPEC.md` status. Depends on: T1 to T8.

- Send the 4 stills of SC-001 and one dusk still (18:30, both themes) to the owner for the design review of A9 before the PR leaves draft.
- Ship step of the spec contract: `status: shipped`; ADDED 0092 entries and the MODIFIED 0051/FR-008, 0051/SC-009 into `office-isometric.md` (and the 0051 Out of scope line "any day and night or weather effect" gets "(day and night: 0092)"), MODIFIED 0049/FR-001 into `settings-and-about.md`, History entries in both; move the change directory to `archive/`.

Acceptance: the living specs hold the new text of each entry and only the noted parts changed (word diff); the legacy check and the link check find 0 items and 0 new broken links.

### T10 Sky picture (D15; FR-009, FR-011, US4, SC-007)

Files: `I/sky-picture.ts`, `I/sky-picture.spec.ts`, `I/art/sky-colors.ts`, `I/solid-shapes.ts` (the `sky` shape for `pane`), `I/scene.ts`, `I/scene-colors.ts`, `D/styles/tokens.css` (sky tokens removed), `I/office-look-colors.ts` (`skyColorOf` replaced by the picture's color list). Depends on: T9 of the first build.

Acceptance: a unit test paints the picture at steps 0, 30, 60 on a fake context and finds the day blues, the dusk warm horizon, and the stars only from step 30; the same picture twice for one step; `setLook` repaints only on another step; the scene keeps its draw call count except for the pane mesh moving from one material to another.

### T11 Light pools (D16; FR-010, FR-003, US5, SC-008)

Files: `I/light-pools.ts`, `I/light-pools.spec.ts`, `I/scene.ts`, `I/office-look-colors.ts` (`pooledColorOf`). Depends on: T10.

Acceptance: a unit test finds, for a floor with one floor lamp, one desk lamp, and 3 desks, the expected pools and none for a floor with no desk; the pool mesh is hidden while `areLampsLit` is false and shown in the same frame as the lamps; the day look draws no pool.

### T12 Dark ring ink (D17; FR-012, US2/S3, SC-009)

Files: `D/styles/tokens.css`, the contrast test. Depends on: T11.

Acceptance: the contrast test holds at least 3:1 for `--acc-ring` against the floor in the day look, the night look, every step, and under the brightest pool, in both themes, and at least 3:1 for `--acc-ink` on `--acc-ring`.

### T13 Contrast test and e2e for the owner review (D18; SC-007, SC-008, SC-009)

Files: `I/office-look-colors.spec.ts`, `E/office-day-night.spec.ts`. Depends on: T12.

Acceptance: the contrast test of T2 holds with the sky picture and the pools in the Behind set; e2e finds the sky in the panes (not black) at 12:00 in both themes, stars at 23:00, a pool brighter than the floor away from it at 23:00 and none at 12:00, and the existing look tests pass.

### T14 Stills v2 and the PR text (A9)

Files: none in the repository. Depends on: T13.

Acceptance: stills of the light theme and the dark theme at 12:00 and 23:00, and of the Needs you ring in the light theme by day and in the dark theme by day and by night, are made from the app by a test run, with the numbers of every changed ink in the PR text.

### T15 Quiet sky (D19; FR-009, FR-011, SC-007)

Files: `I/sky-picture.ts`, `I/sky-picture.spec.ts`, `I/sky-material.ts`, `I/sky-material.spec.ts`, `I/art/sky-colors.ts`, `I/scene.ts`, `I/scene-colors.ts`, `I/room-furniture.ts` (export of the pane count), `D/styles/tokens.css`, `E/office-day-night.spec.ts`. Depends on: T14. Commit: `feat(desktop): make the window sky quiet (0092)`.

Acceptance: the unit tests find one flat color, at most one cloud in a window, and 3 to 5 stars of one color in a window; e2e finds the theme's sky color in the panes by day and by night, stars at night, and a sky to wall contrast under 3:1; new stills for the owner.

## Commit strategy

| Commit | Tasks | Files staged                                                                                                                                                                     | Message                                                                              |
| ------ | ----- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| 1      | T3    | `D/modules/office-light/**`, `D/main.ts`, `D/modules/panel/views/settings-view.svelte`, `E/icon-color.spec.ts`                                                                   | `feat(desktop): add the Office light choice to Settings (0092)`                      |
| 2      | T1    | `I/office-look.ts`, `I/office-look.spec.ts`                                                                                                                                      | `feat(desktop): compute the look of the office from the local time (0092)`           |
| 3      | T2    | `I/light.ts`, `I/office-look-colors*.ts`, `I/scene-colors.ts`, `D/styles/tokens.css`, `D/shared/color-mix.ts`, `I/signal-color.ts`, `I/signal-contrast.spec.ts`, ink files of D6 | `feat(desktop): pick the night colors of the office and check their contrast (0092)` |
| 4      | T4    | `I/scene.ts`, `I/furniture.ts` if changed                                                                                                                                        | `feat(desktop): light the office scene by the look of the time (0092)`               |
| 5      | T5    | `I/look-watch.ts`, `I/look-watch.spec.ts`, `I/isometric-building.svelte`                                                                                                         | `feat(desktop): follow the minute of dawn and dusk in the office (0092)`             |
| 6      | T6    | `E/support/mock-core.ts`, `E/support/isometric-fixtures.ts`, `E/office-day-night.spec.ts`, `E/office-isometric.spec.ts`                                                          | `test(office): check the day and night look end to end (0092)`                       |
| 7      | T8    | `docs/ARCHITECTURE.md`                                                                                                                                                           | `docs: name the office light module in the architecture (0092)`                      |
| 8      | T9    | `specs/living/office-isometric/SPEC.md`, `specs/living/settings-and-about/SPEC.md`, `specs/changes/active/0092-office-day-night/**`, `specs/changes/archive/0092-office-day-night/**`      | `docs(specs): ship the office day and night look (0092)`                             |
| 9      | docs  | `specs/**`                                                                                                                                                                       | `docs(specs): record the owner review of the office look (0092)`                     |
| 10     | T10   | `I/sky-picture*.ts`, `I/art/sky-colors.ts`, `I/solid-shapes.ts`, `I/scene.ts`, `I/scene-colors.ts`, `D/styles/tokens.css`, `I/office-look-colors.ts`                             | `feat(desktop): show a day and a night sky in the office windows (0092)`             |
| 11     | T11   | `I/light-pools*.ts`, `I/scene.ts`, `I/office-look-colors.ts`                                                                                                                     | `feat(desktop): light the night office with warm pools from its lamps (0092)`        |
| 12     | T12   | `D/styles/tokens.css`                                                                                                                                                            | `feat(desktop): make the Needs you ring clear in the dark theme (0092)`              |
| 13     | T13   | `I/office-look-colors.spec.ts`, `E/office-day-night.spec.ts`                                                                                                                     | `test(office): check the sky, the pools, and the ring ink (0092)`                    |

T7 commits nothing. Commits are GPG signed, as every commit of this repository.

## Dependencies

- T3 first (T1 imports its `OfficeLight` type). T1 after T3.
- T2 after T1. T4 after T2. T5 after T1, T3, T4. T6 after T5. T7 after T6. T8 after T3, parallel to T4 to T6. T9 last.

## QA and evidence

- Unit: `bun test src scripts` green; the new specs `office-look`, `office-look-colors`, `look-watch`, `office-light` cover the acceptance lists above.
- Static: `bun run check`, `bun run lint`, prettier on touched files.
- e2e: `bun run e2e` full suite once, and `E/office-day-night.spec.ts` 3 runs in a row.
- Real surface: T7 in the desktop app.
- Contrast: T2 test output lists the lowest ratio per item and theme; the PR text quotes them.
- Owner: stills of T9 reviewed (A9).
- Rollback: revert the PR; the saved `office-harness.office-light` entry is ignored by an older build, so no cleanup is needed.

## Final verification

1. Plan and spec compliance: every row of Traceability has its evidence, or is recorded as not run with a reason.
2. Code quality: the diff reread with the clean code lens; no debug output; boundaries rule 1 holds (`scripts/check-boundaries.sh` if it covers the desktop).
3. Real-surface QA: T7 evidence present.
4. Scope fidelity: nothing outside Scope In; the day look of the scene unchanged (existing pixel tests pass with no change of their expected values).
5. Commit text: `bash scripts/check-commit-msg.sh --range <base> HEAD` when the script is on the base, else the hand check of Context, Gates.
6. Ship step (T9).

## Traceability

| Item        | Tasks          | Evidence                                                                  |
| ----------- | -------------- | ------------------------------------------------------------------------- |
| FR-001      | T1, T5, T6     | `office-look.spec.ts`; e2e forced colors and SC-005                       |
| FR-002      | T2, T4, T6     | `office-look-colors.spec.ts` luminance and mascot ratio; e2e SC-001       |
| FR-003      | T1, T4, T5, T6 | `office-look.spec.ts` step table; `look-watch.spec.ts`; e2e SC-003        |
| FR-004      | T2, T4, T6     | contrast test per theme; e2e theme change at 23:00 keeps `night`          |
| FR-005      | T2             | contrast test 2 x 124; desk shades                                        |
| FR-006      | T5, T6, T7     | `look-watch.spec.ts` jump and late timer; e2e SC-004; T7 hands-on         |
| FR-007      | T3             | card e2e (radios, Tab, arrows) in `office-day-night.spec.ts`              |
| FR-008      | T3, T5, T6     | model tests; e2e SC-005 and refused save                                  |
| 0051/FR-008 | T4, T2         | day look unchanged (existing tests); lamp switch only with the look       |
| 0051/SC-009 | T5, T6         | existing SC-009 e2e under D10; e2e SC-003                                 |
| 0049/FR-001 | T3             | `icon-color.spec.ts` description; card order e2e                          |
| SC-001      | T6, T9         | e2e pixels and stills; owner review                                       |
| SC-002      | T2             | contrast test                                                             |
| SC-003      | T6             | e2e frame count                                                           |
| SC-004      | T6             | e2e hidden window                                                         |
| SC-005      | T6             | e2e Office light pick and reload                                          |
| SC-006      | T6             | e2e props equal at 12:00 and 23:00                                        |
| US1/S1      | T1, T6         | e2e SC-001 at 12:00                                                       |
| US1/S2      | T1, T6         | e2e SC-001 at 23:00                                                       |
| US1/S3      | T1, T5, T6     | e2e SC-003                                                                |
| US1/S4      | T4, T6         | e2e theme change at 23:00                                                 |
| US2/S1      | T2             | contrast test, plate text                                                 |
| US2/S2      | T2             | contrast test, Needs you and signal                                       |
| US3/S1      | T3             | card e2e                                                                  |
| US3/S2      | T3, T6         | e2e SC-005                                                                |
| US3/S3      | T3, T6         | e2e SC-005                                                                |
| PB-1        | T6             | e2e SC-006                                                                |
| PB-2        | T5, T6         | D9 attributes outside the accessibility tree; snapshot equal              |
| PB-3        | T5, T6         | e2e SC-003 with reduced motion; watch test                                |
| PB-4        | T4             | light direction unchanged, no shadow                                      |
| PB-5        | T4, T6         | only the canvas changes; e2e header and Floors list colors equal at 23:00 |
| PB-6        | T3, T6         | theme value unchanged in model test and e2e SC-005                        |
| PB-7        | T7             | speed tests at 23:00                                                      |
| PB-8        | T3             | storage key per OS user, not office data; no request added                |
| FR-009      | T10            | `sky-picture.spec.ts`; e2e panes show the sky                             |
| FR-010      | T11            | `light-pools.spec.ts`; e2e pool brighter than the floor                   |
| FR-011      | T10, T11, T13  | e2e dark theme at 12:00 has no black pane                                 |
| FR-012      | T12, T13       | contrast test `--acc-ring`; ring stills                                   |
| SC-007      | T13, T14       | e2e panes, stills                                                         |
| SC-008      | T13, T14       | e2e pool and floor pixels                                                 |
| SC-009      | T13, T14       | contrast test with sky and pools; ring stills                             |

T7 and T8 have no criterion of their own: T7 is the real-surface gate of FR-006 and PB-7, T8 is the architecture rule of the plan contract.

## Risks

- **Light theme contrast** (T2): handled by D6 before scene code; the worst case is a few new ink tokens.
- **Time zone change in the webview:** a running webview may keep the old zone until reload on some platforms. T7 checks it; if a platform keeps the old zone, it is recorded as a Deviation with the owner, since the spec asks within 1 minute.
- **Software WebGL in e2e:** pixel values from SwiftShader differ a little from a graphics chip; the SC-001 test uses luminance ratios and "brighter than", not exact colors.
