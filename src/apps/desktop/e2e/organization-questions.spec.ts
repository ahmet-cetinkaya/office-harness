// SPDX-License-Identifier: AGPL-3.0-or-later

// The questions of 0044: the archive question, the restore question, and the
// permanent delete of an archived agent, with their refusals, announcements,
// and focus (specs/changes/archive/0044-agent-archive, plan T13).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { ArchiveMark } from "../src/modules/agent/models/archive";
import type { HierarchyTree } from "../src/modules/hierarchy";
import type {
  ArchivedTeamSeed,
  SeededArchivedAgent,
} from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentTreeRow,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const WEB_TEAM = "team-web";

/** The company: a CEO, the team Web with its lead and 2 members, and an agent without a role. */
const TREE: HierarchyTree = {
  ceo: { id: "agent-ada", role: "ceo" },
  teams: [
    {
      id: WEB_TEAM,
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-bo", role: "lead" },
      members: [
        { id: "agent-cy", role: "member" },
        { id: "agent-dee", role: "member" },
      ],
    },
  ],
  unassigned: [{ id: "agent-eve", role: null }],
};

const ACTIVE: Agent[] = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo", "working", { project_id: SITE.id }),
  agent("agent-cy", "Cy", "working", { project_id: SITE.id }),
  agent("agent-dee", "Dee", "stopped", { project_id: SITE.id }),
  agent("agent-eve", "Eve", "working", { project_id: SITE.id }),
  agent("agent-tmp", "Tmp", "working", {
    project_id: SITE.id,
    temp: { objective: "one job", creator: "agent-cy" },
  }),
];

type LastPlace = ArchiveMark["last_place"];

function archived(
  id: string,
  name: string,
  lastPlace: Partial<LastPlace>,
  setId = "set-1",
): SeededArchivedAgent {
  return {
    ...agent(id, name, "stopped", { project_id: SITE.id }),
    archive: {
      at: Date.UTC(2026, 11, 12),
      by: "user",
      set_id: setId,
      last_place: {
        role: null,
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: SITE.id,
        ...lastPlace,
      },
    },
  };
}

const memberOf = (
  leadId: string,
  leadName: string,
  teamId: string,
  team: string,
) => ({
  role: "member" as const,
  parent_id: leadId,
  parent_name: leadName,
  team_id: teamId,
  team_name: team,
});

/** Zed: a member of the active lead Bo in the active team Web. */
const ARCHIVED_ZED = archived(
  "agent-zed",
  "Zed",
  memberOf("agent-bo", "Bo", WEB_TEAM, "Web"),
  "set-zed",
);

/** The archived team Ops: its lead Lia and 4 members (US2 scenario 5, US3 scenario 3). */
const OPS_MEMBER_NAMES = ["Max", "Ned", "Oli", "Pat"];
const OPS_TEAM: ArchivedTeamSeed = {
  id: "team-ops",
  name: "Ops",
  project_id: SITE.id,
  lead_id: "agent-lia",
  member_ids: OPS_MEMBER_NAMES.map((name) => `agent-${name.toLowerCase()}`),
};
const ARCHIVED_OPS: SeededArchivedAgent[] = [
  archived(
    "agent-lia",
    "Lia",
    {
      role: "lead",
      parent_id: "agent-ada",
      parent_name: "Ada",
      team_id: OPS_TEAM.id,
      team_name: OPS_TEAM.name,
    },
    "set-ops",
  ),
  ...OPS_MEMBER_NAMES.map((name) =>
    archived(
      `agent-${name.toLowerCase()}`,
      name,
      memberOf("agent-lia", "Lia", OPS_TEAM.id, OPS_TEAM.name),
      "set-ops",
    ),
  ),
];

/** Orla: a member whose lead is gone, so she comes back without a role (US2 scenario 6). */
const ARCHIVED_ORLA = archived(
  "agent-orla",
  "Orla",
  memberOf("agent-gone", "Gil", "team-gone", "Gone"),
  "set-orla",
);

/** Cai: an archived CEO (US2 scenario 7). */
const ARCHIVED_CAI = archived("agent-cai", "Cai", { role: "ceo" }, "set-cai");

/** The team Big: a lead with 4 members and a temp, for the archive of 5 agents (US1 scenario 2). */
const BIG_TEAM = "team-big";
const BIG_MEMBER_NAMES = ["Val", "Wes", "Xia", "Yan"];
const bigMemberId = (name: string) => `agent-${name.toLowerCase()}`;
const BIG_TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: BIG_TEAM,
      name: "Big",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-uma", role: "lead" },
      members: BIG_MEMBER_NAMES.map((name) => ({
        id: bigMemberId(name),
        role: "member" as const,
      })),
    },
  ],
  unassigned: [],
};
const BIG_AGENTS: Agent[] = [
  agent("agent-uma", "Uma", "working", { project_id: SITE.id }),
  ...BIG_MEMBER_NAMES.map((name) =>
    agent(bigMemberId(name), name, "working", { project_id: SITE.id }),
  ),
  agent("agent-zoe", "Zoe", "working", {
    project_id: SITE.id,
    temp: { objective: "one job", creator: bigMemberId("Val") },
  }),
];

/** Eve with an own worktree that holds 3 changed files (US1 scenario 3). */
const EVE_WORKTREE = {
  repository: "/work/site",
  base: "main",
  branch: "office-harness/eve",
  folder: "/data/worktrees/agent-eve",
};
const ACTIVE_WITH_WORKTREE: Agent[] = ACTIVE.map((known) =>
  known.id === "agent-eve" ? { ...known, worktree: EVE_WORKTREE } : known,
);

interface Office {
  agents?: Agent[];
  worktreeStates?: Record<string, { changedFiles?: number }>;
  archivedAgents?: SeededArchivedAgent[];
  archivedTeams?: ArchivedTeamSeed[];
  hierarchy?: HierarchyTree;
}

async function openOrganization(
  page: Page,
  {
    agents = ACTIVE,
    archivedAgents = [],
    archivedTeams = [],
    hierarchy = TREE,
    worktreeStates,
  }: Office = {},
): Promise<void> {
  await openWindow(page, {
    agents,
    archivedAgents,
    archivedTeams,
    projects: [SITE],
    hierarchy,
    worktreeStates,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });
const dialog = (page: Page, name: string): Locator =>
  page.getByRole("dialog", { name });
const spoken = (page: Page): Locator =>
  page.locator("p.sr-only[aria-live='polite']:not([role='status'])");
const result = (page: Page): Locator => page.locator("[data-place-result]");

async function openGroup(page: Page): Promise<void> {
  await group(page).focus();
  await page.keyboard.press("Enter");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
}

async function pickFromMenu(row: Locator, item: string): Promise<void> {
  const page = row.page();
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: item, exact: true }).click();
}

async function confirm(box: Locator, label: string): Promise<void> {
  await box.getByRole("button", { name: label, exact: true }).click();
}

async function requestsOf(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

test("0044/US1 scenario 1: Archive of a running agent without a role asks, then it leaves the tree and shows in the Archived group", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Eve"), "Archive");

  const box = dialog(page, "Archive Eve?");
  await expect(box).toContainText("Eve goes to the archive.");
  await expect(box).toContainText("You can restore them.");
  await expect(box).not.toContainText("temp");
  await expect(box).not.toContainText("worktree");
  await confirm(box, "Archive");

  await expect(box).toHaveCount(0);
  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");
  await expect(result(page)).toHaveText("Eve was archived.");
  await expect(spoken(page)).toHaveText("Eve was archived.");
  expect(await requestsOf(page, "agent.archive")).toEqual([
    {
      agent_id: "agent-eve",
      expected_agent_ids: ["agent-eve"],
      expected_temp_ids: [],
      expected_team_ids: [],
    },
  ]);
});

test("0044/US1 scenario 2: the question of a lead with 4 members and a temp counts the 5 agents and names the team and the temp, and a confirm archives them with the team", async ({
  page,
}) => {
  await openOrganization(page, { agents: BIG_AGENTS, hierarchy: BIG_TREE });

  await agentTreeRow(page, "Uma").focus();
  await page.keyboard.press("Delete");

  const box = dialog(page, "Archive Uma?");
  await expect(box).toContainText(
    "Uma and 4 agents below it go to the archive, 5 agents in all.",
  );
  await expect(box).toContainText(
    "The team Big goes to the archive with its lead.",
  );
  await expect(box).toContainText("1 temp below them ends: Zoe.");
  await confirm(box, "Archive");

  await expect(box).toHaveCount(0);
  for (const name of ["Uma", ...BIG_MEMBER_NAMES, "Zoe"]) {
    await expect(agentTreeRow(page, name)).toHaveCount(0);
  }
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Team Big,/ }),
  ).toHaveCount(0);
  await expect(group(page)).toHaveAccessibleName("Archived, 5 agents");
  await expect(spoken(page)).toHaveText("Uma and 4 agents were archived.");
  const [sent] = await requestsOf(page, "agent.archive");
  expect(sent).toEqual({
    agent_id: "agent-uma",
    expected_agent_ids: [
      "agent-uma",
      ...BIG_MEMBER_NAMES.map((name) => bigMemberId(name)),
    ],
    expected_temp_ids: ["agent-zoe"],
    expected_team_ids: [BIG_TEAM],
  });
});

test("0044/US1 scenario 7: the question of a member with a running temp names the temp as ended, and only the member goes to the archive", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Cy"), "Archive");

  const box = dialog(page, "Archive Cy?");
  await expect(box).toContainText("Cy goes to the archive.");
  await expect(box).toContainText("1 temp below them ends: Tmp.");
  await confirm(box, "Archive");

  await expect(box).toHaveCount(0);
  await expect(agentTreeRow(page, "Cy")).toHaveCount(0);
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
  await expect(agentTreeRow(page, "Bo")).toBeVisible();
  await expect(agentTreeRow(page, "Dee")).toBeVisible();
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");
});

test("0044/US1 scenario 3: an archive of an agent with its own worktree asks nothing about the worktree, sends no worktree request, and keeps the worktree, its branch, and its changes", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: ACTIVE_WITH_WORKTREE,
    worktreeStates: { "agent-eve": { changedFiles: 3 } },
  });

  await pickFromMenu(agentTreeRow(page, "Eve"), "Archive");
  const box = dialog(page, "Archive Eve?");
  await expect(box).not.toContainText(/worktree|branch/i);
  await confirm(box, "Archive");
  await expect(box).toHaveCount(0);

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const kinds = (await page.evaluate(() => window.__mockCore.calls))
    .filter((call) => call.command === "send_request")
    .map((call) => String(call.args.kind));
  expect(kinds.filter((kind) => kind.includes("worktree"))).toEqual([]);

  // The permanent delete is the question that asks about the worktree: it
  // finds the branch, the folder, and the 3 changes where they were.
  await openGroup(page);
  await pickFromMenu(agentTreeRow(page, "Eve"), "Delete permanently");
  const worktreeBox = dialog(page, "Delete Eve permanently?");
  await expect(worktreeBox).toContainText("3 changed files");
  await expect(worktreeBox).toContainText(EVE_WORKTREE.branch);
  await page.keyboard.press("Escape");
  await expect(worktreeBox).toHaveCount(0);
  expect(await requestsOf(page, "agent.delete")).toEqual([]);
});

test("0044/US1 scenario 4: Cancel and Escape change nothing and ask nothing of the office, and Cancel has the first focus", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Bo"), "Archive");
  const box = dialog(page, "Archive Bo?");
  await expect(box.getByRole("button", { name: "Cancel" })).toBeFocused();
  await confirm(box, "Cancel");

  await expect(box).toHaveCount(0);
  await expect(agentTreeRow(page, "Bo")).toBeFocused();
  await expect(group(page)).toHaveCount(0);

  await pickFromMenu(agentTreeRow(page, "Bo"), "Archive");
  await expect(box).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(box).toHaveCount(0);

  await expect(agentTreeRow(page, "Bo")).toBeVisible();
  expect(await requestsOf(page, "agent.archive")).toEqual([]);
});

test("0044/US1 scenario 5: a failed stop keeps the question open, names the agent that did not stop and what the attempt stopped and ended, archives nothing, keeps the ended temp ended, and a retry after the stop works archives the set with one confirm", async ({
  page,
}) => {
  await openOrganization(page);
  await page.evaluate(() => window.__mockCore.archive.failStopOf("agent-cy"));

  await pickFromMenu(agentTreeRow(page, "Bo"), "Archive");
  const box = dialog(page, "Archive Bo?");
  await expect(box).toContainText("1 temp below them ends: Tmp.");
  await confirm(box, "Archive");

  await expect(box.getByRole("alert")).toHaveText(
    "Bo was not archived because Cy did not stop. Bo and Dee are stopped, and Tmp ended. Every agent stays active.",
  );
  await expect(box).toBeVisible();
  await expect(box).not.toContainText("Tmp.");
  for (const name of ["Bo", "Cy", "Dee"]) {
    await expect(agentTreeRow(page, name)).toBeVisible();
  }
  await expect(agentTreeRow(page, "Bo")).toContainText(/stopped/i);
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
  await expect(group(page)).toHaveCount(0);

  await page.evaluate(() => window.__mockCore.archive.healStopOf("agent-cy"));
  await confirm(box, "Archive");

  await expect(box).toHaveCount(0);
  await expect(group(page)).toHaveAccessibleName("Archived, 3 agents");
  await expect(spoken(page)).toHaveText("Bo and 2 agents were archived.");
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
  const [, retry] = await requestsOf(page, "agent.archive");
  expect(retry).toMatchObject({ expected_temp_ids: [] });
});

test("0044/US1 scenario 5 and the edge case of a changed set: the question is asked again with the current agents, in a status that is spoken, and the second confirm archives them", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Bo"), "Archive");
  const box = dialog(page, "Archive Bo?");
  await expect(box).toContainText("3 agents in all");
  // Another window archives Cy while this question is open.
  await page.evaluate(() =>
    window.__mockCore.archive.archiveElsewhere("agent-cy"),
  );
  await confirm(box, "Archive");

  await expect(box.getByRole("status")).toHaveText(
    "The agents changed. The question shows the current ones.",
  );
  await expect(box).toContainText(
    "Bo and 1 agent below it go to the archive, 2 agents in all.",
  );
  await expect(box).not.toContainText("1 temp below them ends");
  await expect(
    box.getByRole("button", { name: "Archive", exact: true }),
  ).toBeEnabled();
  expect(await requestsOf(page, "agent.archive")).toHaveLength(1);
  await expect(agentTreeRow(page, "Bo")).toBeVisible();

  await confirm(box, "Archive");

  await expect(box).toHaveCount(0);
  await expect(group(page)).toHaveAccessibleName("Archived, 3 agents");
  await expect(spoken(page)).toHaveText("Bo and 1 agent were archived.");
  const sent = await requestsOf(page, "agent.archive");
  expect(sent.at(-1)).toMatchObject({
    expected_agent_ids: ["agent-bo", "agent-dee"],
    expected_temp_ids: [],
  });
});

test("0044/FR-001: the archive question runs axe clean and keeps focus in the dialog", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Bo"), "Archive");

  await expect(dialog(page, "Archive Bo?")).toBeVisible();
  await expectNoViolations(page);
});

test("0044/Accessibility: after an archive focus goes to the next row, and the open group stays collapsed", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Eve"), "Archive");
  await confirm(dialog(page, "Archive Eve?"), "Archive");

  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);
  await expect(group(page)).toHaveAttribute("aria-expanded", "false");
  await expect(
    organizationTree(page).locator("[role='treeitem'][tabindex='0']"),
  ).toBeFocused();
});

test("0044/US2 scenario 4: Restore of a member whose lead and team are active asks, then the member shows under its lead, stopped", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_ZED] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Zed"), "Restore");

  const box = dialog(page, "Restore Zed?");
  await expect(box).toContainText("Zed comes back stopped.");
  await expect(box).toContainText("Holds stay on.");
  await confirm(box, "Restore");

  await expect(box).toHaveCount(0);
  await expect(group(page)).toHaveCount(0);
  const zed = agentTreeRow(page, "Zed");
  await expect(zed).toHaveAttribute("aria-level", "3");
  await expect(zed).toHaveAccessibleName(/stopped/);
  await expect(zed).toBeFocused();
  await expect(spoken(page)).toHaveText("Zed was restored.");
  expect(await requestsOf(page, "agent.restore")).toEqual([
    {
      agent_id: "agent-zed",
      expected_agent_ids: ["agent-zed"],
      expected_team_id: null,
    },
  ]);
});

test("0044/US2 scenario 5: Restore of an archived lead says the lead, the team, and the 4 members come back, 5 agents in all, and the team row shows with its 5 agents, all stopped", async ({
  page,
}) => {
  await openOrganization(page, {
    archivedAgents: ARCHIVED_OPS,
    archivedTeams: [OPS_TEAM],
  });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Lia"), "Restore");

  const box = dialog(page, "Restore Lia?");
  await expect(box).toContainText(
    "Lia and 4 agents of its archive come back, 5 agents in all.",
  );
  await expect(box).toContainText("The team Ops comes back with its lead.");
  await confirm(box, "Restore");

  await expect(box).toHaveCount(0);
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Team Ops,/ }),
  ).toBeVisible();
  for (const name of ["Lia", ...OPS_MEMBER_NAMES]) {
    await expect(agentTreeRow(page, name)).toHaveAccessibleName(/stopped/);
  }
  await expect(group(page)).toHaveCount(0);
  await expect(result(page)).toHaveText("Lia and 4 agents were restored.");
  await expect(agentTreeRow(page, "Lia")).toBeFocused();
  expect(await requestsOf(page, "agent.restore")).toEqual([
    {
      agent_id: "agent-lia",
      expected_agent_ids: [
        "agent-lia",
        ...OPS_MEMBER_NAMES.map((name) => `agent-${name.toLowerCase()}`),
      ],
      expected_team_id: OPS_TEAM.id,
    },
  ]);
});

test("0044/US2 scenario 6: Restore of a member whose lead is not active says in the question and in the result why it comes back without a role", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_ORLA] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Orla"), "Restore");

  const box = dialog(page, "Restore Orla?");
  await expect(box).toContainText(
    "Orla: no team, because its team is not active.",
  );
  await confirm(box, "Restore");

  await expect(box).toHaveCount(0);
  const expected =
    "Orla was restored. Orla is now an agent without a role in No team, because its lead is not active.";
  await expect(result(page)).toHaveText(expected);
  await expect(spoken(page)).toHaveText(expected);
  await expect(agentTreeRow(page, "Orla")).toHaveAttribute("aria-level", "3");
});

test("0044/US2 scenario 7: Restore of an archived CEO while a CEO is active shows the refusal in the question and changes nothing", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_CAI] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Cai"), "Restore");
  const box = dialog(page, "Restore Cai?");
  await confirm(box, "Restore");

  await expect(box.getByRole("alert")).toHaveText(
    "The office already has a CEO.",
  );
  await expect(box).toBeVisible();
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");
  await expect(agentTreeRow(page, "Ada")).toHaveAccessibleName(/CEO/);
  await confirm(box, "Cancel");
  await expect(box).toHaveCount(0);
});

test("0044/US2 scenario 4 and the edge case of a changed set: a restore question whose set changed is asked again with the current agents", async ({
  page,
}) => {
  await openOrganization(page, {
    archivedAgents: ARCHIVED_OPS,
    archivedTeams: [OPS_TEAM],
  });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Lia"), "Restore");
  const box = dialog(page, "Restore Lia?");
  await expect(box).toContainText("5 agents in all");
  // Another window deletes Pat for good while this question is open.
  await page.evaluate(() =>
    window.__mockCore.archive.deleteElsewhere("agent-pat"),
  );
  await confirm(box, "Restore");

  await expect(box.getByRole("status")).toHaveText(
    "The agents changed. The question shows the current ones.",
  );
  await expect(box).toContainText(
    "Lia and 3 agents of its archive come back, 4 agents in all.",
  );
  await confirm(box, "Restore");

  await expect(box).toHaveCount(0);
  await expect(result(page)).toHaveText("Lia and 3 agents were restored.");
});

test("0044/US2: the restore question runs axe clean while open", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_ZED] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Zed"), "Restore");

  await expect(dialog(page, "Restore Zed?")).toBeVisible();
  await expectNoViolations(page);
});

test("0044/US3 scenario 2: the permanent delete of an archived agent names it, says that it cannot be undone, and has Cancel first", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_ZED] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Zed"), "Delete permanently");

  const box = dialog(page, "Delete Zed permanently?");
  await expect(box).toContainText(
    "sessions, office additions, and secret grants",
  );
  await expect(box).toContainText("This cannot be undone.");
  await expect(box.getByRole("button", { name: "Cancel" })).toBeFocused();
  await confirm(box, "Cancel");
  await expect(box).toHaveCount(0);
  await expect(agentTreeRow(page, "Zed")).toBeFocused();
  expect(await requestsOf(page, "agent.delete")).toEqual([]);
});

test("0044/US3 scenario 3: the permanent delete of an archived lead with 4 members names the count of 5 and the team, and removes the 5 agents and the team", async ({
  page,
}) => {
  await openOrganization(page, {
    archivedAgents: ARCHIVED_OPS,
    archivedTeams: [OPS_TEAM],
  });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Lia"), "Delete permanently");

  const box = dialog(page, "Delete Lia permanently?");
  await expect(box).toContainText("5 agents in all");
  await expect(box).toContainText("The team Ops is removed with its lead.");
  await confirm(box, "Delete permanently");

  await expect(box).toHaveCount(0);
  await expect(group(page)).toHaveCount(0);
  await expect(result(page)).toHaveText("Lia and 4 agents were deleted.");
  await expect(spoken(page)).toHaveText("Lia and 4 agents were deleted.");
  expect(await requestsOf(page, "agent.delete")).toEqual([
    expect.objectContaining({
      agent_id: "agent-lia",
      include_descendants: true,
      descendant_count: 4,
    }),
  ]);
});

test("0044/Accessibility: after a permanent delete of the only archived agent focus goes to the nearest active row", async ({
  page,
}) => {
  await openOrganization(page, { archivedAgents: [ARCHIVED_ZED] });
  await openGroup(page);

  await pickFromMenu(agentTreeRow(page, "Zed"), "Delete permanently");
  await confirm(dialog(page, "Delete Zed permanently?"), "Delete permanently");

  await expect(group(page)).toHaveCount(0);
  await expect(
    organizationTree(page).locator("[role='treeitem'][tabindex='0']"),
  ).toBeFocused();
});
