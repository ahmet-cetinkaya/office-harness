// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { baselineGrid } from "./layout-baseline";

/*
 * PB-2 of 0064: the props change nothing of the layout that the 0051 drew. The
 * json file holds the geometry as the layout gave it at 75f9274, before the
 * reserved places, over a grid of offices and sizes.
 */
const BASELINE_FILE = join(import.meta.dir, "layout-baseline.json");

describe("the layout without props (0064/PB-2)", () => {
  test("the floors, the desks, the rows, and the heights equal those before the reserved places, over a grid of offices and sizes", () => {
    const before = JSON.parse(readFileSync(BASELINE_FILE, "utf8"));
    expect(Object.keys(before).length).toBeGreaterThan(0);
    expect(baselineGrid()).toEqual(before);
  });
});
