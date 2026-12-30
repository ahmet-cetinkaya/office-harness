// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { placeNames, TakenBoxes, type Box, type NameWish } from "./graph-names";

const SIZE = { width: 400, height: 300 };
const wish = (fields: Partial<NameWish>): NameWish => ({
  point: 1,
  x: 200,
  y: 150,
  radius: 10,
  width: 80,
  rank: 0,
  isNeeded: false,
  ...fields,
});
const LEFT_SIDE = 1;
const BELOW = 2;

describe("placeNames", () => {
  test("puts a name at the right of its dot", () => {
    const [name] = placeNames([wish({})], new TakenBoxes(), SIZE, new Map());
    expect(name).toEqual({ point: 1, left: 210, top: 142, side: 0 });
  });

  test("goes to another side when the first one is taken", () => {
    const taken = new TakenBoxes();
    taken.take([205, 100, 400, 200]);
    const [name] = placeNames([wish({})], taken, SIZE, new Map());
    expect(name!.side).toBe(LEFT_SIDE);
  });

  test("keeps the side that the name had", () => {
    const before = new Map([[1, LEFT_SIDE]]);
    const [name] = placeNames([wish({})], new TakenBoxes(), SIZE, before);
    expect(name!.side).toBe(LEFT_SIDE);
  });

  test("leaves out a name without room, but not a needed one", () => {
    const taken = new TakenBoxes();
    taken.take([0, 0, 400, 300]);
    const wishes = [wish({}), wish({ point: 2, isNeeded: true })];
    const names = placeNames(wishes, taken, SIZE, new Map());
    expect(names.map(({ point }) => point)).toEqual([2]);
  });

  test("a needed name covers a plate only when each side has one", () => {
    const taken = new TakenBoxes();
    taken.take([0, 0, 400, 300]);
    const right: Box = [205, 134, 300, 154];
    const left: Box = [100, 134, 195, 154];
    const placed = placeNames(
      [wish({ isNeeded: true })],
      taken,
      SIZE,
      new Map(),
      [right, left],
    );
    expect(placed[0]!.side).toBe(BELOW);
  });

  test("gives the place to the name with the higher rank", () => {
    const wishes = [wish({ point: 1, width: 380 }), wish({ point: 2, x: 12 })];
    wishes[1]!.rank = 5;
    const [first] = placeNames(wishes, new TakenBoxes(), SIZE, new Map());
    expect(first!.point).toBe(2);
  });
});
