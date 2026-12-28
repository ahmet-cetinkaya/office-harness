// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { Agent } from "../../modules/agent";
import type { HierarchyTree } from "../../modules/hierarchy";
import { buildBuilding, type Floor } from "./building";
import { floorActions, floorRequestOf } from "./floor-actions";

function agent(id: string): Agent {
  return {
    id,
    name: id,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "stopped",
    created_at: 0,
    last_line: null,
  };
}

const WITH_CEO: HierarchyTree = {
  ceo: { id: "ceo", role: "ceo" },
  teams: [
    {
      id: "t1",
      name: "Backend",
      project_id: "p-api",
      created_at: 1,
      lead: { id: "lead", role: "lead" },
      members: [{ id: "m1", role: "member" }],
    },
  ],
  unassigned: [{ id: "loose", role: null }],
};
const WITHOUT_CEO: HierarchyTree = { ...WITH_CEO, ceo: null };

function floorOf(tree: HierarchyTree, id: string): Floor {
  const building = buildBuilding({
    agents: ["ceo", "lead", "m1", "loose"].map(agent),
    tree,
    projects: [],
    projectChoice: null,
    search: "",
    needsYou: [],
  });
  const floor = building.floors.find((candidate) => candidate.id === id);
  if (floor === undefined) throw new Error(`no floor ${id}`);
  return floor;
}

const idsOf = (floor: Floor, tree: HierarchyTree, choice: string | null) =>
  floorActions(floor, tree, choice).map((action) => action.id);

describe("a team floor", () => {
  const floor = floorOf(WITH_CEO, "t1");

  test("offers Add member and From template", () => {
    expect(floorActions(floor, WITH_CEO, null)).toEqual([
      {
        id: "add_member",
        label: "Add member",
        place: { teamId: "t1", projectId: null },
      },
      {
        id: "from_template",
        label: "From template",
        place: { teamId: "t1", projectId: null },
      },
    ]);
  });

  test("offers Add lead first while the team has no lead (0075/FR-003)", () => {
    const tree = {
      ...WITH_CEO,
      teams: [{ ...WITH_CEO.teams[0], lead: null }],
    };
    const actions = floorActions(floorOf(tree, "t1"), tree, null);
    expect(actions.map((action) => action.label)).toEqual([
      "Add lead",
      "Add member",
      "From template",
    ]);
    expect(floorRequestOf(actions[0])).toEqual({
      kind: "add_lead",
      teamId: "t1",
    });
  });

  test("does not depend on the project choice", () => {
    expect(idsOf(floor, WITH_CEO, "p-web")).toEqual(
      idsOf(floor, WITH_CEO, null),
    );
  });
});

describe("the CEO floor", () => {
  test("with a CEO offers New team and New agent in the choice", () => {
    const floor = floorOf(WITH_CEO, "ceo");
    expect(floorActions(floor, WITH_CEO, "p-web")).toEqual([
      {
        id: "new_team",
        label: "New team",
        place: { teamId: null, projectId: "p-web" },
      },
      {
        id: "new_agent",
        label: "New agent",
        place: { teamId: null, projectId: "p-web" },
      },
    ]);
  });

  test("without a CEO adds From template and Create CEO", () => {
    const floor = floorOf(WITHOUT_CEO, "ceo");
    const actions = floorActions(floor, WITHOUT_CEO, null);
    expect(actions.map((action) => action.id)).toEqual([
      "new_team",
      "new_agent",
      "from_template",
      "new_ceo",
    ]);
    expect(actions[3].label).toBe("Create CEO");
    expect(actions[1].place.projectId).toBeNull();
  });
});

describe("the No team floor", () => {
  const floor = floorOf(WITH_CEO, "no-team");

  test("with a project choice offers New agent and From template", () => {
    expect(floorActions(floor, WITH_CEO, "p-web")).toEqual([
      {
        id: "new_agent",
        label: "New agent",
        place: { teamId: null, projectId: "p-web" },
      },
      {
        id: "from_template",
        label: "From template",
        place: { teamId: null, projectId: "p-web" },
      },
    ]);
  });

  test("without a project offers New agent only", () => {
    expect(idsOf(floor, WITH_CEO, null)).toEqual(["new_agent"]);
  });
});

test("every one of the four floors offers an action (SC-008)", () => {
  const floors = buildBuilding({
    agents: ["ceo", "lead", "m1", "loose"].map(agent),
    tree: WITH_CEO,
    projects: [],
    projectChoice: null,
    search: "",
    needsYou: [],
  }).floors;
  expect(floors).toHaveLength(3);
  for (const floor of floors) {
    expect(floorActions(floor, WITH_CEO, null).length).toBeGreaterThan(0);
  }
});

describe("the dialog of a picked entry", () => {
  const requestsOf = (
    floor: Floor,
    tree: HierarchyTree,
    choice: string | null,
  ) => floorActions(floor, tree, choice).map(floorRequestOf);

  test("a team floor asks for a member and a template in the team", () => {
    expect(requestsOf(floorOf(WITH_CEO, "t1"), WITH_CEO, null)).toEqual([
      { kind: "add_member", teamId: "t1" },
      { kind: "from_template", projectId: null, teamId: "t1" },
    ]);
  });

  test("the CEO floor without a CEO asks as the Organization header does", () => {
    expect(
      requestsOf(floorOf(WITHOUT_CEO, "ceo"), WITHOUT_CEO, "p-web"),
    ).toEqual([
      { kind: "new_team", projectId: "p-web" },
      { kind: "new_agent", projectId: "p-web" },
      { kind: "from_template", projectId: "p-web", teamId: null },
      { kind: "new_ceo" },
    ]);
  });
});
