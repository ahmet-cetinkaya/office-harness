// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { shownStatusText, type Agent } from "../../modules/agent";
import type { HierarchyTree, HierarchyTreeTeam } from "../../modules/hierarchy";
import type { NeedsYouItem } from "../../modules/needs-you";
import {
  buildBuilding,
  floorCaption,
  floorCaptionText,
  NO_TEAM_FLOOR_LABEL,
  type Building,
  type BuildingInput,
} from "./building";

function agent(id: string, extra: Partial<Agent> = {}): Agent {
  return {
    id,
    name: id,
    command: "claude",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 0,
    last_line: null,
    ...extra,
  };
}

function temp(id: string, creator: string, extra: Partial<Agent> = {}): Agent {
  return agent(id, { temp: { objective: "job", creator }, ...extra });
}

function team(
  id: string,
  createdAt: number,
  lead: string | null,
  members: string[],
): HierarchyTreeTeam {
  return {
    id,
    name: id,
    project_id: null,
    created_at: createdAt,
    lead: lead === null ? null : { id: lead, role: "lead" },
    members: members.map((member) => ({ id: member, role: "member" })),
  };
}

function treeOf(ceo: string | null, teams: HierarchyTreeTeam[]): HierarchyTree {
  return {
    ceo: ceo === null ? null : { id: ceo, role: "ceo" },
    teams,
    unassigned: [],
  };
}

function item(agentId: string): NeedsYouItem {
  return {
    agent_id: agentId,
    kind: "failed",
    detail: null,
    first_event_at: 0,
    latest_at: 0,
    origin_notification_id: null,
    report: null,
  };
}

function build(input: Partial<BuildingInput> & { agents: Agent[] }): Building {
  return buildBuilding({
    tree: treeOf(null, []),
    projects: [],
    projectChoice: null,
    search: "",
    needsYou: [],
    ...input,
  });
}

const labels = (building: Building): string[] =>
  building.floors.map((floor) => floor.label);
const names = (floor: {
  lead: { name: string } | null;
  others: { name: string }[];
}) => [
  ...(floor.lead === null ? [] : [floor.lead.name]),
  ...floor.others.map((desk) => desk.name),
];

// SC-001: a CEO, teams docs, mobile, billing created in this order, two agents
// without a role, and one temp of the mobile lead.
const SC001_AGENTS = [
  agent("ceo"),
  agent("docs-lead"),
  agent("docs-1"),
  agent("mobile-lead"),
  agent("mobile-1"),
  agent("mobile-2"),
  agent("billing-lead"),
  agent("billing-1"),
  agent("loose-1"),
  agent("loose-2"),
  temp("temp-1", "mobile-lead"),
];
const SC001_TEAMS = [
  team("docs", 100, "docs-lead", ["docs-1"]),
  team("mobile", 200, "mobile-lead", ["mobile-1", "mobile-2"]),
  team("billing", 300, "billing-lead", ["billing-1"]),
];

describe("SC-001: the building from the top", () => {
  const building = build({
    agents: SC001_AGENTS,
    tree: treeOf("ceo", SC001_TEAMS),
  });

  test("shows the CEO floor, the newest team on top, and the No team floor", () => {
    expect(labels(building)).toEqual([
      "4 · CEO office",
      "3 · billing",
      "2 · mobile",
      "1 · docs",
      NO_TEAM_FLOOR_LABEL,
    ]);
  });

  test("the CEO sits in its office and each lead sits alone", () => {
    expect(building.floors[0].lead?.name).toBe("ceo");
    expect(building.floors[0].lead?.tag).toBe("CEO");
    expect(building.floors[2].lead?.tag).toBe("lead");
    expect(building.floors[2].lead?.name).toBe("mobile-lead");
  });

  test("the members follow the order of the Agents view, the temp on its parent's floor", () => {
    const mobile = building.floors[2];
    expect(mobile.others.map((desk) => desk.name)).toEqual([
      "mobile-1",
      "mobile-2",
      "temp-1",
    ]);
    expect(mobile.others[2].tag).toBe("temp");
  });

  test("the No team floor holds the 2 agents without a role", () => {
    expect(names(building.floors[4])).toEqual(["loose-1", "loose-2"]);
  });

  test("a fourth team takes number 4 on top and keeps the first 3 numbers", () => {
    const withFourth = build({
      agents: [...SC001_AGENTS, agent("api-lead")],
      tree: treeOf("ceo", [...SC001_TEAMS, team("api", 400, "api-lead", [])]),
    });
    expect(labels(withFourth).slice(0, 5)).toEqual([
      "5 · CEO office",
      "4 · api",
      "3 · billing",
      "2 · mobile",
      "1 · docs",
    ]);
  });

  test("teams made at the same time are ordered by team id", () => {
    const tied = build({
      agents: [agent("x"), agent("y")],
      tree: treeOf(null, [team("b", 5, "y", []), team("a", 5, "x", [])]),
    });
    expect(labels(tied).slice(1)).toEqual(["2 · b", "1 · a"]);
  });
});

describe("plate texts", () => {
  test("the plate has the name, the tag, and the full status word", () => {
    const building = build({
      agents: [agent("ceo", { status: "waiting_for_input" }), temp("t", "ceo")],
      tree: treeOf("ceo", []),
    });
    const desk = building.floors[0].lead;
    expect(desk).toMatchObject({
      name: "ceo",
      tag: "CEO",
      status: "waiting for input",
    });
    expect(building.floors[0].others[0]).toMatchObject({
      tag: "temp",
      status: "working",
    });
  });

  test("a member and an agent without a role have no tag", () => {
    const building = build({
      agents: [agent("l"), agent("m"), agent("n")],
      tree: treeOf(null, [team("t", 1, "l", ["m"])]),
    });
    expect(building.floors[1].others[0].tag).toBeNull();
    expect(building.floors[2].others[0].tag).toBeNull();
  });
});

describe("the project choice and the search", () => {
  const agents = [
    agent("ceo", { project_id: "p1" }),
    agent("ada", { project_id: "p1" }),
    agent("bob", { project_id: "p2" }),
    agent("cleo", { project_id: "p2" }),
  ];
  const tree = treeOf("ceo", [
    team("t1", 1, "ada", []),
    team("t2", 2, "bob", ["cleo"]),
  ]);

  test("the CEO floor stays while the CEO is outside the choice, and says so", () => {
    const building = build({ agents, tree, projectChoice: "p2" });
    expect(building.floors[0].lead).toBeNull();
    expect(building.floors[0].note).toBe("ceo-outside-choice");
    expect(labels(building)).toEqual(["3 · CEO office", "2 · t2"]);
  });

  test("a floor shows only while a desk matches the search", () => {
    const building = build({ agents, tree, search: "cle" });
    expect(labels(building)).toEqual(["3 · CEO office", "2 · t2"]);
    expect(building.floors[0].note).toBe("ceo-outside-choice");
    expect(building.floors[1].lead).toBeNull();
    expect(names(building.floors[1])).toEqual(["cleo"]);
    expect(building.hasNoSearchMatch).toBe(false);
  });

  test("a search of only spaces is no search", () => {
    const building = build({ agents, tree, search: "   " });
    expect(labels(building)).toEqual(["3 · CEO office", "2 · t2", "1 · t1"]);
    expect(building.hasNoSearchMatch).toBe(false);
  });

  test("no desk matches: only the CEO floor shows and the search is said to match nothing", () => {
    const building = build({ agents, tree, search: "zzz" });
    expect(labels(building)).toEqual(["3 · CEO office"]);
    expect(building.hasNoSearchMatch).toBe(true);
  });

  test("a team keeps its number while its floor is hidden", () => {
    const building = build({ agents, tree, search: "ada" });
    expect(labels(building)).toEqual(["3 · CEO office", "1 · t1"]);
    const other = build({ agents, tree, search: "cleo" });
    expect(labels(other)).toEqual(["3 · CEO office", "2 · t2"]);
  });
});

describe("edge cases of 0032", () => {
  test("no agents: the CEO floor says so and no other floor shows", () => {
    const building = build({ agents: [], tree: treeOf(null, []) });
    expect(labels(building)).toEqual(["1 · CEO office"]);
    expect(building.floors[0].note).toBe("no-agents");
  });

  test("no CEO: the CEO floor says there is no CEO, never that the CEO is outside the choice", () => {
    const building = build({ agents: [agent("a")] });
    expect(building.floors[0].note).toBe("no-ceo");
  });

  test("a CEO in the tree whose agent is gone counts as no CEO", () => {
    const building = build({ agents: [agent("a")], tree: treeOf("gone", []) });
    expect(building.floors[0].note).toBe("no-ceo");
  });

  test("a team without members shows its lead office and says so", () => {
    const building = build({
      agents: [agent("l")],
      tree: treeOf(null, [team("t", 1, "l", [])]),
    });
    expect(building.floors[1].note).toBe("no-members");
    expect(building.floors[1].lead?.name).toBe("l");
  });

  test("a team of its lead and a temp still says it has no members", () => {
    const building = build({
      agents: [agent("l"), temp("t", "l")],
      tree: treeOf(null, [team("t-1", 1, "l", [])]),
    });
    expect(building.floors[1].note).toBe("no-members");
    expect(building.floors[1].others.map((desk) => desk.name)).toEqual(["t"]);
  });

  test("a plate says Stopping while the stop request is open, as the Agents row does", () => {
    const building = build({
      agents: [agent("l", { status: "running" })],
      tree: treeOf(null, [team("t", 1, "l", [])]),
      stoppingAgentIds: new Set(["l"]),
    });
    expect(building.floors[1].lead?.status).toBe(
      shownStatusText(agent("l", { status: "running" }), true),
    );
  });

  test("a team whose members are filtered out does not say it has no members", () => {
    const building = build({
      agents: [agent("l"), agent("m")],
      tree: treeOf(null, [team("t", 1, "l", ["m"])]),
      search: "l",
    });
    expect(building.floors[1].note).toBeNull();
    expect(building.floors[1].others).toEqual([]);
  });

  test("the lead does not match but a member does: the floor shows with an empty lead office", () => {
    const building = build({
      agents: [agent("boss"), agent("ann")],
      tree: treeOf(null, [team("t", 1, "boss", ["ann"])]),
      search: "ann",
    });
    expect(building.floors[1].lead).toBeNull();
    expect(names(building.floors[1])).toEqual(["ann"]);
  });

  test("no agent without a role: the No team floor does not show", () => {
    const building = build({
      agents: [agent("l")],
      tree: treeOf(null, [team("t", 1, "l", [])]),
    });
    expect(labels(building)).not.toContain(NO_TEAM_FLOOR_LABEL);
  });

  test("a deleted team: its floor goes and the floors above go down by one", () => {
    const agents = [agent("a"), agent("b"), agent("c")];
    const teams = [
      team("A", 1, "a", []),
      team("B", 2, "b", []),
      team("C", 3, "c", []),
    ];
    expect(labels(build({ agents, tree: treeOf(null, teams) }))).toEqual([
      "4 · CEO office",
      "3 · C",
      "2 · B",
      "1 · A",
    ]);
    expect(
      labels(build({ agents, tree: treeOf(null, [teams[0], teams[2]]) })).slice(
        0,
        3,
      ),
    ).toEqual(["3 · CEO office", "2 · C", "1 · A"]);
  });

  test("a role change moves the desk to its new floor", () => {
    const agents = [agent("l"), agent("m")];
    const before = build({
      agents,
      tree: treeOf(null, [team("t", 1, "l", ["m"])]),
    });
    expect(names(before.floors[1])).toEqual(["l", "m"]);
    const after = build({
      agents,
      tree: treeOf(null, [team("t", 1, "l", [])]),
    });
    expect(names(after.floors[1])).toEqual(["l"]);
    expect(names(after.floors[2])).toEqual(["m"]);
    expect(after.floors[2].label).toBe(NO_TEAM_FLOOR_LABEL);
  });

  test("a temp whose parent has no role sits on the No team floor", () => {
    const building = build({ agents: [agent("p"), temp("t", "p")] });
    expect(labels(building)).toEqual(["1 · CEO office", NO_TEAM_FLOOR_LABEL]);
    expect(names(building.floors[1])).toEqual(["p", "t"]);
  });

  test("a temp made by the user or by a deleted agent sits on the No team floor", () => {
    const building = build({
      agents: [temp("u", "user"), temp("g", "gone")],
    });
    expect(names(building.floors[1])).toEqual(["u", "g"]);
  });

  test("a temp of the CEO sits on the CEO floor outside the CEO's office", () => {
    const building = build({
      agents: [agent("ceo"), temp("t", "ceo")],
      tree: treeOf("ceo", []),
    });
    expect(building.floors[0].lead?.name).toBe("ceo");
    expect(building.floors[0].others.map((desk) => desk.name)).toEqual(["t"]);
    expect(labels(building)).toEqual(["1 · CEO office"]);
  });

  test("a temp of a temp follows the chain, and a loop of temps ends on the No team floor", () => {
    const chain = build({
      agents: [agent("l"), temp("t1", "l"), temp("t2", "t1")],
      tree: treeOf(null, [team("t", 1, "l", [])]),
    });
    expect(names(chain.floors[1])).toEqual(["l", "t1", "t2"]);
    const loop = build({ agents: [temp("x", "y"), temp("y", "x")] });
    expect(names(loop.floors[1])).toEqual(["x", "y"]);
  });

  test("a temp of the CEO shows on the CEO floor while the CEO is outside the choice", () => {
    const building = build({
      agents: [
        agent("ceo", { project_id: "p1" }),
        temp("t", "ceo", { project_id: "p2" }),
      ],
      tree: treeOf("ceo", []),
      projectChoice: "p2",
    });
    expect(building.floors[0].note).toBe("ceo-outside-choice");
    expect(building.floors[0].others.map((desk) => desk.name)).toEqual(["t"]);
  });
});

describe("Needs you", () => {
  const agents = [
    agent("ceo"),
    agent("l"),
    agent("m1"),
    agent("m2"),
    agent("n"),
  ];
  const tree = treeOf("ceo", [team("t", 1, "l", ["m1", "m2"])]);

  test("marks the desks and counts the items on each floor", () => {
    const building = build({
      agents,
      tree,
      needsYou: [item("ceo"), item("m1"), item("m2"), item("n")],
    });
    expect(building.floors.map((floor) => floor.needsYouCount)).toEqual([
      1, 2, 1,
    ]);
    expect(building.floors[1].others[0].hasNeedsYou).toBe(true);
    expect(building.floors[1].lead?.hasNeedsYou).toBe(false);
  });

  test("counts only the desks that show", () => {
    const building = build({
      agents,
      tree,
      search: "m1",
      needsYou: [item("ceo"), item("m1"), item("m2")],
    });
    expect(building.floors.map((floor) => floor.needsYouCount)).toEqual([0, 1]);
  });

  test("an item of a deleted agent counts nowhere", () => {
    const building = build({ agents, tree, needsYou: [item("gone")] });
    expect(building.floors.every((floor) => floor.needsYouCount === 0)).toBe(
      true,
    );
  });
});

describe("project groups (0114)", () => {
  const projects = [
    { id: "p-shop", name: "shop" },
    { id: "p-garden", name: "Garden" },
    { id: "p-empty", name: "Empty" },
  ];
  const inProject = (
    id: string,
    createdAt: number,
    projectId: string | null,
  ): HierarchyTreeTeam => ({
    ...team(id, createdAt, `${id}-lead`, []),
    project_id: projectId,
  });
  const teams = [
    inProject("g1", 1, "p-garden"),
    inProject("s1", 2, "p-shop"),
    inProject("g2", 3, "p-garden"),
    inProject("none", 4, null),
    inProject("g3", 5, "p-garden"),
    inProject("gone", 6, "p-deleted"),
  ];
  const agents = teams.map((one) =>
    agent(`${one.id}-lead`, { project_id: one.project_id }),
  );
  const buildGroups = (
    input: Partial<BuildingInput> & { agents?: Agent[] } = {},
  ) => build({ agents, projects, tree: treeOf(null, teams), ...input });
  const groupsOf = (building: Building) =>
    building.projectGroups.map(({ accessibleName, floors }) => [
      accessibleName,
      ...floors.map((floor) => floor.label),
    ]);

  test("the teams of a project stand together, projects by name, then the teams without one in no group, numbered from the bottom", () => {
    const building = buildGroups();
    expect(groupsOf(building)).toEqual([
      ["Project Garden, 3 teams", "6 · g3", "5 · g2", "4 · g1"],
      ["Project shop, 1 team", "3 · s1"],
    ]);
    expect(labels(building).slice(1)).toEqual([
      "6 · g3",
      "5 · g2",
      "4 · g1",
      "3 · s1",
      "2 · gone",
      "1 · none",
    ]);
  });

  test("a hidden floor keeps its number, and a group goes with its last floor", () => {
    expect(groupsOf(buildGroups({ projectChoice: "p-garden" }))).toEqual([
      ["Project Garden, 3 teams", "6 · g3", "5 · g2", "4 · g1"],
    ]);
    expect(groupsOf(buildGroups({ search: "s1" }))).toEqual([
      ["Project shop, 1 team", "3 · s1"],
    ]);
  });

  test("a new team moves only the numbers above it", () => {
    const newest = inProject("s2", 7, "p-shop");
    const building = buildGroups({
      agents: [...agents, agent("s2-lead")],
      tree: treeOf(null, [...teams, newest]),
    });
    expect(labels(building).slice(1)).toEqual([
      "7 · g3",
      "6 · g2",
      "5 · g1",
      "4 · s2",
      "3 · s1",
      "2 · gone",
      "1 · none",
    ]);
  });

  test("an office without a project has no group and the floors of today", () => {
    const building = buildGroups({ projects: [] });
    expect(building.projectGroups).toEqual([]);
    expect(labels(building).slice(1)).toEqual([
      "6 · gone",
      "5 · g3",
      "4 · none",
      "3 · g2",
      "2 · s1",
      "1 · g1",
    ]);
  });
});

describe("floorCaption", () => {
  test("names the floor number, the agents, and who needs you", () => {
    const [ceoFloor] = build({
      agents: [agent("ceo")],
      tree: treeOf("ceo", []),
      needsYou: [item("ceo")],
    }).floors;
    const caption = floorCaption(ceoFloor);
    expect(caption).toEqual({
      number: "Floor 1",
      name: "CEO office",
      project: null,
      agents: "1 agent",
      needsYou: "1 needs you",
    });
    expect(floorCaptionText(caption)).toBe(
      "Floor 1 · CEO office · 1 agent · 1 needs you",
    );
    expect(floorCaption({ ...ceoFloor, needsYouCount: 2 }).needsYou).toBe(
      "2 need you",
    );
  });

  test("a name with its own writing direction does not move the numbers beside it", () => {
    const captionOf = (name: string) => {
      const building = build({
        agents: [agent("a")],
        projects: [{ id: "p", name }],
        tree: treeOf(null, [
          { ...team("t1", 1, "a", []), name, project_id: "p" },
        ]),
      });
      return [
        floorCaptionText(floorCaption(building.floors[1])),
        building.projectGroups[0].accessibleName,
      ];
    };
    expect(captionOf("\u05d2\u05df 7")).toEqual([
      "Floor 1 · \u2068\u05d2\u05df 7\u2069 · \u2068\u05d2\u05df 7\u2069 · 1 agent",
      "Project \u2068\u05d2\u05df 7\u2069, 1 team",
    ]);
    // A sign that turns the text around, or that closes the isolation early.
    expect(captionOf("Gar\u202eden\u2069")).toEqual([
      "Floor 1 · Garden · Garden · 1 agent",
      "Project Garden, 1 team",
    ]);
  });

  test("names the project of a team only when it has one, also with a separator in a name", () => {
    const captions = build({
      agents: [agent("a"), agent("b"), agent("loose")],
      projects: [{ id: "p", name: "Garden" }],
      tree: treeOf(null, [
        { ...team("t1", 1, "a", []), name: "Web · Shop", project_id: "p" },
        team("t2", 2, "b", []),
      ]),
    }).floors.map((floor) => floorCaptionText(floorCaption(floor)));
    expect(captions).toEqual([
      "Floor 3 · CEO office · 0 agents",
      "Floor 2 · Web · Shop · Garden · 1 agent",
      "Floor 1 · t2 · 1 agent",
      "Floor 0 · No team · 1 agent",
    ]);
  });
});

describe("a team without a lead (0098/FR-003)", () => {
  const agents = [agent("ceo"), agent("m1"), agent("bo")];
  const tree = treeOf("ceo", [
    team("led", 1, "bo", []),
    team("new", 2, null, ["m1"]),
    team("empty", 3, null, []),
  ]);
  const teamFloorsOf = (
    input: Pick<Partial<BuildingInput>, "search" | "projectChoice"> = {},
  ) =>
    build({ agents, tree, ...input }).floors.filter(
      (floor) => floor.kind === "team",
    );

  test("shows with its members, an empty lead office, and the sign for no lead", () => {
    expect(
      teamFloorsOf().map(({ id, hasNoLead, lead, others }) => [
        id,
        hasNoLead,
        lead?.name ?? null,
        others.length,
      ]),
    ).toEqual([
      ["empty", true, null, 0],
      ["new", true, null, 1],
      ["led", false, "bo", 0],
    ]);
  });

  test("shows without agents only in its project choice and without a search", () => {
    const idsOf = (input: Parameters<typeof teamFloorsOf>[0]) =>
      teamFloorsOf(input).map((floor) => floor.id);
    expect(idsOf({ search: "m1" })).toEqual(["new"]);
    expect(idsOf({ projectChoice: "p-other" })).toEqual([]);
  });
});
