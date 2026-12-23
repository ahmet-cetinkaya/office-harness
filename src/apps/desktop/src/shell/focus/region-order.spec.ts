// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { REGIONS, regionAfter, type Region } from "./region-order";

const always = () => true;

describe("F6 and Shift+F6 cycle the regions", () => {
  test("the order is navigation, middle, card, agent, status", () => {
    expect(REGIONS).toEqual([
      "navigation",
      "middle",
      "card",
      "agent",
      "status",
    ]);
  });

  test("F6 visits every region once and returns to the start", () => {
    const visited: Region[] = [];
    let current: Region | null = "navigation";
    for (let press = 0; press < REGIONS.length; press += 1) {
      current = regionAfter(current, 1, always);
      visited.push(current as Region);
    }
    expect(visited).toEqual([
      "middle",
      "card",
      "agent",
      "status",
      "navigation",
    ]);
  });

  test("Shift+F6 visits the same regions backward", () => {
    const visited: Region[] = [];
    let current: Region | null = "navigation";
    for (let press = 0; press < REGIONS.length; press += 1) {
      current = regionAfter(current, -1, always);
      visited.push(current as Region);
    }
    expect(visited).toEqual([
      "status",
      "agent",
      "card",
      "middle",
      "navigation",
    ]);
  });

  test("outside every region, F6 starts at the first and Shift+F6 at the last", () => {
    expect(regionAfter(null, 1, always)).toBe("navigation");
    expect(regionAfter(null, -1, always)).toBe("status");
  });

  test("a region that cannot take focus is skipped", () => {
    // The card page and the agent region never show together (0104).
    const withoutAgent = (region: Region) =>
      region !== "agent" && region !== "card";
    expect(regionAfter("middle", 1, withoutAgent)).toBe("status");
    expect(regionAfter("status", -1, withoutAgent)).toBe("middle");
  });

  test("with no region available there is no target", () => {
    expect(regionAfter("middle", 1, () => false)).toBeNull();
  });

  test("the current region is the target only when it is the one left", () => {
    expect(regionAfter("middle", 1, (region) => region === "middle")).toBe(
      "middle",
    );
  });
});
