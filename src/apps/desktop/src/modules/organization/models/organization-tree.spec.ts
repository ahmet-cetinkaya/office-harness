// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import type { Agent, ArchivedAgent, Project } from "../../agent";
import { readArchivedAgents } from "../../agent";
import type { HierarchyTree, HierarchyTreeTeam } from "../../hierarchy";
import {
  ARCHIVED_GROUP_KEY,
  buildOrganization,
  INITIAL_COLLAPSED_KEYS,
  type OrganizationInput,
  type OrganizationRow,
} from "./organization-tree";

let nextCreatedAt = 1;

function agent(
  id: string,
  projectId: string | null,
  overrides: Partial<Agent> = {},
): Agent {
  return {
    id,
    name: id,
    command: "claude",
    working_folder: "/work",
    project_id: projectId,
    machine_id: "m",
    status: "stopped",
    created_at: nextCreatedAt++,
    last_line: null,
    ...overrides,
  };
}

function temp(id: string, projectId: string | null, creator: string): Agent {
  return agent(id, projectId, { temp: { objective: "check", creator } });
}

function team(
  id: string,
  projectId: string | null,
  createdAt: number,
  leadId: string | null,
  memberIds: string[] = [],
): HierarchyTreeTeam {
  return {
    id,
    name: id,
    project_id: projectId,
    created_at: createdAt,
    lead: leadId === null ? null : { id: leadId, role: "lead" },
    members: memberIds.map((memberId) => ({ id: memberId, role: "member" })),
  };
}

const PROJECTS: Project[] = [
  { id: "p-web", name: "web", folder: "/web" },
  { id: "p-api", name: "Api", folder: "/api" },
  { id: "p-docs", name: "docs", folder: "/docs" },
];

/** In order of creation; see the expected tree in the first test. */
const AGENTS: Agent[] = [
  agent("ceo", null),
  agent("wl", "p-web"),
  agent("wm1", "p-web"),
  agent("wm2", "p-web"),
  agent("w2l", "p-web"),
  agent("al", "p-api"),
  agent("am", "p-web"),
  agent("lw", "p-web"),
  agent("ln", null),
  temp("tm", "p-web", "wm1"),
  temp("tt", "p-web", "tm"),
  temp("tu", "p-api", "user"),
  temp("tl", "p-web", "wl"),
  agent("fl", null),
];

/** The tree answer lists a temp under a lead as a member, as the server does. */
const TREE: HierarchyTree = {
  ceo: { id: "ceo", role: "ceo" },
  teams: [
    team("t-web", "p-web", 100, "wl", ["wm2", "wm1", "tl"]),
    team("t-web2", "p-web", 200, "w2l"),
    team("t-api", "p-api", 50, "al", ["am"]),
    team("t-free", null, 10, "fl"),
  ],
  unassigned: [
    { id: "lw", role: null },
    { id: "ln", role: null },
    { id: "tu", role: null },
  ],
};

function build(overrides: Partial<OrganizationInput> = {}) {
  return buildOrganization({
    tree: TREE,
    agents: AGENTS,
    archivedAgents: [],
    projects: PROJECTS,
    needsYouAgentIds: new Set(),
    projectChoice: null,
    search: "",
    statusFilter: "all",
    collapsedKeys: new Set(),
    ...overrides,
  });
}

function shape(rows: OrganizationRow[]): string[] {
  return rows.map((row) => `${"  ".repeat(row.level - 1)}${row.key}`);
}

function rowOf(rows: OrganizationRow[], key: string): OrganizationRow {
  const row = rows.find((candidate) => candidate.key === key);
  if (row === undefined) throw new Error(`no row ${key}`);
  return row;
}

function archived(
  id: string,
  projectId: string | null,
  role: ArchivedAgent["archive"]["last_place"]["role"] = "member",
): ArchivedAgent {
  return {
    ...agent(id, projectId),
    archive: {
      at: 1,
      by: "user",
      set_id: "set-1",
      last_place: {
        role,
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: projectId,
      },
    },
  };
}

/** Three archived agents, listed out of order and with mixed case. */
const ARCHIVED: ArchivedAgent[] = [
  archived("bo", "p-web"),
  archived("Zed", "p-api", "lead"),
  archived("ann", null),
];

/** What a new window shows: the Archived group collapsed. */
function buildNewWindow(overrides: Partial<OrganizationInput> = {}) {
  return build({
    archivedAgents: ARCHIVED,
    collapsedKeys: new Set(INITIAL_COLLAPSED_KEYS),
    ...overrides,
  });
}

function withStatus(
  agents: readonly Agent[],
  statusById: Record<string, string>,
): Agent[] {
  return agents.map((known) => ({
    ...known,
    status: statusById[known.id] ?? known.status,
  }));
}

describe("organization tree order (FR-001)", () => {
  test("shows the CEO, the projects by name, the teams newest first, temps nested, and the groups last", () => {
    expect(shape(build().rows)).toEqual([
      "agent:ceo",
      "project:p-api",
      "  team:t-api",
      "    agent:al",
      "    agent:am",
      "  no-team:p-api",
      "    agent:tu",
      "project:p-docs",
      "project:p-web",
      "  team:t-web2",
      "    agent:w2l",
      "  team:t-web",
      "    agent:wl",
      "      agent:tl",
      "    agent:wm1",
      "      agent:tm",
      "        agent:tt",
      "    agent:wm2",
      "  no-team:p-web",
      "    agent:lw",
      "no-project",
      "  team:t-free",
      "    agent:fl",
      "  no-team:none",
      "    agent:ln",
    ]);
  });

  test("says the place of each agent row", () => {
    const { rows } = build();
    const placeOf = (key: string) => rowOf(rows, key).place;

    expect(placeOf("agent:ceo")).toBe("ceo");
    expect(placeOf("agent:wl")).toBe("lead");
    expect(placeOf("agent:wm1")).toBe("member");
    expect(placeOf("agent:tl")).toBe("temp");
    expect(placeOf("agent:tu")).toBe("temp");
    expect(placeOf("agent:lw")).toBe("none");
  });

  test("names the agent above each agent: the CEO for a lead, the lead for a member, the maker for a temp", () => {
    const { rows } = build();
    const parentOf = (key: string) => rowOf(rows, key).parentAgentId;

    expect(parentOf("agent:ceo")).toBeNull();
    expect(parentOf("agent:wl")).toBe("ceo");
    expect(parentOf("agent:wm1")).toBe("wl");
    expect(parentOf("agent:tt")).toBe("tm");
    expect(parentOf("agent:lw")).toBeNull();
    expect(parentOf("agent:tu")).toBeNull();
  });

  test("marks a team agent from another project and no one else", () => {
    const crossKeys = build()
      .rows.filter((row) => row.isCrossProject)
      .map((row) => row.key);

    expect(crossKeys).toEqual(["agent:am"]);
  });

  test("puts a temp whose maker is gone, or whose makers loop, in the No team group", () => {
    const agents = [
      ...AGENTS,
      temp("orphan", "p-web", "gone"),
      temp("loop-a", "p-web", "loop-b"),
      temp("loop-b", "p-web", "loop-a"),
      temp("under-loop", "p-web", "loop-a"),
    ];

    const { rows } = build({ agents });
    const noTeam = rows.filter((row) => row.parentKey === "no-team:p-web");

    expect(noTeam.map((row) => row.key)).toEqual([
      "agent:lw",
      "agent:orphan",
      "agent:loop-a",
      "agent:loop-b",
    ]);
    expect(rowOf(rows, "agent:under-loop").parentKey).toBe("agent:loop-a");
  });

  test("shows an agent the tree answer does not hold yet in the No team group", () => {
    const { rows } = build({ agents: [...AGENTS, agent("new", "p-api")] });

    expect(rowOf(rows, "agent:new").parentKey).toBe("no-team:p-api");
  });

  test("leaves out a tree entry whose agent is gone", () => {
    const agents = AGENTS.filter((known) => known.id !== "wm2");

    expect(build({ agents }).rows.some((row) => row.key === "agent:wm2")).toBe(
      false,
    );
  });

  test("shows no No project group while it holds no rows", () => {
    const tree = { ...TREE, teams: TREE.teams.slice(0, 3) };
    const agents = AGENTS.filter(
      (known) => known.id !== "ln" && known.id !== "fl",
    );

    expect(build({ tree, agents }).rows.map((row) => row.key)).not.toContain(
      "no-project",
    );
  });
});

describe("organization tree for one project (FR-001)", () => {
  test("shows another project only above an agent of the choice and counts only the choice", () => {
    const { rows } = build({ projectChoice: "p-web" });

    expect(shape(rows)).toEqual([
      "project:p-api",
      "  team:t-api",
      "    agent:am",
      "project:p-web",
      "  team:t-web2",
      "    agent:w2l",
      "  team:t-web",
      "    agent:wl",
      "      agent:tl",
      "    agent:wm1",
      "      agent:tm",
      "        agent:tt",
      "    agent:wm2",
      "  no-team:p-web",
      "    agent:lw",
    ]);
    expect(rowOf(rows, "project:p-api").counts?.agents).toBe(1);
    expect(rowOf(rows, "team:t-api").counts?.agents).toBe(1);
  });

  test("treats a chosen project that is gone as all projects", () => {
    expect(shape(build({ projectChoice: "p-gone" }).rows)).toEqual(
      shape(build().rows),
    );
  });
});

describe("organization counts (FR-001, A-7)", () => {
  const agents = withStatus(AGENTS, {
    wl: "working",
    tm: "waiting_for_input",
    al: "starting",
    lw: "asleep",
  });
  const needsYouAgentIds = new Set(["tt", "am"]);

  test("counts the agents, the running agents, and the agents with an item under each place", () => {
    const { rows } = build({ agents, needsYouAgentIds });

    expect(rowOf(rows, "project:p-web").counts).toEqual({
      agents: 8,
      running: 2,
      needsYou: 1,
    });
    expect(rowOf(rows, "team:t-web").counts).toEqual({
      agents: 6,
      running: 2,
      needsYou: 1,
    });
    expect(rowOf(rows, "project:p-docs").counts).toEqual({
      agents: 0,
      running: 0,
      needsYou: 0,
    });
    expect(rowOf(rows, "no-team:p-web").counts?.agents).toBe(1);
    expect(rowOf(rows, "agent:wl").counts).toBeNull();
    expect(rowOf(rows, "agent:tt").needsYou).toBe(true);
  });

  test("keeps the counts while the person searches and filters", () => {
    const { rows } = build({
      agents,
      needsYouAgentIds,
      search: "tt",
      statusFilter: "needs_you",
    });

    expect(rowOf(rows, "project:p-web").counts?.agents).toBe(8);
    expect(rowOf(rows, "team:t-web").counts?.running).toBe(2);
  });

  test("counts each filter choice with the search", () => {
    expect(build({ agents, needsYouAgentIds }).filterCounts).toEqual({
      all: 14,
      running: 3,
      needs_you: 2,
    });
    expect(
      build({ agents, needsYouAgentIds, search: "T" }).filterCounts,
    ).toEqual({ all: 4, running: 1, needs_you: 1 });
    expect(
      build({ agents, needsYouAgentIds, projectChoice: "p-api" }).filterCounts,
    ).toEqual({ all: 2, running: 1, needs_you: 0 });
  });
});

describe("organization search and filter (FR-002)", () => {
  test("shows the agents whose name holds the search, ignoring case, with the rows above them", () => {
    const { rows, isNoMatch } = build({ search: " TM " });

    expect(shape(rows)).toEqual([
      "project:p-web",
      "  team:t-web",
      "    agent:wm1",
      "      agent:tm",
    ]);
    expect(isNoMatch).toBe(false);
  });

  test("shows the running agents for Running and the agents with an item for Needs you", () => {
    const agents = withStatus(AGENTS, { ceo: "working", ln: "starting" });

    expect(shape(build({ agents, statusFilter: "running" }).rows)).toEqual([
      "agent:ceo",
      "no-project",
      "  no-team:none",
      "    agent:ln",
    ]);
    expect(
      shape(
        build({ needsYouAgentIds: new Set(["fl"]), statusFilter: "needs_you" })
          .rows,
      ),
    ).toEqual(["no-project", "  team:t-free", "    agent:fl"]);
  });

  test("shows the CEO row by the same rule as other agent rows", () => {
    expect(build({ search: "ceo" }).rows.map((row) => row.key)).toEqual([
      "agent:ceo",
    ]);
    expect(build({ search: "wl" }).rows.map((row) => row.key)).not.toContain(
      "agent:ceo",
    );
  });

  test("shows every project and team row of the choice while the search is empty and the filter is All", () => {
    const keys = (input: Partial<OrganizationInput>) =>
      build(input).rows.map((row) => row.key);

    expect(keys({})).toContain("project:p-docs");
    expect(keys({ projectChoice: "p-docs" })).toEqual(["project:p-docs"]);
    expect(keys({ search: "wl" })).not.toContain("project:p-docs");
  });

  test("expands every row above a match whatever its collapsed state, and keeps the person's state after", () => {
    const collapsedKeys = new Set(["project:p-web", "agent:wm1"]);

    const searched = build({ search: "tt", collapsedKeys }).rows;
    const cleared = build({ collapsedKeys }).rows;

    expect(searched.every((row) => !row.hasRows || row.isExpanded)).toBe(true);
    expect(rowOf(searched, "agent:tt").level).toBe(5);
    expect(rowOf(cleared, "project:p-web").isExpanded).toBe(false);
    expect(cleared.some((row) => row.parentKey === "project:p-web")).toBe(
      false,
    );
  });

  test("is browsing only without a search and with the filter on All, so collapse keys wait until then", () => {
    expect(build({}).isBrowsing).toBe(true);
    expect(build({ search: "ana" }).isBrowsing).toBe(false);
    expect(build({ statusFilter: "running" }).isBrowsing).toBe(false);
  });

  test("says that no agent matches while the search and the filter hide every agent", () => {
    expect(build({ search: "nobody" }).isNoMatch).toBe(true);
    expect(build({ search: "nobody" }).rows).toEqual([]);
    expect(build({ statusFilter: "running" }).isNoMatch).toBe(true);
    expect(build({ projectChoice: "p-docs" }).isNoMatch).toBe(false);
  });
});

describe("organization tree item state (FR-008)", () => {
  test("gives each row its true level, its position among its shown siblings, and the set size", () => {
    const { rows } = build();
    const position = (key: string) => {
      const row = rowOf(rows, key);
      return [row.level, row.position, row.setSize];
    };

    expect(position("agent:ceo")).toEqual([1, 1, 5]);
    expect(position("no-project")).toEqual([1, 5, 5]);
    expect(position("team:t-web")).toEqual([2, 2, 3]);
    expect(position("agent:wm2")).toEqual([3, 3, 3]);
    expect(position("agent:tt")).toEqual([5, 1, 1]);
  });

  test("gives an expanded state only to rows with shown rows below them", () => {
    const { rows } = build({ collapsedKeys: new Set(["team:t-api"]) });

    expect(rowOf(rows, "team:t-api")).toMatchObject({
      hasRows: true,
      isExpanded: false,
    });
    expect(rowOf(rows, "agent:wm1")).toMatchObject({
      hasRows: true,
      isExpanded: true,
    });
    expect(rowOf(rows, "project:p-docs")).toMatchObject({
      hasRows: false,
      isExpanded: false,
    });
  });
});

describe("organization build time (SC-008)", () => {
  test("builds 200 agents in under 50 ms", () => {
    const projects = Array.from({ length: 5 }, (_, index) => ({
      id: `p${index}`,
      name: `Project ${index}`,
      folder: `/p${index}`,
    }));
    const agents: Agent[] = [agent("big-ceo", null)];
    const teams: HierarchyTreeTeam[] = [];
    for (let teamIndex = 0; teamIndex < 18; teamIndex += 1) {
      const projectId = `p${teamIndex % 5}`;
      const lead = agent(`lead${teamIndex}`, projectId);
      const members = Array.from({ length: 7 }, (_, memberIndex) =>
        agent(`m${teamIndex}-${memberIndex}`, projectId),
      );
      const temps = members
        .slice(0, 2)
        .map((member) => temp(`t-${member.id}`, projectId, member.id));
      agents.push(lead, ...members, ...temps);
      teams.push(
        team(
          `team${teamIndex}`,
          projectId,
          teamIndex,
          lead.id,
          members.map((member) => member.id),
        ),
      );
    }
    agents.push(
      ...Array.from({ length: 19 }, (_, index) => agent(`loose${index}`, null)),
    );
    expect(agents.length).toBe(200);

    const started = performance.now();
    const { rows } = buildOrganization({
      tree: { ceo: { id: "big-ceo", role: "ceo" }, teams, unassigned: [] },
      agents,
      archivedAgents: [],
      projects,
      needsYouAgentIds: new Set(["m3-3"]),
      projectChoice: null,
      search: "",
      statusFilter: "all",
      collapsedKeys: new Set(),
    });
    const elapsed = performance.now() - started;

    expect(rows.filter((row) => row.kind === "agent").length).toBe(200);
    expect(elapsed).toBeLessThan(50);
  });
});

describe("the Archived group (0044/FR-005, MODIFIED 0040/FR-001)", () => {
  test("shows no group while nothing is archived", () => {
    expect(build().rows.some((row) => row.kind === "archived")).toBe(false);
  });

  test("shows the group last at level 1, collapsed in a new window, with the number of archived agents", () => {
    const { rows } = buildNewWindow();
    const group = rows[rows.length - 1];

    expect(group.key).toBe(ARCHIVED_GROUP_KEY);
    expect(group).toMatchObject({
      kind: "archived",
      level: 1,
      hasRows: true,
      isExpanded: false,
      parentKey: null,
    });
    expect(group.counts?.agents).toBe(3);
    expect(rows.some((row) => row.key.startsWith("archived-agent:"))).toBe(
      false,
    );
  });

  test("lists the archived agents under the open group sorted by name without regard to case", () => {
    const { rows } = buildNewWindow({ collapsedKeys: new Set() });

    expect(shape(rows).slice(-4)).toEqual([
      ARCHIVED_GROUP_KEY,
      "  archived-agent:ann",
      "  archived-agent:bo",
      "  archived-agent:Zed",
    ]);
    expect(rowOf(rows, "archived-agent:Zed")).toMatchObject({
      kind: "agent",
      level: 2,
      place: "lead",
      parentKey: ARCHIVED_GROUP_KEY,
    });
    expect(rowOf(rows, "archived-agent:bo").archive).not.toBeNull();
  });

  test("keeps the group last after the No project group", () => {
    const keys = buildNewWindow().rows.map((row) => row.key);

    expect(keys.indexOf("no-project")).toBeGreaterThan(-1);
    expect(keys.indexOf(ARCHIVED_GROUP_KEY)).toBeGreaterThan(
      keys.indexOf("no-project"),
    );
  });

  test("counts only the archived agents of the project choice and hides the group when none is left", () => {
    const web = buildNewWindow({ projectChoice: "p-web" });
    expect(rowOf(web.rows, ARCHIVED_GROUP_KEY).counts?.agents).toBe(1);

    const docs = buildNewWindow({ projectChoice: "p-docs" });
    expect(docs.rows.some((row) => row.kind === "archived")).toBe(false);
  });

  test("leaves archived agents out of every count and of the status filter (US2 scenario 1)", () => {
    const plain = build();
    const withArchive = buildNewWindow();

    expect(withArchive.filterCounts).toEqual(plain.filterCounts);
    for (const key of ["project:p-web", "project:p-api", "team:t-web"]) {
      expect(rowOf(withArchive.rows, key).counts).toEqual(
        rowOf(plain.rows, key).counts,
      );
    }
  });

  test("hides the group under the filters Running and Needs you", () => {
    for (const statusFilter of ["running", "needs_you"] as const) {
      const { rows } = buildNewWindow({
        statusFilter,
        agents: withStatus(AGENTS, { wl: "working" }),
        needsYouAgentIds: new Set(["wl"]),
      });

      expect(rows.some((row) => row.kind === "archived")).toBe(false);
      expect(rows.some((row) => row.key.startsWith("archived-agent:"))).toBe(
        false,
      );
    }
  });

  test("a search that an archived name holds expands the group and shows that agent only (US2 scenario 2)", () => {
    const { rows } = buildNewWindow({ search: "ZED" });

    expect(shape(rows)).toEqual([ARCHIVED_GROUP_KEY, "  archived-agent:Zed"]);
    expect(rows[0].isExpanded).toBe(true);
  });

  test("a search that only an archived name holds is not a no-match state", () => {
    expect(buildNewWindow({ search: "ann" }).isNoMatch).toBe(false);
    expect(buildNewWindow({ search: "nobody" }).isNoMatch).toBe(true);
  });

  test("a search that no archived name holds leaves the group out", () => {
    const { rows } = buildNewWindow({ search: "wl" });

    expect(rows.some((row) => row.kind === "archived")).toBe(false);
  });

  test("the person's expand shows the agents while browsing", () => {
    expect(buildNewWindow({ collapsedKeys: new Set() }).rows).toHaveLength(
      build().rows.length + 4,
    );
  });

  test("shows an archived agent whose place the office could not read, without a role", () => {
    const [unplaced] = readArchivedAgents([
      {
        ...agent("unplaced", null),
        archive: { at: 1, by: "user", set_id: "set-1", last_place: null },
      },
    ]);

    const docs = build({
      archivedAgents: unplaced === undefined ? [] : [unplaced],
    });

    expect(rowOf(docs.rows, "archived-agent:unplaced")).toMatchObject({
      place: "none",
    });
  });
});

describe("a team without a lead (0098/FR-003)", () => {
  const treeWith = (ceo: HierarchyTree["ceo"]): HierarchyTree => ({
    ceo,
    teams: [
      team("t-new", "p-web", 300, null, ["wm1"]),
      team("t-empty", null, 400, null),
    ],
    unassigned: [],
  });
  const agents = [agent("ceo", null), agent("wm1", "p-web")];

  test("says so on its row, and its member has the CEO as the parent", () => {
    const { rows } = build({ agents, tree: treeWith(TREE.ceo) });
    expect(rowOf(rows, "team:t-new").hasNoLead).toBe(true);
    expect(rowOf(rows, "agent:wm1").parentAgentId).toBe("ceo");
    expect(rowOf(rows, "project:p-web").hasNoLead).toBe(false);
  });

  test("its member has no parent agent while the office has no CEO", () => {
    const { rows } = build({ agents: [agents[1]], tree: treeWith(null) });
    expect(rowOf(rows, "agent:wm1").parentAgentId).toBeNull();
  });

  test("shows without agents and without a project while all projects show", () => {
    const keysIn = (overrides: Partial<OrganizationInput>) =>
      build({ agents, tree: treeWith(TREE.ceo), ...overrides }).rows.map(
        (row) => row.key,
      );
    expect(keysIn({})).toContain("team:t-empty");
    expect(keysIn({ projectChoice: "p-web" })).not.toContain("team:t-empty");
    expect(keysIn({ search: "wm1" })).not.toContain("team:t-empty");
  });
});
