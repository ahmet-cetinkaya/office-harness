// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { isPointInRect } from "./pointer-anchor";

const BOX = { left: 10, top: 20, right: 110, bottom: 60 };

describe("isPointInRect", () => {
  test("is true inside the box and on its edges", () => {
    expect(isPointInRect({ x: 50, y: 40 }, BOX)).toBe(true);
    expect(isPointInRect({ x: 10, y: 20 }, BOX)).toBe(true);
    expect(isPointInRect({ x: 110, y: 60 }, BOX)).toBe(true);
  });

  test("is false outside the box on any side", () => {
    expect(isPointInRect({ x: 9, y: 40 }, BOX)).toBe(false);
    expect(isPointInRect({ x: 111, y: 40 }, BOX)).toBe(false);
    expect(isPointInRect({ x: 50, y: 19 }, BOX)).toBe(false);
    expect(isPointInRect({ x: 50, y: 61 }, BOX)).toBe(false);
  });
});
