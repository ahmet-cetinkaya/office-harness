# QA report: Office view in an isometric style (0051)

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

**Result.** Every D11 budget is met on this computer. T5 can start once the design is picked (OD-2).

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

**Result.** Every D11 budget is still met with the full art on this computer.
