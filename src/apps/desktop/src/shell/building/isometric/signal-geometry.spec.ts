// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  isLineInView,
  lengthOf,
  viewLineOf,
  type DeskPlace,
  type SignalView,
} from "./signal-geometry";

const VIEW: SignalView = {
  top: 1_000,
  width: 800,
  height: 600,
  pinnedHeight: 0,
};
const PINNED_VIEW: SignalView = { ...VIEW, pinnedHeight: 200 };

function place(x: number, y: number, isPinned = false): DeskPlace {
  return { point: { x, y }, isPinned, floorTop: 0 };
}

describe("signal geometry", () => {
  test("a scrolling desk moves with the view, a pinned one stays", () => {
    const line = viewLineOf(place(100, 80, true), place(300, 1_400), VIEW);
    expect(line.from).toEqual({ x: 100, y: 80 });
    expect(line.to).toEqual({ x: 300, y: 400 });
    expect(lengthOf(line)).toBeCloseTo(Math.hypot(200, 320), 6);
  });

  test("a line wholly in view, partly in view, or wholly outside", () => {
    const inside = viewLineOf(place(100, 1_100), place(500, 1_300), VIEW);
    const partly = viewLineOf(place(100, 1_100), place(500, 2_000), VIEW);
    const below = viewLineOf(place(100, 1_700), place(500, 2_000), VIEW);
    const above = viewLineOf(place(100, 200), place(500, 900), VIEW);
    expect(isLineInView(inside, VIEW)).toBe(true);
    expect(isLineInView(partly, VIEW)).toBe(true);
    expect(isLineInView(below, VIEW)).toBe(false);
    expect(isLineInView(above, VIEW)).toBe(false);
  });

  test("a line between scrolling floors is cut below the pinned band", () => {
    const underBand = viewLineOf(
      place(100, 1_050),
      place(500, 1_150),
      PINNED_VIEW,
    );
    expect(underBand.clipTop).toBe(200);
    expect(isLineInView(underBand, PINNED_VIEW)).toBe(false);
  });

  test("a line from the pinned floor crosses the band", () => {
    const line = viewLineOf(
      place(100, 80, true),
      place(500, 1_500),
      PINNED_VIEW,
    );
    expect(line.clipTop).toBe(0);
    expect(isLineInView(line, PINNED_VIEW)).toBe(true);
  });

  test("a vertical line outside the sides is out of view", () => {
    const left = viewLineOf(place(-10, 1_100), place(-10, 1_400), VIEW);
    expect(isLineInView(left, VIEW)).toBe(false);
  });
});
