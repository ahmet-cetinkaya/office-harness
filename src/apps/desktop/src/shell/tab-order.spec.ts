// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  isChangingSlot,
  moveToSlot,
  normalizeOrder,
  placeInOrder,
  slotAtPointer,
  tabMoveStep,
} from "./tab-order";

const MOST_TABS = 10;

function tabsOf(count: number): string[] {
  return Array.from({ length: count }, (_, index) => `tab-${index}`);
}

describe("moveToSlot (0082/SC-006)", () => {
  test("every tab lands in every slot, the others keep their order", () => {
    for (let count = 1; count <= MOST_TABS; count += 1) {
      const tabs = tabsOf(count);
      for (let from = 0; from < count; from += 1) {
        for (let slot = 0; slot <= count; slot += 1) {
          const moved = moveToSlot(tabs, from, slot);
          const landed = slot > from ? slot - 1 : slot;
          expect(moved).toHaveLength(count);
          expect(moved[landed]).toBe(tabs[from]);
          expect(moved.filter((tab) => tab !== tabs[from])).toEqual(
            tabs.filter((tab) => tab !== tabs[from]),
          );
        }
      }
    }
  });

  test("the slots on either side of a tab change nothing", () => {
    expect(isChangingSlot(2, 2)).toBe(false);
    expect(isChangingSlot(2, 3)).toBe(false);
    expect(isChangingSlot(2, 1)).toBe(true);
    expect(isChangingSlot(2, 4)).toBe(true);
    expect(moveToSlot(["a", "b", "c"], 1, 2)).toEqual(["a", "b", "c"]);
  });
});

describe("slotAtPointer", () => {
  test("the slot is the number of tab centers left of the pointer", () => {
    const centers = [10, 30, 50];
    expect(slotAtPointer(centers, 0)).toBe(0);
    expect(slotAtPointer(centers, 20)).toBe(1);
    expect(slotAtPointer(centers, 45)).toBe(2);
    expect(slotAtPointer(centers, 99)).toBe(3);
  });
});

describe("tabMoveStep (0082/FR-006)", () => {
  const keys = (key: string, modifiers: Partial<KeyboardEvent> = {}) => ({
    key,
    shiftKey: true,
    ctrlKey: true,
    metaKey: false,
    altKey: false,
    ...modifiers,
  });

  test("Ctrl+Shift or Cmd+Shift with Left or Right moves one step", () => {
    expect(tabMoveStep(keys("ArrowLeft"))).toBe(-1);
    expect(tabMoveStep(keys("ArrowRight"))).toBe(1);
    expect(
      tabMoveStep(keys("ArrowRight", { ctrlKey: false, metaKey: true })),
    ).toBe(1);
  });

  test("other keys and modifiers move nothing", () => {
    expect(tabMoveStep(keys("ArrowRight", { shiftKey: false }))).toBeNull();
    expect(tabMoveStep(keys("ArrowRight", { ctrlKey: false }))).toBeNull();
    expect(tabMoveStep(keys("ArrowRight", { altKey: true }))).toBeNull();
    expect(tabMoveStep(keys("Home"))).toBeNull();
  });
});

describe("normalizeOrder (0082/FR-007)", () => {
  const DEFAULTS = ["office", "tasks", "settings", "about"] as const;

  test("a missing value means the default order", () => {
    expect(normalizeOrder(null, DEFAULTS)).toEqual([...DEFAULTS]);
  });

  test("unknown names go, the first of a repeat counts, missing ones follow", () => {
    expect(
      normalizeOrder(["settings", "board", "office", "settings"], DEFAULTS),
    ).toEqual(["settings", "office", "tasks", "about"]);
  });
});

describe("placeInOrder", () => {
  const ORDER = ["a", "b", "c", "d", "e"];

  test("the moved name goes before the open tab that now follows it", () => {
    expect(placeInOrder(ORDER, ["e", "b", "d"], "e")).toEqual([
      "a",
      "e",
      "b",
      "c",
      "d",
    ]);
  });

  test("moved to the end, it goes after the open tab that now precedes it", () => {
    expect(placeInOrder(ORDER, ["b", "d", "a"], "a")).toEqual([
      "b",
      "c",
      "d",
      "a",
      "e",
    ]);
  });

  test("the open tabs read the same from the new order", () => {
    const open = ["d", "a", "c"];
    const order = placeInOrder(ORDER, open, "d");
    expect(order.filter((name) => open.includes(name))).toEqual(open);
  });
});
