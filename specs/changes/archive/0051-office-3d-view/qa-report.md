# QA report: Office view in an isometric style (0051)

## Delivered state

This section says what is proved for the head of the PR. The sections below it are history: each one measured an earlier state of the scene and says which. A budget counts as met here only if it was measured on the delivered scene (solid objects, mascots, 30 degrees, each floor in perspective).

**T12 is open.** T12 is the new measurement of the final 30-degree scene in the packaged app. The overnight run could not draw frames, because the display of the measuring computer was off. It runs on the final head, and its numbers come as a docs-only commit to this file. The merge waits for it. Earlier 30-degree builds were measured: one run while the computer was in use had 86 to 93 percent of the scroll frames at 17 ms or less, which is under the 95 percent of SC-008; a run 25 minutes later had 96 to 99 percent. The delivered head was not measured, so neither run counts as a result.

Gates at the head, on `main` at 006ea4f, `bun test src` 1525 pass and 0 fail, svelte-check 0 errors and 0 warnings, eslint and prettier clean, Playwright 867 of 868 pass with software drawing; the one failure, a keyboard test of the file tree that this PR does not change, passed 10 of 10 when run again alone.

| Criterion | Status  | Evidence and the state it ran on                                                                                                                                                                                                                                                                            |
| --------- | ------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| SC-001    | MET     | End-to-end test of the default style, find, and open (`office-isometric.spec.ts`), run on the head, passed                                                                                                                                                                                                  |
| SC-002    | MET     | End-to-end test, 12 of 12 plates equal in both styles, run on the head, passed                                                                                                                                                                                                                              |
| SC-003    | MET     | End-to-end tests of the seeded Unavailable state, "Try again", and 5 reloads, run on the head, passed                                                                                                                                                                                                       |
| SC-004    | MET     | End-to-end test of 30 desks by keyboard, run on the head, passed                                                                                                                                                                                                                                            |
| SC-005    | MET     | End-to-end test of 20 announcements in each style, run on the head, passed                                                                                                                                                                                                                                  |
| SC-006    | MET     | Unit tests of Next waiting and the end-to-end test in both styles, run on the head, passed                                                                                                                                                                                                                  |
| SC-007    | PARTIAL | Show time was measured on the packaged app before the solid scene (T8 and the perspective run), 70 to 243 ms. Not measured on this head; T12 measures it. One defect is open: in 5 of 5 tries on the RTX card, no frame of the scene was drawn in 20 seconds and no error showed (see Open defects)         |
| SC-008    | OPEN    | Not measured on this head; T12 measures it. The earlier 30-degree runs gave 86 to 93 percent and then 96 to 99 percent at 17 ms or less, so the 95 percent budget is not shown to hold                                                                                                                      |
| SC-009    | PARTIAL | The end-to-end draw count with reduce motion and with a hidden page (software drawing, on the head, passed) and the unit tests of the poses pass. The packaged-app counts are from T8, before the solid scene. T12 measures them again                                                                      |
| SC-010    | PARTIAL | Size: 135,168 bytes more, measured with the perspective, before the solid scene. Memory: 24.4 MB more, T8, with the NVIDIA card only and before the solid scene. Not measured on this head; T12 measures both                                                                                               |
| SC-011    | MET     | End-to-end test of the restart and the round trip, run on the head, passed                                                                                                                                                                                                                                  |
| SC-012    | PARTIAL | Unit tests on the head: every kind has its mascot and its colour, and each face shade differs by at least 10 percent (`mascots.spec.ts`, passed). Not yet done: the still at 1440 by 900 with three shades, the desk top of at least 20 CSS px, and the check with the 5 commands in the app. T12 does them |

### Open defects and owner items

- **No frame drawn, no notice.** In 5 of 5 tries on the RTX 4080 SUPER in the first run of the perspective measurement, no frame of the scene was drawn in 20 seconds after the Office view opened, with no error. The user then sees the desks over an empty canvas, with no notice. The cause was not found. A second run in a new session drew normally. This is an open defect, and SC-007 stays PARTIAL because of it. An option for the owner, not built: a scene that is Available but draws no frame within 2 seconds could count as `cannot_start`.
- **The speed check and a slow computer.** The run with the processor of the app limited to 25 percent failed the check (median 110 ms), so the view showed Flat. It shows that the check fails on a slow machine. It does not show that a laptop of the A8 class passes: that laptop would probably get Flat.
- **The A8 laptop.** No laptop of the A8 class was measured. The Radeon 610M only approximates its graphics, and the processor and the memory of the measuring computer are much stronger. This stays an open item for the owner.
- **Memory with the Radeon 610M** was not measured. Memory was measured with the NVIDIA card only.
- **Scroll with the mouse wheel.** The lag between the desks and the drawing in a wheel scroll was not checked. It needs a person at a real display. This stays an open item for the owner.

## T4 spike on the development computer (2026-12-12)

The gate of PLAN D11, measured before any art, with placeholder shapes for the rooms and the characters.

**Computer and setup.** The development computer, Linux, with no real display for tests. The browser is the Chromium of the end-to-end tests, without a window, drawing WebGL in software (`--use-angle=swiftshader`), at 1440 by 900 CSS px. Software drawing is slower than a graphics chip, so the frame times are a pessimistic trend only. T8 measures SC-007, SC-008, and SC-010 on the reference computer with the packaged app.

**Office.** 100 agents in 10 teams (CEO, 10 leads, 89 members), statuses in turn working, waiting for input, asleep, stopped; the 12-agent office of 3 teams for the screenshots.

| Measure                                                                          | Budget                                | Result                                                                                           |
| -------------------------------------------------------------------------------- | ------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Size of the frontend files, brotli at quality 9 as the release build embeds them | at most 1 MB more (SC-010)            | 126,110 bytes more: 295,366 before, 421,476 after                                                |
| New scene chunk, loaded only for the Isometric style                             | none                                  | 541,273 bytes, 132,746 gzip, 119,903 brotli                                                      |
| Main chunk                                                                       | none                                  | 13,853 bytes more (layout, overlay, motion), 6,145 brotli                                        |
| Memory after 60 seconds: proportional set size of all browser processes          | at most 50 MB more than Flat (SC-010) | Flat 384.2 MB, Isometric 362.8 MB (21.3 MB less); script heap 11.2 MB and 19.3 MB (8.1 MB more)  |
| Frames drawn in 10 seconds with "reduce motion" on, nothing changing             | 0 (FR-007)                            | 0                                                                                                |
| Frames drawn per second with motion on                                           | at most 12 (SC-009)                   | 5.8                                                                                              |
| Frame interval while scrolling 180 frames of 24 px                               | trend for SC-008                      | Flat: median 16.7 ms, 95th percentile 16.7 ms, 100 percent at 17 ms or less. Isometric: the same |
| Frames between a scroll event and the scene's redraw                             | 0 (PLAN D5)                           | 0 in 162 of 162 redraws                                                                          |
| Scroll to the side at a 360 CSS px wide window                                   | none (FR-002)                         | none, page and floor area                                                                        |

**Notes.**

- The first run drew 10 frames in 10 seconds with "reduce motion" on. The Needs you list publishes its wait times once a second, which builds the building again with nothing new to draw. The scene now takes new content only when the drawing changes (`sceneContentKey`), and the second run drew 0 frames.
- The installed size is computed, not measured: a release build embeds each frontend file compressed with brotli at quality 9, so the computed delta is what the binary gains, apart from a few bytes of file names. A release build here would have replaced the release binary that other work on this computer uses. T8 measures the packaged app.
- The memory of the Isometric style came out lower than that of the Flat style, which animates 100 SVG characters with CSS. The script heap is 8.1 MB higher. Both are far under the budget; T8 measures the web view of the packaged app.
- The lag between the desk buttons and the drawing was measured for scrolls driven by the page. A scroll that the browser runs on its own thread, as a mouse wheel can, cannot be timed from the page; T8 checks it by eye on a real display.

**Dependencies (PLAN D14).** Resolved in `bun.lock`; publish dates from the npm registry. All are 14 days old or older. Only `three` is bundled; the others are type packages and their dependencies, used at build time only.

| Package                   | Version | Published  | Use                                                                    |
| ------------------------- | ------- | ---------- | ---------------------------------------------------------------------- |
| three                     | 0.187.0 | 2026-10-30 | runtime                                                                |
| @types/three              | 0.187.0 | 2026-10-30 | types                                                                  |
| @types/webxr              | 0.5.24  | 2025-09-29 | types, through @types/three                                            |
| @types/stats.js           | 0.17.4  | 2025-05-05 | types, through @types/three                                            |
| meshoptimizer             | 1.1.1   | 2026-04-15 | through @types/three, not bundled                                      |
| @tweenjs/tween.js         | 23.1.3  | 2024-07-25 | through @types/three, not bundled                                      |
| @dimforge/rapier3d-compat | 0.12.0  | 2024-01-28 | through @types/three, not bundled                                      |
| fflate                    | 0.8.3   | 2026-05-16 | through @types/three, pinned by `overrides` in the root `package.json` |

**Result.** State measured: the placeholder shapes, before any art, on the development computer. Every D11 budget was met in that state. T5 could start once the design was picked (OD-2).

## T5 with the full art (2026-12-12)

The D11 measures again, with the look of the design copy (mockup B): the wood floor and the walls, the window strips, the shelf, the picture, the plants, the rug, the laptops, and the characters as pictures of the 0032 art. Same computer, browser, setup, and offices as T4.

| Measure                                                                          | Budget                                | Result                                                                                 |
| -------------------------------------------------------------------------------- | ------------------------------------- | -------------------------------------------------------------------------------------- |
| Size of the frontend files, brotli at quality 9 as the release build embeds them | at most 1 MB more (SC-010)            | 134,718 bytes more: 295,366 before, 430,084 after                                      |
| Scene chunk, loaded only for the Isometric style                                 | none                                  | 557,983 bytes, 137,955 gzip, 124,614 brotli                                            |
| Chunk that paints the character pictures, loaded with the scene                  | none                                  | 755 bytes, 498 gzip, 422 brotli                                                        |
| Main chunk                                                                       | none                                  | 22,660 bytes more than before 0051, 9,508 brotli                                       |
| Memory after 60 seconds: proportional set size of all browser processes          | at most 50 MB more than Flat (SC-010) | Flat 382.7 MB, Isometric 397.8 MB (15.1 MB more); script heap 11.2 MB and 19.3 MB      |
| Frames drawn in 10 seconds with "reduce motion" on, nothing changing             | 0 (FR-007)                            | 0                                                                                      |
| Frames drawn per second with motion on                                           | at most 12 (SC-009)                   | 6.1                                                                                    |
| Frame interval while scrolling 180 frames of 24 px                               | trend for SC-008                      | Flat: median 16.7 ms, 95th percentile 16.7 ms. Isometric: median 16.7 ms, 95th 16.8 ms |
| Frames between a scroll event and the scene's redraw                             | 0 (PLAN D5)                           | 0 in 179 of 179 redraws                                                                |
| Scroll to the side at a 360 CSS px wide window                                   | none (FR-002)                         | none, page and floor area                                                              |

**Notes.**

- The Isometric style now uses 15.1 MB more than Flat; with the placeholder shapes of T4 it used 21.3 MB less. The texture of the character pictures (936 by 978 px) and the furniture make the difference. The budget is met with room to spare.
- Motion draws 6.1 frames per second, up from 5.8: the sleep sign now drifts as in Flat, so asleep characters also move.
- The script heap is the same as in T4 because the browser rounds it unless precise memory is turned on; the proportional set size is the measure of the budget.

**Result.** State measured: the unlit scene with the pictures of the characters (before the perspective, the solid objects, and the mascots), on the development computer. Every D11 budget was met in that state.

## T8 reference measurements with the packaged app (2026-12-12)

SC-007, SC-008, SC-010, and A9, measured with the release build of the app on a real display.

**Computer.** A desktop computer, not of the A8 class (see Deviations in the spec): ASUS PRIME X670-P board, AMD Ryzen 7 7800X3D (8 cores, 16 threads), 30.5 GiB of memory, Linux 7.3.1. Two graphics chips: an NVIDIA GeForce RTX 4080 SUPER that drives the 2560 by 1440 display, and the AMD Radeon 610M integrated graphics of the processor. Web view: WebKitGTK 2.54.1 on Wayland. Window: 1100 by 720 CSS px, with the agent region.

**Setup.** The app and its server were built in release mode to a private output folder, from this branch and from `main` at 5ed4a27. The app ran against a private server and private data folders, through WebDriver, and each window was closed at the end of its run. The office has 100 agents in 10 teams (10 leads, 90 members, no CEO). The page recorded the time of each WebGL call with a script added through WebDriver; the app has no test hook.

| Measure                                                                              | Budget                                | Result                                                                                                                                                        |
| ------------------------------------------------------------------------------------ | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Size of the release app against `main`                                               | at most 1 MB more (SC-010)            | 134,992 bytes more: 20,937,856 before, 21,072,848 after. The server program is the same, byte for byte                                                        |
| Memory after 60 seconds: proportional set size of the app and its web view processes | at most 50 MB more than Flat (SC-010) | Isometric 485.7, 487.7, 490.1 MB; Flat 457.3, 463.3, 588.6 MB. Medians 487.7 and 463.3 MB: 24.4 MB more                                                       |
| Time from opening the Office view to the first frame of the scene, 5 tries           | under 2 seconds (SC-007)              | RTX 4080 SUPER: 174 to 237 ms. Radeon 610M: 85 to 98 ms                                                                                                       |
| Frame interval during a scroll of the building from top to bottom in 10 seconds      | 95 percent at 17 ms or less (SC-008)  | RTX 4080 SUPER, 2 runs: 99.7 and 99.8 percent, 95th percentile 17 ms, slowest 20 ms. Radeon 610M: 99.3 and 99.2 percent, 95th percentile 17 ms, slowest 21 ms |
| Speed check with the graphics driver                                                 | passes (FR-006)                       | RTX 4080 SUPER: passed, 60 frames, median 16 ms. Radeon 610M: passed, 60 frames, median 16 ms                                                                 |
| Speed check with software drawing                                                    | fails, if A9 holds                    | Passed, 60 frames, median 16 ms (A9 deviation in the spec)                                                                                                    |
| Speed check with the processor of the app limited to 25 percent (`cpulimit`)         | fails, and the view shows Flat        | Failed: 22 frames, median 110 ms. The view showed Flat and "this computer draws it too slowly", with Try again                                                |
| Frames drawn in 10 seconds with motion on, 4 waiting agents in view                  | at most 12 per second (SC-009)        | 15 frames: 1.5 per second                                                                                                                                     |
| Frames drawn in 10 seconds with the window minimized, waiting agents in view         | 0 (FR-007, SC-009)                    | 0; the page reported itself hidden                                                                                                                            |
| Frames drawn in 10 seconds with reduce motion on, 5 waiting agents in view           | 0 (FR-007, SC-009)                    | 0; the page reported reduce motion                                                                                                                            |
| Frame interval during the 10-second scroll with 30 waiting agents                    | 95 percent at 17 ms or less (SC-008)  | 99.7 percent, 95th percentile 17 ms, slowest 31 ms                                                                                                            |

**Notes.**

- **A defect found and fixed.** The first run of the packaged app showed "it cannot start on this computer". The character pictures were loaded from `blob:` addresses, and the content security policy of the app allows images only from the app and from `data:` addresses. The end-to-end tests serve the page without that policy, so they did not see the defect. The pictures now load from `data:` addresses, and the policy is unchanged. A unit test (`paint-atlas.spec.ts`) checks the scheme against the image policy of `tauri.conf.json`.
- **Software drawing.** `LIBGL_ALWAYS_SOFTWARE=1` with `WEBKIT_DISABLE_DMABUF_RENDERER=1`, as the plan gives, did not give software drawing: the EGL library of the NVIDIA driver ignores the first variable, and the web view still held the NVIDIA device open. The software run therefore also selected the Mesa EGL library and `GALLIUM_DRIVER=llvmpipe`. In that run the web view held no graphics device open and loaded only Mesa, so it drew in software. The web view reports the drawing chip as "Apple GPU" in each run, so the chip was read from the devices and libraries that its processes held open.
- **Integrated graphics.** The scene was drawn on the Radeon 610M with the Mesa EGL library and `DRI_PRIME=pci-0000_10_00_0`; its processes loaded no NVIDIA library. The display stays on the NVIDIA card, so each frame is copied to it.
- **Memory.** The first Flat sample, 588.6 MB, is an outlier: the two later pairs give 28.4 and 26.8 MB more for Isometric. Memory was measured with the NVIDIA driver only.
- **Motion.** The agents of the first runs were stopped, and a stopped character does not move. For the motion rows, 30 agents ran a plain shell, so they showed "waiting for input", which breathes and blinks, and the floor area was scrolled to their floors, because motion is drawn only for characters in view. Reduce motion was set for the web view through a private GTK settings file (`enable-animations=false`), not through the settings of the computer.
- **Show time** is the time from the click on the Office link, with the scene set Available, to the first WebGL draw of the scene. It does not include the start of the app.
- **Scroll frame times** are the intervals between animation frames while the page moved the floor area from top to bottom in 10 seconds (12,309 px), not a timeline of the web view; a slow frame shows as a long interval either way.
- **Not checked: the lag between the desks and the drawing in a scroll by the mouse wheel**, which the web view runs on its own thread (T4 note). It needs a person to watch the real display; it is an item for the owner.

**Result.** State measured: the unlit scene with pictures, before the perspective, the solid objects, and the mascots, on a desktop computer. The budgets of SC-007, SC-008, and SC-010 were met in that state, with both graphics chips, except that memory was measured with the NVIDIA card only. The frame counts of FR-007 and SC-009 held in the packaged app in that state. The run with the processor limited to 25 percent failed the check and showed Flat with the reason; it shows that the check fails on a slow machine, not that an A8 laptop passes. The software run passed the check, so A9 is recorded as a deviation, and the reference computer is recorded as a deviation from A8.

## Each floor in perspective, measured again (2026-12-12)

The look changed after T8: each floor is drawn in perspective (Deviations in the spec, D17 in the plan). The measures that depend on the drawing were taken again with a new release build of that state, on the same computer and with the same setup, office, and window as the T8 measurements above.

| Measure                                                                         | Budget                               | Result                                                                                                                                                                          |
| ------------------------------------------------------------------------------- | ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Size of the release app against `main` at 5ed4a27                               | at most 1 MB more (SC-010)           | 135,168 bytes more: 20,937,856 before, 21,073,024 after                                                                                                                         |
| Time from opening the Office view to the first frame of the scene, 5 tries      | under 2 seconds (SC-007)             | RTX 4080 SUPER: 184 to 243 ms. Radeon 610M: 70 to 84 ms                                                                                                                         |
| Frame interval during a scroll of the building from top to bottom in 10 seconds | 95 percent at 17 ms or less (SC-008) | RTX 4080 SUPER, 2 runs: 99.8 and 99.2 percent, 95th percentile 17 ms, slowest 20 ms. Radeon 610M, 2 runs: 98.9 and 99.5 percent, 95th percentile 17 ms, slowest 1,438 and 20 ms |
| Speed check with the graphics driver                                            | passes (FR-006)                      | RTX 4080 SUPER: passed, 60 frames, median 16 ms. Radeon 610M: passed, 60 frames, median 16 ms                                                                                   |
| Speed check with software drawing (Mesa llvmpipe)                               | as in T8 (A9 deviation)              | Passed, 60 frames, median 16 ms                                                                                                                                                 |
| Speed check with the processor of the app limited to 25 percent                 | fails, and the view shows Flat       | Failed: 17 frames, median 110 ms. The view showed Flat and "this computer draws it too slowly", with Try again                                                                  |

**Notes.**

- **The first run with the RTX 4080 SUPER** gave no show time: in 5 of 5 tries, no frame of the scene was drawn within 20 seconds after the Office view opened, while the scroll in the same session drew normally. A second run in a new session gave the times above. The cause was not found. This is an open defect (see Delivered state).
- **One slow frame** of 1,438 ms came in the first scroll on the Radeon 610M; the share of frames at 17 ms or less stayed above the budget, and the second run had none.
- **Memory and motion** were not measured again with the perspective: the perspective adds no texture and no per-frame work, only one attribute of four numbers per drawn part. Their last measure is T8, before the solid scene.
- **The server program** has no source change against 5ed4a27, but this build of it differs in bytes from the build of `main`, so the size row compares the app only.
- **Checks of the overlay** at 1440 and 360 CSS px, with the pointer areas outlined: the plates of one row do not cover each other, a plate stays above the desk in front, the floor sign is clear of the desks, and there is no scroll to the side at 360 CSS px. Unit tests in `isometric-layout.spec.ts` check the same rules at 336 and 1200 CSS px.

**Result.** State measured: the unlit scene with pictures and each floor in perspective, before the solid objects and the mascots. SC-007 had the open defect of the first run. SC-008 and the size budget of SC-010 were met in that state, with both graphics chips. The slowed run failed the check and showed Flat with the reason. None of this was measured on the delivered scene.
