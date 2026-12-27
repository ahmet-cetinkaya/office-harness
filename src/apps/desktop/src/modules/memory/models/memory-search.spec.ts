// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { memoryItem } from "./memory-fixture";
import {
  hiddenMatches,
  itemsFor,
  matchesQuery,
  type MemoryLook,
} from "./memory-search";

const EVERYTHING: MemoryLook = {
  query: "",
  filter: "all",
  showsPutAway: false,
};
const idsOf = (items: { item_id: string }[]) =>
  items.map((item) => item.item_id);

describe("the search of a memory", () => {
  test("finds an entry whose title or text holds each word, in any case and inside a word", () => {
    const entry = { title: "Browser tests", text: "Run them alone" };

    expect(matchesQuery("ALONE rows", entry)).toBe(true);
    expect(matchesQuery("  ", entry)).toBe(true);
    expect(matchesQuery("browser parallel", entry)).toBe(false);
  });

  test("puts the entries with every word in the title first, then the newest", () => {
    const items = [
      memoryItem("in-text", { text: "the port is 4100", changed_at: 9 }),
      memoryItem("old-title", { title: "Port of the server", changed_at: 1 }),
      memoryItem("new-title", { title: "Port of the tests", changed_at: 5 }),
    ];

    expect(idsOf(itemsFor(items, { ...EVERYTHING, query: "port" }))).toEqual([
      "new-title",
      "old-title",
      "in-text",
    ]);
  });

  test("hides what is put away until the person asks, and counts its matches", () => {
    const items = [
      memoryItem("active"),
      memoryItem("archived", { state: "archived" }),
      memoryItem("rejected", { state: "rejected" }),
    ];

    expect(idsOf(itemsFor(items, EVERYTHING))).toEqual(["active"]);
    expect(hiddenMatches(items, EVERYTHING)).toBe(2);
    const all = { ...EVERYTHING, showsPutAway: true };
    expect(itemsFor(items, all)).toHaveLength(3);
    expect(hiddenMatches(items, all)).toBe(0);
  });

  test("the filters keep what waits and what needs a look", () => {
    const items = [
      memoryItem("plain"),
      memoryItem("waiting", { marks: ["waiting"] }),
      memoryItem("flagged", { marks: ["needs_look"] }),
    ];

    expect(
      idsOf(itemsFor(items, { ...EVERYTHING, filter: "waiting" })),
    ).toEqual(["waiting"]);
    expect(
      idsOf(itemsFor(items, { ...EVERYTHING, filter: "needs_look" })),
    ).toEqual(["flagged"]);
  });
});
