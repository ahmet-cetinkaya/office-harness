// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { slotCentreOf, WALL_GAP, type Arrangement } from "./arrangement";
import { ROOM_FOOTPRINTS } from "./furniture-kinds";
import type {
  ReservedPlace,
  ReservedPlaceKind,
  ScreenBox,
} from "./isometric-layout";
import { isPropVisible, type WorldBox } from "./prop-obstacles";
import {
  furnitureTextOf,
  placeRoomProps,
  placeWallBoard,
  roomPropPlacesOf,
  WALL_BOARD_SLOT,
  type PlacedRoomProp,
  type PlacementFrame,
  type PropObstacles,
} from "./prop-placement";

const ROOM = {
  left: 100,
  right: 1300,
  floorY: 0,
  wallTop: 70,
  sideWallTop: 70,
  depth: 600,
};
/** The slots below stand one after the other along the left wall. */
const FIRST_SLOT = "left-wall:0";
const SECOND_SLOT = "left-wall:1";
const RIGHT_WALL_SLOT = "side-wall:0";
const NO_OBSTACLES: PropObstacles = { world: [], screen: [], hiding: [] };
const centreOf = slotCentreOf(ROOM.right - ROOM.left);

/** A flat map of the floor: x across, z down, so a box shows as its footprint. */
const FRAME: PlacementFrame = {
  room: ROOM,
  screenBoxOf: ({ center, size }) => ({
    left: center.x - size.x / 2,
    top: center.z - size.z / 2,
    width: size.x,
    height: size.z,
  }),
  depthOf: ({ center }) => center.z,
};

const ARRANGEMENT: Arrangement = [
  { kind: "cabinet", slot: FIRST_SLOT },
  { kind: "seating", slot: SECOND_SLOT },
];

/** The footprint of a prop against the left wall: its back at the wall, its width along it. */
function footprintAt(slot: string, kind: "cabinet" | "seating"): WorldBox {
  const { x, z } = centreOf(slot);
  const { width, depth, height } = ROOM_FOOTPRINTS[kind];
  return {
    center: { x: ROOM.left + x + depth / 2, y: height / 2, z },
    size: { x: depth, y: height, z: width },
  };
}

function screenAreaOf(box: WorldBox): ScreenBox {
  return FRAME.screenBoxOf(box);
}

function placedBoxOf(props: PlacedRoomProp[], slot: string): WorldBox | null {
  return props.find((prop) => prop.slot === slot)!.box;
}

describe("placeRoomProps (0064/D2)", () => {
  test("stands each prop on the floor at the centre of its slot, measured from the left wall", () => {
    const placed = placeRoomProps(ARRANGEMENT, FRAME, NO_OBSTACLES);
    expect(placed.map(({ box }) => box)).toEqual([
      footprintAt(FIRST_SLOT, "cabinet"),
      footprintAt(SECOND_SLOT, "seating"),
    ]);
  });

  test("stands a prop with its back at the wall it backs onto, along that wall (0089)", () => {
    const [left, right] = placeRoomProps(
      [
        { kind: "cabinet", slot: FIRST_SLOT },
        { kind: "cabinet", slot: RIGHT_WALL_SLOT },
      ],
      FRAME,
      NO_OBSTACLES,
    );
    const { width, depth } = ROOM_FOOTPRINTS.cabinet;
    const leftBox = left.box!;
    const rightBox = right.box!;
    expect(leftBox.center.x - leftBox.size.x / 2).toBe(ROOM.left + WALL_GAP);
    expect(rightBox.center.x + rightBox.size.x / 2).toBe(ROOM.right - WALL_GAP);
    for (const box of [leftBox, rightBox]) {
      expect(box.size).toEqual({ x: depth, y: box.size.y, z: width });
    }
  });

  test("keeps the order of the arrangement and its kind and slot", () => {
    const placed = placeRoomProps(ARRANGEMENT, FRAME, NO_OBSTACLES);
    expect(placed.map(({ kind, slot }) => ({ kind, slot }))).toEqual([
      ...ARRANGEMENT,
    ]);
  });
});

describe("placeRoomProps leaves a prop out (0064/D3, FR-005)", () => {
  test("a prop that would share space with an obstacle is left out, and no other prop moves", () => {
    const wall: WorldBox = footprintAt(FIRST_SLOT, "seating");
    const placed = placeRoomProps(ARRANGEMENT, FRAME, {
      ...NO_OBSTACLES,
      world: [wall],
    });
    expect(placedBoxOf(placed, FIRST_SLOT)).toBeNull();
    expect(placedBoxOf(placed, SECOND_SLOT)).toEqual(
      footprintAt(SECOND_SLOT, "seating"),
    );
  });

  test("a prop that only touches an obstacle stays", () => {
    const own = footprintAt(FIRST_SLOT, "cabinet");
    const beside: WorldBox = {
      ...own,
      center: { ...own.center, x: own.center.x + own.size.x },
    };
    const placed = placeRoomProps(ARRANGEMENT, FRAME, {
      ...NO_OBSTACLES,
      world: [beside],
    });
    expect(placedBoxOf(placed, FIRST_SLOT)).toEqual(own);
  });

  test("a prop that would cover a place on screen is left out", () => {
    const place = screenAreaOf(footprintAt(SECOND_SLOT, "seating"));
    const placed = placeRoomProps(ARRANGEMENT, FRAME, {
      ...NO_OBSTACLES,
      screen: [place],
    });
    expect(placedBoxOf(placed, SECOND_SLOT)).toBeNull();
    expect(placedBoxOf(placed, FIRST_SLOT)).toEqual(
      footprintAt(FIRST_SLOT, "cabinet"),
    );
  });

  test("a prop that would leave its room is left out", () => {
    const narrow = { ...ROOM, right: ROOM.left + centreOf(FIRST_SLOT).x };
    const placed = placeRoomProps(
      ARRANGEMENT,
      { ...FRAME, room: narrow },
      NO_OBSTACLES,
    );
    expect(placed.every(({ box }) => box === null)).toBe(true);
  });

  test("a prop that would stand past the front edge is left out", () => {
    const shallow = { ...ROOM, depth: centreOf(FIRST_SLOT).z };
    const placed = placeRoomProps(
      ARRANGEMENT,
      { ...FRAME, room: shallow },
      NO_OBSTACLES,
    );
    expect(placedBoxOf(placed, FIRST_SLOT)).toBeNull();
  });

  test("the same input gives the same places, and an obstacle gone brings the prop back", () => {
    const blocked: PropObstacles = {
      ...NO_OBSTACLES,
      world: [footprintAt(FIRST_SLOT, "cabinet")],
    };
    const first = placeRoomProps(ARRANGEMENT, FRAME, blocked);
    expect(placeRoomProps(ARRANGEMENT, FRAME, blocked)).toEqual(first);
    const free = placeRoomProps(ARRANGEMENT, FRAME, NO_OBSTACLES);
    expect(placedBoxOf(free, FIRST_SLOT)).not.toBeNull();
    expect(placedBoxOf(free, SECOND_SLOT)).toEqual(
      placedBoxOf(first, SECOND_SLOT),
    );
  });
});

describe("placeRoomProps sets the visible flag (0064/D3)", () => {
  const cabinet = footprintAt(FIRST_SLOT, "cabinet");
  /** A height no kind has, so that the frame below can tell the part from a prop. */
  const PART_HEIGHT = 10;

  /** A part nearer to the viewer that covers `share` of the cabinet from its left. */
  function hidingPart(share: number): WorldBox {
    return {
      center: {
        x: cabinet.center.x - cabinet.size.x / 2 + (share * cabinet.size.x) / 2,
        y: 0,
        z: cabinet.center.z + cabinet.size.z,
      },
      size: { x: share * cabinet.size.x, y: PART_HEIGHT, z: cabinet.size.z },
    };
  }

  /** The part shows over the rows of the cabinet, so that its share is its width. */
  function frameWithCoverRows(): PlacementFrame {
    return {
      ...FRAME,
      screenBoxOf: (box) => {
        const area = FRAME.screenBoxOf(box);
        const isPart = box.size.y === PART_HEIGHT;
        const rows = FRAME.screenBoxOf(cabinet);
        return isPart ? { ...area, top: rows.top, height: rows.height } : area;
      },
    };
  }

  function visibilityWith(part: WorldBox): boolean {
    const [placed] = placeRoomProps([ARRANGEMENT[0]], frameWithCoverRows(), {
      ...NO_OBSTACLES,
      hiding: [part],
    });
    return placed.isVisible;
  }

  test("a prop with nothing in front of it is visible", () => {
    const [placed] = placeRoomProps([ARRANGEMENT[0]], FRAME, NO_OBSTACLES);
    expect(placed.isVisible).toBe(true);
  });

  test("a prop at most half under a nearer part is visible", () => {
    expect(visibilityWith(hidingPart(0.4))).toBe(true);
  });

  test("a prop more than half under a nearer part is placed but not visible", () => {
    expect(visibilityWith(hidingPart(0.8))).toBe(false);
    const [placed] = placeRoomProps([ARRANGEMENT[0]], frameWithCoverRows(), {
      ...NO_OBSTACLES,
      hiding: [hidingPart(0.8)],
    });
    expect(placed.box).not.toBeNull();
  });

  test("a part behind the prop hides nothing of it", () => {
    const behind = hidingPart(1);
    const moved: WorldBox = {
      ...behind,
      center: { ...behind.center, z: cabinet.center.z - cabinet.size.z },
    };
    expect(visibilityWith(moved)).toBe(true);
  });

  test("a prop that is left out is not visible", () => {
    const [placed] = placeRoomProps([ARRANGEMENT[0]], FRAME, {
      ...NO_OBSTACLES,
      world: [cabinet],
    });
    expect(placed.box).toBeNull();
    expect(placed.isVisible).toBe(false);
  });
});

describe("the focus mark places and room props (0064/D3, M1)", () => {
  const cabinet = footprintAt(FIRST_SLOT, "cabinet");
  const OTHER_KINDS: ReservedPlaceKind[] = [
    "plate",
    "needs-you-sign",
    "selected-mark",
    "sleep-sign",
    "mascot",
    "floor-sign",
    "floor-note",
  ];

  function placeOf(kind: ReservedPlaceKind, box: ScreenBox): ReservedPlace {
    return { kind, agentId: null, box };
  }

  /** A focus mark place that lies over the whole cabinet on screen. */
  const focusMark = placeOf("focus-mark", screenAreaOf(cabinet));

  test("a room prop keeps clear of every reserved place but the focus marks", () => {
    const others = OTHER_KINDS.map((kind, index) =>
      placeOf(kind, { left: index, top: index, width: 1, height: 1 }),
    );
    expect(roomPropPlacesOf([focusMark, ...others])).toEqual(
      others.map(({ box }) => box),
    );
  });

  test("a room prop more than half inside a focus mark place, and under nothing else, is placed and visible", () => {
    const [placed] = placeRoomProps([ARRANGEMENT[0]], FRAME, {
      ...NO_OBSTACLES,
      screen: roomPropPlacesOf([focusMark]),
    });
    expect(placed.box).toEqual(cabinet);
    expect(placed.isVisible).toBe(true);
  });

  test("a desk prop in the same place is not visible, since it keeps every reserved place as a cover", () => {
    expect(isPropVisible(screenAreaOf(cabinet), [focusMark.box])).toBe(false);
  });
});

describe("placeWallBoard (0064/D12)", () => {
  /** The place of the board: hung on the back wall, which the flat map shows as its top edge. */
  const BOARD: WorldBox = {
    center: { x: 700, y: 50, z: 2 },
    size: { x: 52, y: 30, z: 4 },
  };
  /** A low prop on the floor right under the board: apart in the world, over it on screen. */
  const UNDER_BOARD: WorldBox = {
    center: { x: BOARD.center.x, y: 15, z: BOARD.center.z },
    size: { x: 56, y: 30, z: 4 },
  };

  function roomPropAt(box: WorldBox): PlacedRoomProp {
    return { kind: "cabinet", slot: FIRST_SLOT, box, isVisible: true };
  }

  test("shows a board that is clear and visible, under the name of the second strip", () => {
    expect(placeWallBoard(BOARD, [], FRAME, NO_OBSTACLES)).toEqual({
      kind: "wall-board",
      slot: WALL_BOARD_SLOT,
      box: BOARD,
      isVisible: true,
    });
  });

  test("leaves the board out where it would share space with a placed room prop", () => {
    const board = placeWallBoard(
      BOARD,
      [roomPropAt(BOARD)],
      FRAME,
      NO_OBSTACLES,
    );
    expect(board.box).toBeNull();
    expect(board.isVisible).toBe(false);
  });

  test("leaves the board out where a placed room prop covers it on screen", () => {
    expect(
      placeWallBoard(BOARD, [roomPropAt(UNDER_BOARD)], FRAME, NO_OBSTACLES).box,
    ).toBeNull();
  });

  test("a room prop that is left out does not keep the board out", () => {
    const leftOut = { ...roomPropAt(BOARD), box: null, isVisible: false };
    expect(placeWallBoard(BOARD, [leftOut], FRAME, NO_OBSTACLES).box).toEqual(
      BOARD,
    );
  });

  test("leaves the board out where a part of the floor crosses or covers it", () => {
    const crossed = { ...NO_OBSTACLES, world: [BOARD] };
    const covered = { ...NO_OBSTACLES, screen: [screenAreaOf(BOARD)] };
    expect(placeWallBoard(BOARD, [], FRAME, crossed).box).toBeNull();
    expect(placeWallBoard(BOARD, [], FRAME, covered).box).toBeNull();
  });

  test("leaves out a board that would be clear but more than half hidden, so that the strip stays", () => {
    const nearer: WorldBox = {
      ...BOARD,
      center: { ...BOARD.center, z: BOARD.center.z + 1 },
    };
    const board = placeWallBoard(BOARD, [], FRAME, {
      ...NO_OBSTACLES,
      hiding: [nearer],
    });
    expect(board.box).toBeNull();
    expect(board.isVisible).toBe(false);
  });

  test("leaves the room props as they were", () => {
    const roomProps = [roomPropAt(UNDER_BOARD)];
    const before = structuredClone(roomProps);
    placeWallBoard(BOARD, roomProps, FRAME, NO_OBSTACLES);
    expect(roomProps).toEqual(before);
  });

  test("a board that is left out reads as left out", () => {
    const board = placeWallBoard(
      BOARD,
      [roomPropAt(BOARD)],
      FRAME,
      NO_OBSTACLES,
    );
    expect(furnitureTextOf([board])).toBe(
      `wall-board@${WALL_BOARD_SLOT}=left-out`,
    );
  });
});

describe("furnitureTextOf (0064/D7)", () => {
  const shown: PlacedRoomProp = {
    kind: "cabinet",
    slot: FIRST_SLOT,
    box: footprintAt(FIRST_SLOT, "cabinet"),
    isVisible: true,
  };

  test("names each shown prop as kind@slot", () => {
    expect(furnitureTextOf([shown])).toBe(`cabinet@${FIRST_SLOT}`);
  });

  test("marks a prop that is left out and a placed prop that is not visible", () => {
    const text = furnitureTextOf([
      shown,
      {
        ...shown,
        kind: "seating",
        slot: SECOND_SLOT,
        box: null,
        isVisible: false,
      },
      { ...shown, kind: "floor-lamp", slot: "side-wall:1", isVisible: false },
    ]);
    expect(text).toBe(
      `cabinet@${FIRST_SLOT} seating@${SECOND_SLOT}=left-out floor-lamp@side-wall:1=hidden`,
    );
  });

  test("is empty for no props, as while props are hidden", () => {
    expect(furnitureTextOf([])).toBe("");
  });
});
