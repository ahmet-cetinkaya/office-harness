// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "bun:test";
import { memoryPlaces, placeText, waitingIn } from "./memory-places";

const PROJECTS = [
  { id: "shop", name: "Shop" },
  { id: "notes", name: "Notes" },
];
const TEAMS = [
  { id: "alone", name: "Alone", project_id: null },
  { id: "web", name: "Web", project_id: "shop" },
];

test("each project comes with its teams, and a team without one at the end", () => {
  expect(memoryPlaces(PROJECTS, TEAMS).map(placeText)).toEqual([
    "Shop",
    "Web, Shop",
    "Notes",
    "Alone",
  ]);
});

test("only the memories of the tree count what waits (0119/FR-006)", () => {
  const news = (waiting: number) => ({ new: 1, changed: 0, waiting });
  const known = new Map([
    ["project:shop", news(2)],
    ["team:web", news(1)],
    ["team:archived", news(5)],
  ]);
  expect(waitingIn(memoryPlaces(PROJECTS, TEAMS), known)).toBe(3);
});
