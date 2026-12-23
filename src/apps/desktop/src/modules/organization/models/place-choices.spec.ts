// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, Project } from "../../agent";
import type { HierarchyTree } from "../../hierarchy";
import {
  agentMoveChoices,
  agentPlaceIn,
  leadCandidates,
  leadTeamChoices,
  NO_PLACE,
  teamMoveChoices,
} from "./place-choices";

const SITE: Project = { id: "site", name: "Site", folder: "/site" } as Project;
const DOCS: Project = { id: "docs", name: "docs", folder: "/docs" } as Project;

function agent(id: string, name: string, extra: Partial<Agent> = {}): Agent {
  return { id, name, project_id: "site", ...extra } as Agent;
}

const AGENTS = [
  agent("ceo", "Ada"),
  agent("bo", "Bo"),
  agent("cy", "Cy"),
  agent("eve", "Eve"),
  agent("di", "Di"),
  agent("tim", "Tim", { temp: { creator: "user" } as Agent["temp"] }),
];

const TREE: HierarchyTree = {
  ceo: { id: "ceo", role: "ceo" },
  teams: [
    {
      id: "web",
      name: "Web",
      project_id: "site",
      created_at: 1,
      lead: { id: "bo", role: "lead" },
      members: [{ id: "cy", role: "member" }],
    },
    {
      id: "api",
      name: "api",
      project_id: null,
      created_at: 2,
      lead: { id: "eve", role: "lead" },
      members: [],
    },
  ],
  unassigned: [{ id: "di", role: null }],
};

describe("agentPlaceIn", () => {
  test("reads the role and the team, and no role for the rest", () => {
    expect(agentPlaceIn(TREE, "ceo")).toEqual({ role: "ceo", teamId: null });
    expect(agentPlaceIn(TREE, "bo")).toEqual({ role: "lead", teamId: "web" });
    expect(agentPlaceIn(TREE, "cy")).toEqual({ role: "member", teamId: "web" });
    expect(agentPlaceIn(TREE, "di")).toEqual({ role: null, teamId: null });
  });
});

describe("agentMoveChoices (FR-006)", () => {
  test("a member gets the other teams with their lead and No team of its project", () => {
    expect(agentMoveChoices(TREE, AGENTS, [SITE], "cy")).toEqual([
      { value: "api", label: "Team api, parent Eve" },
      { value: NO_PLACE, label: "No team of project Site, no parent" },
    ]);
  });

  test("an agent without a role gets every team and not No team", () => {
    expect(
      agentMoveChoices(TREE, AGENTS, [SITE], "di").map(
        (choice) => choice.value,
      ),
    ).toEqual(["api", "web"]);
  });
});

describe("teamMoveChoices", () => {
  test("offers every project and No project except the current place", () => {
    expect(teamMoveChoices(TREE.teams[0], [SITE, DOCS])).toEqual([
      { value: "docs", label: "Project docs" },
      { value: NO_PLACE, label: "No project" },
    ]);
    expect(
      teamMoveChoices(TREE.teams[1], [SITE]).map((choice) => choice.label),
    ).toEqual(["Project Site"]);
  });
});

describe("leadCandidates", () => {
  test("offers the members and the agents without a role that are not temps", () => {
    expect(leadCandidates(TREE, AGENTS, "web")).toEqual([
      { value: "cy", label: "Cy, member" },
      { value: "di", label: "Di, no role" },
    ]);
  });

  test("a gone team has no candidates", () => {
    expect(leadCandidates(TREE, AGENTS, "gone")).toEqual([]);
  });
});

describe("leadTeamChoices", () => {
  test("a member may lead only its own team; an agent without a role any team", () => {
    expect(leadTeamChoices(TREE, AGENTS, "cy")).toEqual([
      { value: "web", label: "Team Web, lead Bo" },
    ]);
    expect(
      leadTeamChoices(TREE, AGENTS, "di").map((choice) => choice.value),
    ).toEqual(["api", "web"]);
  });
});

describe("a team without a lead (0098)", () => {
  const [web, api] = TREE.teams;
  const tree: HierarchyTree = {
    ...TREE,
    teams: [web, { ...api, lead: null }],
  };

  test("a member that moves there gets the CEO, or nobody, as its parent", () => {
    const firstLabel = (of: HierarchyTree) =>
      agentMoveChoices(of, AGENTS, [SITE], "cy")[0].label;
    expect(firstLabel(tree)).toBe("Team api, parent Ada");
    expect(firstLabel({ ...tree, ceo: null })).toBe("Team api, no parent");
  });

  test("Make lead says that it has no lead", () => {
    expect(leadTeamChoices(tree, AGENTS, "di")[0].label).toBe(
      "Team api, no lead",
    );
  });
});
