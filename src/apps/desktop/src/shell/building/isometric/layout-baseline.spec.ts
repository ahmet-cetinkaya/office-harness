// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

import { baselineGrid } from "./layout-baseline";

/*
 * PB-2 of 0064: the props change nothing of the layout. The json file holds
 * the geometry of 0051 with the frames and the raised back walls of 0114, over
 * a grid of offices and sizes.
 */
const BASELINE_FILE = join(import.meta.dir, "layout-baseline.json");

describe("the layout without props (0064/PB-2)", () => {
  test("the floors, the desks, the rows, and the heights equal the stored ones, over a grid of offices and sizes", () => {
    const before = JSON.parse(readFileSync(BASELINE_FILE, "utf8"));
    expect(Object.keys(before).length).toBeGreaterThan(0);
    expect(baselineGrid()).toEqual(before);
  });
});
