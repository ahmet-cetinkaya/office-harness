// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  isSamePlan,
  litAround,
  litFor,
  planOf,
  sceneOf,
  type MemoryPlace,
} from "./graph-scene";
import { DEFAULT_STRENGTHS } from "./graph-strengths";
import { graphEntry } from "./memory-fixture";

const SHOP: MemoryPlace = {
  scope: { kind: "project", id: "shop" },
  name: "Shop",
  project: null,
};
const WEB: MemoryPlace = {
  scope: { kind: "team", id: "web" },
  name: "Web",
  project: { id: "shop", name: "Shop" },
};
const PLACES = [SHOP, WEB];
const ENTRIES = [
  graphEntry("a", { scope: SHOP.scope, links: ["b"], marks: ["pinned"] }),
  graphEntry("b", { scope: WEB.scope, links: ["a", "gone"] }),
  graphEntry("c", { scope: WEB.scope, marks: ["waiting"] }),
];
const [SHOP_HUB, WEB_HUB, A, B, C] = [0, 1, 2, 3, 4];

describe("the scene of the graph", () => {
  const scene = sceneOf(PLACES, ENTRIES);

  test("has a hub for each memory, also for an empty one", () => {
    expect(
      sceneOf(PLACES, []).hubs.map(({ name, entryCount }) => [
        name,
        entryCount,
      ]),
    ).toEqual([
      ["Shop", 0],
      ["Web", 0],
    ]);
    expect(scene.hubs[WEB_HUB!]).toMatchObject({
      entryCount: 2,
      waitingCount: 1,
    });
  });

  test("draws one line for two entries that link to each other", () => {
    expect(scene.links).toEqual([[0, 1]]);
    expect(scene.dots[0]!.radius).toBeGreaterThan(scene.dots[1]!.radius);
  });

  test("leaves out an entry whose memory the tree does not know", () => {
    const strange = graphEntry("x", { scope: { kind: "team", id: "new" } });
    expect(sceneOf(PLACES, [...ENTRIES, strange]).dots).toHaveLength(3);
  });

  test("lights a dot with its hub and the entries that are joined to it", () => {
    expect(litAround(scene, A!)).toEqual(new Set([A!, SHOP_HUB!, B!]));
  });

  test("lights a project with everything of its teams", () => {
    expect(litAround(scene, SHOP_HUB!).size).toBe(5);
  });

  test("lights the matches with their hubs", () => {
    expect(litFor(scene, [ENTRIES[2]!])).toEqual(new Set([C!, WEB_HUB!]));
  });

  test("gives the same plan while only words change", () => {
    const planFor = (entries: typeof ENTRIES) =>
      planOf(sceneOf(PLACES, entries), [40, 30], {
        aspect: 1,
        nameScale: 1,
        strengths: DEFAULT_STRENGTHS,
      });
    const renamed = ENTRIES.map((entry) => ({ ...entry, title: "Other" }));
    expect(isSamePlan(planFor(ENTRIES), planFor(renamed))).toBe(true);
    expect(isSamePlan(planFor(ENTRIES), planFor(ENTRIES.slice(1)))).toBe(false);
  });
});
