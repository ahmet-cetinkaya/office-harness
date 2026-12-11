// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { VIEW_ICON_PATHS } from "./view-icons";

const GRID_SIZE = 20;
const CENTER = GRID_SIZE / 2;
const GEAR_TEETH = 8;

interface Point {
  x: number;
  y: number;
}

/** Splits a path into the parts that each start with a move. */
function subpathsOf(path: string): string[] {
  return path.split(/(?=M)/);
}

/** The absolute points of a part drawn with moves and lines only. */
function polygonPointsOf(subpath: string): Point[] {
  return [...subpath.matchAll(/[ML]\s*(-?[\d.]+)[\s,]+(-?[\d.]+)/g)].map(
    ([, x, y]) => ({ x: Number(x), y: Number(y) }),
  );
}

function distanceFromCenter({ x, y }: Point): number {
  return Math.hypot(x - CENTER, y - CENTER);
}

/** Counts the runs of outer points around the closed outline. */
function countTeeth(points: Point[]): number {
  const radii = points.map(distanceFromCenter);
  const middle = (Math.max(...radii) + Math.min(...radii)) / 2;
  const isOuter = radii.map((radius) => radius > middle);
  return isOuter.filter((outer, index) => outer && !isOuter.at(index - 1))
    .length;
}

describe("the Settings row icon (0049/SC-012)", () => {
  const [outline, hole, ...others] = subpathsOf(VIEW_ICON_PATHS.settings);

  test("is one closed outline and one hole, with no ray stroke", () => {
    expect(others).toEqual([]);
    expect(outline).toMatch(/^M[\d.\sL]+z$/);
    expect(hole).toMatch(/^M[\d.\s]+a[\d.\s-]+z$/);
  });

  test(`the outline has ${GEAR_TEETH} teeth`, () => {
    expect(countTeeth(polygonPointsOf(outline!))).toBe(GEAR_TEETH);
  });

  test("the hole is a circle at the center, inside the outline", () => {
    const [, x, y, radius] = hole!.match(/^M([\d.]+)\s([\d.]+)a([\d.]+)/) ?? [];
    const top = { x: Number(x), y: Number(y) };
    const innerRadius = Math.min(
      ...polygonPointsOf(outline!).map(distanceFromCenter),
    );
    expect(top.x).toBe(CENTER);
    expect(CENTER - top.y).toBe(Number(radius));
    expect(Number(radius)).toBeLessThan(innerRadius);
  });

  test(`every point lies inside the ${GRID_SIZE} by ${GRID_SIZE} grid`, () => {
    for (const { x, y } of polygonPointsOf(outline!)) {
      expect(x).toBeGreaterThanOrEqual(0);
      expect(x).toBeLessThanOrEqual(GRID_SIZE);
      expect(y).toBeGreaterThanOrEqual(0);
      expect(y).toBeLessThanOrEqual(GRID_SIZE);
    }
  });
});
