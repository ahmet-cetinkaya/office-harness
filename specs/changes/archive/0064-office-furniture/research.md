0064-sc002

# 0064 research: free space, speed baseline, and the desk top

The text on the first line is the one seed of the SC-002 check. T1 (the simulation in `sc002-simulation.ts`), T3 (the guide), and T5 (the test on placed props) all use it. It was written before the first simulation run and no run changes it to pass a check.

## Start gate

The 0051 isometric Office view is merged: `src/apps/desktop/src/shell/building/isometric/` exists on this branch (base d423ca4). Baseline checks on the branch all pass: `bun install --frozen-lockfile`, `bun test src` (1575 pass, 0 fail, 123 files), `bun run check` (1775 files, 0 errors, 0 warnings), `bun run lint`, `bun run format:check`, and 129 Playwright building tests. T1 changes no code under `src/`.

## R1: free space and slot table

Result: no early stop. SC-001 and SC-002 hold with the slots below. Widths are building widths in CSS px (middle region width, capped at 1152, minus 24). A middle region of 1200 px gives a building of 1128 px, 5 desk columns. All numbers come from the throwaway layout script (`t1-layout-script.ts`, not committed) over team sizes 1 to 14.

### Width map

Columns = floor((width - 24) / 192). Building width ranges: 1 column 336 to 407, 2 columns 408 to 599, 3 columns 600 to 791, 4 columns 792 to 983, 5 columns 984 to 1128. A region of 1200, 1250, and 1600 px all give 1128. Measured on 411 regions from 360 to 1256 px.

### Slots at the widest width of 5 columns (1128), team floor of 8 desks

Centres are in world units from the left wall of the room (x) and from the back wall (z). The desk grid ends at x = 972. One column is 192 units. The lead row is superseded by R5 and R5c: `lead:back-left` at (14, 28) and `lead:left-middle` at (18, 66).

| Slot                                  | Centre x                         | Sub-position z     | Kinds that fit at the cap     |
| ------------------------------------- | -------------------------------- | ------------------ | ----------------------------- |
| margin-end:0                          | 1022                             | 140, 228, 316, 404 | cabinet, seating, water, lamp |
| margin-end:1                          | 1022                             | 472                | cabinet, seating, water, lamp |
| side-wall:0                           | 1088                             | 140, 228, 316, 404 | cabinet, seating, water, lamp |
| side-wall:1                           | 1088                             | 472                | cabinet, seating, water, lamp |
| cell:1:3 (empty cell of the last row) | 684                              | 308, 396           | cabinet, seating, water, lamp |
| cell:1:4 (empty cell of the last row) | 876                              | 308, 396           | cabinet, seating, water, lamp |
| lead:back-left (superseded by R5)     | 13 to 19 from the room left face | 28 or 192          | lamp                          |

The strip beside the last column is 150 units wide at 1128 (grid right edge 972, inner right wall 1122). The empty cells of a partly filled last row hold a large free area (free depth 210 to 272, free width 222 to 400).

### Free size per slot family and width

Largest free rectangle (obstacles up to 30 high, 4 unit grid), team floor of 8 desks: 336 px 172 x 2404; 408 px 396 x 272; 600 px 588 x 272; 792 px 580 x 272; 984 px 772 x 272; 1128 px 916 x 272. Over all team sizes 1 to 14 and all widths: team minimum 324 x 88; CEO floor minimum 324 x 48; No team minimum 284 x 88.

Capacity (OD-18) by width, team floor of 8:

| Family     | Narrow end of a column count (408, 600, 792, 984)              | Widest of a column count                                                            |
| ---------- | -------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| margin-end | none (strip 6 units)                                           | all four floor kinds, 2 to 5 columns                                                |
| side-wall  | none (strip 6 units)                                           | all four kinds at 2 to 5 columns; at 1 column only the lamp at 336, all four at 407 |
| cell       | all four kinds at 600 and 984; where the row has an empty cell | all four kinds                                                                      |

So capacity is judged at the widest width of a column count, and a family with no capacity at the narrow end is left out there (OD-18 holds).

### Slot families: stay, drop, add (OD-4)

- Stay: margin-end, cell, lead, ceo-office.
- Add: side-wall (lever c, a second lane 66 units beyond the margin-end lane; it passes the cap test at the widest width of each column count).
- Drop: back-wall. (Superseded by R5 for the wall board: it is not a slot, but stands in place of the second window strip, FR-007.) A wall board of 52, 40, 30, or 24 units wide fits 0 of 349 boundary positions: the window strips, the picture, the shelf, and the desk art, plates, and Needs you signs cover the back wall above the desks. The wall board kind is therefore not placeable and is not counted. Four floor kinds remain: cabinet, seating, water point, floor lamp. Also dropped: front (no reserved free place was found in front of the last row that kept a clear walk to the door).

### Footprint caps (D4, OD-9)

| Kind                  | Cap (w x d x h) | Result                                       |
| --------------------- | --------------- | -------------------------------------------- |
| cabinet               | 56 x 24 x 40    | confirmed (fits margin-end, side-wall, cell) |
| seating               | 64 x 30 x 30    | confirmed                                    |
| water or coffee point | 24 x 22 x 44    | confirmed                                    |
| floor lamp            | 14 x 14 x 56    | confirmed                                    |
| wall board            | 52 x 4 x 30     | no slot; in place of the second strip (R5)   |
| cup                   | 10 x 10 x 9     | confirmed                                    |
| desk lamp             | 14 x 14 x 22    | lowered to 14 x 14 x 14                      |
| stack of paper        | 18 x 14 x 6     | confirmed                                    |
| small plant           | 14 x 14 x 14    | confirmed                                    |
| book                  | 18 x 13 x 4     | confirmed                                    |

### Lead room corners (A13 measure)

Superseded by R5 (measured with the focus mark place open to room props) and R5c (the kinds of each lead slot). The R1 text stays as the record of the first measure.

The lead room is 196 wide and about 200 deep in the back left corner. Only the lamp cap (14 x 14 x 56) fits, and only near the left wall: a corner pocket (x 13 to 30 from the left wall, z 8 to 72) and a front left pocket (x 13 to 26, z 130 to 192). Over 336 scenes (width by team size) the two spots (x 13, z 192) and (x 19, z 28) together cover every scene, so the lamp fits at every width and team size at one of them. The water point fits only in a few pockets at wide widths with at most 3 desks. Cabinet and seating do not fit at all (the window, the wall, and the reserved places leave 14 to 20 units beside the left wall).

### CEO office beside the CEO desk

The CEO floor holds at most 3 columns and is compact (room 600 wide at 1128). Depth is 180 with no temp agents and 532 with 1 to 3.

- ceo-office:left (x about 14 from the grid left edge): water point or lamp with no temps (free 40 x 58); lamp only with 3 temps (14 x 18); none at 336.
- ceo-office:right (x about 216 from the desk): cabinet, seating, or water with 0 to 3 temps (free width 156); sub-position z 100; none at 336.
- With 1 or more temps the cell slots (for example cell:1:1 and cell:1:2) add capacity for all four kinds.

### SC-001 count of new kinds at 1200 px (8 agents)

| Floor type | Seed                                                  | Count | SC-001 | OD-13 floor |
| ---------- | ----------------------------------------------------- | ----- | ------ | ----------- |
| team       | minimum over the 1,000 office draws (10,000 team ids) | 4     | 4      | 3           |
| CEO        | fixed (`ceo`)                                         | 2     | 2      | 1           |
| No team    | fixed (`no-team`)                                     | 3     | 3      | 2           |

The team floor count includes the lead room lamp; the lead room has at least 1 prop. No count is below its SC-001 target, so no Deviation is written in SPEC.md. Margin: the team floor meets 4 only because all four floor kinds are placed (there are exactly 4); the CEO floor has exactly 2 slots, so both must take different kinds.

### SC-002 share (D2)

The seeded simulation `sc002-simulation.ts` (seed `0064-sc002`, 1,000 offices of 10 team ids, 8 desks, 5 columns, 1200 px) gives:

| Levers                                      | Share of offices with at most 1 pair that does not differ |
| ------------------------------------------- | --------------------------------------------------------- |
| none                                        | 0.000                                                     |
| a: repeated kind after the SC-001 minimum   | 0.129                                                     |
| a and b: seeded sub-positions in deep slots | 0.747                                                     |
| a, b, and c: side-wall family               | 0.999                                                     |

0.999 is at or above 0.9, so there is no early stop (OD-14). All three levers are needed. Output: `.agents/work/0064-office-furniture/evidence/t1-sim-output.txt`. Run it with `bun specs/changes/0064-office-furniture/sc002-simulation.ts`.

The drafted `arrangementOf` hashes `floorKey|columns|desks` with FNV-1a and draws with mulberry32. It places the lead lamp first, then one seeded slot for each kind missing from the minimum (4, 2, or 3), then offers each remaining slot a seeded kind with chance 0.5 (lever a). Lever b picks one of the sub-positions of the slot. Lever c adds the side-wall slots.

### Sub-positions of each deep slot

margin-end:0 and side-wall:0: z 140, 228, 316, 404 (88 units apart; the first starts 96 units from the wall, the last keeps 36 units clear of the front). cell:1:3 and cell:1:4: z 308 and 396. margin-end:1, side-wall:1, lead, and ceo-office: one position each (ceo-office z 100).

### Reserved places (judgement)

Measured from the real overlay: plate 132 wide (max 140 by CSS), 34 high, gap 2; floor note 319 wide, 20 high plus a 24 button and 8 gap, inset 12 (shown on the CEO floor and on a team floor without members, which can hold a lead and any number of temps, so T4 keeps its place on every floor but the No team floor); focus ring 2 px with 2 px offset; Needs you sign 20 px at 12 px right; sleep sign lift 2. The mascot place includes the breathing scale 1.03 and the 2 px bob. Plant and hill obstacles of 0051 are kept.

## R2: SC-006 baseline (props hidden)

There are no props in the baseline: it is the 0051 final measurement of the same scene drawing code, so no new run was made and no release build was made.

- Source: `office-harness/.worktrees/feat-0051/.agents/work/0051-office-3d-view/evidence/t12-30-fix/results.jsonl` and its folder, and the section "T12 solid scene and mascots, measured again" of `specs/changes/archive/0051-office-3d-view/qa-report.md`.
- Build: 79020cc. The scene drawing code is the same as main d423ca4: `git diff a5aa1ac d423ca4 -- src/apps/desktop/src/shell/building src/apps/desktop/src/styles` is empty, and 79020cc differs from a5aa1ac only in `scene-check.ts` and its spec.
- Computer: the development computer of 0051 (real display, release app, 100 agents): an AMD Ryzen 7 7800X3D processor (read on the same computer with `lscpu`, 2026-12-13), an RTX 4080 SUPER (driver, reported as WebGL 2.0), and the processor's integrated Radeon 610M.
- Speed check (60 check frames): driver median 16 ms (max 19 and 20); integrated median 16 ms (max 29); software rendering median 16 ms (max 51); slowed by 25: median 16 ms (50 frames); slowed by 10: fails (2 frames, median 475 ms).
- Scroll, 10 s, 8657 px, 623 frames, 100 agents: driver 4 runs, share of frames at or under 17 ms 0.9920, 0.9936, 0.9968, 1.0; median 16 ms, p95 17 ms, max 17 to 22 ms. Integrated 0.9872 and 0.9904 (max 20 and 29 ms). With 30 waiting agents: 0.9823 (max 30 ms, 622 frames).
- Show time: driver 60 to 229 ms (10 runs), integrated 62 to 79 ms (5 runs).
- Other: motion 3.2 frames per s; minimized 0; memory (PSS) 499,241 kB isometric against 482,983 kB flat in the results file (the qa-report text says 487.5 against 471.7 MB, 15.9 MB more); app size +155,648 bytes.
- Gap: no figure for scroll frame times of the software renderer is in the evidence.

## R4: desk top (OD-9)

The prop base lies on the desk top. Height is the height at which the prop box stays outside the mascot screen box cut at the back edge of the desk top (all poses, breathing included), outside the sleep sign and the plate, and outside the laptop footprint (1 unit margin from the desk edge and from the laptop). Over 38 desks (team floors at 1128 with 8 and 14 desks, 336 with 8, 791 with 8) the worst desk is the lead desk of row 0 at 336 with 8 desks. Free height by side (minimum over desks, in units):

| Kind (cap height)  | Left of laptop | Right of laptop | Behind laptop | In front |
| ------------------ | -------------- | --------------- | ------------- | -------- |
| cup (9)            | 17.0           | 17.0            | 5.3           | no room  |
| desk lamp (22)     | 14.7           | 14.7            | 2.9           | no room  |
| stack of paper (6) | 14.7           | 14.7            | 2.9           | no room  |
| small plant (14)   | 14.7           | 14.7            | 2.9           | no room  |
| book (4)           | 15.2           | 15.2            | 3.5           | no room  |

Both sides of the laptop have room for every kind, so there is no early stop (OD-5). Only the desk lamp cap goes down, from 22 to 14. Do not place props behind the laptop (under 6 units) or in front of it (no room).

At T11 each desk prop stands at the outer end of its side of the laptop and at the front edge of the desk top, 1 unit from each edge, so it is as far as it can be from the laptop and as low on screen as it can be, below the mascot. The props reuse the tones the design page names, so no tone is added. One difference from D5: the leaves of the small plant are three narrow boxes, not round shapes; at desk size they read as leaves (stills `design/t11-desk-props-light.png` and `design/t11-desk-props-dark.png`). With 100 agents the layout build with every prop shown costs about 0.55 to 0.67 ms more than with props hidden (a rough local run; T13 measures it for OD-17).

## R5: measured again after the owner's answers (2026-12-13)

The owner answered the questions of the mockup page at the late stop of T5: a room prop may stand where the focus mark of a desk can show, the lead room gets a second place, and the wall board shows by the free width of the back wall (SPEC, Clarifications). Measured on the T5 placement code with placeholder boxes, in a throwaway copy, seed `0064-sc002`. Widths are building widths.

### Lead room, with the focus mark place open to room props

Over 182 scenes (13 building widths, teams of 1 to 14), the fits per place (x from the inner face of the left wall, z from the back wall):

| Place     | Cabinet | Seating | Water point | Floor lamp |
| --------- | ------- | ------- | ----------- | ---------- |
| (19, 28)  | 0       | 0       | 0           | 158        |
| (14, 28)  | 0       | 0       | 0           | 182        |
| (18, 66)  | 0       | 0       | 77          | 182        |
| (14, 190) | 0       | 0       | 0           | 99         |
| (34, 186) | 5       | 0       | 21          | 29         |

The two lead slots are therefore `lead:back-left` at (14, 28), floor lamp only, and `lead:left-middle` at (18, 66), floor lamp or water point. Over 8 team ids and the 182 scenes (1,456), 0 scenes show no lead prop, 1,056 show 1, and 400 show 2. FR-004 holds in every scene.

### Window strips and the wall board

Number of 160-wide window strips on the back wall (n) by column count: team floor 1 column 0, 2 columns 0 to 1, 3 columns 1 to 2, 4 columns 2, 5 columns 2 to 3; CEO floor never more than 1; No team floor 2 columns 1 to 2, 3 columns 2, 4 columns 2 to 3, 5 columns 3 to 4. n is never more than 3 on a team floor. With the rule of FR-007 (the second strip becomes the board where n is 2 or more), a team floor can get a board from building width 791, the No team floor from 599, and the CEO floor never. Inside one column count the second strip moves with the width, by up to 9.5 (3 columns), 95.5 (4 columns), and 129.5 units (5 columns), so the board cannot stay fixed to the desks; it follows the strips (FR-007).

Team floors (teams of 1 to 14) that show the board, 52 wide, top at the strip top: 791 and 792: 2 of 14 (blocked by the Needs you sign); 983 and 984: 3 of 14 (blocked by a mascot); 1128: 14 of 14. A board 30 wide fits 14 of 14 at 791 and 792 and still 3 of 14 at 983 and 984. The No team floor shows no board at any width (blocked by the floor sign, a mascot, or the sleep sign). Hung at the middle of the strip, the counts are the same.

### Counts at 1200 px with both changes

| Check                                    | Result                                                      |
| ---------------------------------------- | ----------------------------------------------------------- |
| SC-001 team floor of 8 (1,000 floors)    | 965 show 5 kinds, 35 show 4; minimum 4 (target 4)           |
| SC-001 team floor of 8 (10,000 team ids) | 9,691 show 5 kinds, 309 show 4; minimum 4                   |
| Wall board on a team floor of 8          | visible on 1,000 of 1,000; no seeded room prop blocks it    |
| SC-001 CEO floor, no temp                | 2 kinds (target 2); 1 kind with 1 or 3 temps (not a target) |
| SC-001 No team floor of 8                | 3 kinds (target 3), no board                                |
| SC-002 on placed props                   | 1.000 (target 0.9)                                          |
| FR-004                                   | 0 scenes without a visible lead prop                        |

Without the wall board, 35 of 1,000 team floors show 3 kinds (the seating of `side-wall:1` left out); the board brings each of them to 4. No count change is needed. The summary and the raw outputs are kept outside the repository with the evidence of the plan.

The lead room and count rows of R5 come from `lead:left-middle` drawn second; R5b and R5c below replace them.

## R5b: the draw order of the plan review (2026-12-14)

`lead:left-middle` drawn last, after the SC-001 minimum and lever (a), from the floor lamp and the water point, a repeat allowed, not counted toward the minimum; the focus mark places neither obstacles nor covers for room props (they were both on the T5 code, which left out `lead:back-left` on 685 of 1,000 floors). Same seed and placeholder boxes.

| Team floor of 8 at building 1128 | 4 kinds or more | 3 kinds | 2 kinds | Minimum |
| -------------------------------- | --------------- | ------- | ------- | ------- |
| 1,000 ids, no board              | 650             | 338     | 12      | 2       |
| 1,000 ids, with board            | 988             | 12      | 0       | 3       |
| 10,000 ids, no board             | 6,394           | 3,498   | 108     | 2       |
| 10,000 ids, with board           | 9,892           | 108     | 0       | 3       |

SC-001 fails with this order. No prop is left out by an obstacle; two are placed but not visible. The lamp of `lead:back-left` is hidden on 339 floors: the middle slot drew a lamp on 486 floors, which stands nearer and hides more than half of it. The seating of `side-wall:1` is hidden on 40 floors: a plant of the 0051 set hides 0.442 of it, under the limit of 0.5, and a cabinet at `margin-end:1` adds 0.09.

**Window strips and the wall board.** n = floor((W + 100) / 260), where W is the free wall width (strip 160, gap 100): 2 strips from W 420, 3 from W 680. The team size does not change W.

| Building width | Team floor: n / W / boards of 14 | CEO floor: n / W / boards of 3 | No team floor: n / W / boards of 14 |
| -------------- | -------------------------------- | ------------------------------ | ----------------------------------- |
| 312            | 0 / 24 / 0                       | 0 / 78 / 0                     | 0 / 142 / 0                         |
| 336            | 0 / -16 / 0                      | 0 / 102 / 0                    | 1 / 166 / 0                         |
| 407            | 0 / 55 / 0                       | 1 / 173 / 0                    | 1 / 237 / 0                         |
| 408            | 0 / 56 / 0                       | 1 / 174 / 0                    | 1 / 238 / 0                         |
| 600            | 1 / 248 / 0                      | 1 / 366 / 0                    | 2 / 430 / 0                         |
| 676            | 1 / 324 / 0                      | 1 / 366 / 0                    | 2 / 506 / 0                         |
| 791            | 2 / 439 / 2                      | 1 / 366 / 0                    | 2 / 621 / 0                         |
| 792            | 2 / 440 / 2                      | 1 / 366 / 0                    | 2 / 622 / 0                         |
| 983            | 2 / 631 / 3                      | 1 / 366 / 0                    | 3 / 813 / 0                         |
| 984            | 2 / 632 / 3                      | 1 / 366 / 0                    | 3 / 814 / 0                         |
| 1128           | 3 / 776 / 14                     | 1 / 366 / 0                    | 4 / 958 / 0                         |

The smallest building width with 2 strips is 772 for a team floor and 590 for the No team floor, and with 3 strips 1032 and 850; the CEO floor stays at 1 (its W stops at 366). Named scenes: window and board, a team floor of 1 at 792; window, board, and window, a team floor of 8 at 1128. No No team floor shows a board.

**Focus ring.** Contrast of `--foc` against the faces of each kind (top, front, side; face shades 1.00, 0.61, 0.35 of color 1 on each channel, with the seating and the paper color taken as the same in both themes):

| Theme and kind                  | Top   | Front | Side  |
| ------------------------------- | ----- | ----- | ----- |
| Light: cabinet                  | 5.64  | 2.49  | 1.36  |
| Light: seating                  | 3.00  | 1.60  | 1.09  |
| Light: water point, lamp, board | 14.91 | 5.51  | 2.25  |
| Dark: cabinet                   | 4.37  | 8.25  | 12.33 |
| Dark: seating                   | 4.56  | 8.53  | 12.49 |
| Dark: water point, lamp, board  | 1.09  | 2.48  | 6.07  |

Against the floor: 10.58 (light) and 10.28 (dark). Of 3,094 desks, 173 have a ring that crosses a room prop, all at the lead desk: the lamp of `lead:back-left` 7.7 to 9.3 percent of the ring's length, the lamp of `lead:left-middle` 7.8 to 8.0, the water point 6.9 to 7.2. Screen boxes are whole rectangles, so these are upper bounds.

## R5c: the rules of OD-22 and OD-23 (2026-12-14)

`lead:left-middle` holds the water point only (drawn last, a repeat allowed, not counted); `side-wall:1` holds no seating at any column count; the rest as R5b.

| Check                               | Result                                                                       |
| ----------------------------------- | ---------------------------------------------------------------------------- |
| SC-001 team floor of 8 (1,000 ids)  | 4 kinds on all without the board, 5 on all with it; the board visible on all |
| SC-001 team floor of 8 (10,000 ids) | 4 kinds on all without the board, 5 on all with it                           |
| SC-001 CEO floor                    | 2 kinds with no temp (target 2); 1 with 1 or 3 temps (not a target)          |
| SC-001 No team floor of 8           | 3 kinds (target 3), no board (a mascot blocks it)                            |
| FR-004 (1,456 team floors)          | 0 without a visible lead prop; 840 with 1, 616 with 2                        |
| Lamp of `lead:back-left` hidden     | 0 of 1,456; the water point hides at most 0.496 of it                        |
| SC-002 on placed props              | 0.997 (target 0.9)                                                           |
| Focus ring over room props          | at most 9.3 percent of a ring, lead desk only; no desk above 10              |

SC-002 simulation by lever: none 0.000, (a) 0.129, (a) and (b) 0.747, all three 0.997, so all three levers of D2 stay needed. Over the SC-005 grid, 107 floors that were below their SC-001 minimum in R5 now meet it and 4 fall below it (at 407, 599, and 1128 with other team sizes than 8); the narrow widths cannot reach the minimum by design (A7).

**Worst-case visibility guard.** For each column count at its widest width (407, 599, 791, 983, 1128) and team sizes 1 to 14 on a team floor, every slot, sub-position, and kind of its capacity (2,160 candidates), against the fixed scene plus, for every nearer slot, the kind and sub-position that hide it most, all at once: no candidate is hidden by more than half. With the two removed pairs put back, the guard reports exactly them (the lamp of `lead:back-left` behind a lamp of `lead:left-middle`, 52 of 70 floors, worst 0.65; the seating of `side-wall:1` behind a cabinet of `margin-end:1`, 5 floors, worst 0.53). The CEO and No team floors were not covered; the guard test of T5 adds them.

## Gaps and judgement calls

- The slot table is a draft for T2 and T3. Centres of the lead and CEO slots are relative to the room or desk, not measured in one world frame; the SC-002 simulation uses them only for distances.
- Superseded by R5: the wall board has no slot, but stands in place of the second window strip where it fits and is visible (FR-007), and then counts toward SC-001. Before the owner's answers, as R1 measured, no wall board showed on any floor.
- Raw outputs and the command log are in `.agents/work/0064-office-furniture/evidence/` (not committed).

## R3: SC-006 and OD-17 with props (T9)

Props are on in every run named "props" and off (`window.__OFFICE_SCENE_PROPS__ = false` set after the app is ready and before the Office opens) in every run named "hidden". The budgets are the ones of SC-006 (the 0051 budgets). The R2 numbers are the baseline.

- Build: fe78219 (branch `feat/0064-room-props`), release app and sidecar built with the 0051 script into a temporary folder.
- Computer: AMD Ryzen 7 7800X3D (16 logical processors, `lscpu`), real display. Renderer records: the driver runs hold `/dev/nvidia0` and `renderD129` (0000:01:00.0, the RTX 4080 SUPER of R2), the integrated runs hold `renderD128` (0000:10:00.0, the processor's Radeon 610M) and `renderD129`, all reported as WebGL 2.0; the software run holds no device (Mesa software drawing). Other jobs ran on the computer during the runs (a virtual machine and a .NET build), so the load was not controlled.
- Harness: a private copy of the 0051 measurement harness (not committed) with the new app paths and the hidden option. 100 agents in 10 teams, private server, data folder, and session bus.
- Evidence: `.agents/work/0064-office-furniture/evidence/` folders `t9-props` (first full run with props), `t9-hidden-loaded` (first hidden run, taken while the computer was busy), `t9-hidden` and `t9-props-pair` (the hidden and props runs of `integrated driver memory` one after the other), `t9-props-driver-again` (one more driver run with props).

| Measure                                                   | With props                                                                          | Hidden                                                                                 | R2 baseline            | Budget                             | Verdict                                    |
| --------------------------------------------------------- | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- | ---------------------- | ---------------------------------- | ------------------------------------------ |
| First show, driver                                        | 76 to 234 ms (10 runs)                                                              | 131 to 263 ms (10 runs)                                                                | 60 to 229 ms           | under 2 s                          | pass                                       |
| First show, integrated                                    | 69 to 99 ms (10 runs)                                                               | 128 to 271 ms (5 runs, loaded run)                                                     | 62 to 79 ms            | under 2 s                          | pass                                       |
| Scroll, 10 s, driver, share of frames at 17 ms or less    | 0.9920, 0.9920, 0.9952, 0.9952, 0.8523, 0.9357 (6 runs)                             | 0.9919, 0.9904 (quiet); 0.9422, 0.9390 (loaded run)                                    | 0.9920 to 1.0 (4 runs) | at least 0.95                      | pass in 4 of 6 runs, miss in 2 (see below) |
| Scroll, integrated                                        | 0.9920, 0.9920, 0.9888, 0.9855                                                      | 0.6162, 0.6093 (loaded run)                                                            | 0.9872, 0.9904         | at least 0.95                      | pass                                       |
| Scroll with 30 agents waiting (motion phase)              | 0.9802 (605 frames, max 114 ms)                                                     | not run                                                                                | 0.9823                 | at least 0.95                      | pass                                       |
| Idle frames, reduce motion on, statuses settled           | 0, 0, 0 in 3 counts of 10 s                                                         | not run                                                                                | not in R2              | 0                                  | pass                                       |
| Frames with reduce motion on while statuses still changed | 4.3 per s                                                                           | not run                                                                                | not in R2              | none set                           | noted                                      |
| Idle frames, reduce motion off                            | 3.2 per s                                                                           | not run                                                                                | 3.2 per s              | at most 12 per s                   | pass                                       |
| Frames while minimized                                    | 0                                                                                   | not run                                                                                | 0                      | 0                                  | pass                                       |
| Memory (PSS), isometric against Flat                      | 471,442 against 450,700 kB (+20.3 MB); repeat 452,793 against 435,788 kB (+16.6 MB) | 429,661 against 423,759 kB (+5.8 MB); loaded run 309,315 against 267,430 kB (+40.9 MB) | +15.9 MB (+16,258 kB)  | at most 50 MB more than Flat       | pass                                       |
| App size (desktop binary plus sidecar)                    | +833,072 bytes (+163,664 and +669,408)                                              | not applicable                                                                         | +155,648 bytes         | at most 1 MB more than before 0051 | pass                                       |
| Speed check median, driver                                | 16 ms (max 29, 23, 17)                                                              | 16 ms (max 36, 45)                                                                     | 16 ms (max 19, 20)     | not set                            | noted                                      |
| Speed check median, integrated                            | 16 ms (max 38, 36)                                                                  | 16 ms (max 100, quiet run); 22 ms (max 75, loaded run)                                 | 16 ms (max 29)         | not set                            | noted                                      |
| Speed check, software (Mesa)                              | median 20 ms, max 72, available                                                     | not run                                                                                | median 16 ms, max 51   | passes the check                   | pass, 4 ms slower than R2                  |
| Speed check, slowed by 25, 10, 5                          | median 16 ms in each, scene available                                               | not run                                                                                | 25: 16 ms; 10: fails   | not set                            | noted                                      |

- Show time: driver (`showMs`, 5 tries each in 2 runs) and integrated (5 tries each in 2 runs). The driver show time with props is inside the R2 range; the slowest, 234 ms, is 5 ms above the R2 slowest.
- Scroll misses: two driver runs with props (the first pair run, 0.8523 with max 124 ms and 0.9357 with max 70 ms) were under 0.95. The run before and the run after, with the same app, gave 0.9920 and 0.9952. Runs with props hidden show the same swing when the computer is busy (0.9422 and 0.9390 on the driver, 0.61 on the integrated graphics), so the dips follow the load of the computer and not the props, but this was not proven; the share depends on other jobs and is not a stable number on this computer. Under OD-7, T9 is a trend and T13 is the binding run, so this open point (the driver scroll under 0.95 in 2 of 6 runs) is carried to T13, which measures it again on the slowed processor setup.
- Memory: the absolute PSS moves by about 20 MB between runs of the same build, so the Flat difference is a trend of 16 to 21 MB with props. It is 1 to 5 MB above R2 and far inside 50 MB. The hidden figure of the loaded run is not used.
- App size: the baseline is a release build of main d423ca4, made on Dec 12 with the 0051 build script. `office-harness-desktop` 21,101,520 against 20,937,856 bytes; `office-harnessd` 18,818,808 against 18,149,400 bytes. The sidecar grows by 669,408 bytes for reasons outside the scene code (it is the Rust server), so the 833,072 bytes is the whole difference between the two builds and not a measure of the props alone.
- Speed check: `checkFrames` is 60 in every run.

SC-006 line (integrated speed check median, props against hidden, at most 10 percent above): with props 16 ms (2 runs: 16, 16); hidden 16 ms (quiet run) and 22 ms (loaded run). Props are 0 percent above the quiet hidden run, so the line holds (pass). The hidden quiet run did not finish its show phase (`no scene frame`, then the 120 s script timeout), so the hidden integrated show and scroll figures come from the loaded run only. The speed check is 60 frames of 16 ms on a real display, so a 10 percent step is 1.6 ms, below the 1 ms resolution of the timer; the line cannot see a smaller change than one frame step.

OD-17 line (cost of `isometricLayout` plus `sceneContentKey` at 100 agents in 10 teams, window 1944 by 1080, middle region 1200 CSS px, at most 2 ms more with props than hidden, as the median of 100 rebuilds from Needs you wait-time ticks): MISS without the D8 cache (build fe78219); the cache is measured below.

| Run           | Rebuilds | Median  | p90      | Max      |
| ------------- | -------- | ------- | -------- | -------- |
| Props, run 1  | 102      | 7.70 ms | 10.78 ms | 15.44 ms |
| Props, run 2  | 102      | 5.80 ms | 9.53 ms  | 13.27 ms |
| Hidden, run 1 | 102      | 1.76 ms | 3.78 ms  | 8.14 ms  |
| Hidden, run 2 | 102      | 1.67 ms | 3.27 ms  | 4.59 ms  |

The difference of the medians is 5.9 ms (run 1 props against run 1 hidden) and 4.1 ms (run 2 props against run 2 hidden), over the 2 ms budget.

- Method: Playwright with Chromium (swiftshader), a production build with `vite build --minify false` so function names stay, preview on port 4477. 100 agents (CEO, 10 teams of 9, 9 without a role), 6 agents with a waiting Needs you item, viewport 1944 by 1080. The CDP profiler ran with a 25 microsecond sampling interval for 102 s. The time of every sample whose stack holds `isometricLayout` or `sceneContentKey` was added (each sample counts the time to the next one, at most 5 ms), and the samples were grouped into one rebuild when less than 200 ms lay between them. The function names did show in the profile, both `isometricLayout` and `sceneContentKey`.
- Deviations: the ticks are the real one-second ticks of the Needs you clock over 102 s, not ticks of a paused page clock, so the profile holds 102 rebuilds, not exactly 100. The profiler at 25 microseconds slows the page, so the figures are larger than an unprofiled run; both modes carry the same overhead, so the difference between them is the figure to read. The figures vary by up to 2 ms between runs of the same mode, so a difference of 4 ms and more is not noise.

With the D8 cache: build 452e280 (the placement cache in `furnishing-cache.ts`, with the review fixes). Same method as above, one run each, run one after the other. Before the props run the load average was 7.69 and before the hidden run 10.12, with a virtual machine running on the computer in both; no .NET or cargo build ran.

| Run                | Rebuilds | Median  | p90     | Max     |
| ------------------ | -------- | ------- | ------- | ------- |
| Props, with cache  | 102      | 1.97 ms | 3.80 ms | 4.63 ms |
| Hidden, with cache | 102      | 1.98 ms | 3.67 ms | 5.49 ms |

The difference of the medians is -0.01 ms (props 1.97 ms, hidden 1.98 ms), inside the 2 ms budget: pass. Without the cache the difference was 4.1 to 5.9 ms and the props median was 5.8 to 7.7 ms. With the cache the props median is the same as the hidden one, within the noise of one run each. The function names `isometricLayout` and `sceneContentKey` showed in the profile. The packaged app was not rebuilt and the driver scroll was not re-measured with the cache, because the load was not low (load average 7 to 10 and a virtual machine running).

Gaps: the hidden setup was not run for the motion, reduce motion, minimized, software, and slowed phases (not asked); the hidden integrated show and scroll come from the loaded run only, and the quiet hidden run lost its show phase; the scroll share of the driver is not stable on this computer under load; the OD-17 figures use real-time ticks and a profiler, not a page clock; no separate figure for the cost of the key alone; the with-cache OD-17 figures are one run per mode on a busy computer, and the packaged-app measures (scroll, show, memory, size) were not repeated with the cache; the app size difference includes changes outside the props; screenshots are in the evidence folders only.

## R6: the fit table (T12a, Amendment 3)

The check of OD-18 failed for 1,427 of 6,620 cases, because the capacity of a slot (D2) was never measured against the placement. `src/shell/building/isometric/fit-table.ts` now lists, for each floor type, column count, row count, slot, and sub-position, the kinds that the real placement keeps.

- **Size.** 684 entries, 60,299 bytes (2,330 lines after prettier). A key is `floor type|columns|rows|spot`, for example `team|5|2|side-wall:1`. A cell is named by its column only, because the row count is in the key. A spot that the table does not list holds no kind. Floors of more than 14 desks use the rows of 14.
- **How it is made.** `bun run scripts/generate-fit-table.ts` (from `src/apps/desktop`, then `bunx prettier --write` on the file) places every kind of every slot alone, at every sub-position, at the widest building width of each column count (407, 599, 791, 983, 1128), for 1 to 14 desks on the three floor types, with the same helpers as the sweeps (`placement-measure.ts`). A kind is listed for a key only when it was placed in every desk count that gives the key.
- **The draw.** `arrangementOf` draws only kinds and sub-positions that the table lists, so it still depends on the floor key, the columns, and the desk count and never on the live width (FR-002). A slot with no fitting kind stays empty. Cost: a lookup, about 11 microseconds for one arrangement, and the placed floors stay in the cache of D8.
- **Drift guard.** The check of OD-18 in `furniture-sweep.spec.ts` (the `failing` mark is removed) places every kind that the table lists and every drawn prop, at the same widths and desk counts, and fails when one is left out. When placement changes, make the table again.
- **SC-001 at 1200 px, before and after** (the same seeds as R5c): team floor of 8, 1,000 team ids, 4 kinds on all without the board and 5 on all with it, before and after; CEO floor with no temp, 2 and 2; No team floor of 8, 3 and 3. The lead room shows a prop on all 1,000 team floors. No count changed, so no Deviation is written.
