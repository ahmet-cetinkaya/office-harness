// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { Agent } from "../../modules/agent";
import type { HierarchyTree } from "../../modules/hierarchy";
import { buildOrganization, rowActions } from "../../modules/organization";
import { ASLEEP_STATUS } from "../../modules/sleep";
import { buildBuilding, type Desk, type Floor } from "./building";
import { deskActionRow } from "./desk-actions";

function agent(id: string, extra: Partial<Agent> = {}): Agent {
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
    ...extra,
  };
}

const AGENTS: Agent[] = [
  agent("ceo", { status: "working" }),
  agent("lead", { status: "idle" }),
  agent("member-stopped"),
  agent("member-asleep", { status: ASLEEP_STATUS }),
  agent("member-running", { status: "working" }),
  agent("temp", { temp: { objective: "job", creator: "lead" } }),
  agent("none-stopped"),
  agent("none-running", { status: "working" }),
];

const TREE: HierarchyTree = {
  ceo: { id: "ceo", role: "ceo" },
  teams: [
    {
      id: "t1",
      name: "Backend",
      project_id: null,
      created_at: 1,
      lead: { id: "lead", role: "lead" },
      members: ["member-stopped", "member-asleep", "member-running"].map(
        (id) => ({ id, role: "member" }),
      ),
    },
  ],
  unassigned: [],
};

const building = buildBuilding({
  agents: AGENTS,
  tree: TREE,
  projects: [],
  projectChoice: null,
  search: "",
  needsYou: [],
});

const organization = buildOrganization({
  tree: TREE,
  agents: AGENTS,
  archivedAgents: [],
  projects: [],
  needsYouAgentIds: new Set(),
  projectChoice: null,
  search: "",
  statusFilter: "all",
  collapsedKeys: new Set(),
});

function desksWithFloor(): { desk: Desk; floor: Floor }[] {
  return building.floors.flatMap((floor) =>
    [...(floor.lead === null ? [] : [floor.lead]), ...floor.others].map(
      (desk) => ({ desk, floor }),
    ),
  );
}

describe("deskActionRow", () => {
  test("every agent state has the Organization row's menu (SC-001)", () => {
    const desks = desksWithFloor();
    expect(desks).toHaveLength(AGENTS.length);
    for (const { desk, floor } of desks) {
      const row = organization.rows.find(
        (candidate) => candidate.agent?.id === desk.agentId,
      );
      expect(row).toBeDefined();
      expect(rowActions(deskActionRow(desk, floor))).toEqual(rowActions(row!));
    }
  });

  test("the place follows the desk's tag and floor, and nothing is archived", () => {
    const places = Object.fromEntries(
      desksWithFloor().map(({ desk, floor }) => [
        desk.agentId,
        deskActionRow(desk, floor),
      ]),
    );
    expect(places["ceo"].place).toBe("ceo");
    expect(places["lead"].place).toBe("lead");
    expect(places["temp"].place).toBe("temp");
    expect(places["member-stopped"].place).toBe("member");
    expect(places["none-stopped"].place).toBe("none");
    expect(places["ceo"].archive).toBeNull();
  });
});
