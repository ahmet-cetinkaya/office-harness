// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { HierarchyTree } from "../../hierarchy";
import {
  directPlaceOf,
  needsPlace,
  noTeamText,
  teamChoices,
} from "./create-place";

const TREE: HierarchyTree = {
  ceo: { id: "ceo", role: "ceo" },
  teams: [
    {
      id: "team-1",
      name: "api",
      project_id: null,
      created_at: 1,
      lead: { id: "lead-1", role: "lead" },
      members: [],
    },
    {
      id: "team-2",
      name: "web",
      project_id: null,
      created_at: 2,
      lead: null,
      members: [],
    },
  ],
  unassigned: [],
};

describe("create place", () => {
  test("only a lead and a member need a place", () => {
    expect(needsPlace("lead")).toBe(true);
    expect(needsPlace("member")).toBe(true);
    expect(needsPlace("ceo")).toBe(false);
    expect(needsPlace(null)).toBe(false);
  });

  test("a lead and a member send their team, which gives the parent", () => {
    expect(directPlaceOf("member", TREE, "team-1")).toEqual({
      team_id: "team-1",
    });
    expect(directPlaceOf("lead", TREE, "team-2")).toEqual({
      team_id: "team-2",
    });
  });

  test("a lead can go only into a team without one, a member into every team", () => {
    const namesFor = (role: "lead" | "member") =>
      teamChoices(TREE, role, null).map(({ name }) => name);
    expect(namesFor("lead")).toEqual(["web"]);
    expect(namesFor("member")).toEqual(["api", "web"]);
  });

  test("a dialog opened on a team offers no other team", () => {
    const namesFor = (role: "lead" | "member", teamId: string) =>
      teamChoices(TREE, role, teamId).map(({ name }) => name);
    expect(namesFor("member", "team-1")).toEqual(["api"]);
    expect(namesFor("lead", "team-1")).toEqual([]);
    expect(namesFor("lead", "team-2")).toEqual(["web"]);
  });

  test("the reason without a team names the team that the dialog was opened on", () => {
    expect(noTeamText(TREE, "team-1")).toBe("The team api has a lead.");
    expect(noTeamText(TREE, "gone")).toBe("The team is gone.");
    expect(noTeamText(TREE, null)).toBe("Every team has a lead.");
    expect(noTeamText({ ...TREE, teams: [] }, null)).toBe(
      "The office has no team yet.",
    );
  });

  test("a CEO and a template with no role send no place", () => {
    expect(directPlaceOf("ceo", TREE, "team-1")).toBeNull();
    expect(directPlaceOf(null, TREE, "team-1")).toBeNull();
  });

  test("an unknown team sends no place", () => {
    expect(directPlaceOf("member", TREE, "gone")).toBeNull();
  });
});
