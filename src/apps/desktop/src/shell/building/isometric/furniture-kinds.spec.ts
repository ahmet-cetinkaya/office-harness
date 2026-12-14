// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  DESK_FOOTPRINTS,
  DESK_KINDS,
  MIN_HUNG_DEPTH,
  PLACEABLE_ROOM_KINDS,
  ROOM_FOOTPRINTS,
  ROOM_KINDS,
} from "./furniture-kinds";

describe("furniture kinds (0064/D4)", () => {
  test("hold the two closed lists of the spec", () => {
    expect([...ROOM_KINDS]).toEqual([
      "cabinet",
      "seating",
      "water-point",
      "wall-board",
      "floor-lamp",
    ]);
    expect([...DESK_KINDS]).toEqual([
      "cup",
      "desk-lamp",
      "paper-stack",
      "small-plant",
      "book",
    ]);
  });

  test("give every kind a footprint with the confirmed caps", () => {
    expect(ROOM_FOOTPRINTS.cabinet).toMatchObject({
      width: 56,
      depth: 24,
      height: 40,
    });
    expect(ROOM_FOOTPRINTS["floor-lamp"]).toMatchObject({
      width: 14,
      depth: 14,
      height: 56,
    });
    expect(DESK_FOOTPRINTS["desk-lamp"]).toMatchObject({
      width: 14,
      depth: 14,
      height: 14,
    });
    expect(Object.keys(ROOM_FOOTPRINTS).sort()).toEqual([...ROOM_KINDS].sort());
    expect(Object.keys(DESK_FOOTPRINTS).sort()).toEqual([...DESK_KINDS].sort());
  });

  test("keeps the wall board in the list, hung, thick enough, and without a slot", () => {
    const board = ROOM_FOOTPRINTS["wall-board"];
    expect(board).toMatchObject({
      width: 52,
      depth: 4,
      height: 30,
      mounting: "hung",
    });
    expect(board.depth).toBeGreaterThanOrEqual(MIN_HUNG_DEPTH);
    expect(board.hasSlot).toBe(false);
    expect(PLACEABLE_ROOM_KINDS).not.toContain("wall-board");
    expect(PLACEABLE_ROOM_KINDS).toHaveLength(ROOM_KINDS.length - 1);
  });

  test("every footprint side is positive", () => {
    for (const footprint of [
      ...Object.values(ROOM_FOOTPRINTS),
      ...Object.values(DESK_FOOTPRINTS),
    ]) {
      expect(
        Math.min(footprint.width, footprint.depth, footprint.height),
      ).toBeGreaterThan(0);
    }
  });
});
