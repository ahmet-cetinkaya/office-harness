// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { boundsOf, fitTo, inGraph, onScreen, zoomAt } from "./graph-camera";

const SIZE = { width: 800, height: 600 };

test("the fitted camera shows all places in the middle", () => {
  const bounds = boundsOf(Float32Array.from([-500, -100, 700, 300]))!;
  const camera = fitTo(bounds, SIZE);
  const first = onScreen(camera, { x: -500, y: -100 });
  const last = onScreen(camera, { x: 700, y: 300 });
  expect(first.x).toBeGreaterThan(0);
  expect(last.x).toBeLessThan(SIZE.width);
  expect(first.x + last.x).toBeCloseTo(SIZE.width);
  expect(first.y + last.y).toBeCloseTo(SIZE.height);
});

test("a zoom keeps the place under the pointer", () => {
  const camera = { scale: 1, left: 20, top: 30 };
  const spot = { x: 200, y: 150 };
  const zoomed = zoomAt(camera, spot, 2, 1);
  expect(zoomed.scale).toBe(2);
  expect(inGraph(zoomed, spot)).toEqual(inGraph(camera, spot));
});

test("a zoom stops at its limits", () => {
  const camera = { scale: 1, left: 0, top: 0 };
  const spot = { x: 0, y: 0 };
  expect(zoomAt(camera, spot, 100, 1).scale).toBe(5);
  expect(zoomAt(camera, spot, 0.01, 1).scale).toBe(0.6);
});

test("nothing has no bounds", () => {
  expect(boundsOf(new Float32Array())).toBeNull();
});
