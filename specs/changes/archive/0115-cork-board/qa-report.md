# QA report: 0115

Checked on 2026-12-28 on Linux with unit tests, browser tests in headless Chromium, and pictures of a demo office.

| Criterion | What was done | What was seen |
|---|---|---|
| SC-001 | Teams of 0, 4, 12, and 40 tasks at 1080, 1440, and 2400 px in both themes. Each picture was compared by eye with its list of tasks. The demo office also had a card of a temp, a card without an assignee, and a team with more done tasks than its grid holds. | 24 of 24 boards show the right notes. The numbers of each caption are the numbers of cards of the team. |
| SC-002 | The layout was computed for teams of 1 to 14 agents over many widths, on both sides of each limit of FR-002. | No head, sign, or focus mark stands over a cork board, and the wall holds the boards that FR-002 names. |
| SC-003 | The places of the notes were computed for boards of 1 to 200 notes. | One changed card moves no other loose note, the loose notes reach each quarter of the column, and few loose notes stay in sight as often as the criterion asks. |
| SC-004 | 200 cards on 10 boards, scrolled for 10 seconds, 3 runs each against the version without this change, on one graphics processor (RTX 4080). | 100 percent of the frames took 17 ms or less. The median was 16.7 ms in both versions. A scroll painted 0 boards. A still office drew 7.2 to 9.8 frames a second, as before, and 0 with "reduce motion" on. A changed card painted 1 board, and a card that moved to another team painted 2. One board with 200 notes shows them all. |
| SC-005 | An accessibility check of the building, and the existing tests of the keys. | The four numbers are there once on each team floor, no cork board is in the tree, and the building stays one tab stop. |

US1: one reader, an AI model, got one still picture of the building and no word about the office. It named the team with the most work (about 90 percent sure) and the team with the least. It named both teams with a blocked task, 75 percent sure, because the columns have no headings.

Tests: `cork-boards.spec.ts` in the browser; `cork-boards.spec.ts`, `board-picture.spec.ts`, `room-furniture.spec.ts`, `furniture-sweep.spec.ts`, `isometric-layout.spec.ts`, and `layout-baseline.spec.ts` for the scene; `team-tasks.spec.ts` for the numbers and the project choice.

## Not tried

- macOS and Windows, and a screen reader.
- The browser engines that the app itself uses. All pictures and browser tests are from Chromium.
- The reference computer of SC-004 (0051/A8). The numbers come from another one, with a desktop graphics processor.

## Known limits

- The columns of the board have no headings. A reader learns the meaning of a color from the tooltip or from the Tasks view.
- The scene draws 14 parts for each frame in place of 12.
