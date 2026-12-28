# QA report: 0114

Checked on 2026-12-28 on Linux with unit tests, browser tests in headless Chromium, and pictures of a demo office.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | A browser test with teams of two projects and one team without a project, created in turns. One reader, an AI model, got a picture of the building with 5 teams in 3 projects and 1 team without one, and no word about the office. | The Office view and the Floors list show the same order, the same 2 groups, and the plain floor below them. The test has one sample, not 10. The reader named the project of 5 of 5 teams and the 1 team that has none. |
| SC-002 | A team moved to another project, a team left its project, a team was added, a team was deleted, and a project got another name. | The numbers have no gap, and the focused desk keeps the focus in view, in 5 of 5 changes. |
| SC-003 | Two names of 60 letters at 360, 700, and 1200 px. | The caption shows a part of both names and the full numbers on one line, in 3 of 3 widths. |
| SC-004 | Pictures with Turkish, Arabic, Chinese, and Japanese names, looked at by eye. A test reads the direction of each written name. | No empty box, and each name in its direction. No font file was added. |
| SC-005 | 31 agents on 10 boards, scrolled for 10 seconds, 3 runs each against the version without this change, on two graphics processors. This was done before the ground took the place of the line. | 100 percent of the frames took 17 ms or less. The median was 16.7 ms in both versions. A scroll and a change of status wrote 0 names. |
| SC-006 | An accessibility check of the building and the Floors list, and the existing tests of the keys. | Each group has its name, the boards are not in the tree, and the building stays one tab stop. |
| SC-007 | The layout was computed for teams of 1 to 14 agents over many widths. | The board shows on 14 of 14 floors with no head, sign, or focus mark over it. At 60 layouts the desks and the furniture moved by 0 px inside their rooms. |

The look of the project groups was checked in pictures: the light and the dark theme, day and night, 720, 1080, and 1440 px, one group and several, a group next to a plain team, and a forced-colors mode, where a border takes the place of the tint. In all 14 palettes and both themes the texts on the ground reach 4.5:1.

A focused desk stays in view when a new width gives the floors their boards or takes them away. Without the repair the desk was out of view in both directions.

Tests: `project-floors.spec.ts` and `name-boards.spec.ts` in the browser; `name-boards.spec.ts`, `isometric-layout.spec.ts`, `room-furniture.spec.ts`, `furniture-sweep.spec.ts`, and `layout-baseline.spec.ts` for the scene; `palette-scheme.spec.ts` for the contrast.

## Tests of other changes that were changed

- `office-signal.spec.ts`: a signal ran between two desks of the lowest floor. That floor now stands below the window, where no signal runs (0081/FR-006). The test takes two desks in view.
- `office-day-night.spec.ts`: the test came back from Settings, and the Office opened at the scroll place of Settings. In the taller building the measured floor was then out of view. The test scrolls to the top before it measures.

## Not tried

- macOS and Windows, and a screen reader.
- The browser engines that the app itself uses. All pictures and browser tests are from Chromium.

## Known limits

- All views share one scroll place, so the Office can open scrolled down after a visit to a long view.
