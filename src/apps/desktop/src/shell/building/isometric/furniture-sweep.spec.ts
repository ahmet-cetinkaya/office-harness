// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import type { NeedsYouItem } from "../../../modules/needs-you";
import {
  arrangementOf,
  fitKeyOf,
  fitsAt,
  type ArrangementInput,
  differentArrangements,
  facingOf,
  floorFootprintOf,
  slotCentreOf,
  WALL_GAP,
} from "./arrangement";
import { FIT_TABLE } from "./fit-table";
import { lookOf } from "../../assets/characters/character-eyes";
import { leadIdOf, type OfficeSeed, type TeamSeed } from "./furniture-fixtures";
import { isRoundKind } from "./furniture";
import {
  DESK_FOOTPRINTS,
  DESK_KINDS,
  ROOM_FOOTPRINTS,
  type RoomKind,
} from "./furniture-kinds";
import {
  boxCorners,
  characterBoxAt,
  deskBoxAt,
  DESK_SIZE,
  DOOR_WIDTH,
  floorViewAt,
  FOCUS_MARK_OFFSET_PX,
  FOCUS_MARK_WIDTH_PX,
  LARGEST_LAPTOP,
  furnitureOf,
  GLASS_HEIGHT,
  GLASS_THICKNESS,
  sceneContentKey,
  sceneContentOf,
  screenBoundsOf,
  type IsometricFloor,
  type IsometricDesk,
  type IsometricLayout,
  type SceneBox,
  type ScreenBox,
} from "./isometric-layout";
import { hashText, seededPicker } from "./prop-identity";
import {
  hiddenShare,
  MAX_HIDDEN_SHARE,
  screenBoxesOverlap,
  worldBoxesOverlap,
  type WorldBox,
} from "./prop-obstacles";
import { placeRoomProps, type PlacedRoomProp } from "./prop-placement";
import {
  PROP_SIZES,
  STRIP_HEIGHT,
  STRIP_WIDTH,
  type ScenePropPlacement,
} from "./room-furniture";
import {
  buildingWidthOf,
  capacitySpotsOf,
  columnsOf,
  FLOOR_TYPES,
  floorBoxesOf,
  floorOfKind,
  layoutOf,
  placementOf,
  roomOf,
  seedOfType,
  TEAM_SIZES,
  WIDEST_WIDTH_PER_COLUMNS,
  type Placement,
} from "./placement-measure";
import { buildProp } from "./room-props";
import type { SceneTone } from "./scene-colors";

/*
 * The sweeps of 0064/T5: the placed props over the grid of SC-005, over a
 * resize, and over the offices of SC-001 and SC-002, all on the real layout.
 * The clearance check below is written apart from the placement code.
 */

const SWEEP_REGIONS = [336, 480, 700, 1200, 1600] as const;
const CEO_TEMPS = [0, 1, 3] as const;
const REGION_1200 = 1200;
const BUILDING_WIDTH_1200 = buildingWidthOf(REGION_1200);
const PLACE_TOLERANCE = 1;
/** Boxes that only touch, or a sum of floats, differ by less than this. */
const GEOMETRY_TOLERANCE = 1e-6;
const LEAD_SLOT_PREFIX = "lead:";

const FLOOR_COVERING_TONES: readonly SceneTone[] = [
  "floor",
  "plank",
  "rug",
  "carpet",
];
const DESK_TONES: readonly SceneTone[] = ["desk", "laptop", "screen-lit"];
const WALL_PIECE_TONES: readonly SceneTone[] = [
  "pane",
  "frame",
  "sill",
  "paper",
];
const WALL_PIECE_MAX_DEPTH = 20;

interface SweepCase {
  label: string;
  seed: OfficeSeed;
}

/** The grid of SC-005: team sizes, the CEO floor with temps, and the No team floor. */
function sweepCases(): SweepCase[] {
  return [
    ...TEAM_SIZES.map((size) => ({
      label: `team of ${size}`,
      seed: { teams: [{ id: "alpha", size }], hasCeo: true },
    })),
    ...CEO_TEMPS.map((temps) => ({
      label: `CEO floor with ${temps} temps`,
      seed: { hasCeo: true, temps },
    })),
    ...TEAM_SIZES.map((size) => ({
      label: `No team floor of ${size}`,
      seed: { looseAgents: size },
    })),
  ];
}

interface SweepEntry {
  label: string;
  withProps: IsometricLayout;
  withoutProps: IsometricLayout;
}

function sweepGrid(): SweepEntry[] {
  return sweepCases().flatMap(({ label, seed }) =>
    SWEEP_REGIONS.map((region) => {
      const width = buildingWidthOf(region);
      return {
        label: `${label} at region ${region}`,
        withProps: layoutOf(seed, width),
        withoutProps: layoutOf(seed, width, false),
      };
    }),
  );
}

const GRID = sweepGrid();

/**
 * Whether a scene box is a part of a room prop or of the wall board: it lies
 * wholly inside the footprint of one. FR-005 keeps every footprint clear of
 * every other part, and the planks and the rug, which are never wholly inside
 * one, are the only parts that may cross it.
 */
function isPropPart(part: SceneBox, footprints: readonly WorldBox[]): boolean {
  const isInsideOn = (axis: "x" | "y" | "z", { center, size }: WorldBox) =>
    part.center[axis] - part.size[axis] / 2 >=
      center[axis] - size[axis] / 2 - GEOMETRY_TOLERANCE &&
    part.center[axis] + part.size[axis] / 2 <=
      center[axis] + size[axis] / 2 + GEOMETRY_TOLERANCE;
  return footprints.some((footprint) =>
    (["x", "y", "z"] as const).every((axis) => isInsideOn(axis, footprint)),
  );
}

/** The footprints of the room props and the wall boards of every floor of a layout. */
function footprintsOf(layout: IsometricLayout): WorldBox[] {
  return layout.floors.flatMap(placedBoxesOf);
}

/** The laptop is 30 wide in the middle of a desk, and a desk prop stands on either side of it. */
const LAPTOP_WIDTH = 30;
/** From a character's base to the front of its desk: the desk depth, the gap, and the character's half depth. */
const CHARACTER_TO_DESK_FRONT = DESK_SIZE.depth + 2 + 1;
const TALLEST_DESK_PROP = Math.max(
  ...DESK_KINDS.map((kind) => DESK_FOOTPRINTS[kind].height),
);

/** The two places on a desk top beside the laptop, where the desk props of the desks of a layout stand. */
function deskPropFootprintsOf(layout: IsometricLayout): WorldBox[] {
  const sideWidth = (DESK_SIZE.width - LAPTOP_WIDTH) / 2;
  return layout.desks.flatMap(({ home }) => {
    const desk = deskBoxAt(home.x, home.y, home.z + CHARACTER_TO_DESK_FRONT);
    return [-1, 1].map((side) => ({
      center: {
        x: desk.center.x + (side * (LAPTOP_WIDTH + sideWidth)) / 2,
        y: desk.center.y + desk.size.y / 2 + TALLEST_DESK_PROP / 2,
        z: desk.center.z,
      },
      size: { x: sideWidth, y: TALLEST_DESK_PROP, z: desk.size.z },
    }));
  });
}

/** A desk as the layout gives it with props hidden: its desk prop key is empty. */
function withoutDeskPropsKey(desk: IsometricDesk): IsometricDesk {
  return { ...desk, propsKey: "" };
}

/** The boxes of a layout that are no part of a room prop, a wall board, or a desk prop. */
function boxesWithoutPropParts(layout: IsometricLayout): SceneBox[] {
  const footprints = [...footprintsOf(layout), ...deskPropFootprintsOf(layout)];
  return layout.boxes.filter((part) => !isPropPart(part, footprints));
}

/** The scene props of a layout that are no round part of a room prop. */
function shapesWithoutPropParts(layout: IsometricLayout): ScenePropPlacement[] {
  return layout.props.filter(({ kind }) => !isRoundKind(kind));
}

function worldObstaclesOf(
  layout: IsometricLayout,
  floor: IsometricFloor,
  boxes: readonly SceneBox[],
): WorldBox[] {
  const views = layout.floors.map(({ view }) => view);
  const instanced = shapesWithoutPropParts(layout)
    .filter(({ base }) => floorViewAt(views, base.y) === floor.view)
    .map(({ kind, base }) => ({
      center: { x: base.x, y: base.y + PROP_SIZES[kind].y / 2, z: base.z },
      size: PROP_SIZES[kind],
    }));
  return [
    ...boxes.filter(({ tone }) => !FLOOR_COVERING_TONES.includes(tone)),
    ...instanced,
    ...floor.desks.map(({ home }) => characterBoxAt(home)),
  ];
}

function screenOf(floor: IsometricFloor, box: WorldBox) {
  return screenBoundsOf(floor.view, boxCorners(box.center, box.size));
}

function screenObstaclesOf(floor: IsometricFloor, boxes: readonly SceneBox[]) {
  const isWallPiece = ({ tone, center, size }: SceneBox) =>
    WALL_PIECE_TONES.includes(tone) &&
    center.z - size.z / 2 < GEOMETRY_TOLERANCE &&
    size.z <= WALL_PIECE_MAX_DEPTH;
  // A room prop may stand where a focus mark can show (0064/D3, M1).
  const places = floor.reservedPlaces.filter(
    ({ kind }) => kind !== "focus-mark",
  );
  return [
    ...places.map(({ box }) => box),
    ...floor.desks.map(({ artBox }) => artBox),
    ...boxes
      .filter((part) => isWallPiece(part) || DESK_TONES.includes(part.tone))
      .map((part) => screenOf(floor, part)),
  ];
}

/** The room props and the wall board that stand on the floor. */
function placedBoxesOf(floor: IsometricFloor): WorldBox[] {
  return furnitureOf(floor).flatMap(({ box }) => box ?? []);
}

/** Why each placed prop of every floor of the layout is not clear, one text each. */
function clearanceProblemsOf(layout: IsometricLayout): string[] {
  const slabs = layout.boxes.filter(({ tone }) => tone === "floor");
  const footprints = footprintsOf(layout);
  return layout.floors.flatMap((floor, index) => {
    const boxes = floorBoxesOf(layout, floor).filter(
      (part) => !isPropPart(part, footprints),
    );
    const world = worldObstaclesOf(layout, floor, boxes);
    const screen = screenObstaclesOf(floor, boxes);
    const slab = slabs[index];
    const placed = placedBoxesOf(floor);
    return placed.flatMap((box, position) => {
      const name = `${floor.floor.id} prop ${position}`;
      const problems: string[] = [];
      if (world.some((other) => worldBoxesOverlap(box, other))) {
        problems.push(`${name} crosses a part of the floor`);
      }
      const onScreen = screenOf(floor, box);
      if (screen.some((place) => screenBoxesOverlap(onScreen, place))) {
        problems.push(`${name} covers a place on screen`);
      }
      if (!isInsideSlab(box, slab)) problems.push(`${name} leaves its floor`);
      const others = placed.filter((_, other) => other !== position);
      if (others.some((other) => worldBoxesOverlap(box, other))) {
        problems.push(`${name} crosses another prop`);
      }
      return problems;
    });
  });
}

function isInsideSlab(box: WorldBox, slab: SceneBox): boolean {
  const reach = (axis: "x" | "z") => ({
    from: slab.center[axis] - slab.size[axis] / 2,
    to: slab.center[axis] + slab.size[axis] / 2,
  });
  const x = reach("x");
  const z = reach("z");
  const slabTop = slab.center.y + slab.size.y / 2;
  return (
    box.center.x - box.size.x / 2 >= x.from &&
    box.center.x + box.size.x / 2 <= x.to &&
    box.center.z - box.size.z / 2 >= z.from &&
    box.center.z + box.size.z / 2 <= z.to &&
    box.center.y - box.size.y / 2 >= slabTop - GEOMETRY_TOLERANCE
  );
}

function isLeadProp({ slot }: PlacedRoomProp): boolean {
  return slot.startsWith(LEAD_SLOT_PREFIX);
}

/** The new kinds that show on the floor, the wall board included (SC-001). */
function visibleKindCount(floor: IsometricFloor): number {
  const shown = furnitureOf(floor).filter(({ isVisible }) => isVisible);
  return new Set(shown.map(({ kind }) => kind)).size;
}

function isWindowStrip({ tone, center, size }: SceneBox): boolean {
  return (
    tone === "frame" &&
    size.y === STRIP_HEIGHT &&
    center.z - size.z / 2 < GEOMETRY_TOLERANCE
  );
}

/** The frames of the window strips right of the lead room, from left to right. */
function stripFramesOf(
  layout: IsometricLayout,
  floor: IsometricFloor,
): SceneBox[] {
  const leadX = floor.floor.kind === "team" ? floor.desks[0].home.x : -Infinity;
  return floorBoxesOf(layout, floor)
    .filter(isWindowStrip)
    .filter(({ center }) => center.x > leadX + GEOMETRY_TOLERANCE)
    .sort((first, second) => first.center.x - second.center.x);
}

/** The full window strips right of the lead room: the n of research R5b. */
function stripCountOf(layout: IsometricLayout, floor: IsometricFloor): number {
  return stripFramesOf(layout, floor).filter(
    ({ size }) => size.x === STRIP_WIDTH,
  ).length;
}

/** What hangs on the back wall right of the lead room, from left to right. */
function wallPiecesOf(
  layout: IsometricLayout,
  floor: IsometricFloor,
): string[] {
  const windows = stripFramesOf(layout, floor).map(({ center }) => ({
    x: center.x,
    name: "window",
  }));
  const board = floor.wallBoard?.box ?? null;
  const pieces =
    board === null
      ? windows
      : [...windows, { x: board.center.x, name: "board" }];
  return pieces
    .sort((first, second) => first.x - second.x)
    .map(({ name }) => name);
}

function teamFloorsOf(layout: IsometricLayout): IsometricFloor[] {
  return layout.floors.filter(({ floor }) => floor.kind === "team");
}

/** The boxes of `from` that `to` does not hold, matched one for one by value. */
function boxesMissingFrom(
  from: readonly SceneBox[],
  to: readonly SceneBox[],
): SceneBox[] {
  const held = new Map<string, number>();
  for (const part of to) {
    const key = JSON.stringify(part);
    held.set(key, (held.get(key) ?? 0) + 1);
  }
  return from.filter((part) => {
    const key = JSON.stringify(part);
    const count = held.get(key) ?? 0;
    if (count === 0) return true;
    held.set(key, count - 1);
    return false;
  });
}

const STRIP_TONES: readonly SceneTone[] = [
  "frame",
  "pane",
  "pane",
  "pane",
  "sill",
];

/**
 * Why the boxes that the layout with props leaves out are not exactly those
 * of the second window strip of each floor where a board shows (0064/D12).
 */
function replacedProblemsOf(
  layout: IsometricLayout,
  replaced: readonly SceneBox[],
): string[] {
  const views = layout.floors.map(({ view }) => view);
  return layout.floors.flatMap((floor) => {
    const own = replaced.filter(
      ({ center }) => floorViewAt(views, center.y) === floor.view,
    );
    const board = floor.wallBoard?.box ?? null;
    if (board === null) {
      return own.length === 0
        ? []
        : [`${floor.floor.id} loses boxes without a board`];
    }
    const tones = own.map(({ tone }) => tone).sort();
    const frame = own.find(({ tone }) => tone === "frame");
    const isUnderBoard =
      frame !== undefined &&
      Math.abs(frame.center.x - board.center.x) < GEOMETRY_TOLERANCE &&
      Math.abs(
        frame.center.y + frame.size.y / 2 - (board.center.y + board.size.y / 2),
      ) < GEOMETRY_TOLERANCE;
    const isOneStrip =
      JSON.stringify(tones) === JSON.stringify([...STRIP_TONES].sort());
    return isOneStrip && isUnderBoard
      ? []
      : [
          `${floor.floor.id} loses ${tones.join(",")}, not the strip under its board`,
        ];
  });
}

/** What a failed sweep prints: how many failed and the first few. */
function summaryOf(failures: readonly string[]) {
  return { count: failures.length, first: failures.slice(0, 5) };
}

const NO_FAILURES = { count: 0, first: [] };

describe("the SC-005 sweep of the placed room props (0064/FR-005)", () => {
  test("covers the grid of team sizes, widths, CEO temps, and No team agents", () => {
    expect(GRID).toHaveLength(
      (TEAM_SIZES.length * 2 + CEO_TEMPS.length) * SWEEP_REGIONS.length,
    );
    const placedCount = GRID.reduce(
      (sum, { withProps }) =>
        sum +
        withProps.floors.reduce(
          (inFloors, floor) => inFloors + placedBoxesOf(floor).length,
          0,
        ),
      0,
    );
    expect(placedCount).toBeGreaterThan(0);
  });

  test("0 props cross or cover an obstacle, 0 stand outside their floor, and no two props touch", () => {
    const failures = GRID.flatMap(({ label, withProps }) =>
      clearanceProblemsOf(withProps).map((problem) => `${label}: ${problem}`),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("no head, sign, plate, or focus mark stands over a cork board (0115/SC-002)", () => {
    const failures = GRID.flatMap(({ label, withProps }) =>
      teamFloorsOf(withProps).flatMap(({ corkBox, reservedPlaces }) =>
        reservedPlaces
          .filter(
            ({ box }) => corkBox !== null && screenBoxesOverlap(corkBox, box),
          )
          .map(({ kind }) => `${label}: ${kind}`),
      ),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("0 lead rooms are without a visible room prop (FR-004)", () => {
    const failures = GRID.flatMap(({ label, withProps }) =>
      teamFloorsOf(withProps)
        .filter(
          ({ roomProps }) =>
            !roomProps.some((prop) => isLeadProp(prop) && prop.isVisible),
        )
        .map(({ floor }) => `${label}: ${floor.id}`),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("the layout with props, less the 0064 entries, equals the layout with props hidden, less the second window strip where a board shows (PB-2)", () => {
    for (const { label, withProps, withoutProps } of GRID) {
      const stripped: IsometricLayout = {
        ...withProps,
        boxes: boxesWithoutPropParts(withProps),
        props: shapesWithoutPropParts(withProps),
        desks: withProps.desks.map(withoutDeskPropsKey),
        floors: withProps.floors.map((floor) => ({
          ...floor,
          desks: floor.desks.map(withoutDeskPropsKey),
          roomProps: [],
          wallBoard: null,
        })),
      };
      const replaced = boxesMissingFrom(withoutProps.boxes, stripped.boxes);
      expect({
        label,
        problems: replacedProblemsOf(withProps, replaced),
      }).toEqual({ label, problems: [] });
      expect({ label, layout: stripped }).toEqual({
        label,
        layout: {
          ...withoutProps,
          boxes: withoutProps.boxes.filter((part) => !replaced.includes(part)),
        },
      });
    }
  });

  test("a layout with props hidden holds no room prop, no wall board, and no part of a prop", () => {
    for (const { withProps, withoutProps } of GRID) {
      expect(
        withoutProps.floors.every(({ roomProps }) => roomProps.length === 0),
      ).toBe(true);
      expect(
        withoutProps.floors.every(({ wallBoard }) => wallBoard === null),
      ).toBe(true);
      const partTexts = new Set(
        withProps.floors.flatMap((floor) =>
          furnitureOf(floor).flatMap(({ kind, slot, box }) =>
            box === null
              ? []
              : buildProp(kind, box, facingOf(slot))!.boxes.map((part) =>
                  JSON.stringify(part),
                ),
          ),
        ),
      );
      expect(
        withoutProps.boxes.some((part) => partTexts.has(JSON.stringify(part))),
      ).toBe(false);
      expect(withoutProps.props).toEqual(shapesWithoutPropParts(withoutProps));
    }
  });

  test("every placed prop is drawn as its parts, which lie inside its footprint", () => {
    const layout = layoutOf({ looseAgents: 8 }, BUILDING_WIDTH_1200);
    const floor = floorOfKind(layout, "no-team");
    const placed = furnitureOf(floor).filter(({ box }) => box !== null);
    expect(placed.length).toBeGreaterThan(0);
    for (const { kind, slot, box } of placed) {
      const parts = buildProp(kind, box!, facingOf(slot))!;
      expect(parts.boxes.length).toBeGreaterThan(0);
      for (const part of parts.boxes) {
        expect(isPropPart(part, [box!])).toBe(true);
        expect(layout.boxes).toContainEqual(part);
      }
      for (const shape of parts.shapes) {
        expect(layout.props).toContainEqual(shape);
      }
    }
  });
});

/** The slot table of 0089, written out apart from the arrangement code. */
const TABLE_WALL_GAP = 6;
const TABLE_WALL_FIRST_Z = 84;
const TABLE_WALL_PITCH = 88;
const CEO_LEFT_SLOT = "ceo-office:left";
const CEO_RIGHT_SLOT = "ceo-office:right";
const TABLE_CEO_Z = 100;
const TABLE_CEO_LEFT_X = 26;

/**
 * The centre of the footprint of `kind` at `slot` by the table, for a room
 * `roomWidth` wide: a prop against a side wall has its back at the wall and
 * its width along it.
 */
function tableCentreOf(slot: string, kind: RoomKind, roomWidth: number) {
  const [family, index] = slot.split(":");
  const wallZ = TABLE_WALL_FIRST_Z + Number(index) * TABLE_WALL_PITCH;
  const halfDepth = ROOM_FOOTPRINTS[kind].depth / 2;
  const rightWall = roomWidth - TABLE_WALL_GAP - halfDepth;
  if (slot === "lead:back-left") return { x: 14, z: 28 };
  if (slot === "lead:left-middle") return { x: 18, z: 66 };
  if (slot === CEO_LEFT_SLOT) return { x: TABLE_CEO_LEFT_X, z: TABLE_CEO_Z };
  if (slot === CEO_RIGHT_SLOT) return { x: rightWall, z: TABLE_CEO_Z };
  if (family === "left-wall") {
    return { x: TABLE_WALL_GAP + halfDepth, z: wallZ };
  }
  if (family === "side-wall") return { x: rightWall, z: wallZ };
  throw new Error(`No table centre for ${slot}`);
}

describe("the slot places (0064/D2)", () => {
  test("each placed centre equals the table centre of 0089, within 1 unit", () => {
    let comparedCount = 0;
    const seeds: OfficeSeed[] = [
      { teams: [{ id: "alpha", size: 14 }], hasCeo: true, temps: 3 },
      { looseAgents: 14 },
    ];
    for (const width of WIDEST_WIDTH_PER_COLUMNS) {
      for (const seed of seeds) {
        for (const floor of layoutOf(seed, width).floors) {
          for (const { slot, kind, box } of floor.roomProps) {
            if (box === null) continue;
            const table = tableCentreOf(slot, kind, floor.width);
            expect(Math.abs(box.center.x - floor.left - table.x)).toBeLessThan(
              PLACE_TOLERANCE,
            );
            expect(Math.abs(box.center.z - table.z)).toBeLessThan(
              PLACE_TOLERANCE,
            );
            comparedCount += 1;
          }
        }
      }
    }
    expect(comparedCount).toBeGreaterThan(0);
  });
});

describe("the arranged slots of every floor shape (0064/D2, 0089)", () => {
  const shapes: OfficeSeed[] = [
    ...TEAM_SIZES.map((size) => ({ teams: [{ id: "alpha", size }] })),
    ...TEAM_SIZES.map((size) => ({ looseAgents: size })),
    { hasCeo: true },
  ];

  test("no arranged slot leaves its room, and every prop against a side wall has its back at the wall", () => {
    let checkedCount = 0;
    WIDEST_WIDTH_PER_COLUMNS.forEach((width, index) => {
      for (const seed of shapes) {
        const layout = layoutOf(seed, width);
        for (const floor of layout.floors) {
          const room = roomOf(floor, floorBoxesOf(layout, floor));
          const columns = columnsOf(floor, index + 1);
          const centreOf = slotCentreOf(floor.width);
          const arrangement = arrangementOf({
            floorKey: floor.floor.id,
            columns,
            deskCount: floor.desks.length,
          });
          for (const { kind, slot } of arrangement) {
            const { x, z } = centreOf(slot);
            const facing = facingOf(slot);
            const footprint = floorFootprintOf(kind, facing);
            expect(z - footprint.z / 2).toBeGreaterThanOrEqual(0);
            expect(z + footprint.z / 2).toBeLessThanOrEqual(room.depth);
            if (facing === "left") expect(x).toBe(floor.width - WALL_GAP);
            if (facing === "right") expect(x).toBe(WALL_GAP);
            checkedCount += 1;
          }
        }
      }
    });
    expect(checkedCount).toBeGreaterThan(0);
  });

  test("no placed room prop of the open floor stands between the desks: each lies nearer a side wall than any desk (0089)", () => {
    let checkedCount = 0;
    WIDEST_WIDTH_PER_COLUMNS.forEach((width) => {
      for (const seed of shapes) {
        for (const floor of layoutOf(seed, width).floors) {
          const deskXs = floor.desks.map(({ home }) => home.x - floor.left);
          for (const { slot, box } of floor.roomProps) {
            if (box === null || facingOf(slot) === "front") continue;
            const x = box.center.x - floor.left;
            const toWall = Math.min(x, floor.width - x);
            for (const deskX of deskXs) {
              expect(toWall).toBeLessThan(Math.abs(x - deskX));
            }
            checkedCount += 1;
          }
        }
      }
    });
    expect(checkedCount).toBeGreaterThan(0);
  });

  test("the right prop of the CEO office keeps its back to the right wall at 2 and at 3 columns", () => {
    const placedGaps = [556, 599, 600, 791].map((width) => {
      const floor = floorOfKind(layoutOf({ hasCeo: true }, width), "ceo");
      const right = floor.roomProps.find(({ slot }) => slot === CEO_RIGHT_SLOT);
      if (right?.box == null) return null;
      const { center, size } = right.box;
      return floor.left + floor.width - (center.x + size.x / 2);
    });
    const placed = placedGaps.filter((gap) => gap !== null);
    expect(placed.length).toBeGreaterThanOrEqual(2);
    for (const gap of placed) expect(gap).toBeCloseTo(WALL_GAP, 6);
  });
});

describe("a resize that keeps the desk columns (0064/FR-002, SC-003)", () => {
  /**
   * The region widths at both ends of each column count, whose building
   * widths are 216 and 407, 408 and 599, 600 and 791, 792 and 983, and 984
   * and 1128, and the pair 556 and 599 of the CEO floor (2 columns).
   */
  const RESIZES = [
    [240, 431],
    [432, 623],
    [624, 815],
    [816, 1007],
    [1008, 1152],
    [580, 623],
  ] as const;

  interface Offset {
    kind: string;
    isPlaced: boolean;
    dx: number;
    dz: number;
  }

  /**
   * Each prop by slot: its kind and its place relative to the wall it backs
   * onto, or else to the first desk, or to the left wall of a floor without
   * an agent (0089). The wall board is not a room prop of the arrangement and
   * is left out: it follows the second window strip, which moves with the
   * width (0064/FR-007).
   */
  function offsetsOf(floor: IsometricFloor): Map<string, Offset> {
    const desk = floor.desks[0]?.home ?? { x: floor.left, z: 0 };
    const leftWall = { x: floor.left, z: desk.z };
    const rightWall = { x: floor.left + floor.width, z: desk.z };
    return new Map(
      floor.roomProps.map(({ kind, slot, box }) => {
        const facing = facingOf(slot);
        const isOnLeftWall = facing === "right" || slot === CEO_LEFT_SLOT;
        const reference =
          facing === "left" ? rightWall : isOnLeftWall ? leftWall : desk;
        const offset: Offset = {
          kind,
          isPlaced: box !== null,
          dx: box === null ? 0 : box.center.x - reference.x,
          dz: box === null ? 0 : box.center.z - reference.z,
        };
        return [slot, offset];
      }),
    );
  }

  function differencesOf(first: IsometricLayout, second: IsometricLayout) {
    const failures: string[] = [];
    first.floors.forEach((floor, index) => {
      const before = offsetsOf(floor);
      const after = offsetsOf(second.floors[index]);
      expect([...after.keys()]).toEqual([...before.keys()]);
      for (const [slot, was] of before) {
        const now = after.get(slot)!;
        if (now.kind !== was.kind) failures.push(`${slot} changes kind`);
        if (!was.isPlaced || !now.isPlaced) continue;
        const moved =
          Math.abs(now.dx - was.dx) > GEOMETRY_TOLERANCE ||
          Math.abs(now.dz - was.dz) > GEOMETRY_TOLERANCE;
        if (moved) failures.push(`${floor.floor.id} ${slot} moves`);
      }
    });
    return failures;
  }

  for (const [from, to] of RESIZES) {
    test(`from ${from} to ${to} CSS px and back, each prop keeps its kind and its place beside the desks or against its wall, and only left-out or brought-back props differ`, () => {
      for (const { label, seed } of sweepCases()) {
        const small = layoutOf(seed, buildingWidthOf(from));
        const large = layoutOf(seed, buildingWidthOf(to));
        expect({ label, moved: differencesOf(small, large) }).toEqual({
          label,
          moved: [],
        });
        const back = layoutOf(seed, buildingWidthOf(from));
        expect(back.floors.map(({ roomProps }) => roomProps)).toEqual(
          small.floors.map(({ roomProps }) => roomProps),
        );
      }
    });
  }
});

describe("a long team name and the longest note (0064/FR-005)", () => {
  const LONG_NAME = "The team with a name too long for any floor sign to hold";
  const LEAD_ONLY_TEAM = (name: string): TeamSeed => ({
    id: "alpha",
    name,
    size: 1,
  });
  /** The search matches the lead only, so the CEO floor says it is outside the search. */
  const NOTE_SEARCH = "lead";

  function noteOffice(name: string): OfficeSeed {
    return {
      teams: [LEAD_ONLY_TEAM(name)],
      hasCeo: true,
      search: NOTE_SEARCH,
    };
  }

  test("the office shows the two notes", () => {
    const layout = layoutOf(noteOffice(LONG_NAME), BUILDING_WIDTH_1200);
    expect(layout.floors.map(({ floor }) => floor.note).sort()).toEqual([
      "ceo-outside-choice",
      "no-members",
    ]);
  });

  test("keeps every prop clear at every width of the sweep", () => {
    const failures = SWEEP_REGIONS.flatMap((region) =>
      clearanceProblemsOf(
        layoutOf(noteOffice(LONG_NAME), buildingWidthOf(region)),
      ).map((problem) => `region ${region}: ${problem}`),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("a rename moves no prop", () => {
    for (const region of SWEEP_REGIONS) {
      const width = buildingWidthOf(region);
      const long = layoutOf(noteOffice(LONG_NAME), width);
      const short = layoutOf(noteOffice("a"), width);
      expect(long.floors.map(({ roomProps }) => roomProps)).toEqual(
        short.floors.map(({ roomProps }) => roomProps),
      );
    }
  });
});

describe("SC-001: visible new kinds on the placed floors at 1200 CSS px", () => {
  const SAMPLE_BUILDINGS = 100;
  const TEAMS_PER_BUILDING = 10;
  const TEAM_FLOOR_KINDS = 4;
  const CEO_FLOOR_KINDS = 2;
  const NO_TEAM_FLOOR_KINDS = 3;
  const TEAM_SIZE = 8;

  function teamIdOf(building: number, team: number): string {
    return `team-${building}-${team}`;
  }

  /** The team floors of 1,000 team ids, 10 to a building. */
  function sampledTeamFloors(): IsometricFloor[] {
    return Array.from({ length: SAMPLE_BUILDINGS }, (_, building) => {
      const teams = Array.from({ length: TEAMS_PER_BUILDING }, (_, team) => ({
        id: teamIdOf(building, team),
        size: TEAM_SIZE,
      }));
      return teamFloorsOf(layoutOf({ teams }, BUILDING_WIDTH_1200));
    }).flat();
  }

  test("a team floor of 8 agents shows at least 4 new kinds, on 1,000 team ids", () => {
    const failures = sampledTeamFloors()
      .map((floor) => ({ id: floor.floor.id, kinds: visibleKindCount(floor) }))
      .filter(({ kinds }) => kinds < TEAM_FLOOR_KINDS)
      .map(({ id, kinds }) => `${id}: ${kinds} kinds`);
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("a team floor of 8 agents shows a visible prop in its lead room, on 1,000 team ids", () => {
    const failures = sampledTeamFloors()
      .filter(
        ({ roomProps }) =>
          !roomProps.some((prop) => isLeadProp(prop) && prop.isVisible),
      )
      .map(({ floor }) => floor.id);
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("the CEO floor with the CEO and no temp shows at least 2 new kinds", () => {
    const layout = layoutOf({ hasCeo: true }, BUILDING_WIDTH_1200);
    expect(visibleKindCount(floorOfKind(layout, "ceo"))).toBeGreaterThanOrEqual(
      CEO_FLOOR_KINDS,
    );
  });

  test("a No team floor of 8 agents shows at least 3 new kinds", () => {
    const layout = layoutOf({ looseAgents: TEAM_SIZE }, BUILDING_WIDTH_1200);
    expect(
      visibleKindCount(floorOfKind(layout, "no-team")),
    ).toBeGreaterThanOrEqual(NO_TEAM_FLOOR_KINDS);
  });
});

describe("SC-002 on the placed props (0064/FR-002)", () => {
  const OFFICES = 1_000;
  const TEAMS_PER_OFFICE = 10;
  const TEAM_SIZE = 8;
  const PAIRS_PER_OFFICE = (TEAMS_PER_OFFICE * (TEAMS_PER_OFFICE - 1)) / 2;
  /** The largest share of pairs of team floors that may not differ (0089, modifies 0064/SC-002). */
  const MAX_ALIKE_PAIR_SHARE = 0.1;
  const ID_DRAWS = 2;
  const HEX_RADIX = 16;
  const HEX_DIGITS = 8;
  const UINT32_RANGE = 4_294_967_296;
  const TEST_TIMEOUT_MS = 120_000;
  const RESEARCH_FILE = join(
    import.meta.dir,
    "../../../../../../..",
    "specs/changes/archive/0064-office-furniture/research.md",
  );

  /** The seed of the SC-002 check is the first line of research.md. */
  function seedText(): string {
    return readFileSync(RESEARCH_FILE, "utf8").split("\n")[0].trim();
  }

  function teamIdFrom(next: () => number): string {
    return Array.from({ length: ID_DRAWS }, () =>
      Math.floor(next() * UINT32_RANGE)
        .toString(HEX_RADIX)
        .padStart(HEX_DIGITS, "0"),
    ).join("-");
  }

  function nonDifferentPairsOf(layout: IsometricLayout): number {
    const placed = layout.floors.map(({ roomProps }) =>
      roomProps.filter(({ box }) => box !== null),
    );
    const centres = new Map(
      layout.floors.flatMap((floor) =>
        floor.roomProps.flatMap(({ slot, box }) =>
          box === null
            ? []
            : [[slot, { x: box.center.x - floor.left, z: box.center.z }]],
        ),
      ),
    );
    const centreOf = (slot: string) => centres.get(slot)!;
    let count = 0;
    placed.forEach((first, index) => {
      for (const second of placed.slice(index + 1)) {
        if (!differentArrangements(first, second, centreOf)) count++;
      }
    });
    return count;
  }

  test("reads the seed of research.md", () => {
    expect(seedText()).toBe("0064-sc002");
  });

  test(
    "over 1,000 offices of 10 teams of 8 agents, at most 10 percent of the pairs of team floors do not differ (0089)",
    () => {
      const next = seededPicker(hashText(seedText()));
      let alikePairs = 0;
      for (let office = 0; office < OFFICES; office++) {
        const teams = Array.from({ length: TEAMS_PER_OFFICE }, () => ({
          id: teamIdFrom(next),
          size: TEAM_SIZE,
        }));
        alikePairs += nonDifferentPairsOf(
          layoutOf({ teams }, BUILDING_WIDTH_1200),
        );
      }
      const share = alikePairs / (OFFICES * PAIRS_PER_OFFICE);
      console.log(
        `SC-002 on placed props (seed ${seedText()}): ${share.toFixed(3)} of the pairs do not differ (at most ${MAX_ALIKE_PAIR_SHARE})`,
      );
      expect(share).toBeLessThanOrEqual(MAX_ALIKE_PAIR_SHARE);
    },
    TEST_TIMEOUT_MS,
  );
});

describe("the wall board (0064/D12, FR-007)", () => {
  const BOARD_SCENE_TEAM_OF_1 = 792;
  const BOARD_SCENE_TEAM_OF_8 = 1128;
  const COLUMNS_AT_1128 = 5;
  const CEO_ROW_TEMPS = [0, 1, 3] as const;

  function teamOf(size: number): OfficeSeed {
    return { teams: [{ id: "alpha", size }], hasCeo: true };
  }

  /** Strips of 160 and boards that show, per floor type: [strips, boards]. */
  type WallResult = [strips: number, boards: number];
  interface ThresholdRow {
    width: number;
    team: WallResult;
    ceo: WallResult;
    noTeam: WallResult;
  }

  /**
   * The table of research R5b: boards of 14 team sizes, 3 CEO floors, 14 No
   * team floors. Since 0114 a name board hangs above the heads, so every team
   * floor with a full strip shows it.
   */
  const THRESHOLD_ROWS: readonly ThresholdRow[] = [
    { width: 312, team: [0, 0], ceo: [0, 0], noTeam: [0, 0] },
    { width: 336, team: [0, 0], ceo: [0, 0], noTeam: [1, 0] },
    { width: 407, team: [0, 0], ceo: [1, 0], noTeam: [1, 0] },
    { width: 408, team: [0, 0], ceo: [1, 0], noTeam: [1, 0] },
    { width: 600, team: [1, 14], ceo: [1, 0], noTeam: [2, 0] },
    { width: 676, team: [1, 14], ceo: [1, 0], noTeam: [2, 0] },
    { width: 791, team: [1, 14], ceo: [1, 0], noTeam: [2, 0] },
    { width: 792, team: [1, 14], ceo: [1, 0], noTeam: [2, 0] },
    { width: 983, team: [2, 14], ceo: [1, 0], noTeam: [3, 0] },
    { width: 984, team: [2, 14], ceo: [1, 0], noTeam: [3, 0] },
    { width: 1128, team: [2, 14], ceo: [1, 0], noTeam: [4, 0] },
  ];

  interface WallCase {
    withProps: IsometricLayout;
    withoutProps: IsometricLayout;
    kind: IsometricFloor["floor"]["kind"];
  }

  function wallCasesAt(
    width: number,
  ): Record<keyof Omit<ThresholdRow, "width">, WallCase[]> {
    const caseOf = (seed: OfficeSeed, kind: WallCase["kind"]): WallCase => ({
      withProps: layoutOf(seed, width),
      withoutProps: layoutOf(seed, width, false),
      kind,
    });
    return {
      team: TEAM_SIZES.map((size) => caseOf(teamOf(size), "team")),
      ceo: CEO_ROW_TEMPS.map((temps) => caseOf({ hasCeo: true, temps }, "ceo")),
      noTeam: TEAM_SIZES.map((size) =>
        caseOf({ looseAgents: size }, "no-team"),
      ),
    };
  }

  const TABLE_CASES = THRESHOLD_ROWS.map(({ width }) => ({
    width,
    cases: wallCasesAt(width),
  }));

  function wallResultOf(cases: readonly WallCase[]): WallResult {
    const strips = new Set(
      cases.map(({ withoutProps, kind }) =>
        stripCountOf(withoutProps, floorOfKind(withoutProps, kind)),
      ),
    );
    expect(strips.size).toBe(1);
    const boards = cases.filter(
      ({ withProps, kind }) =>
        (floorOfKind(withProps, kind).wallBoard?.box ?? null) !== null,
    ).length;
    return [[...strips][0], boards];
  }

  /**
   * Why the board of a floor does not follow D12 and 0114/FR-005: none below 2
   * strips, or below 1 on a team floor; where it shows, centred on the second
   * or the only strip, which it replaces; where it is
   * left out, the strips as without props and no board box.
   */
  function boardProblemsOf(
    withProps: IsometricLayout,
    withoutProps: IsometricLayout,
  ): string[] {
    return withProps.floors.flatMap((floor, index) => {
      const bare = withoutProps.floors[index];
      const name = floor.floor.id;
      const strips = stripFramesOf(withoutProps, bare);
      const fullStrips = stripCountOf(withoutProps, bare);
      const shown = floor.wallBoard?.box ?? null;
      const boardBoxes = floorBoxesOf(withProps, floor).filter((part) =>
        isPropPart(part, shown === null ? [] : [shown]),
      );
      const leastStrips = floor.floor.kind === "team" ? 1 : 2;
      if (fullStrips < leastStrips) {
        return floor.wallBoard === null
          ? []
          : [`${name} has a board below ${leastStrips} strips`];
      }
      if (floor.wallBoard === null) return [`${name} has no board entry`];
      const keptFrames = stripFramesOf(withProps, floor);
      if (shown === null) {
        const isKept =
          JSON.stringify(keptFrames) === JSON.stringify(strips) &&
          boardBoxes.length === 0;
        return isKept ? [] : [`${name} drops the strip of a board left out`];
      }
      const replaced = strips[fullStrips < 2 ? 0 : 1];
      const isCentred =
        Math.abs(shown.center.x - replaced.center.x) < GEOMETRY_TOLERANCE;
      const isReplaced =
        JSON.stringify(keptFrames) ===
          JSON.stringify(strips.filter((frame) => frame !== replaced)) &&
        JSON.stringify(boardBoxes) ===
          JSON.stringify(buildProp("wall-board", shown)!.boxes);
      return isCentred && isReplaced
        ? []
        : [`${name} shows a board that is not in place of its strip`];
    });
  }

  test("a team floor of 1 at building width 792 shows the board beside the cork board", () => {
    const layout = layoutOf(teamOf(1), BOARD_SCENE_TEAM_OF_1);
    expect(wallPiecesOf(layout, floorOfKind(layout, "team"))).toEqual([
      "board",
    ]);
  });

  test("a team floor of 8 at building width 1128 shows a window and the board beside the cork board", () => {
    const layout = layoutOf(teamOf(8), BOARD_SCENE_TEAM_OF_8);
    expect(wallPiecesOf(layout, floorOfKind(layout, "team"))).toEqual([
      "window",
      "board",
    ]);
  });

  test("the strip count and the boards of each building width and floor type are those of research R5b", () => {
    const measured = TABLE_CASES.map(({ width, cases }) => {
      return {
        width,
        team: wallResultOf(cases.team),
        ceo: wallResultOf(cases.ceo),
        noTeam: wallResultOf(cases.noTeam),
      };
    });
    expect(measured).toEqual([...THRESHOLD_ROWS]);
  });

  test("no board below 2 strips, or below 1 on a team floor, a board that shows takes the place of the second or the only strip, and a board left out keeps it", () => {
    const tableCases = TABLE_CASES.flatMap(({ cases }) =>
      Object.values(cases).flat(),
    );
    const failures = [...GRID, ...tableCases].flatMap(
      ({ withProps, withoutProps }) => boardProblemsOf(withProps, withoutProps),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("a team floor of 8 at a 1200 px region holds the first strip and the board right of the lead room, and at 336 px the strips of 0051 and no board", () => {
    const wide = layoutOf(teamOf(8), BUILDING_WIDTH_1200);
    expect(wallPiecesOf(wide, floorOfKind(wide, "team")).slice(0, 2)).toEqual([
      "window",
      "board",
    ]);
    const narrowWidth = buildingWidthOf(SWEEP_REGIONS[0]);
    const narrow = layoutOf(teamOf(8), narrowWidth);
    const narrowFloor = floorOfKind(narrow, "team");
    const bare = layoutOf(teamOf(8), narrowWidth, false);
    expect(narrowFloor.wallBoard).toBeNull();
    expect(stripFramesOf(narrow, narrowFloor)).toEqual(
      stripFramesOf(bare, floorOfKind(bare, "team")),
    );
  });

  test("the seeded room props are the same with and without the board", () => {
    let comparedCount = 0;
    for (const size of TEAM_SIZES) {
      const floor = floorOfKind(
        layoutOf(teamOf(size), BOARD_SCENE_TEAM_OF_8),
        "team",
      );
      if ((floor.wallBoard?.box ?? null) === null) continue;
      const bareLayout = layoutOf(teamOf(size), BOARD_SCENE_TEAM_OF_8, false);
      const bare = floorOfKind(bareLayout, "team");
      const { frame, obstacles } = placementOf(bareLayout, bare);
      const alone = placeRoomProps(
        arrangementOf({
          floorKey: bare.floor.id,
          columns: COLUMNS_AT_1128,
          deskCount: bare.desks.length,
        }),
        frame,
        obstacles,
      );
      expect(propStatesOf(floor.roomProps)).toEqual(propStatesOf(alone));
      expect(largestCentreGap(floor.roomProps, alone)).toBeLessThan(
        GEOMETRY_TOLERANCE,
      );
      comparedCount += 1;
    }
    expect(comparedCount).toBeGreaterThan(0);
  });
});

/** Kind, slot, and state of each prop, without its place. */
function propStatesOf(props: readonly PlacedRoomProp[]) {
  return props.map(({ kind, slot, box, isVisible }) => ({
    kind,
    slot,
    isPlaced: box !== null,
    isVisible,
  }));
}

/** The largest distance on one axis between the centres of two lists of the same props. */
function largestCentreGap(
  first: readonly PlacedRoomProp[],
  second: readonly PlacedRoomProp[],
): number {
  return Math.max(
    0,
    ...first.flatMap(({ box }, index) => {
      const other = second[index].box;
      if (box === null || other === null) return [];
      return (["x", "y", "z"] as const).map((axis) =>
        Math.abs(box.center[axis] - other.center[axis]),
      );
    }),
  );
}

describe("the worst-case visibility guard (0064/OD-23)", () => {
  const GUARD_TIMEOUT_MS = 300_000;

  interface Candidate {
    slot: string;
    name: string;
    screen: ScreenBox;
    depth: number;
  }

  /** Every kind of every slot of the floor that the check of D3 lets stand. */
  function candidatesOf(
    floor: IsometricFloor,
    columns: number,
    { frame, obstacles }: Placement,
  ): Candidate[] {
    return capacitySpotsOf(floor, columns).flatMap(({ slot, kind }) => {
      const [placed] = placeRoomProps([{ kind, slot }], frame, obstacles);
      if (placed.box === null) return [];
      return [
        {
          slot,
          name: `${kind}@${slot}`,
          screen: frame.screenBoxOf(placed.box),
          depth: frame.depthOf(placed.box),
        },
      ];
    });
  }

  /** The candidates hidden more than half by the fixed scene and the worst nearer candidate of every other slot. */
  function hiddenCandidatesOf(
    candidates: readonly Candidate[],
    { frame, obstacles }: Placement,
    where: string,
  ): string[] {
    return candidates.flatMap((candidate) => {
      const scene = [
        ...obstacles.hiding
          .filter((part) => frame.depthOf(part) > candidate.depth)
          .map(frame.screenBoxOf),
        ...obstacles.screen,
      ];
      const worstBySlot = new Map<
        string,
        { share: number; screen: ScreenBox }
      >();
      for (const other of candidates) {
        if (other.slot === candidate.slot || other.depth <= candidate.depth) {
          continue;
        }
        const share = hiddenShare(candidate.screen, [other.screen]);
        if (share > (worstBySlot.get(other.slot)?.share ?? 0)) {
          worstBySlot.set(other.slot, { share, screen: other.screen });
        }
      }
      const worst = [...worstBySlot.values()].map(({ screen }) => screen);
      const share = hiddenShare(candidate.screen, [...scene, ...worst]);
      return share > MAX_HIDDEN_SHARE
        ? [`${where}: ${candidate.name} hidden ${share.toFixed(3)}`]
        : [];
    });
  }

  test(
    "every kind of every slot stays visible against the scene and the worst nearer kind of every other slot, on every floor type, column count, and team size of 1 to 14",
    () => {
      let checkedCount = 0;
      const failures = FLOOR_TYPES.flatMap((type) =>
        WIDEST_WIDTH_PER_COLUMNS.flatMap((width, index) =>
          TEAM_SIZES.flatMap((deskCount) => {
            const seed = seedOfType(type, deskCount);
            const layout = layoutOf(seed, width, false);
            const floor = floorOfKind(layout, type);
            const columns = columnsOf(floor, index + 1);
            const placed = floorOfKind(layoutOf(seed, width), type);
            const drawn = arrangementOf({
              floorKey: floor.floor.id,
              columns,
              deskCount: floor.desks.length,
            });
            expect(
              placed.roomProps.map(({ kind, slot }) => ({ kind, slot })),
            ).toEqual([...drawn]);
            const placement = placementOf(layout, floor);
            const candidates = candidatesOf(floor, columns, placement);
            checkedCount += candidates.length;
            return hiddenCandidatesOf(
              candidates,
              placement,
              `${floor.floor.id} at ${columns} columns`,
            );
          }),
        ),
      );
      expect(checkedCount).toBeGreaterThan(0);
      expect(summaryOf(failures)).toEqual(NO_FAILURES);
    },
    GUARD_TIMEOUT_MS,
  );

  /**
   * The drift guard of the fit table (0064/T12a, OD-18), both ways. The
   * table lists a kind for a key exactly when placement keeps it in every
   * measurement of that key, at the widest width of each column count and at
   * every team size; so a listed kind that stops fitting, and a kind that
   * fits everywhere but is not listed, both fail, and so does an entry that
   * no measurement reaches. Every drawn prop is placed too. When placement changes, run `bun run scripts/generate-fit-table.ts`
   * to make the table again.
   */
  test(
    "the fit table lists exactly the kinds that placement keeps, and every drawn prop is placed (0064/OD-18)",
    () => {
      interface Measurement {
        where: string;
        input: ArrangementInput;
        slot: string;
        kind: RoomKind;
        isPlaced: boolean;
      }
      const drift: string[] = [];
      const measurements = FLOOR_TYPES.flatMap((type) =>
        WIDEST_WIDTH_PER_COLUMNS.flatMap((width, index) =>
          TEAM_SIZES.flatMap((deskCount): Measurement[] => {
            const layout = layoutOf(seedOfType(type, deskCount), width, false);
            const floor = floorOfKind(layout, type);
            const columns = columnsOf(floor, index + 1);
            const { frame, obstacles } = placementOf(layout, floor);
            const input = {
              floorKey: floor.floor.id,
              columns,
              deskCount: floor.desks.length,
            };
            const where = `${type} of ${deskCount} at ${columns} columns`;
            const isPlaced = (kind: RoomKind, slot: string) =>
              placeRoomProps([{ kind, slot }], frame, obstacles)[0].box !==
              null;
            for (const { kind, slot } of arrangementOf(input)) {
              if (!isPlaced(kind, slot)) {
                drift.push(`${where}: ${kind}@${slot} is drawn, not placed`);
              }
            }
            return capacitySpotsOf(floor, columns).map(({ kind, slot }) => ({
              where,
              input,
              slot,
              kind,
              isPlaced: isPlaced(kind, slot),
            }));
          }),
        ),
      );
      const keptEverywhere = new Map<string, boolean>();
      for (const { input, slot, kind, isPlaced } of measurements) {
        const id = `${fitKeyOf(input, slot)}|${kind}`;
        keptEverywhere.set(id, (keptEverywhere.get(id) ?? true) && isPlaced);
      }
      for (const { where, input, slot, kind } of measurements) {
        const id = `${fitKeyOf(input, slot)}|${kind}`;
        if (fitsAt(input, slot, kind) !== keptEverywhere.get(id)) {
          drift.push(
            `${where}: ${kind}@${slot} is ${keptEverywhere.get(id) ? "kept, not listed" : "listed, not kept"}`,
          );
        }
      }
      for (const [key, kinds] of Object.entries(FIT_TABLE)) {
        for (const kind of kinds) {
          if (!keptEverywhere.has(`${key}|${kind}`)) {
            drift.push(`${key}: ${kind} is listed, not measured`);
          }
        }
      }
      expect(measurements.length).toBeGreaterThan(0);
      expect(summaryOf(drift)).toEqual(NO_FAILURES);
    },
    GUARD_TIMEOUT_MS,
  );

  /**
   * The table is made from layouts of the fixture offices, whose desks the
   * app places against its largest laptop (0064/D3). The two agree only
   * while the fixtures show that laptop, so a change of either shows here.
   */
  test("the desks that the fit table is measured on show the largest laptop (0064/OD-18)", () => {
    const layout = layoutOf(seedOfType("team", TEAM_SIZES.length), 1128, false);
    const laptops = layout.floors
      .flatMap(({ desks }) => desks)
      .map(({ desk }) => lookOf(desk.agent.status).laptop);
    expect(laptops.length).toBeGreaterThan(0);
    expect(new Set(laptops)).toEqual(new Set([LARGEST_LAPTOP]));
  });
});

describe("the focus ring over room props (0064/OD-24)", () => {
  const MAX_RING_SHARE = 0.15;
  /** The focus mark place of a desk is four bands from its outer edge to the ring. */
  const MARK_REACH = FOCUS_MARK_OFFSET_PX + FOCUS_MARK_WIDTH_PX;
  /** The middle of the 2 px ring lies this far outside the desk button. */
  const RING_OUTSET = FOCUS_MARK_OFFSET_PX + FOCUS_MARK_WIDTH_PX / 2;

  interface Ring {
    left: number;
    right: number;
    top: number;
    bottom: number;
  }

  /**
   * The middle line of the ring at the narrowest and the widest desk button,
   * from the bands of the focus mark place: left, right, top, and bottom.
   */
  function ringsOf(bands: readonly ScreenBox[]): Ring[] {
    const [, rightBand, topBand, bottomBand] = bands;
    const centre = topBand.left + topBand.width / 2;
    const widest = topBand.width / 2 - MARK_REACH;
    const narrowest = rightBand.left - FOCUS_MARK_OFFSET_PX - centre;
    const top = topBand.top + MARK_REACH - RING_OUTSET;
    const bottom = bottomBand.top - FOCUS_MARK_OFFSET_PX + RING_OUTSET;
    return [narrowest, widest].map((half) => ({
      left: centre - half - RING_OUTSET,
      right: centre + half + RING_OUTSET,
      top,
      bottom,
    }));
  }

  function ringLengthOf({ left, right, top, bottom }: Ring): number {
    return 2 * (right - left + bottom - top);
  }

  /** How much of the ring lies inside `box`. */
  function lengthInside(ring: Ring, box: ScreenBox): number {
    const boxRight = box.left + box.width;
    const boxBottom = box.top + box.height;
    const across = (y: number) =>
      y < box.top || y > boxBottom
        ? 0
        : Math.max(
            0,
            Math.min(ring.right, boxRight) - Math.max(ring.left, box.left),
          );
    const down = (x: number) =>
      x < box.left || x > boxRight
        ? 0
        : Math.max(
            0,
            Math.min(ring.bottom, boxBottom) - Math.max(ring.top, box.top),
          );
    return (
      across(ring.top) +
      across(ring.bottom) +
      down(ring.left) +
      down(ring.right)
    );
  }

  /** The largest share of a ring that one room prop crosses, per desk of the floor. */
  function ringSharesOf(
    floor: IsometricFloor,
  ): { desk: string; share: number }[] {
    const props = placedBoxesOf(floor).map((box) => screenOf(floor, box));
    return floor.desks.map(({ desk }) => {
      const bands = floor.reservedPlaces
        .filter(
          ({ kind, agentId }) =>
            kind === "focus-mark" && agentId === desk.agentId,
        )
        .map(({ box }) => box);
      const shares = ringsOf(bands).flatMap((ring) =>
        props.map((prop) => lengthInside(ring, prop) / ringLengthOf(ring)),
      );
      return { desk: desk.agentId, share: Math.max(0, ...shares) };
    });
  }

  test("on every desk of the sweep, at most 15 percent of the focus ring crosses a room prop (the ring has the same place in both themes)", () => {
    const shares = GRID.flatMap(({ label, withProps }) =>
      withProps.floors.flatMap((floor) =>
        ringSharesOf(floor).map((entry) => ({ label, ...entry })),
      ),
    );
    const largest = Math.max(0, ...shares.map(({ share }) => share));
    console.log(
      `OD-24: largest share of a focus ring over a room prop ${(largest * 100).toFixed(1)} percent of ${shares.length} desks`,
    );
    const failures = shares
      .filter(({ share }) => share > MAX_RING_SHARE)
      .map(({ label, desk, share }) => `${label}: ${desk} ${share.toFixed(3)}`);
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });
});

describe("the scene key with props (0064/D8, 0051/FR-007)", () => {
  const TEAM_SIZE = 8;

  function keyOf(seed: OfficeSeed, hasProps = true): string {
    return sceneContentKey(
      sceneContentOf(layoutOf(seed, BUILDING_WIDTH_1200, hasProps)),
    );
  }

  function waitingSince(agentId: string, at: number): NeedsYouItem {
    return {
      agent_id: agentId,
      kind: "waiting_for_input",
      detail: null,
      first_event_at: at,
      latest_at: at,
      origin_notification_id: null,
      report: null,
    };
  }

  /** Two teams whose agents are alike, so that only the team id differs. */
  const alpha: OfficeSeed = {
    teams: [{ id: "alpha", agentPrefix: "agent", size: TEAM_SIZE }],
  };
  const bravo: OfficeSeed = {
    teams: [{ id: "bravo", agentPrefix: "agent", size: TEAM_SIZE }],
  };

  test("changes when the arrangement changes", () => {
    expect(keyOf(alpha)).not.toBe(keyOf(bravo));
  });

  test("is the same for another team while the props are hidden, so the change comes from the props", () => {
    expect(keyOf(alpha, false)).toBe(keyOf(bravo, false));
  });

  test("stays when a Needs you wait time changes (0051/FR-007)", () => {
    const team = alpha.teams![0];
    const waiting = (at: number): OfficeSeed => ({
      teams: [team],
      needsYou: [waitingSince(leadIdOf(team), at)],
    });
    expect(keyOf(waiting(1_000))).toBe(keyOf(waiting(90_000)));
  });
});

describe("the lead room (0064/T7, FR-004, US3)", () => {
  const LEAD_DESK_TONES: readonly SceneTone[] = [
    ...DESK_TONES,
    "chair",
    "shadow",
  ];
  const LEAD_PLACE_KINDS = [
    "plate",
    "mascot",
    "needs-you-sign",
    "selected-mark",
    "sleep-sign",
  ];
  /** The search that matches the members of a team and not its lead. */
  const MEMBERS_ONLY_SEARCH = "member";
  const MIN_SIZE_WITH_MEMBERS = 2;

  interface LeadRoomCase {
    label: string;
    layout: IsometricLayout;
    withoutProps: IsometricLayout;
    floor: IsometricFloor;
  }

  function leadRoomCasesOf(entries: readonly SweepEntry[]): LeadRoomCase[] {
    return entries.flatMap(({ label, withProps, withoutProps }) =>
      teamFloorsOf(withProps).map((floor) => ({
        label,
        layout: withProps,
        withoutProps,
        floor,
      })),
    );
  }

  const LEAD_ROOM_CASES = leadRoomCasesOf(GRID);

  function carpetOf(layout: IsometricLayout, floor: IsometricFloor): SceneBox {
    return floorBoxesOf(layout, floor).find(({ tone }) => tone === "carpet")!;
  }

  function leadPropsOf(floor: IsometricFloor) {
    return floor.roomProps.filter(isLeadProp);
  }

  function leadDeskOf(floor: IsometricFloor) {
    return floor.desks.find(({ desk }) => desk.tag === "lead");
  }

  function spanOnAxis(part: WorldBox, axis: "x" | "y" | "z") {
    return {
      from: part.center[axis] - part.size[axis] / 2,
      to: part.center[axis] + part.size[axis] / 2,
    };
  }

  /** Why a placed lead prop does not stand on the floor of the lead room, one text each. */
  function standingProblemsOf(
    layout: IsometricLayout,
    floor: IsometricFloor,
  ): string[] {
    const carpet = carpetOf(layout, floor);
    const slab = floorBoxesOf(layout, floor).find(
      ({ tone }) => tone === "floor",
    )!;
    const floorTop = spanOnAxis(slab, "y").to;
    const room = {
      x: spanOnAxis(carpet, "x"),
      z: spanOnAxis(carpet, "z"),
    };
    return leadPropsOf(floor).flatMap(({ kind, box }) => {
      if (box === null) return [];
      const name = `${floor.floor.id} ${kind}`;
      const problems: string[] = [];
      const bottom = spanOnAxis(box, "y").from;
      if (Math.abs(bottom - floorTop) > PLACE_TOLERANCE) {
        problems.push(`${name} does not stand on the floor`);
      }
      const x = spanOnAxis(box, "x");
      const z = spanOnAxis(box, "z");
      const isInside =
        x.from >= room.x.from - GEOMETRY_TOLERANCE &&
        x.to <= room.x.to - GLASS_THICKNESS + GEOMETRY_TOLERANCE &&
        z.from >= room.z.from - GEOMETRY_TOLERANCE &&
        z.to <= room.z.to + GEOMETRY_TOLERANCE;
      if (!isInside) problems.push(`${name} is not inside the lead room`);
      return problems;
    });
  }

  /** The boxes of a lead room that a prop may not cross: the desk, the chair, the laptop, and the lead. */
  function leadWorldPartsOf(
    layout: IsometricLayout,
    floor: IsometricFloor,
  ): WorldBox[] {
    const carpet = carpetOf(layout, floor);
    const roomX = spanOnAxis(carpet, "x");
    const roomZ = spanOnAxis(carpet, "z");
    const footprints = footprintsOf(layout);
    const parts = floorBoxesOf(layout, floor)
      .filter((part) => !isPropPart(part, footprints))
      .filter(
        ({ tone, center }) =>
          LEAD_DESK_TONES.includes(tone) &&
          center.x > roomX.from &&
          center.x < roomX.to &&
          center.z < roomZ.to,
      );
    const lead = leadDeskOf(floor);
    return lead === undefined ? parts : [...parts, characterBoxAt(lead.home)];
  }

  /** The opening in the glass side wall: its front part, up to the glass top (SPEC A13). */
  function doorOpeningOf(
    layout: IsometricLayout,
    floor: IsometricFloor,
  ): WorldBox {
    const carpet = carpetOf(layout, floor);
    const roomX = spanOnAxis(carpet, "x");
    const roomZ = spanOnAxis(carpet, "z");
    const floorTop = spanOnAxis(carpet, "y").from;
    return {
      center: {
        x: roomX.to - GLASS_THICKNESS / 2,
        y: floorTop + GLASS_HEIGHT / 2,
        z: roomZ.to - DOOR_WIDTH / 2,
      },
      size: {
        x: GLASS_THICKNESS,
        y: GLASS_HEIGHT,
        z: DOOR_WIDTH,
      },
    };
  }

  /** What the lead room shows on screen that a prop may not cover: the desk, the lead's places, the window, the floor sign. */
  function leadScreenPlacesOf(
    layout: IsometricLayout,
    floor: IsometricFloor,
  ): ScreenBox[] {
    const roomX = spanOnAxis(carpetOf(layout, floor), "x");
    const lead = leadDeskOf(floor);
    const own = lead === undefined ? [] : [lead.artBox];
    const places = floor.reservedPlaces.filter(
      ({ kind, agentId }) =>
        kind === "floor-sign" ||
        (agentId !== null &&
          agentId === lead?.desk.agentId &&
          LEAD_PLACE_KINDS.includes(kind)),
    );
    const isInRoom = ({ center }: SceneBox) =>
      center.x > roomX.from && center.x < roomX.to;
    const isBackWallPiece = ({ center, size }: SceneBox) =>
      center.z - size.z / 2 < GEOMETRY_TOLERANCE &&
      size.z <= WALL_PIECE_MAX_DEPTH;
    const footprints = footprintsOf(layout);
    const parts = floorBoxesOf(layout, floor).filter(
      (part) =>
        (!isPropPart(part, footprints) &&
          DESK_TONES.includes(part.tone) &&
          isInRoom(part)) ||
        (WALL_PIECE_TONES.includes(part.tone) &&
          isInRoom(part) &&
          isBackWallPiece(part)),
    );
    return [
      ...own,
      ...places.map(({ box }) => box),
      ...parts.map((part) => screenOf(floor, part)),
    ];
  }

  /** Why a placed lead prop crosses or covers a part of the lead room, one text each. */
  function coverProblemsOf(
    layout: IsometricLayout,
    floor: IsometricFloor,
  ): string[] {
    const world = [
      ...leadWorldPartsOf(layout, floor),
      doorOpeningOf(layout, floor),
    ];
    const screen = [
      ...leadScreenPlacesOf(layout, floor),
      screenOf(floor, doorOpeningOf(layout, floor)),
    ];
    return leadPropsOf(floor).flatMap(({ kind, box }) => {
      if (box === null) return [];
      const name = `${floor.floor.id} ${kind}`;
      const problems: string[] = [];
      if (world.some((part) => worldBoxesOverlap(box, part))) {
        problems.push(`${name} crosses a part of the lead room`);
      }
      const onScreen = screenOf(floor, box);
      if (screen.some((place) => screenBoxesOverlap(onScreen, place))) {
        problems.push(`${name} covers a place of the lead room on screen`);
      }
      return problems;
    });
  }

  function visibleLeadPropCount(floor: IsometricFloor): number {
    return leadPropsOf(floor).filter(({ isVisible }) => isVisible).length;
  }

  function failuresOf(
    cases: readonly LeadRoomCase[],
    check: (entry: LeadRoomCase) => string[],
  ): string[] {
    return cases.flatMap((entry) =>
      check(entry).map((problem) => `${entry.label}: ${problem}`),
    );
  }

  test("the sweep holds a lead room at every width and team size", () => {
    expect(LEAD_ROOM_CASES).toHaveLength(
      TEAM_SIZES.length * SWEEP_REGIONS.length,
    );
    expect(
      LEAD_ROOM_CASES.every(({ floor }) => leadDeskOf(floor) !== undefined),
    ).toBe(true);
  });

  test("each lead room holds a visible room prop that stands on its floor inside the room", () => {
    const failures = failuresOf(LEAD_ROOM_CASES, ({ layout, floor }) => [
      ...(visibleLeadPropCount(floor) === 0
        ? [`${floor.floor.id} has no visible lead room prop`]
        : []),
      ...standingProblemsOf(layout, floor),
    ]);
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("no lead room prop crosses or covers the desk, chair, laptop, lead, plate, window, floor sign, or door opening", () => {
    const failures = failuresOf(LEAD_ROOM_CASES, ({ layout, floor }) =>
      coverProblemsOf(layout, floor),
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  test("the lead room keeps its size with props shown", () => {
    const failures = failuresOf(
      LEAD_ROOM_CASES,
      ({ layout, withoutProps, floor }) => {
        const hiddenFloor = floorOfKind(withoutProps, "team");
        const isSame = (tone: SceneTone) =>
          JSON.stringify(
            floorBoxesOf(layout, floor).filter((part) => part.tone === tone),
          ) ===
          JSON.stringify(
            floorBoxesOf(withoutProps, hiddenFloor).filter(
              (part) => part.tone === tone,
            ),
          );
        const tones: SceneTone[] = ["carpet", "glass"];
        return tones
          .filter((tone) => !isSame(tone))
          .map((tone) => `${floor.floor.id} changes its ${tone}`);
      },
    );
    expect(summaryOf(failures)).toEqual(NO_FAILURES);
  });

  describe("the empty lead room, where the lead does not match the search", () => {
    const EMPTY_ROOM_CASES = leadRoomCasesOf(
      SWEEP_REGIONS.flatMap((region) =>
        TEAM_SIZES.filter((size) => size >= MIN_SIZE_WITH_MEMBERS).map(
          (size) => {
            const seed: OfficeSeed = {
              teams: [{ id: "alpha", size }],
              search: MEMBERS_ONLY_SEARCH,
            };
            const width = buildingWidthOf(region);
            return {
              label: `team of ${size} at region ${region}`,
              withProps: layoutOf(seed, width),
              withoutProps: layoutOf(seed, width, false),
            };
          },
        ),
      ),
    );

    test("shows no lead desk", () => {
      expect(EMPTY_ROOM_CASES.length).toBeGreaterThan(0);
      expect(
        EMPTY_ROOM_CASES.filter(({ floor }) => leadDeskOf(floor) !== undefined),
      ).toEqual([]);
    });

    test("keeps its visible props, clear of what the room holds", () => {
      const failures = failuresOf(EMPTY_ROOM_CASES, ({ layout, floor }) => [
        ...(visibleLeadPropCount(floor) === 0
          ? [`${floor.floor.id} has no visible lead room prop`]
          : []),
        ...standingProblemsOf(layout, floor),
        ...coverProblemsOf(layout, floor),
      ]);
      expect(summaryOf(failures)).toEqual(NO_FAILURES);
    });

    test("keeps its size, its label, and its sign", () => {
      const failures = failuresOf(
        EMPTY_ROOM_CASES,
        ({ layout, withoutProps, floor }) => {
          const hiddenFloor = floorOfKind(withoutProps, "team");
          const problems: string[] = [];
          if (floor.floor.label !== hiddenFloor.floor.label) {
            problems.push(`${floor.floor.id} changes its label`);
          }
          if (JSON.stringify(floor.sign) !== JSON.stringify(hiddenFloor.sign)) {
            problems.push(`${floor.floor.id} changes its sign`);
          }
          if (
            JSON.stringify(carpetOf(layout, floor)) !==
            JSON.stringify(carpetOf(withoutProps, hiddenFloor))
          ) {
            problems.push(`${floor.floor.id} changes its size`);
          }
          return problems;
        },
      );
      expect(summaryOf(failures)).toEqual(NO_FAILURES);
    });
  });

  describe("a team with only a lead", () => {
    const LEAD_ONLY_CASES = leadRoomCasesOf(
      SWEEP_REGIONS.map((region) => {
        const seed: OfficeSeed = { teams: [{ id: "alpha", size: 1 }] };
        const width = buildingWidthOf(region);
        return {
          label: `region ${region}`,
          withProps: layoutOf(seed, width),
          withoutProps: layoutOf(seed, width, false),
        };
      }),
    );

    function notePlaceOf(floor: IsometricFloor): ScreenBox {
      return floor.reservedPlaces.find(({ kind }) => kind === "floor-note")!
        .box;
    }

    test("shows the note that says it has no members, and a visible lead room prop", () => {
      expect(LEAD_ONLY_CASES).toHaveLength(SWEEP_REGIONS.length);
      for (const { floor } of LEAD_ONLY_CASES) {
        expect(floor.floor.note).toBe("no-members");
        expect(visibleLeadPropCount(floor)).toBeGreaterThan(0);
      }
    });

    test("keeps the place of the floor note clear of every room prop", () => {
      const failures = failuresOf(LEAD_ONLY_CASES, ({ floor }) =>
        furnitureOf(floor)
          .filter(({ box }) => box !== null)
          .filter(({ box }) =>
            screenBoxesOverlap(screenOf(floor, box!), notePlaceOf(floor)),
          )
          .map(({ kind }) => `${floor.floor.id} ${kind} covers the floor note`),
      );
      expect(summaryOf(failures)).toEqual(NO_FAILURES);
    });
  });
});
