// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchivedAgent } from "../../agent";
import {
  agentsWithoutActiveLead,
  archiveExpectationOf,
  restoreExpectationOf,
} from "./archive-question";
import type { HierarchyTree } from "./hierarchy";

const TREE: HierarchyTree = {
  ceo: { id: "ada", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "bo", role: "lead" },
      members: [
        { id: "cy", role: "member" },
        { id: "tmp", role: "member" },
      ],
    },
  ],
  unassigned: [{ id: "eve", role: null }],
};

function agent(id: string, creator?: string): Agent {
  return {
    id,
    name: id,
    command: "claude",
    working_folder: "/work",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1,
    last_line: null,
    ...(creator === undefined ? {} : { temp: { objective: "job", creator } }),
  };
}

function archived(
  id: string,
  lastPlace: Partial<ArchivedAgent["archive"]["last_place"]>,
): ArchivedAgent {
  return {
    ...agent(id),
    archive: {
      at: 1,
      by: "user",
      set_id: "set-1",
      last_place: {
        role: null,
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: null,
        ...lastPlace,
      },
    },
  };
}

describe("the set that an archive question names", () => {
  const agents = [
    agent("bo"),
    agent("cy"),
    agent("tmp", "cy"),
    agent("tmp-child", "tmp"),
    agent("eve"),
  ];

  test("a lead covers its members, their temps (and the temps of a temp), and its team", () => {
    expect(archiveExpectationOf(TREE, agents, "bo")).toEqual({
      agentIds: ["bo", "cy"],
      tempIds: ["tmp", "tmp-child"],
      teamIds: ["team-web"],
    });
  });

  test("an agent without a role covers itself only", () => {
    expect(archiveExpectationOf(TREE, agents, "eve")).toEqual({
      agentIds: ["eve"],
      tempIds: [],
      teamIds: [],
    });
  });
});

describe("the set that a restore question names", () => {
  const lead = archived("lia", { role: "lead", team_id: "team-ops" });
  const member = archived("max", { role: "member", parent_id: "lia" });

  test("a lead brings back its archived agents and its team", () => {
    expect(restoreExpectationOf([lead, member], "lia")).toEqual({
      agentIds: ["lia", "max"],
      teamId: "team-ops",
    });
  });

  test("a member brings back no team", () => {
    expect(restoreExpectationOf([lead, member], "max")).toEqual({
      agentIds: ["max"],
      teamId: null,
    });
  });
});

describe("the agents that come back without a lead", () => {
  const orphan = archived("orla", { role: "member", parent_id: "gil" });
  const sibling = archived("max", { role: "member", parent_id: "lia" });
  const lead = archived("lia", { role: "lead" });

  test("a member whose lead is neither active nor restored with it is named", () => {
    expect(agentsWithoutActiveLead([orphan], [], ["orla"])).toEqual(["orla"]);
  });

  test("a member whose lead is active or restored with it is not named", () => {
    expect(agentsWithoutActiveLead([orphan], [agent("gil")], ["orla"])).toEqual(
      [],
    );
    expect(
      agentsWithoutActiveLead([lead, sibling], [], ["lia", "max"]),
    ).toEqual([]);
  });
});
