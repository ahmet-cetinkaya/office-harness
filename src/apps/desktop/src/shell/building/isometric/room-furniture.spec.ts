// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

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
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), TEAM_ROOM, null);
    expect(panesOf(wall)).toHaveLength(6);
    expect(wall.props.map(({ kind }) => kind)).toEqual(["hill"]);
  });

  test("a wall at 360 CSS px still gets one window strip, without a picture", () => {
    const wall = wallFurnishing(roomOf(NARROW_ROOM_WIDTH), TEAM_ROOM, null);
    expect(panesOf(wall)).toHaveLength(3);
    expect(wall.props).toEqual([]);
  });

  test("the windows keep clear of the floor sign at the top left", () => {
    for (const width of [NARROW_ROOM_WIDTH, WIDE_ROOM_WIDTH]) {
      const room = roomOf(width);
      for (const { center, size } of panesOf(
        wallFurnishing(room, TEAM_ROOM, null),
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
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), TEAM_ROOM, null);
    const strip = wall.boardStrip!;
    expect(strip.boxes.map(({ tone }) => tone)).toEqual(STRIP_TONES);
    for (const part of strip.boxes) expect(wall.boxes).toContain(part);
    const [firstPane] = panesOf(wall);
    expect(strip.boxes).not.toContain(firstPane);
  });

  test("gives the wall board a place centred on the strip, its top at the strip top, hung on the wall", () => {
    const plainRoom = { ...TEAM_ROOM, hasNameBoard: false };
    const wall = wallFurnishing(roomOf(WIDE_ROOM_WIDTH), plainRoom, null);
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
  const PARTIAL_STRIP_WIDTH = 330;

  test("a name board may take its place while it has the full width", () => {
    const wall = wallFurnishing(roomOf(ONE_STRIP_WIDTH), TEAM_ROOM, null);
    expect(wall.boardStrip!.boxes.map(({ tone }) => tone)).toContain("frame");
    expect(wall.boardStrip!.board.size.x).toBe(STRIP_WIDTH);
  });

  test("no board takes the place of a narrower one, and no plain board of the only one", () => {
    const partial = wallFurnishing(
      roomOf(PARTIAL_STRIP_WIDTH),
      TEAM_ROOM,
      null,
    );
    expect(panesOf(partial).length).toBeGreaterThan(0);
    expect(partial.boardStrip).toBeNull();
    const plainRoom = { ...TEAM_ROOM, hasNameBoard: false };
    const plain = wallFurnishing(roomOf(ONE_STRIP_WIDTH), plainRoom, null);
    expect(plain.boardStrip).toBeNull();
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
