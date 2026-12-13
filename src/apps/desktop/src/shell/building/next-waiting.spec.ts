// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { isNextWaitingKey, nextWaiting, noWaitingText } from "./next-waiting";

// Needs you order (0008/FR-003): c first, then a, then e. Desks b and d have
// no item; desk e is hidden by the search.
const ORDER = ["c", "a", "e"];
const SHOWN = ["a", "b", "c", "d"];

function nextFrom(fromDeskId: string | null, shown = SHOWN): string | null {
  const next = nextWaiting(ORDER, shown, fromDeskId);
  return next.kind === "desk" ? next.agentId : null;
}

describe("next waiting (0051/FR-003)", () => {
  test("with no focused desk, the first item in the Needs you order is next", () => {
    expect(nextFrom(null)).toBe("c");
  });

  test("from a desk with an item, the next item in the order is next", () => {
    expect(nextFrom("c")).toBe("a");
  });

  test("after the last shown item, the first comes again", () => {
    expect(nextFrom("a")).toBe("c");
  });

  test("from a desk without an item, the first item is next", () => {
    expect(nextFrom("b")).toBe("c");
    expect(nextFrom("gone")).toBe("c");
  });

  test("an item whose desk does not show is skipped", () => {
    expect(nextFrom("a", [...SHOWN, "e"])).toBe("e");
    expect(nextFrom("a")).toBe("c");
  });

  test("a single item is both the next and the first", () => {
    expect(nextWaiting(["a"], SHOWN, "a")).toEqual({
      kind: "desk",
      agentId: "a",
    });
  });

  test("with no item, nobody waits", () => {
    expect(nextWaiting([], SHOWN, "a")).toEqual({
      kind: "none",
      reason: "nobody",
    });
  });

  test("with items whose desks all are hidden, the hidden reason applies", () => {
    expect(nextWaiting(["e"], SHOWN, null)).toEqual({
      kind: "none",
      reason: "hidden",
    });
  });

  test("each reason has its own text", () => {
    expect(noWaitingText("nobody")).toBe("No agent needs you.");
    expect(noWaitingText("hidden")).toBe(
      "No agent in the current project choice or search needs you.",
    );
  });
});

describe("next waiting key", () => {
  const press = (
    key: string,
    modifiers: Partial<Record<"ctrlKey" | "altKey" | "metaKey", boolean>> = {},
  ) =>
    isNextWaitingKey({
      key,
      ctrlKey: false,
      altKey: false,
      metaKey: false,
      ...modifiers,
    });

  test("N in either case is the key", () => {
    expect(press("n")).toBe(true);
    expect(press("N")).toBe(true);
  });

  test("N with Ctrl, Alt, or Cmd is not the key", () => {
    expect(press("n", { ctrlKey: true })).toBe(false);
    expect(press("N", { altKey: true })).toBe(false);
    expect(press("n", { metaKey: true })).toBe(false);
  });

  test("other keys are not the key", () => {
    expect(press("m")).toBe(false);
    expect(press("Enter")).toBe(false);
  });
});
