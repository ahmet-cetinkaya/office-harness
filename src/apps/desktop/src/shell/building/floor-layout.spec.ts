// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  columnsFor,
  floorLayout,
  isFloorPinned,
  LEAD_OFFICE_FIXED_PART,
  memberRows,
} from "./floor-layout";
import type { Desk } from "./building";
import { CEO_PIN_MIN_HEIGHT } from "../layout-mode";

const TALL = 900;

describe("floorLayout", () => {
  test("the fixed part of a lead office beside the rows is 231 px", () => {
    expect(LEAD_OFFICE_FIXED_PART).toBe(231);
  });

  test("at 360 px the lead office stands above and two desks fit per row", () => {
    const layout = floorLayout({ regionWidth: 360, floorAreaHeight: TALL });
    expect(layout.isLeadBeside).toBe(false);
    expect(layout.officeColumns).toBe(2);
    expect(layout.openColumns).toBe(2);
  });

  test("at 371 px one member column still does not fit beside the lead office", () => {
    const layout = floorLayout({ regionWidth: 371, floorAreaHeight: TALL });
    expect(layout.isLeadBeside).toBe(false);
  });

  test("at 372 px the lead office stands beside one member column", () => {
    const layout = floorLayout({ regionWidth: 372, floorAreaHeight: TALL });
    expect(layout.isLeadBeside).toBe(true);
    expect(layout.officeColumns).toBe(1);
  });

  test("at 548 px the lead office stands beside two member columns", () => {
    const layout = floorLayout({ regionWidth: 548, floorAreaHeight: TALL });
    expect(layout.isLeadBeside).toBe(true);
    expect(layout.officeColumns).toBe(2);
  });

  test("at 689 px the lead office stands beside three member columns", () => {
    const layout = floorLayout({ regionWidth: 689, floorAreaHeight: TALL });
    expect(layout.isLeadBeside).toBe(true);
    expect(layout.officeColumns).toBe(3);
  });

  test("a floor without a lead office has more desks per row than one with it", () => {
    const layout = floorLayout({ regionWidth: 689, floorAreaHeight: TALL });
    expect(layout.openColumns).toBe(4);
  });

  test("a region narrower than the insets still gives one column", () => {
    const layout = floorLayout({ regionWidth: 0, floorAreaHeight: TALL });
    expect(layout.openColumns).toBe(1);
    expect(layout.officeColumns).toBe(1);
  });

  test("the CEO floor is pinned at a floor area of 604 px and not at 603 px", () => {
    expect(CEO_PIN_MIN_HEIGHT).toBe(604);
    expect(
      floorLayout({ regionWidth: 689, floorAreaHeight: 604 }).isCeoPinned,
    ).toBe(true);
    expect(
      floorLayout({ regionWidth: 689, floorAreaHeight: 603 }).isCeoPinned,
    ).toBe(false);
  });
});

describe("columnsFor", () => {
  const layout = floorLayout({ regionWidth: 689, floorAreaHeight: TALL });

  test("a floor with a lead office has the columns beside it", () => {
    expect(columnsFor(layout, "team")).toBe(3);
  });

  test("the compact CEO floor has at most 3 columns, fewer in a narrow region", () => {
    const wide = floorLayout({ regionWidth: 1200, floorAreaHeight: TALL });
    const narrow = floorLayout({ regionWidth: 300, floorAreaHeight: TALL });
    expect(columnsFor(wide, "ceo")).toBe(3);
    expect(columnsFor(narrow, "ceo")).toBe(1);
  });

  test("the No team floor has the open columns", () => {
    expect(columnsFor(layout, "no-team")).toBe(4);
  });
});

describe("memberRows", () => {
  test("cuts the desks into rows of the column count, in order", () => {
    expect(memberRows(["a", "b", "c", "d", "e"], 2)).toEqual([
      ["a", "b"],
      ["c", "d"],
      ["e"],
    ]);
  });

  test("gives no row for no desk", () => {
    expect(memberRows([], 3)).toEqual([]);
  });
});

describe("isFloorPinned", () => {
  const tall = floorLayout({ regionWidth: 689, floorAreaHeight: TALL });
  const short = floorLayout({ regionWidth: 689, floorAreaHeight: 603 });
  const desk = (tag: Desk["tag"]) => ({ tag }) as Desk;

  test("a CEO floor with no temps is pinned in a tall floor area only", () => {
    const floor = { kind: "ceo" as const, others: [] };
    expect(isFloorPinned(tall, floor)).toBe(true);
    expect(isFloorPinned(short, floor)).toBe(false);
  });

  test("a CEO floor with a temp scrolls with the other floors at any height", () => {
    const floor = { kind: "ceo" as const, others: [desk("temp")] };
    expect(isFloorPinned(tall, floor)).toBe(false);
    expect(isFloorPinned(short, floor)).toBe(false);
  });

  test("a team floor is never pinned", () => {
    expect(isFloorPinned(tall, { kind: "team", others: [] })).toBe(false);
  });
});
