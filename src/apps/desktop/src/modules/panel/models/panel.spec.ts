// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchivedAgent } from "../../agent";
import type { HierarchyTree } from "../../hierarchy";
import { readConfirmations } from "../../needs-you";
import {
  agentHierarchy,
  hierarchyText,
  isEmptyProject,
  offersKeepAwakeSwitch,
  needsYouConfirmationRowsOf,
  needsYouRowsOf,
  projectNameOf,
  visibleAgents,
} from "./panel";

function agent(id: string, overrides: Partial<Agent> = {}): Agent {
  return {
    id,
    name: `Agent ${id}`,
    command: "claude",
    working_folder: "/work",
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 1,
    last_line: null,
    ...overrides,
  };
}

const PROJECTS = [
  { id: "p-site", name: "Site", folder: "/work/site" },
  { id: "p-api", name: "Api", folder: "/work/api" },
];

describe("panel list", () => {
  test("all projects shows the agents of every project and the no-project agents", () => {
    const agents = [
      agent("a", { project_id: "p-site" }),
      agent("b", { project_id: null }),
      agent("c", { project_id: "p-api" }),
    ];
    expect(visibleAgents(agents, null).map((entry) => entry.id)).toEqual([
      "a",
      "b",
      "c",
    ]);
  });

  test("one project shows only its own agents", () => {
    const agents = [
      agent("a", { project_id: "p-site" }),
      agent("b", { project_id: null }),
      agent("c", { project_id: "p-api" }),
    ];
    expect(visibleAgents(agents, "p-site").map((entry) => entry.id)).toEqual([
      "a",
    ]);
  });

  test("a no-project agent never shows under one project", () => {
    const agents = [agent("b", { project_id: null })];
    expect(visibleAgents(agents, "p-site")).toEqual([]);
    expect(visibleAgents(agents, null)).toHaveLength(1);
  });

  test("an empty project is named, an empty choice under all projects is not", () => {
    expect(isEmptyProject(PROJECTS, [], "p-site")).toBe(true);
    expect(isEmptyProject(PROJECTS, [agent("a")], "p-site")).toBe(false);
    expect(isEmptyProject(PROJECTS, [], null)).toBe(false);
    expect(isEmptyProject(PROJECTS, [], "p-gone")).toBe(false);
  });

  test("the project name comes from the agent's project, or not at all", () => {
    expect(projectNameOf(agent("a", { project_id: "p-api" }), PROJECTS)).toBe(
      "Api",
    );
    expect(projectNameOf(agent("b"), PROJECTS)).toBeNull();
  });

  test("the hierarchy gives the role, and the team name for a team agent", () => {
    const tree: HierarchyTree = {
      ceo: { id: "ceo", role: "ceo" },
      teams: [
        {
          id: "t",
          name: "Backend",
          project_id: null,
          created_at: 1,
          lead: { id: "lead", role: "lead" },
          members: [{ id: "member", role: "member" }],
        },
      ],
      unassigned: [{ id: "outside", role: null }],
    };
    expect(agentHierarchy(tree, "ceo")).toEqual({
      role: "ceo",
      teamName: null,
    });
    expect(agentHierarchy(tree, "lead")).toEqual({
      role: "lead",
      teamName: "Backend",
    });
    expect(agentHierarchy(tree, "member")).toEqual({
      role: "member",
      teamName: "Backend",
    });
    expect(agentHierarchy(tree, "outside")).toEqual({
      role: null,
      teamName: null,
    });
    expect(agentHierarchy(tree, "nobody")).toEqual({
      role: null,
      teamName: null,
    });
  });

  test("the hierarchy line reads as text, or is empty outside the hierarchy", () => {
    expect(hierarchyText({ role: "ceo", teamName: null })).toBe("CEO");
    expect(hierarchyText({ role: "lead", teamName: "Backend" })).toBe(
      "team lead, Backend",
    );
    expect(hierarchyText({ role: null, teamName: null })).toBe("");
  });

  test("the keep-awake switch is offered for a CEO only (0088, FR-001)", () => {
    expect(offersKeepAwakeSwitch({ role: "ceo", teamName: null })).toBe(true);
    expect(offersKeepAwakeSwitch({ role: "lead", teamName: "Backend" })).toBe(
      false,
    );
    expect(offersKeepAwakeSwitch({ role: "member", teamName: "Backend" })).toBe(
      false,
    );
    expect(offersKeepAwakeSwitch({ role: null, teamName: null })).toBe(false);
  });

  test("a Needs you item shows a row with its agent's name and project, and the item of a deleted agent shows none", () => {
    const item = (agentId: string) => ({
      agent_id: agentId,
      kind: "waiting_for_input" as const,
      detail: null,
      first_event_at: 0,
      latest_at: 0,
      origin_notification_id: null,
      report: null,
    });
    const rows = needsYouRowsOf(
      [item("a"), item("gone")],
      60_000,
      [agent("a", { name: "Ada", project_id: "p-site" })],
      PROJECTS,
    );

    expect(rows.map((row) => [row.agentName, row.projectName])).toEqual([
      ["Ada", "Site"],
    ]);
  });
});

describe("confirmation rows", () => {
  test("an archived agent and an active agent are named, not read as gone", () => {
    const archived = {
      ...agent("old", { name: "Cy" }),
      archive: {},
    } as unknown as ArchivedAgent;
    const [row] = needsYouConfirmationRowsOf(
      readConfirmations({
        items: [
          {
            kind: "confirmation",
            item_id: "i1",
            asker_id: "a",
            asker_name: "Ada",
            action: "restore_agent",
            state: "open",
            created_at: 1,
            target_name: "Cy",
            expected_agent_ids: ["old", "live", "missing"],
          },
        ],
      }),
      60_000,
      [agent("live", { name: "Bo" })],
      [archived],
      new Map(),
    );

    expect(row.alsoLines).toEqual([
      "Also restores agents: Cy, Bo, an agent that is gone",
    ]);
  });
});
