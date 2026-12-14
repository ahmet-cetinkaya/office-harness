// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { ScreenBox } from "./isometric-layout";
import {
  hiddenShare,
  isPropVisible,
  screenBoxesOverlap,
  worldBoxesOverlap,
  type WorldBox,
} from "./prop-obstacles";

const UNIT: WorldBox = {
  center: { x: 0, y: 0, z: 0 },
  size: { x: 10, y: 10, z: 10 },
};
const SQUARE: ScreenBox = { left: 0, top: 0, width: 10, height: 10 };

function worldBoxAt(x: number, y = 0, z = 0): WorldBox {
  return { ...UNIT, center: { x, y, z } };
}

function screenBoxAt(left: number, top: number, side = 10): ScreenBox {
  return { left, top, width: side, height: side };
}

describe("worldBoxesOverlap (0064/D3)", () => {
  test("boxes that share space overlap", () => {
    expect(worldBoxesOverlap(UNIT, worldBoxAt(9))).toBe(true);
    expect(worldBoxesOverlap(UNIT, worldBoxAt(0, 9, 9))).toBe(true);
  });

  test("boxes that only touch do not overlap", () => {
    expect(worldBoxesOverlap(UNIT, worldBoxAt(10))).toBe(false);
    expect(worldBoxesOverlap(UNIT, worldBoxAt(0, 10))).toBe(false);
    expect(worldBoxesOverlap(UNIT, worldBoxAt(0, 0, 10))).toBe(false);
  });

  test("boxes apart on one axis do not overlap, whatever the other axes say", () => {
    expect(worldBoxesOverlap(UNIT, worldBoxAt(0, 0, 11))).toBe(false);
    expect(worldBoxesOverlap(UNIT, worldBoxAt(11, 0, 0))).toBe(false);
  });

  test("a small box inside a large one overlaps it", () => {
    const small: WorldBox = { ...UNIT, size: { x: 1, y: 1, z: 1 } };
    expect(worldBoxesOverlap(UNIT, small)).toBe(true);
    expect(worldBoxesOverlap(small, UNIT)).toBe(true);
  });
});

describe("screenBoxesOverlap (0064/D3)", () => {
  test("rectangles that share area overlap", () => {
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(9, 9))).toBe(true);
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(2, 2, 2))).toBe(true);
  });

  test("rectangles that only touch do not overlap", () => {
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(10, 0))).toBe(false);
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(0, 10))).toBe(false);
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(10, 10))).toBe(false);
  });

  test("rectangles apart on one axis do not overlap", () => {
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(0, 20))).toBe(false);
    expect(screenBoxesOverlap(SQUARE, screenBoxAt(-20, 0))).toBe(false);
  });
});

describe("the visible flag (0064/D3)", () => {
  test("nothing over a prop hides none of it", () => {
    expect(hiddenShare(SQUARE, [])).toBe(0);
    expect(hiddenShare(SQUARE, [screenBoxAt(20, 20)])).toBe(0);
    expect(isPropVisible(SQUARE, [])).toBe(true);
  });

  test("a cover over the whole prop hides all of it", () => {
    expect(hiddenShare(SQUARE, [screenBoxAt(-5, -5, 30)])).toBe(1);
    expect(isPropVisible(SQUARE, [screenBoxAt(-5, -5, 30)])).toBe(false);
  });

  test("covers that overlap each other count their shared area once", () => {
    const left: ScreenBox = { left: 0, top: 0, width: 6, height: 10 };
    const right: ScreenBox = { left: 4, top: 0, width: 6, height: 10 };
    expect(hiddenShare(SQUARE, [left, right])).toBe(1);
    expect(hiddenShare(SQUARE, [left, left])).toBeCloseTo(0.6);
  });

  test("a prop under exactly half of its box is still visible, and under more it is not", () => {
    const half: ScreenBox = { left: 0, top: 0, width: 5, height: 10 };
    const more: ScreenBox = { left: 0, top: 0, width: 5.5, height: 10 };
    expect(isPropVisible(SQUARE, [half])).toBe(true);
    expect(isPropVisible(SQUARE, [more])).toBe(false);
  });

  test("two covers that each hide a part, together hide more than half", () => {
    const top: ScreenBox = { left: 0, top: 0, width: 10, height: 3 };
    const side: ScreenBox = { left: 0, top: 3, width: 4, height: 7 };
    expect(hiddenShare(SQUARE, [top, side])).toBeCloseTo(0.58);
    expect(isPropVisible(SQUARE, [top, side])).toBe(false);
    expect(isPropVisible(SQUARE, [top])).toBe(true);
  });

  test("a prop without area has nothing to hide", () => {
    const line: ScreenBox = { left: 0, top: 0, width: 10, height: 0 };
    expect(hiddenShare(line, [SQUARE])).toBe(0);
  });
});
