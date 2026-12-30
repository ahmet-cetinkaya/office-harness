// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Point } from "../models/hub-places";

/** Positive while the way over the three points turns left. */
const turnOf = (first: Point, second: Point, third: Point) =>
  (second.x - first.x) * (third.y - first.y) -
  (second.y - first.y) * (third.x - first.x);

function halfOutline(points: readonly Point[]): Point[] {
  const half: Point[] = [];
  for (const point of points) {
    while (half.length > 1 && turnOf(half.at(-2)!, half.at(-1)!, point) <= 0)
      half.pop();
    half.push(point);
  }
  return half.slice(0, -1);
}

/** The corners of the smallest shape without dents that holds the points. */
export function cornersOf(points: readonly Point[]): Point[] {
  if (points.length < 2) return [...points];
  const sorted = [...points].sort(
    (first, second) => first.x - second.x || first.y - second.y,
  );
  return [...halfOutline(sorted), ...halfOutline(sorted.reverse())];
}

/** The same shape with soft corners. */
export function outlineOf(points: readonly Point[]): Path2D {
  const corners = cornersOf(points);
  const path = new Path2D();
  const middleAfter = (index: number): [number, number] => {
    const from = corners[index % corners.length]!;
    const to = corners[(index + 1) % corners.length]!;
    return [(from.x + to.x) / 2, (from.y + to.y) / 2];
  };
  if (corners.length === 0) return path;
  path.moveTo(...middleAfter(0));
  for (let index = 1; index <= corners.length; index += 1) {
    const { x, y } = corners[index % corners.length]!;
    path.quadraticCurveTo(x, y, ...middleAfter(index));
  }
  path.closePath();
  return path;
}
