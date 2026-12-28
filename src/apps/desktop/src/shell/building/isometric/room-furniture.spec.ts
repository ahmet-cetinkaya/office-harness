// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { BACK_WALL_SHRINK } from "./isometric-layout";
import {
  floorFurnishing,
  FLOOR_SIGN_SPACE,
  PROP_SIZES,
  STRIP_WIDTH,
  wallFurnishing,
  type Furnishing,
  type MemberArea,
  type RoomFrame,
} from "./room-furniture";
import type { SceneTone } from "./scene-colors";

/** A team room at the widest middle region, and one at 360 CSS px. */
const WIDE_ROOM_WIDTH = 672;
const NARROW_ROOM_WIDTH = 336;
const ROOM_DEPTH = 300;
const TEAM_ROOM = { hasPicture: true, hasShelf: true, hasNameBoard: true };
/** A room without the boards of a team floor, as the furniture of 0051 has it. */
const PLAIN_ROOM = { ...TEAM_ROOM, hasNameBoard: false };
/** Wide enough for two window strips beside the cork board. */
const VERY_WIDE_ROOM_WIDTH = 1000;

function roomOf(width: number): RoomFrame {
  return {
    left: 12,
    right: 12 + width,
    floorY: 20,
    wallTop: 90,
    sideWallTop: 90,
    depth: ROOM_DEPTH,
  };
}

function membersAcross(room: RoomFrame, rightGap: number): MemberArea {
  return {
    left: room.left + 180,
    right: room.right - rightGap,
    back: 40,
    front: 200,
    leadRoom: null,
  };
}

function panesOf({ boxes }: Furnishing) {
  return boxes.filter(({ tone }) => tone === "pane");
}

function expectInside(room: RoomFrame, { boxes, props }: Furnishing): void {
  for (const { center, size } of boxes) {
    expect(center.x - size.x / 2).toBeGreaterThanOrEqual(room.left);
    expect(center.x + size.x / 2).toBeLessThanOrEqual(room.right);
    expect(center.z - size.z / 2).toBeGreaterThanOrEqual(0);
    expect(center.z + size.z / 2).toBeLessThanOrEqual(room.depth);
    expect(center.y + size.y / 2).toBeLessThanOrEqual(room.wallTop);
  }
  for (const { kind, base } of props) {
    expect(base.x - PROP_SIZES[kind].x / 2).toBeGreaterThanOrEqual(room.left);
    expect(base.x + PROP_SIZES[kind].x / 2).toBeLessThanOrEqual(room.right);
    expect(base.z).toBeLessThanOrEqual(room.depth);
  }
}

describe("wallFurnishing (0051/D16)", () => {
  test("a wide wall gets two window strips with a picture between them", () => {
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), PLAIN_ROOM, null);
    expect(panesOf(wall)).toHaveLength(6);
    expect(wall.props.map(({ kind }) => kind)).toEqual(["hill"]);
  });

  test("a wall at 360 CSS px still gets one window strip, without a picture", () => {
    const wall = wallFurnishing(roomOf(NARROW_ROOM_WIDTH), PLAIN_ROOM, null);
    expect(panesOf(wall)).toHaveLength(3);
    expect(wall.props).toEqual([]);
  });

  test("the windows keep clear of the floor sign at the top left", () => {
    for (const width of [NARROW_ROOM_WIDTH, WIDE_ROOM_WIDTH]) {
      const room = roomOf(width);
      for (const { center, size } of panesOf(
        wallFurnishing(room, PLAIN_ROOM, null),
      )) {
        expect(center.x - size.x / 2).toBeGreaterThan(
          room.left + FLOOR_SIGN_SPACE,
        );
      }
    }
  });

  test("everything on the wall stays inside the room", () => {
    for (const width of [NARROW_ROOM_WIDTH, WIDE_ROOM_WIDTH]) {
      const room = roomOf(width);
      expectInside(room, wallFurnishing(room, TEAM_ROOM, null));
      expectInside(
        room,
        wallFurnishing(
          room,
          { hasPicture: false, hasShelf: false, hasNameBoard: false },
          null,
        ),
      );
    }
  });
});

describe("the second window strip (0064/D12)", () => {
  const STRIP_TONES: SceneTone[] = ["frame", "pane", "pane", "pane", "sill"];

  test("is null where the wall holds fewer than 2 strips", () => {
    const wall = wallFurnishing(roomOf(NARROW_ROOM_WIDTH), TEAM_ROOM, null);
    expect(wall.boardStrip).toBeNull();
  });

  test("holds the frame, panes, and sill of the second strip, as the wall holds them", () => {
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), PLAIN_ROOM, null);
    const strip = wall.boardStrip!;
    expect(strip.boxes.map(({ tone }) => tone)).toEqual(STRIP_TONES);
    for (const part of strip.boxes) expect(wall.boxes).toContain(part);
    const [firstPane] = panesOf(wall);
    expect(strip.boxes).not.toContain(firstPane);
  });

  test("gives the wall board a place centred on the strip, its top at the strip top, hung on the wall", () => {
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), PLAIN_ROOM, null);
    const { boxes, board } = wall.boardStrip!;
    const frame = boxes.find(({ tone }) => tone === "frame")!;
    expect(board.center.x).toBe(frame.center.x);
    expect(board.center.y + board.size.y / 2).toBe(
      frame.center.y + frame.size.y / 2,
    );
    expect(board.center.z - board.size.z / 2).toBe(0);
    expect(board.size).toEqual({ x: 52, y: 30, z: 4 });
  });

  test("gives a name board the size of the strip with its sill (0114/FR-005)", () => {
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), TEAM_ROOM, null);
    const { boxes, board } = wall.boardStrip!;
    const frame = boxes.find(({ tone }) => tone === "frame")!;
    expect(board.center.x).toBe(frame.center.x);
    const sill = boxes.find(({ tone }) => tone === "sill")!;
    const stripTop = frame.center.y + frame.size.y / 2;
    const stripBottom = sill.center.y - sill.size.y / 2;
    expect(board.center.y + board.size.y / 2).toBeCloseTo(stripTop);
    expect(board.center.y - board.size.y / 2).toBeCloseTo(stripBottom);
    expect(board.size.x).toBe(frame.size.x);
  });
});

describe("the only window strip (0114/FR-005)", () => {
  const ONE_STRIP_WIDTH = 460;

  test("a name board may take its place while it has the full width", () => {
    const wall = wallFurnishing(roomOf(ONE_STRIP_WIDTH), TEAM_ROOM, null);
    expect(wall.boardStrip!.boxes.map(({ tone }) => tone)).toContain("frame");
    expect(wall.boardStrip!.board.size.x).toBe(STRIP_WIDTH);
  });

  test("no plain board takes the place of the only one", () => {
    const plain = wallFurnishing(roomOf(ONE_STRIP_WIDTH), PLAIN_ROOM, null);
    expect(plain.boardStrip).toBeNull();
  });
});

describe("the cork board (0115/FR-002)", () => {
  const LEAST_WIDTH = 240;

  test("only a team room has one", () => {
    const room = roomOf(WIDE_ROOM_WIDTH);
    expect(wallFurnishing(room, TEAM_ROOM, null).cork).not.toBeNull();
    expect(wallFurnishing(room, PLAIN_ROOM, null).cork).toBeNull();
  });

  test("it hangs at the right end, clear of every other piece at its height, at every width", () => {
    for (let width = LEAST_WIDTH; width <= VERY_WIDE_ROOM_WIDTH; width += 1) {
      const room = { ...roomOf(width), wallTop: 156 };
      const { boxes, cork, boardStrip } = wallFurnishing(room, TEAM_ROOM, null);
      if (cork === null) continue;
      const left = cork.center.x - cork.size.x / 2;
      const bottom = cork.center.y - cork.size.y / 2;
      expect(room.right - (cork.center.x + cork.size.x / 2)).toBeLessThan(25);
      const others = [...boxes, ...(boardStrip ? [boardStrip.board] : [])];
      for (const { center, size } of others) {
        const isFrame = Math.abs(center.x - cork.center.x) < 1e-6;
        if (isFrame || center.y + size.y / 2 <= bottom) continue;
        expect(center.x + size.x / 2).toBeLessThan(left);
      }
    }
  });

  test("a name board keeps its full width beside it, and a wall too short for both has the cork board alone", () => {
    const both = wallFurnishing(roomOf(470), TEAM_ROOM, null);
    expect(both.boardStrip!.board.size.x).toBe(STRIP_WIDTH);
    expect(both.cork).not.toBeNull();
    const alone = wallFurnishing(roomOf(440), TEAM_ROOM, null);
    expect(alone.boardStrip).toBeNull();
    expect(alone.cork!.size.x).toBeGreaterThan(both.cork!.size.x);
  });

  test.each([
    // The free wall and the boards on it, in CSS px as the wall shows them.
    { freeWall: 89, corkWidth: null, hasNameBoard: false },
    { freeWall: 91, corkWidth: 91, hasNameBoard: false },
    { freeWall: 244, corkWidth: 187.5, hasNameBoard: false },
    { freeWall: 245, corkWidth: 114.5, hasNameBoard: true },
    { freeWall: 400, corkWidth: 187.5, hasNameBoard: true },
  ])(
    "a free wall of $freeWall CSS px has the boards of FR-002",
    ({ freeWall, corkWidth, hasNameBoard }) => {
      const cornerGaps = FLOOR_SIGN_SPACE + 20;
      const room = roomOf(freeWall / BACK_WALL_SHRINK + cornerGaps);
      const { boxes, cork, boardStrip } = wallFurnishing(room, TEAM_ROOM, null);
      const corkFrame = boxes.find(
        ({ center, tone }) => tone === "frame" && center.x === cork?.center.x,
      );
      if (corkWidth === null) expect(corkFrame).toBeUndefined();
      else {
        expect(corkFrame!.size.x * BACK_WALL_SHRINK).toBeCloseTo(corkWidth);
      }
      expect(boardStrip !== null).toBe(hasNameBoard);
    },
  );

  test("a very wide wall keeps two window strips with the picture between them", () => {
    const wall = wallFurnishing(roomOf(VERY_WIDE_ROOM_WIDTH), TEAM_ROOM, null);
    expect(panesOf(wall)).toHaveLength(6);
    expect(wall.props.map(({ kind }) => kind)).toEqual(["hill"]);
  });

  test("a wall too short for it has none, and keeps its window", () => {
    const wall = wallFurnishing(roomOf(LEAST_WIDTH), TEAM_ROOM, null);
    expect(wall.cork).toBeNull();
  });
});

describe("floorFurnishing (0051/D16)", () => {
  test("a plant stands at the front only where the member desks leave room", () => {
    const room = roomOf(WIDE_ROOM_WIDTH);
    expect(floorFurnishing(room, membersAcross(room, 120)).props).toHaveLength(
      2,
    );
    expect(floorFurnishing(room, membersAcross(room, 10)).props).toHaveLength(
      1,
    );
  });

  test("the rug lies under the member desks, and nothing leaves the room", () => {
    const room = roomOf(NARROW_ROOM_WIDTH);
    const ground = floorFurnishing(room, membersAcross(room, 0));
    expect(ground.boxes.filter(({ tone }) => tone === "rug")).toHaveLength(1);
    expectInside(room, ground);
    expect(
      floorFurnishing(room, null).boxes.some(({ tone }) => tone === "rug"),
    ).toBe(false);
  });
});
