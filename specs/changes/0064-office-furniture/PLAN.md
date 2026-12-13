---
status: draft
spec: specs/changes/0064-office-furniture/SPEC.md
commits: per-task
approved_by:
approved_at:
---

# Plan: Furniture and props in the office (0064)

## Summary

The Isometric office gets more furniture. Each room gets solid furniture of new kinds in its free floor and wall space (closed cabinet, seating, water or coffee point, wall board, floor lamp), each lead room gets at least one prop of its own, and each desk gets small props beside the laptop (cup, desk lamp, stack of paper, small plant, book). Nothing is stored: a floor's look comes from its team (or its floor kind), the number of desk columns, and the number of desks that show, and a desk's props come from the agent, both through a small fixed hash, so a restart, a second window, a rename, and a move keep the look, while different teams and agents differ. A prop that would touch a wall, window, desk, plate, sign, mascot, the 0051 set, or another prop is left out, and no floor, room, or desk changes size or place.

**How it is built:** pure functions pick which kinds a floor or desk gets and in which named slot (`arrangement.ts`, `desk-props.ts`); a second layer turns slots into world places and tests each prop against the obstacles of FR-005 in the same space the scene uses (`prop-placement.ts`); the props are more `SceneBox` parts and a few instanced shapes in the existing scene, lit by the one 0051 light. No new dependency, no server change, no stored value.

**What you get:** furnished rooms and lead rooms (phase 1), props on every desk (phase 2), a mockup page where the owner picks the look of each kind, and a switch for tests that draws the scene without props (A14).

**What it will not do:** the spec's Out of scope list, no moving or status-driven props, no setting, no change of the 0051 set or of any floor size.

**Shape of the work:** 13 tasks in 2 phases, 2 pull requests in order (phase 1: T1 to T9, rooms and lead rooms; phase 2: T10 to T13, desks and the final gate), one signed commit per task. **Effort:** Large. **Main risk:** the free space is small. At a middle region of 1200 CSS px the building is 1128 px wide (5 desk columns, about 150 units free beside the last column), so a floor has little free floor beside its desks, so the counts of SC-001 (4 kinds on a team floor, 2 on the CEO floor, 3 on the No team floor) may not be reachable; T1 measures it first and A7 lets a lower count be recorded as a deviation. A second risk is the desk top: a prop beside the laptop may enter the mascot's place, so T1 measures that before any desk art (OD-9).

**Decisions made on the owner's behalf (he may overturn them):** OD-1 to OD-17 under Decisions. **Blocker:** B1, the owner's pick of the look of each kind from the mockup page (T2); it gates T6 to T9 and T11 to T13. T1 and T3 to T5 run before the pick, with placeholder boxes; T10 waits as well, because it needs phase 1 merged. While B1 is open, the work stops at the stop point of B1.

## Goal

Every FR, SC, and PB of `specs/changes/0064-office-furniture/SPEC.md` proven by unit and e2e tests, stills, and measurements, with CI green, then the change merged into the living spec at ship time, with the split of `office-scene` into `office-scene` and `office-isometric` that the spec's Clarifications decide.

## Start gate

**0051 must be on `main` first.** 0051 (PR #266, branch `feat/0051-office-isometric`) holds every file this plan changes (`shell/building/isometric/`). Do not start T1 before `git merge-base --is-ancestor feat/0051-office-isometric main` succeeds (or the merge commit of #266 is on `main`). Branch from that `main`. If 0051 changed shape in review, read each symbol named here again; tasks name symbols, not line numbers.

## Context

Abbreviations: `D/` = `src/apps/desktop/src`, `E/` = `src/apps/desktop/e2e`, `B/` = `D/shell/building`, `I/` = `B/isometric`. Read at the head of `feat/0051-office-isometric` (5839e52) on 2026-12-13. The repository has no project instruction file at its root.

- **Width.** The building view is capped at `max-w-6xl` (1152 px) with `px-3` padding (`B/building-view.svelte`), so `isometricLayout` gets `min(region, 1152) - 24` as `width`: about 1128 at a region of 1200, 1250, or 1600 CSS px, which gives 5 columns and about 150 units free beside the last column. Every width in this plan is a middle region width and goes through that map; T1 records the real map from an e2e measurement (`E/layout-measure.spec.ts` is the precedent). The 1200 to 1250 resize of SC-003 therefore changes nothing in the layout; T8 adds a resize pair below the cap that keeps the columns.
- **Layout.** `I/isometric-layout.ts`: `isometricLayout`, `placeFloor` (builds one floor's `SceneBox` list and prop list from the room frame, `wallFurnishing`, `floorFurnishing`, `officeBoxes`, `deskBoxes`), `floorPlanOf` (room width, columns, rows, the lead room in the back left corner, `COLUMN_WORLD_WIDTH` 192 units), `leadRoomOf`, `memberAreaOf`, `deskBoxAt`, `characterBoxAt` (the character's largest place in every pose), `projectInFloor`, `floorSignOf`, `sceneContentOf`, `sceneContentKey` (the scene redraws only when this text changes), `depthRangeOf`. The layout is pure; the canvas and the HTML overlay both read it.
- **0051 set.** `I/room-furniture.ts`: `wallFurnishing`, `floorFurnishing`, `windowSpans`, `rugs`, `plant`; the shelf and plants stand from the right wall, the picture follows the window strips, so they move with the width. `PropKind` is `plant | hill` with `PROP_SIZES`; the instanced shapes are drawn by `I/furniture.ts` and `I/scene.ts`.
- **Desk and lead room.** `I/desk-furniture.ts` (`deskFurniture`, `chairAt`, laptop 30 wide centred on a desk 84 by 40 by 24, top 7 thick). The lead room is 196 units wide and about 200 deep inside its walls, with its own window and a door in the front 90 units of the glass wall (SPEC A13).
- **Tones and themes.** `I/scene-colors.ts` (`TokenTone`, `TONE_TOKENS`, `sceneColorsOf`), `I/art/decor-colors.ts`, the `--iso-*` tokens in `D/styles/tokens.css` for both themes; `D/shell/theme/no-raw-colors.spec.ts` lists the art folders that may hold raw colors.
- **Identity.** `Floor.id` is `CEO_FLOOR_ID`, `team.id`, or `NO_TEAM_FLOOR_ID` (`B/building.ts`); `Floor.number` and `Floor.teamName` change and must not be inputs. `Desk.agentId` is the agent's id and survives a rename and a move. No hash or seeded random helper exists in the app (searched `D/`), and the spec bans the clock and chance as inputs.
- **Overlay.** `I/isometric-building.svelte` places the plate, signs, marks, and the note over the canvas; the canvas is `pointer-events-none` and `aria-hidden`, so a prop never takes a pointer or a place in the accessibility tree. The plate is at most 140 CSS px wide and 34 high, below the desk's art box.
- **Tests.** Unit: `bun test src` (`I/isometric-layout.spec.ts`, `I/room-furniture.spec.ts`). e2e: `E/office-isometric.spec.ts`, `E/office-scene.spec.ts`, fixtures `E/support/isometric-fixtures.ts`, `E/support/mock-core.ts`, `E/support/window-fixtures.ts`; CI runs Playwright on Linux with software WebGL and the scene check seeded `available`.
- **Rules.** `bun test src`, `svelte-check`, eslint, prettier from `src/apps/desktop`; SPDX header on each new file; no vendor, agent, or workflow names, no em dash, and no readable word on a prop (FR-008, A10); owner reference images never enter the repository; builds and tests run one at a time.
- **Written beside the spec:** `research.md` (T1, the measured free space and the slot table). No `data-model.md` (nothing is stored) and no `contracts/` (no new interface that others use).

## Decisions

- **D1 Identity and the hash (FR-002, FR-003, A5).** `I/prop-identity.ts` holds `hashText` (32-bit FNV-1a over UTF-8) and `seededPicker(seed)` (mulberry32). The arrangement seed is the text `floorKey|columns|deskCount`, where `floorKey` is `Floor.id`; the desk prop seed is `agentId`. Nothing else is read: no name, number, role, time, `Math.random`, or other floor. The two functions are 20 lines and are written here because the app has none and a dependency for 20 lines is not worth its age and weight check.
- **D2 Named slots, so a resize moves nothing (FR-002, A6).** An arrangement is a list of `{ kind, slot }`, where a slot is a name tied to the desk grid, not to the width: `back-wall:<boundary>` (a wall board or a tall piece on the back wall above a column boundary, between two desks, where no mascot stands), `margin-end:<row>` (floor at the right end of a desk row, anchored to the grid's right edge), `cell:<row>:<column>` (an empty cell of a partly filled last row, for example 2 empty cells for 8 agents at 5 columns), `front:<boundary>` (floor in front of the last row, at a column boundary, clear of the plates), `side-wall:<row>` (along the right side wall beside a desk row, clear of the 0051 shelf and plants, a standing piece or a hung board), `ceo-office:<side>` (the CEO's office beside the CEO desk, A11), and `lead:<corner>` (lead room, D6). T1 may add a family where the measurement shows room, and drop one where it shows none (OD-4). The list depends only on columns and desks, so at a width change that keeps the columns, every slot keeps its kind and its place relative to the desks. Each slot has a capacity, the smallest free size that it has at every width with the same column count, from the smallest middle region that gives that count (336 CSS px for 1 column, the 0051 minimum) to the cap, so the choice of kinds never depends on the width. `arrangementOf` draws, from a seeded permutation of the kinds that fit the slot's capacity, the kind of each slot, and so reaches at least 4 distinct kinds on a team floor whenever the slots allow it, instead of leaving it to luck (SC-001). **Variety for SC-002 (OD-14).** With 5 columns, a floor has only about 4 slots for about 4 kinds, so order alone gives about 24 arrangements and SC-002 would pass in about 44 of 100 offices (review arithmetic over 45 pairs of 10 teams). Three levers raise the count of different arrangements without a stored value: (a) once the floor holds the minimum distinct kinds of SC-001, a further slot may take a kind again; (b) a slot deeper or wider than twice the footprint of its kind (a `margin-end` slot is a row deep, 352 units) gets seeded sub-positions spaced further apart than the wider of the kinds that may stand there, so two floors with one kind in different sub-positions show different arrangements under the spec's definition; (c) the `side-wall` family adds slots. T1 computes N, the number of arrangements that differ from each other under the spec's definition at 5 columns and 8 desks, and the predicted SC-002 pass rate; if the rate is below 0.9 with all three levers, the plan stops at the B1 stop point and puts SC-002 to the owner with B1 (a lower SC-002 as a Deviation, or more kinds as a spec change). Each slot is then fitted alone against the obstacles at the current width (D3); a slot that does not fit is left out, and brought back when it fits, which is the only change FR-002 allows. Slots are laid out so that two slots never overlap by construction, so leaving one out never changes another.
- **D3 One geometry for the check (FR-005).** A prop passes only when, in world space, it stays inside its floor and clear of the boxes that the layout already holds for that floor (walls, windows and sills, glass wall, rail, door, desks and their shadows, chairs, the 0051 set, planks excluded by the Cross term, rug excluded), and, in screen space after `projectInFloor`, clear of the largest places that the overlay and the scene can use: the window frames and sills, the picture, the open shelf and its books, the laptop in its largest state, the top of every desk (for a room prop), the plate (140 by 34 CSS px below the desk's art box), the Needs you sign, the selected mark, the focus mark, and the sleep sign of every desk whether shown or not, the mascot in every pose (`characterBoxAt` and the mascot of every kind), the floor sign at the width of its longest name (`FloorSign.maxWidth`), and the floor note at its longest text with the New agent button. These places are exported from the layout as one list per floor (`reservedPlaces`). The overlay sizes come from Tailwind classes in `B/desk.svelte`, not from shared constants; the layout names each size once as a constant, the components keep their classes unchanged (no look change), and an e2e probe guards the drift (T4, OD-16). A placed prop also gets a `visible` flag: at most half of its screen box lies under nearer scene boxes or overlay places; only visible props count toward SC-001 and FR-004.
- **D4 Kinds, footprints, and tones.** `I/furniture-kinds.ts` (types `RoomKind` and `DeskKind`; the name keeps clear of the 0051 `PropKind` of the instanced shapes) holds the two closed lists (room: closed cabinet, seating, water or coffee point, wall board, floor lamp; desk: cup, desk lamp, stack of paper, small plant, book), the footprint of each kind in world units (width, depth, height, and whether it stands or hangs), and its tones. Until B1 is answered, footprints are the caps of the mockup rule in T2: cabinet at most 56 by 24 by 40, seating 64 by 30 by 30, water or coffee point 24 by 22 by 44, floor lamp 14 by 14 by 56, wall board 52 by 4 by 30; cup 10 by 10 by 9, desk lamp 14 by 14 by 22, stack 18 by 14 by 6, small plant 14 by 14 by 14, book 18 by 13 by 4. T1 confirms or lowers each cap against the measured free space; the owner's pick may only choose a look inside its cap, and the number of forms of each kind (OD-12), so the pick never changes a slot, a capacity, or an arrangement rule of T3 and T5. Wall boards are at least 3 units thick so one edge shows beside the front (0051/FR-008, SC-007). New tones are tokens in `D/styles/tokens.css` in both themes, listed in `TONE_TOKENS`; fixed decoration colors (a book spine) go to `I/art/decor-colors.ts`.
- **D5 Shapes.** A prop is built in code from the same boxes the scene already draws (`SceneBox` with a tone) and, only where a round shape is needed (cup, lamp shade, plant leaves), from a new `PropKind` instanced shape in `I/furniture.ts` and `I/scene.ts`, as the plant is today. No model or image file, no text on a prop (marks on a book are bars and dots). A prop that cannot be built is left out and the rest draws (0051/FR-008): `buildProp` returns `null` and the placement skips it.
- **D6 Lead room (FR-004, A13).** Slot `lead:back-left` is the left back corner, which holds a prop at every width; its footprint is limited by A13: inside the 196 by about 200 unit room, 20 units beside the left wall for a tall piece, clear of the window above the sill (11 units), the floor sign, and the wall top, clear of the desk's shadow (8 units past the desk). T1 measures the exact corner rectangles; `lead:back-right` and `lead:front-left` are tried the same way and may stay empty. FR-004 asks for one; the second is added only where the check passes.
- **D7 Props hidden for tests (A14).** `isometricLayout` takes `hasProps` (default true). `B/building-view.svelte`, where `isometricLayout` is called and whose layout also feeds the speed check, reads `window.__OFFICE_SCENE_PROPS__ === false` once at start; the e2e fixture sets it with `page.addInitScript`, and its type is declared next to the reader. Nothing writes it in the app, so the user has no switch (spec: no control). The overlay's floor element also carries `data-furniture`, a read-only text of the placed props as `kind@slot` pairs (`left-out` for a skipped slot, `hidden` for a placed prop that is not visible; the text is empty while props are hidden), so e2e reads the arrangement from the DOM, not from pixels; it adds nothing to the accessibility tree. These two are the only product code that exists for tests; the spec asks for the first (A14).
- **D8 Redraw.** Props are part of `SceneContent.boxes`, so `sceneContentKey` includes them and a change of arrangement redraws once (0032/FR-005). Props animate nothing; the motion tick is not touched. Budget (OD-17): with 100 agents in 10 teams, the layout build plus `sceneContentKey` with props takes at most 2 ms more per rebuild than with props hidden (median of 100 rebuilds on the development computer). T9 measures it; if it is over, the placed props of a floor are kept in a cache keyed by the arrangement seed and the width, so a Needs you wait-time tick reuses them and the key text of props is built once per change.
- **D9 Constitution check.** Desktop only; no server, wire, or schema change; no stored value (PB-4); no new dependency; SPDX header on each new file; the mockup page contains no owner reference image and no vendor art; public text names no vendor, agent, or workflow; builds and tests run one at a time. No conflict.
- **D10 Two phases, two pull requests (OD-1).** The change is large in review and splits at a clean seam: rooms and lead rooms (US1, US3) use the placement engine and need the obstacle model; desk props (US2) reuse the hash and the reserved places and add one task of their own. Each phase passes its checks without the other. No umbrella branch: phase 1 merges to `main`, phase 2 branches from `main` after it. The spec's merge and the living spec split happen once, in T13; if phase 2 is dropped, the ship step of OD-15 runs after phase 1 instead.
- **D11 Commits.** `per-task`: one local signed commit per task, on `feat/0064-room-props` for phase 1 and `feat/0064-desk-props` for phase 2, both from `main`. Push and PR need their own go-ahead.

### Owner decisions taken on his behalf (OD-n)

- **OD-1** Two pull requests in order, no umbrella branch (D10).
- **OD-2** The props-hidden switch is a window global read at scene load, set only by tests, and each floor element carries a read-only `data-furniture` text for tests (D7).
- **OD-3** The hash and the seeded picker are written in the app, not imported (D1).
- **OD-4** The slot families and the footprint caps of D2 and D4 are the starting values; T1 may lower a cap or drop a slot family where the measurement shows no room, and records a lower count as a deviation (A7).
- **OD-5** A desk prop that would enter the largest place of the mascot is not allowed: T10 sets each desk kind's height cap so the prop stays clear, and if no side of the laptop has room for any desk kind, the plan stops and asks (risk R2).
- **OD-6** The floor key is `Floor.id`, and a team keeps its look through a rename, a deletion above it, and a move of the floor.
- **OD-7** SC-006 is checked on the development computer as a trend in T9, and on the reference computer of the 0051 QA report in T13.
- **OD-8** Props are drawn for the Isometric style only; the Flat style and the Unavailable notice are untouched (PB-1).
- **OD-9** The mascot's reserved place for a desk prop is its screen box cut off at the projected back edge of the desk top, because the desk already hides the rest; the whole box would leave no room on a desk top (measured by review: it covers all of it but 9 units at each end). T1 measures the height each desk kind may have under this rule; a kind that cannot fit at any height is a spec change and stops only that kind.
- **OD-10** `deskCount` is the number of desks drawn: the member desks plus the office desk, also when the search hides the lead (the empty desk still draws). An empty desk has no agent, so it shows no desk props; this is recorded in the Clarifications of `SPEC.md` by T5.
- **OD-11** An arrangement is a list of slots with kinds; a prop is counted by SC-001 and FR-004 only when it is visible (D3).
- **OD-12** A9's "number of each kind" is the number of forms (looks) of a kind that the arrangement may use, not how many props of a kind stand on a floor; how many stand comes from the slots (D2). T2 records this reading in the Clarifications with the pick.
- **OD-13** SC-001 counts the visible room props of the whole floor, the lead room included, because a lead room prop is a room prop of the arrangement. A count below SC-001 is a Deviation only down to a floor: a team floor 3 new kinds, the CEO floor 1, the No team floor 2, each as the minimum over 1,000 team ids (T1). Below the floor, T1 stops at the B1 stop point. Every proposed Deviation is shown on the T2 page and put in the B1 question, so the owner sees it before any art.
- **OD-14** SC-002 gets the variety levers of D2 (a repeated kind after the SC-001 minimum, seeded sub-positions in deep slots, the `side-wall` slot family); if T1 predicts a pass rate below 0.9 with all three, the plan stops at the B1 stop point and asks the owner.
- **OD-15** If phase 2 is dropped, a ship step after phase 1 merges FR-001, FR-002, FR-004, FR-005, FR-006, and the room part of MODIFIED 0051/FR-008 into the living specs, with the split of T13, and records FR-003 and SC-004 (desk props) as Deviations with the owner's decision; phase 1 alone never claims the desk props.
- **OD-16** The overlay sizes stay Tailwind classes in the components; the layout names them as constants, and an e2e probe fails when they drift (D3, T4).
- **OD-17** The layout build plus `sceneContentKey` with props may cost at most 2 ms more per rebuild than without, at 100 agents; over that, the cache of D8 is added.

### Blocker

- **B1 (owner): the look of each kind.** The owner chooses the look, the colors, and the number of forms of each kind (OD-12) from the mockup page of T2. B1 gates T6 to T9 and T11 to T13; T10 waits too, because it needs phase 1 merged. No look is chosen on the owner's behalf: a default look that he later overturns would be a spec change (SPEC, Design). The plan can be approved while B1 is open.
- **Stop point while B1 is open.** After the start gate: T1, T3, T4, and T5 done and committed with the placeholder boxes; the T2 page built and shared with the owner, with the T1 numbers, the predicted SC-002 rate, and any proposed Deviation (OD-13, OD-14); then report and wait. Nothing after the stop point runs before the pick is recorded.

## Scope

In: D1 to D11, the tests named per task, the mockup page and the fixed design copy, the measurements, the living spec merge and split, and the archive move at ship.

Out: the spec's Out of scope list (status-driven or moving props, any setting, Flat props, sound, larger floors, new mascots, a change of the 0051 set, cast shadows); any server or wire change; any new dependency; any owner reference image in the repository.

## Phases

| Phase | Outcome                                                                      | Tasks      | Branch (from `main`)   | PR base | Needs                             |
| ----- | ---------------------------------------------------------------------------- | ---------- | ---------------------- | ------- | --------------------------------- |
| 1     | Furnished rooms and furnished lead rooms; the props-hidden switch; stills    | T1 to T9   | `feat/0064-room-props` | `main`  | 0051 on `main`; B1 for T6 to T9   |
| 2     | Props on every desk; the final gate; the living spec merge and split at ship | T10 to T13 | `feat/0064-desk-props` | `main`  | phase 1 merged; B1 for T11 to T13 |

Phase 1 excludes: desk props, FR-003, SC-004. Phase 2 excludes any change of the room props. Each phase passes `bun test src`, `svelte-check`, eslint, prettier, and the Playwright files it adds on its own baseline.

## Tasks

### Phase 1

#### T1 Gate and measurement (D2, D4, D6; A7, A13)

Files: `specs/changes/0064-office-furniture/research.md` (R1 the free space and the slot table, R2 the speed baseline with props hidden, R4 the desk top), the Deviations of `SPEC.md` if a count falls.
Steps: check the start gate; run the baseline checks on the new branch (`bun test src`, `svelte-check`, eslint, prettier, the building e2e files); measure the map from a middle region width to the building width with an e2e measurement and use it for every width below; with a throwaway script (not committed) run `isometricLayout` for team sizes 1 to 14, middle regions 336, 480, 700, 1200, 1600 CSS px, the CEO floor with 0, 1, and 3 temps, and the No team floor with 1 to 14 agents, and record the capacity (D2) and the largest free rectangle in world units after the world obstacles of D3 (min and max over sizes and widths); measure the lead room's corners as A13 does; measure the CEO office beside the CEO desk and the empty cells of a partly filled last row; measure the desk top (R4, OD-9): for each side of the laptop and each desk kind, the height at which the prop stays outside the mascot's screen box cut at the desk top's back edge in every pose of every mascot kind, outside the plate and the sleep sign, and inside the desk (84 by 40); record the speed-check median and the scroll frame times with 100 agents and no props as the baseline of SC-006.
Depends on: none.
Done when: R1 lists, per slot family, the free size at each width (the 1-column capacity at 336 CSS px included), the confirmed or lowered footprint cap of each kind, desk kinds included (D4, OD-9), which slot families stay or are added, the count of new kinds per floor type at 1200 px as the minimum over 1,000 team ids against SC-001 (a lower count down to the floor of OD-13 is written into Deviations with the reason, as A7 says; below the floor, stop), N and the predicted SC-002 pass rate with the levers of D2 (below 0.9, stop, OD-14), and the sub-positions of each deep slot; R2 holds the baseline numbers with the computer's model.

#### T2 Mockup page and the owner's pick (D4, B1; FR-008, A9, A10)

Files: `specs/changes/0064-office-furniture/design/furniture.html`, `furniture-light.png`, `furniture-dark.png`, `README.md`.
Steps: build one static page (hand-written HTML and canvas or inline SVG, no dependency, no owner reference image, no vendor art) that shows a team floor at 1200 CSS px in the look of 0051 with the five room kinds, the five desk kinds, and a lead room, each kind in two or three looks (size class inside the caps of D4 and of R1 and R4, colors in both themes) and its footprint printed; label each look A, B, C. The page also shows the T1 numbers, the predicted SC-002 rate, and every proposed Deviation (OD-13, OD-14), and asks the B1 question with them. Share the page with the owner. When he answers, keep only the chosen looks and write the pick, with the reading of OD-12, under "Owner decisions" in the README and in `SPEC.md`'s Clarifications.
Depends on: T1 (the caps).
Done when: the page opens offline in light and dark; the pick is recorded and the fixed copy is committed; no image in the folder comes from the owner or a vendor; the README lists the footprint and tones of each chosen look. Blocks T6, T7, T11 until the pick is recorded.

#### T3 Kinds, identity, and arrangement (D1, D2, D4; FR-002, SC-002)

Files: `I/prop-identity.ts`, `I/furniture-kinds.ts`, `I/arrangement.ts` (each with its `.spec.ts`).
Tests first: `hashText` fixed vectors; `seededPicker` returns the same sequence for the same seed; `arrangementOf({ floorKey, columns, deskCount })` returns the same list on 1,000 calls and across a simulated restart (new module instance); it differs when only the team changes; it ignores a name, a floor number, and the time (fake clock); a helper `differentArrangements(a, b)` implements the spec's definition (pair by kind then nearest place, differ at 2 unpaired props or a pair further apart than the wider prop) and a test counts, over 1,000 simulated offices of 10 random team ids with 8 desks and 5 columns (the most at any width), that at least 900 offices have at most 1 pair that does not differ (an early guide only; SC-002 is checked on placed output in T5).
Depends on: T1.
Done when: the unit tests pass; `svelte-check`, eslint, prettier clean; every arrangement holds only kinds of the closed lists and each slot at most once; a kind never stands in a slot whose capacity it exceeds; the distinct kinds of a floor's arrangement are at least the number its slots allow; a kind repeats only after the SC-001 minimum is met; sub-positions of one slot are further apart than the wider kind that may stand there.

#### T4 Reserved places and obstacles (D3; FR-005, FR-006)

Files: `I/prop-obstacles.ts` (+ spec), `I/isometric-layout.ts` (`reservedPlaces` per floor; the plate, the signs, the marks, and the floor note with its New agent button as named size constants; the components keep their classes, OD-16), `I/isometric-layout.spec.ts`, `E/office-furniture-probe.spec.ts`.
Tests: `reservedPlaces` holds, for every desk, the plate, the Needs you sign, the selected mark, the focus mark, the sleep sign, and the mascot of every kind in every pose; for a floor, the floor sign at its longest name and the note at its longest text; an overlap helper over world boxes and over screen rectangles; the visible flag of D3; and the e2e probe, which checks that the listed places contain the overlay's real rectangles in every state (selected, Needs you, focused, asleep), at several widths, with a long team name, and for every floor note text.
Depends on: T3.
Done when: unit tests pass; the e2e probe passes; the layout's output is equal to its output before this task, apart from the new `reservedPlaces` field, in `floors` (top, height, left, width, sign, `groundTop`, `backLeft`), `desks` (`artBox`, `home`), `rows`, `height`, and `pinnedHeight` (PB-2; `hasProps` comes in T5).

#### T5 Slots, placement, and the switch (D2, D3, D7, D8; FR-001, FR-005, PB-2, A14)

Files: `I/prop-placement.ts` (+ spec: slot to world place, `placeRoomProps(arrangement, frame, obstacles)` leaves a prop out, never moves another, sets the visible flag; the lead room slots of D6 too), `I/isometric-layout.ts` (`hasProps` input; `placeFloor` adds the placed props as boxes; placeholder boxes in the tone of each kind), `I/scene-colors.ts` and `D/styles/tokens.css` (placeholder tones, replaced in T6), `B/building-view.svelte` (reads the window switch of D7 and passes `hasProps`), `I/isometric-building.svelte` (the `data-furniture` text on each floor element), `E/support/isometric-fixtures.ts` (`openWithoutProps`), `SPEC.md` (a Clarification for OD-10).
Tests first: a sweep over the SC-005 grid (team sizes 1 to 14 x widths 336, 480, 700, 1200, 1600; the CEO floor with 0, 1, 3 temps; the No team floor 1 to 14) that asserts 0 props cross or cover an obstacle of D3, 0 props outside their floor, and the layout with props, with the 0064 entries (prop boxes, `reservedPlaces`, `data-furniture` text) removed, deep-equal to the layout with `hasProps` false (PB-2, both ways with T4); a resize sweep over middle regions 1200 to 1250 and 700 to 750 CSS px (the second pair is below the cap and keeps its 3 columns) and back that asserts each prop keeps kind and place relative to the desks, and that only props flagged as left out or brought back differ; a fixture with a very long team name and the longest note keeps every prop clear; SC-002 over 1,000 simulated offices of 10 random team ids with 8 desks, on the placed props at the real geometry of a 1200 px region (5 columns), at least 900 offices with at most 1 pair that does not differ; SC-001's counts of visible new kinds are computed on the placed output.
Depends on: T3, T4.
Done when: the sweep and the resize tests pass with the placeholder boxes; the layout key changes when the arrangement changes and not when a Needs you wait time changes (0051/FR-007); `bun test src`, `svelte-check`, eslint, prettier clean.

#### T6 Room prop shapes (D4, D5; 0051/FR-008, SC-007) (blocked on B1)

Files: `I/room-props.ts` (+ spec: `buildProp(kind, look, place)` returns the solid parts), `I/furniture.ts` and `I/scene.ts` (only the instanced shapes the picked looks need), `I/scene-colors.ts`, `I/art/decor-colors.ts`, `D/styles/tokens.css` (tones in light and dark), `D/shell/theme/no-raw-colors.spec.ts` if a new art file holds raw colors.
Tests: every kind of the closed list maps to parts; a standing kind has a top, a front, and a side in three shades under the scene's light (reuse the shade check of 0051); a wall board shows a front and an edge in two shades; no part of a prop uses a flat picture; a kind whose build throws is left out and the others still draw; no text in any part list; every tone of `TONE_TOKENS`, the 0051 tones included, shows a shade difference between its top and its front in the dark theme as well as in the light (the MODIFIED 0051/FR-008).
Depends on: T2 (pick), T5.
Done when: the tests pass; a still of one team floor at 1200 px in light and dark, in `design/`, shows each new standing kind in 3 shades and each hung kind in 2 (SC-007), checked by review against the fixed copy of T2.

#### T7 Lead room props (D6; FR-004, US3)

Files: the lead room shapes in `I/room-props.ts` and the stills in `design/`; the lead slots are placed in T5.
Tests (run on the placement of T5 with the shapes of T6): at every width of the grid and every team size, each team floor's lead room holds at least 1 visible prop standing on its floor, covering none of the lead's desk, chair, laptop, mascot, plate, the room's window, the floor sign, and not the door opening; the lead room keeps its size (equal to the size with props hidden); the empty lead room (lead not matching the search) keeps its props and its label; a team with only a lead keeps the floor note clear.
Depends on: T5, T6.
Done when: the tests pass at 336, 480, 700, 1200, 1600 px; the still of a lead room in light and dark is added to `design/`.

#### T8 e2e and accessibility (FR-001, FR-002, FR-006; SC-001, SC-003, SC-005, SC-007, SC-008)

Files: `E/office-furniture.spec.ts`, `E/support/isometric-fixtures.ts`, `E/support/building-fixtures.ts` (a 3-teams, a CEO, 8-agents-without-role office; a 30-agent office).
Tests: team floor of 8 agents at 1200 px shows visible props of at least 4 new kinds, the CEO floor at least 2, the No team floor at least 3 (or the lower count of the Deviations), lead room at least 1 (counted from the `data-furniture` text of D7, not from pixels); 10 reloads keep every floor's arrangement; two windows of the same width show the same arrangement; light and dark theme keep the same props in the same places; a resize of the middle region across the cap (1200 to 1250) and below it (700 to 750) keeps every prop's kind and place relative to the desks; a team above deleted keeps the floor's arrangement; a rename keeps it; the search narrowing and clearing keeps the earlier look when the desk count returns; accessibility tree with 30 agents holds 0 props, one tab stop, the keys of 0005/FR-008 and 6 uses of Next waiting reach the same desks in the same order as with props hidden; 20 pointer points over props give the same desk (or none) and the same pointer shape on hover and click as with props hidden; an axe scan of the Office view with props has no new violation against the scan with props hidden (as `E/office-scene.spec.ts` scans); at 200 percent zoom the props stay clear of every reserved place; a resize that changes the columns and returns brings back the first arrangement; an agent added to a floor redraws the scene once; the CEO floor keeps its props when the CEO is outside the project choice or the search; an office with no agent shows the CEO and No team floors as 0051 does, with no error.
Depends on: T5, T6, T7.
Done when: the new file passes locally and the full Playwright suite passes in CI; the tab-order and pointer tests also pass with the switch of D7 set to hidden and compare equal.

#### T9 Phase 1 gate (SC-006, PB-5)

Files: `specs/changes/0064-office-furniture/research.md` (R3: numbers with props), `docs/ARCHITECTURE.md` (the Isometric scene entry gains the props: `prop-identity`, `arrangement`, `prop-placement`, `prop-obstacles`, hash seeded by team id and agent id, no stored value).
Steps: measure with 100 agents in 10 teams, as T1: first show, 10-second scroll frame times, idle frames with reduce motion on and off and with the window hidden, memory after 60 seconds, app size against the baseline, the speed-check median with and without props, the cost of `sceneContentKey` and of the layout build with 100 agents, since placement runs on every rebuild, including Needs you wait-time ticks, against the budget of OD-17 (add the cache of D8 if it is over).
Depends on: T8.
Done when: R3 holds each number with the computer's model beside the T1 baseline and each is inside the budgets of 0051/SC-007 to SC-010, or the miss is a Deviation with the owner told; the median of the speed check with props is at most 10 percent above the value with props hidden (SC-006); an `advisor` review of the phase diff has no open blocking finding; the phase PR is ready.

### Phase 2

#### T10 Desk prop sets (D1, D4; FR-003, SC-004)

Files: `I/desk-props.ts` (+ spec: `deskPropSetOf(agentId)` returns which kinds and on which side of the laptop), `I/furniture-kinds.ts` (desk kinds).
Steps: read R4 of T1 (the measurement of the desk top under OD-9) and set the desk kind caps of D4 from it; no new measurement.
Tests first: the same agent id gives the same set on 1,000 calls and across a restart; the set ignores a rename, an order, a team, a role, a floor, a command, and the search; every set holds at least 1 prop; over 1,000 simulated offices of 8 random agent ids, at least 900 offices show at least 5 different sets on one floor (SC-004); two sets differ per the spec (a kind or a side).
Depends on: T4, T5 (phase 1 merged).
Done when: the unit tests pass; R4 shows that at least one desk kind has room on at least one side of the laptop for every pose; if none has, stop, set the plan `blocked`, and ask the owner (OD-5, OD-9). Phase 2 starts only after phase 1 merged.

#### T11 Desk prop shapes and placement (D5; FR-003, FR-005, 0051/FR-008) (blocked on B1)

Files: `I/desk-props.ts` (placement on the desk top beside the laptop, parts), `I/desk-furniture.ts` (`deskFurniture` takes the set), `I/isometric-layout.ts` (`deskBoxes` passes the agent's set; an empty desk shows none), `I/scene-colors.ts`, `D/styles/tokens.css`, specs.
Tests: each desk on 12 fixture floors shows at least one desk prop on the top of the desk, none covering the laptop, the mascot in any pose, the plate, or the sleep sign, and none crossing the desk's edge; the same agent keeps its props after a status and command change (the layout's prop boxes for the desk are equal); a desk of an agent that moves to another floor keeps its set; props are solid in 3 shades (reuse the shade check); a desk with props hidden equals the desk before this change; an empty desk (OD-10) shows none.
Depends on: T2 (pick), T10.
Done when: the tests pass; a still of one team floor with desk props at 1200 px in light and dark is added to `design/`.

#### T12 e2e for desks (US2; FR-003, SC-003 desk part, SC-004)

Files: `E/office-furniture-desks.spec.ts`.
Tests: with 8 agents on one team floor, note each desk's set; restart, reorder agents, rename one, move one to another team, change a command, each time the set per agent is equal; at least 5 different sets among 8 agents in 9 of 10 new offices; the status change leaves the props equal and the laptop, mascot, and plate show the agent as before; a floor with 14 desks still shows props on each desk; the project choice and the search change leave each desk's set equal.
Depends on: T11.
Done when: the file passes locally and the full Playwright suite passes in CI.

#### T13 Final measurements, docs, and ship step (SC-006; PB-1 to PB-6)

Files: `specs/changes/0064-office-furniture/qa-report.md` (the numbers of T9 on the final head, and the reference-computer runs of the 0051 QA report), `specs/office-scene/SPEC.md` and the new `specs/office-isometric/SPEC.md`, the archive move of `specs/changes/0064-office-furniture/`, `docs/ARCHITECTURE.md` (desk props).
Split steps (the whole living spec splits, option A of the Clarifications): move every 0051 entry and every 0064 entry (Intent part, Terms, requirements, user experience, key entities, success criteria, edge cases, assumptions, Out of scope, the 0051 Deviation notes) to `office-isometric`, and keep the 0005 and 0032 entries in `office-scene`; split the Sources and History lists and add a split line to the History of both, in date order; split the "Modified requirements" rows; update the lists of other capabilities in both files and in every living spec that names `office-scene` for a 0051 entry; add a "modified by 0064" row for 0051/FR-008; point the Context link of the archived 0051 and 0064 change specs to `office-isometric`; then `git grep -n "office-scene/SPEC.md"` and `git grep -n "0051"` under `specs/` and `docs/` show only links that resolve to the file that now holds the entry.
Steps: repeat the T9 measurements on the final head with 100 agents; run the reference-computer setups of the 0051 QA report (driver, software drawing, slowed processor) as OD-7 says; merge the change into the living specs; then `/ac:verify`.
Depends on: T12; the ship step also needs B1 answered and phase 1 merged.
Done when: `qa-report.md` holds each number and each budget of SC-006 is met or a Deviation records the miss with the owner's decision; both living specs stay under 400 lines and 30 requirements; `git grep -n "0064-office-furniture"` shows no broken path; the public-text scan (no em dash, no vendor or agent names, no readable word on a prop) is clean.

## Commit strategy

One signed local commit per task, staged by path, with the message style of the repository (`type(scope): subject`):

| Task | Files staged                                                                                                                                                       | Message                                                                         |
| ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| T1   | `specs/changes/0064-office-furniture/research.md`, `SPEC.md` (only if a Deviation is written)                                                                      | `docs(spec): measure the free space for the 0064 props`                         |
| T2   | `specs/changes/0064-office-furniture/design/*`, `SPEC.md` (Clarifications)                                                                                         | `docs(spec): add the furniture mockup page and record the owner pick`           |
| T3   | `I/prop-identity*`, `I/furniture-kinds*`, `I/arrangement*`                                                                                                         | `feat(desktop): choose room props from the team and the desk columns`           |
| T4   | `I/prop-obstacles*`, `I/isometric-layout*`, the probe spec                                                                                                         | `feat(desktop): list the places a prop must keep clear`                         |
| T5   | `I/prop-placement*`, `I/isometric-layout*`, `I/isometric-building.svelte`, `I/scene-colors*`, `D/styles/tokens.css`, `B/building-view.svelte`, fixtures, `SPEC.md` | `feat(desktop): place room props and leave out those that do not fit`           |
| T6   | `I/room-props*`, `I/furniture.ts`, `I/scene.ts`, `I/scene-colors*`, `I/art/decor-colors.ts`, `D/styles/tokens.css`, `D/shell/theme/no-raw-colors.spec.ts`          | `feat(desktop): draw the room props as solid shapes`                            |
| T7   | `I/room-props*`, `design/` stills                                                                                                                                  | `feat(desktop): furnish the lead room`                                          |
| T8   | `E/office-furniture.spec.ts`, fixtures                                                                                                                             | `test(desktop): check the furnished rooms in the Office view`                   |
| T9   | `research.md`, `docs/ARCHITECTURE.md`                                                                                                                              | `docs(desktop): record the speed with props and the room prop modules`          |
| T10  | `I/desk-props*`, `I/furniture-kinds*`, `research.md`                                                                                                               | `feat(desktop): choose desk props from the agent`                               |
| T11  | `I/desk-props*`, `I/desk-furniture.ts`, `I/isometric-layout*`, tones, tokens                                                                                       | `feat(desktop): put props on every desk`                                        |
| T12  | `E/office-furniture-desks.spec.ts`                                                                                                                                 | `test(desktop): check the desk props in the Office view`                        |
| T13  | `qa-report.md`, both living specs, the archive move, `docs/ARCHITECTURE.md`                                                                                        | `docs(specs): merge 0064 into the living specs and split the office-scene spec` |

## QA and evidence

- Each task records its commands and output under `.agents/work/0064-office-furniture/evidence/`.
- Stills in `design/` for light and dark: a team floor at 1200 px, a lead room, a desk row, and the same floor at 336 px (props left out, no floor grown).
- Hands-on check on Linux with the packaged app: furnished rooms, a restart that keeps each floor, two windows of one width, a theme change, a window resize from 1200 to 1250 px and back, the search narrowing and clearing, a team rename, a team deleted above a floor, a status and command change on one desk. Screenshots in the evidence folder.
- The reference-computer runs are a task of the owner's computer class (OD-7); until they run, the numbers are marked as trend values.
- Heavy runs go through the floor build slot one at a time.

## Final verification

1. Desktop: `bun test src`, `svelte-check`, eslint, prettier, the Playwright files of T8 and T12 locally; the full Playwright suite in CI (Linux).
2. Rust is unchanged; CI runs its gates as usual, including the Tauri build.
3. Every row of the Traceability table has its evidence.
4. The hands-on check and the T9 and T13 measurements.
5. The ship step (T13), then `/ac:verify`.

## Rollback

- Nothing is stored, so a revert loses no data: revert the merge commit of a phase PR, and the Office view draws as before that phase.
- Revert phase 2 before phase 1, because phase 2 builds on the placement of phase 1.
- If phase 2 is dropped, phase 1 stays, and the ship step of OD-15 records the desk props as Deviations.

## Traceability

| ID                | Tasks           | Evidence                                                                                                                                          |
| ----------------- | --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| FR-001            | T1, T5, T6, T8  | free-space table; sweep of the SC-005 grid; e2e counts of visible new kinds per floor type, CEO office included                                   |
| FR-002            | T3, T5, T8      | arrangement unit tests (restart, name, number, time); resize sweep 1200 to 1250 px; e2e reload, two windows, theme, deleted team above            |
| FR-003            | T10, T11, T12   | desk prop set unit tests; layout equality across status and command; e2e restart, rename, reorder, move                                           |
| FR-004            | T5, T7, T8      | lead room tests at five widths; e2e lead room with and without a matching lead                                                                    |
| FR-005            | T4, T5, T7, T11 | `reservedPlaces` and the overlap sweep: 0 crossings or covers; leave-out tests                                                                    |
| FR-006            | T4, T8          | accessibility tree with 30 agents; pointer and hover equality with props hidden; tab order and keys unchanged                                     |
| 0051/FR-008 (mod) | T6, T11         | three-shade and two-shade unit tests; stills; leave-out test for a prop that cannot be built; no readable word                                    |
| SC-001            | T1, T5, T8      | e2e counts at 1200 px, or the Deviation of T1                                                                                                     |
| SC-002            | T1, T3, T5      | T1 N and predicted rate; T3 guide at 5 columns; T5 1,000 simulated offices on placed props, at least 900 with at most 1 pair that does not differ |
| SC-003            | T5, T8, T12     | 10 reloads, two windows, both themes, deleted team above, resize 1200 to 1250 and back, desk sets after restart                                   |
| SC-004            | T10, T12        | 1,000 simulated offices of 8 agents, at least 900 with at least 5 different sets; same set after restart, rename, command change, move            |
| SC-005            | T5, T7, T8      | the full grid sweep: 0 crossings or covers, 0 props outside a floor, 0 lead rooms without a room prop, heights equal to the hidden-props run      |
| SC-006            | T1, T9, T13     | baseline and with-props numbers; speed-check median at most 10 percent above hidden; 0051 budgets                                                 |
| SC-007            | T6, T11         | stills in light and dark; unit shade checks; review for flat pictures, logos, words                                                               |
| SC-008            | T8              | accessibility tree, tab stop, keys, 6 uses of Next waiting, 20 pointer points                                                                     |
| PB-1              | T5, T8          | the Flat building and the Unavailable notice show no prop (existing specs pass)                                                                   |
| PB-2              | T4, T5          | T4 output equal to before apart from `reservedPlaces`; T5 output with props minus the 0064 entries deep-equal to the output without props         |
| PB-3              | T8              | plate text, mascots, signs, and plate order unchanged (existing Isometric specs pass)                                                             |
| PB-4              | T1, T9          | no new key in `last_view`, no server change; `git diff` shows no `src/apps/office-harnessd`                                                       |
| PB-5              | T9, T13         | speed check limits unchanged; run with props                                                                                                      |
| PB-6              | T8              | no prop takes a click or a key; the desk's action unchanged                                                                                       |

No task without a criterion: T2 is the owner's pick that FR-008 and the spec's Design paragraph require; T9 and T13 are the budgets and the ship step the spec names.

## Risks

- **R1 Little free space.** A floor at a region of 1200 px has 5 columns, a free strip of about 150 world units beside its desks (0 to 191 over widths), and about 15 units between the back wall and the back row behind a chair. SC-001's counts may not be reachable, and order alone gives too few arrangements for SC-002. T1 measures; A7 allows a recorded lower count down to the floor of OD-13; D2 adds the variety levers of OD-14; below either bar the plan stops for the owner; the plan does not move a desk or grow a floor to make room.
- **R2 The desk top.** A prop beside the laptop may enter the mascot's place on screen. T1 measures under OD-9 before any art; a kind that fits at no height is a spec change, and if no kind fits the plan stops and asks the owner (OD-5).
- **R3 Look depends on the owner.** T6, T7, and T11 wait for B1. The logic and the sweeps in T3 to T5 use placeholder boxes and the caps of D4, so they do not wait.
- **R4 Redraw cost.** More boxes make `sceneContentKey` and the layout slower with 100 agents and 10 teams. T9 measures the key and the speed check; the instanced shapes keep draw calls flat.
- **R5 0051 changes in review.** The files named here may move before 0051 merges; the start gate and "read each symbol again" cover it.
