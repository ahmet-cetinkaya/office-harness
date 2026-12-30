// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  entriesFor,
  isLooking,
  isWaiting,
  WHOLE_OFFICE,
  type GraphLook,
} from "./memory-graph";
import { graphEntry } from "./memory-fixture";

const WEB = { kind: "team", id: "web" } as const;
const SHOP = { kind: "project", id: "shop" } as const;

const ENTRIES = [
  graphEntry("old", { changed_at: 1, scope: WEB, kind: "fact" }),
  graphEntry("new", { changed_at: 3, scope: SHOP, marks: ["pinned"] }),
  graphEntry("asked", { changed_at: 2, scope: WEB, state: "proposed" }),
  graphEntry("both", {
    changed_at: 4,
    scope: WEB,
    marks: ["pinned", "waiting"],
  }),
];

const idsFor = (
  look: Partial<GraphLook>,
  found: ReadonlySet<string> | null = null,
) =>
  entriesFor(ENTRIES, { ...WHOLE_OFFICE, ...look }, found).map(
    (entry) => entry.entry_id,
  );

describe("entriesFor", () => {
  test("gives every entry, the newest change first", () => {
    expect(idsFor({})).toEqual(["both", "new", "asked", "old"]);
  });

  test("keeps the entries of the chosen memory", () => {
    expect(idsFor({ scope: SHOP })).toEqual(["new"]);
  });

  test("a proposed entry waits, and so does one with a waiting change", () => {
    expect(idsFor({ marks: new Set(["waiting"]) })).toEqual(["both", "asked"]);
  });

  test("the filters and the search hold together", () => {
    const look = { marks: new Set(["pinned", "waiting"] as const) };
    expect(idsFor(look)).toEqual(["both"]);
    expect(idsFor(look, new Set(["new"]))).toEqual([]);
    expect(idsFor({ kinds: new Set(["fact"]) }, new Set(["old"]))).toEqual([
      "old",
    ]);
  });
});

test("a chosen memory alone is no search", () => {
  expect(isLooking({ ...WHOLE_OFFICE, scope: WEB })).toBe(false);
  expect(isLooking({ ...WHOLE_OFFICE, query: "  " })).toBe(false);
  expect(isLooking({ ...WHOLE_OFFICE, query: "a" })).toBe(true);
});

test("an active entry without the mark does not wait", () => {
  expect(isWaiting(ENTRIES[0]!)).toBe(false);
});
