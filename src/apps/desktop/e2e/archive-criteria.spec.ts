// SPDX-License-Identifier: AGPL-3.0-or-later

// The success criteria of 0044 that the other archive suites leave open
// (plan T15): SC-003 (30 active and 20 archived agents), SC-005 (the 9 visible
// states and the three actions with the keyboard alone), SC-006 (axe), and the
// empty state without the Archived group.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type {
  Agent,
  Project,
  Session,
} from "../src/modules/agent/models/agent";
import type { ArchiveMark } from "../src/modules/agent/models/archive";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { allDesks, deskOf } from "./support/building-fixtures";
import type {
  ArchivedTeamSeed,
  SeededArchivedAgent,
} from "./support/mock-core";
import { navigationRow, openView } from "./support/navigation";
import {
  filterCounts,
  statusBarAgentCount,
} from "./support/organization-counts";
import {
  countPointerActions,
  pointerActionCount,
  runMenuAction,
} from "./support/organization-keys";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  item,
  JUMP_KEY,
  openWindow,
  organizationTree,
  SECOND_MS,
} from "./support/window-fixtures";

const SITE: Project = {
  id: "project-site",
  name: "Site",
  folder: "/work/site",
};
const DOCS: Project = {
  id: "project-docs",
  name: "Docs",
  folder: "/work/docs",
};
const PROJECTS = [SITE, DOCS];

const ARCHIVED_AT = Date.UTC(2026, 11, 12, 10, 0, 0);
const FIRST_CREATED_AT = 1_700_000_000_000;
const SAMPLE_COUNT = 20;
const LONG_TEST_TIMEOUT_MS = 180_000;
const MAX_TAB_PRESSES = 24;
const SWITCHER_KEY = "Control+Shift+K";
const NO_AGENT_HEADING = "No agent selected";
const POSITION_KEYS = Array.from(
  { length: 9 },
  (_, index) => `Alt+${index + 1}`,
);
const RUNNING_STATUSES = ["starting", "working", "waiting_for_input"];
const STATUS_BY_RESIDUE = ["working", "stopped", "waiting_for_input"];
const STATUS_CYCLE = ["waiting_for_input", "working", "stopped", "exited"];

const padded = (number: number): string => String(number).padStart(2, "0");
const isRunning = (status: string): boolean =>
  RUNNING_STATUSES.includes(status);

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });
const dialog = (page: Page, name: string | RegExp): Locator =>
  page.getByRole("dialog", { name });
const spoken = (page: Page): Locator =>
  page.locator("p.sr-only[aria-live='polite']:not([role='status'])");
const result = (page: Page): Locator => page.locator("[data-place-result]");
const tab = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("tab", { name });

// ---- Keys only ------------------------------------------------------------

/** Presses Tab, or Shift+Tab when the target lies before the focus, until the target has the focus. */
async function tabTo(page: Page, target: Locator): Promise<void> {
  for (let press = 0; press < MAX_TAB_PRESSES; press += 1) {
    const position = await target.evaluate((element) => {
      if (element === document.activeElement) return "here";
      const follows =
        document.activeElement?.compareDocumentPosition(element) ?? 0;
      return follows & Node.DOCUMENT_POSITION_PRECEDING ? "before" : "after";
    });
    if (position === "here") return;
    await page.keyboard.press(position === "before" ? "Shift+Tab" : "Tab");
  }
  await expect(target).toBeFocused();
}

/** Answers an open question with one of its buttons, reached with Tab and pressed with Enter. */
async function answerByKeys(
  page: Page,
  box: Locator,
  label: string,
): Promise<void> {
  await tabTo(page, box.getByRole("button", { name: label, exact: true }));
  await page.keyboard.press("Enter");
}

/** Presses the button of the agent region that carries this name, with Tab and Enter. */
async function pressRegionButton(page: Page, name: string): Promise<void> {
  await tabTo(
    page,
    agentRegion(page).getByRole("button", { name, exact: true }),
  );
  await page.keyboard.press("Enter");
}

async function pickFromMenuByKeys(
  page: Page,
  agentName: string,
  label: string,
): Promise<void> {
  await runMenuAction(
    page,
    agentTreeRow(page, agentName),
    `Actions for agent ${agentName}`,
    label,
  );
}

async function openGroupByKeys(page: Page): Promise<void> {
  await group(page).focus();
  await page.keyboard.press("Enter");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
}

/** Opens the agent of a tree row with Enter. */
async function openRowByKeys(page: Page, name: string): Promise<void> {
  await agentTreeRow(page, name).focus();
  await page.keyboard.press("Enter");
  await expect(agentHeading(page)).toHaveText(name);
}

/** Shows the Details tab with the keys: Tab to the tab list, Home, then the arrow key. */
async function showDetailsByKeys(page: Page): Promise<void> {
  if ((await tab(page, "Details").getAttribute("aria-selected")) === "true") {
    return;
  }
  await tabTo(page, agentRegion(page).locator("[role='tab'][tabindex='0']"));
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowRight");
  await expect(tab(page, "Details")).toHaveAttribute("aria-selected", "true");
}

async function expectNoPointerActions(page: Page): Promise<void> {
  expect(await pointerActionCount(page)).toBe(0);
}

// ---- The archive fixtures -----------------------------------------------------

interface Company {
  agents: Agent[];
  hierarchy: HierarchyTree;
  /** The ids under each project row and team row, by the row's name. */
  idsUnder: Map<string, string[]>;
}

const TEAM_COUNT = 4;
const MEMBERS_PER_TEAM = 5;
const LOOSE_COUNT = 5;

/** One CEO, 4 teams of a lead and 5 members over 2 projects, and 5 agents without a role: 30 agents. */
function buildCompany(): Company {
  const agents: Agent[] = [];
  const idsUnder = new Map<string, string[]>();
  const make = (project: Project | null, rows: string[]): Agent => {
    const number = agents.length;
    const made = agent(
      `agent-${number}`,
      `Agent ${padded(number)}`,
      STATUS_BY_RESIDUE[number % STATUS_BY_RESIDUE.length],
      {
        project_id: project?.id ?? null,
        created_at: FIRST_CREATED_AT + number,
      },
    );
    agents.push(made);
    for (const row of rows) {
      idsUnder.set(row, [...(idsUnder.get(row) ?? []), made.id]);
    }
    return made;
  };
  const ceo = make(null, []);
  const teams = Array.from({ length: TEAM_COUNT }, (_, index) => {
    const project = PROJECTS[index % PROJECTS.length];
    const rows = [`Project ${project.name}`, `Team Crew${index}`];
    const lead = make(project, rows);
    const members = Array.from({ length: MEMBERS_PER_TEAM }, () =>
      make(project, rows),
    );
    return {
      id: `team-${index}`,
      name: `Crew${index}`,
      project_id: project.id,
      created_at: index + 1,
      lead: { id: lead.id, role: "lead" as const },
      members: members.map(({ id }) => ({ id, role: "member" as const })),
    };
  });
  const unassigned = Array.from({ length: LOOSE_COUNT }, (_, index) => {
    const project = PROJECTS[index % PROJECTS.length];
    return { id: make(project, [`Project ${project.name}`]).id, role: null };
  });
  return {
    agents,
    hierarchy: { ceo: { id: ceo.id, role: "ceo" }, teams, unassigned },
    idsUnder,
  };
}

type LastPlace = ArchiveMark["last_place"];

function archivedAgent(
  id: string,
  name: string,
  lastPlace: Partial<LastPlace> = {},
  setId = "set-1",
): SeededArchivedAgent {
  return {
    ...agent(id, name, "stopped", {
      project_id: SITE.id,
      last_line: `last words of ${name}`,
    }),
    archive: {
      at: ARCHIVED_AT,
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
  teamName: string,
): Partial<LastPlace> => ({
  role: "member",
  parent_id: leadId,
  parent_name: leadName,
  team_id: teamId,
  team_name: teamName,
});

const ARCHIVED_COMPANY_COUNT = 20;
const archivedId = (index: number): string => `archived-${index}`;
const archivedName = (index: number): string => `Gone ${padded(index)}`;

/** 20 archived agents without a role, over the 2 projects. */
function buildArchivedCompany(): SeededArchivedAgent[] {
  return Array.from({ length: ARCHIVED_COMPANY_COUNT }, (_, index) => ({
    ...archivedAgent(archivedId(index), archivedName(index)),
    project_id: PROJECTS[index % PROJECTS.length].id,
  }));
}

/** The small office of the keyboard and axe tests: a CEO, the team Web with 2 members, and Eve with a worktree. */
const WEB_TEAM = "team-web";
const WEB_TREE: HierarchyTree = {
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
const EVE_WORKTREE = {
  repository: "/work/site",
  base: "main",
  branch: "office-harness/eve",
  folder: "/data/worktrees/agent-eve",
};
const WEB_AGENTS: Agent[] = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo", "working", { project_id: SITE.id }),
  agent("agent-cy", "Cy", "working", { project_id: SITE.id }),
  agent("agent-dee", "Dee", "stopped", { project_id: SITE.id }),
  agent("agent-eve", "Eve", "working", {
    project_id: SITE.id,
    worktree: EVE_WORKTREE,
  }),
];

/** Zed: archived member of the active lead Bo, with 2 task sessions (0052). */
const TASKS = [
  { id: "T-1", name: "fix login" },
  { id: "T-2", name: "add search" },
];
const MINUTE_MS = 60_000;
const ZED_ID = "agent-zed";
const ARCHIVED_ZED = archivedAgent(
  ZED_ID,
  "Zed",
  memberOf("agent-bo", "Bo", WEB_TEAM, "Web"),
  "set-zed",
);
const ZED_SESSIONS: Session[] = TASKS.map((task, index) => ({
  id: `${ZED_ID}-${task.id}`,
  agent_id: ZED_ID,
  cli_session_id: `cli-${task.id}`,
  continued_from: null,
  additions_snapshot: { flags: [], env: [], startup_prompt: null },
  started_at: FIRST_CREATED_AT + index * 10 * MINUTE_MS,
  ended_at: FIRST_CREATED_AT + (index * 10 + 5) * MINUTE_MS,
  exit_result: "0",
  can_continue: true,
  session_name: `web ${task.name} ${task.id}`,
  task_id: task.id,
  task_name: task.name,
  last_used_at: FIRST_CREATED_AT + (index * 10 + 4) * MINUTE_MS,
  name_in_cli: false,
  can_reopen: true,
})).reverse();

/** Orla: a member whose lead is gone, so she comes back without a role. */
const ARCHIVED_ORLA = archivedAgent(
  "agent-orla",
  "Orla",
  memberOf("agent-gone", "Gil", "team-gone", "Gone"),
  "set-orla",
);
/** Cai: an archived CEO, while Ada is the active one. */
const ARCHIVED_CAI = archivedAgent(
  "agent-cai",
  "Cai",
  { role: "ceo" },
  "set-cai",
);

/** The archived team Ops: its lead Lia and 2 members. */
const OPS_TEAM: ArchivedTeamSeed = {
  id: "team-ops",
  name: "Ops",
  project_id: SITE.id,
  lead_id: "agent-lia",
  member_ids: ["agent-max", "agent-ned"],
};
const ARCHIVED_OPS = [
  archivedAgent(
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
  archivedAgent(
    "agent-max",
    "Max",
    memberOf("agent-lia", "Lia", OPS_TEAM.id, OPS_TEAM.name),
    "set-ops",
  ),
  archivedAgent(
    "agent-ned",
    "Ned",
    memberOf("agent-lia", "Lia", OPS_TEAM.id, OPS_TEAM.name),
    "set-ops",
  ),
];

interface WebOffice {
  archivedAgents?: SeededArchivedAgent[];
  archivedTeams?: ArchivedTeamSeed[];
  sessions?: Record<string, Session[]>;
}

async function openWebOffice(
  page: Page,
  { archivedAgents = [], archivedTeams = [], sessions }: WebOffice = {},
): Promise<void> {
  await openWindow(page, {
    agents: WEB_AGENTS,
    archivedAgents,
    archivedTeams,
    projects: [SITE],
    hierarchy: WEB_TREE,
    sessions,
    worktreeStates: { "agent-eve": { changedFiles: 3 } },
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

// ---- SC-003 -----------------------------------------------------------------

/** What the window shows as counts, by the number that the text of each one holds. */
interface ShownCounts {
  filter: { all: number; running: number };
  statusBar: number;
  navigation: number;
  rows: Record<string, { agents: number; running: number }>;
}

async function rowCounts(
  page: Page,
  rowName: string,
): Promise<{ agents: number; running: number }> {
  const label =
    (await organizationTree(page)
      .getByRole("treeitem", { name: new RegExp(`^${rowName},`) })
      .getAttribute("aria-label")) ?? "";
  return {
    agents: Number(label.match(/(\d+) agents?/)?.[1] ?? Number.NaN),
    running: Number(label.match(/(\d+) running/)?.[1] ?? 0),
  };
}

async function shownCounts(
  page: Page,
  rowNames: readonly string[],
): Promise<ShownCounts> {
  const { all, running } = await filterCounts(page);
  const navigationText = await navigationRow(page, /^Organization/).innerText();
  const rows: ShownCounts["rows"] = {};
  for (const rowName of rowNames)
    rows[rowName] = await rowCounts(page, rowName);
  return {
    filter: { all, running },
    statusBar: await statusBarAgentCount(page),
    navigation: Number(navigationText.match(/(\d+)\s*$/)?.[1] ?? Number.NaN),
    rows,
  };
}

function expectedCounts(
  company: Company,
  statuses: ReadonlyMap<string, string>,
): ShownCounts {
  const runningOf = (ids: readonly string[]): number =>
    ids.filter((id) => isRunning(statuses.get(id) ?? "")).length;
  const rows: ShownCounts["rows"] = {};
  for (const [rowName, ids] of company.idsUnder) {
    rows[rowName] = { agents: ids.length, running: runningOf(ids) };
  }
  return {
    filter: {
      all: company.agents.length,
      running: runningOf(company.agents.map(({ id }) => id)),
    },
    statusBar: company.agents.length,
    navigation: company.agents.length,
    rows,
  };
}

const treeLabels = (page: Page): Promise<string[]> =>
  organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((rows) =>
      rows.map((row) => row.getAttribute("aria-label") ?? ""),
    );

async function openCompany(page: Page, company: Company): Promise<void> {
  await openWindow(page, {
    agents: company.agents,
    archivedAgents: buildArchivedCompany(),
    projects: PROJECTS,
    hierarchy: company.hierarchy,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

test("0044/SC-003: with 30 active and 20 archived agents, the status filter, the project and team rows, the status bar, the navigation count, and the Office view count only the active ones in 20 of 20 samples", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  const company = buildCompany();
  expect(company.agents).toHaveLength(30);
  await openCompany(page, company);
  const statuses = new Map(
    company.agents.map(({ id, status }) => [id, status]),
  );
  const rowNames = [...company.idsUnder.keys()];

  for (let sample = 0; sample < SAMPLE_COUNT; sample += 1) {
    const changed = company.agents[(sample * 7 + 1) % company.agents.length].id;
    const status = STATUS_CYCLE[sample % STATUS_CYCLE.length];
    statuses.set(changed, status);
    await page.evaluate(
      ([agentId, nextStatus]) =>
        window.__mockCore.setAgentStatus(agentId, nextStatus),
      [changed, status] as const,
    );

    await expect
      .poll(() => shownCounts(page, rowNames), {
        timeout: ITEM_UPDATE_BUDGET_MS,
        message: `sample ${sample}`,
      })
      .toEqual(expectedCounts(company, statuses));

    await openView(page, "Office");
    await expect(allDesks(page), `sample ${sample}`).toHaveCount(30);
    await expect(page.locator('[data-agent-id^="archived-"]')).toHaveCount(0);
    await openView(page, "Organization");
  }

  await expect(group(page)).toHaveAccessibleName("Archived, 20 agents");
  await expect(group(page)).toHaveText(/20 agents/);
});

test("0044/SC-003: 20 samples of archived agents never show outside the Archived group, in the tree, the Office view, the switcher, or any count", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  const company = buildCompany();
  await openCompany(page, company);
  const archivedNames = Array.from({ length: SAMPLE_COUNT }, (_, index) =>
    archivedName(index),
  );

  // The group is collapsed: the tree holds no row of an archived agent.
  const collapsed = await treeLabels(page);
  expect(collapsed.filter((label) => label.startsWith("Gone "))).toEqual([]);
  expect(collapsed.at(-1)).toBe("Archived, 20 agents");

  await openView(page, "Office");
  for (let sample = 0; sample < SAMPLE_COUNT; sample += 1) {
    await expect(
      deskOf(page, archivedId(sample)),
      `sample ${sample}`,
    ).toHaveCount(0);
    await expect(
      page.getByRole("button", {
        name: new RegExp(`^${archivedNames[sample]},`),
      }),
    ).toHaveCount(0);
  }
  await openView(page, "Organization");

  // The switcher lists the 30 active agents and no archived one.
  await page.keyboard.press(SWITCHER_KEY);
  const switcher = dialog(page, "Find an agent");
  await expect(switcher.getByRole("listitem")).toHaveCount(30);
  await page.keyboard.press("Escape");
  for (let sample = 0; sample < SAMPLE_COUNT; sample += 1) {
    await page.keyboard.press(SWITCHER_KEY);
    await expect(switcher).toBeVisible();
    await page.keyboard.type(archivedNames[sample]);
    await expect(
      switcher.getByText("No agent matches."),
      `sample ${sample}`,
    ).toBeVisible();
    await page.keyboard.press("Enter");
    await expect(switcher).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(switcher).toHaveCount(0);
    await expect(agentHeading(page)).toHaveText(NO_AGENT_HEADING);
  }

  // Expanded, every archived row sits after the group row, at level 2.
  await openGroupByKeys(page);
  const expanded = await treeLabels(page);
  const groupIndex = expanded.indexOf("Archived, 20 agents");
  expect(
    expanded.slice(0, groupIndex).some((label) => label.startsWith("Gone ")),
  ).toBe(false);
  expect(
    expanded.slice(groupIndex + 1).map((label) => label.split(",")[0]),
  ).toEqual(archivedNames);
  for (const name of archivedNames) {
    await expect(agentTreeRow(page, name)).toHaveAttribute("aria-level", "2");
  }
  const rowNames = [...company.idsUnder.keys()];
  expect(await shownCounts(page, rowNames)).toEqual(
    expectedCounts(
      company,
      new Map(company.agents.map(({ id, status }) => [id, status])),
    ),
  );
});

test("0044/SC-003: no agent shortcut opens an archived agent: the position keys open nothing, the switcher and the jump reach only active agents", async ({
  page,
}) => {
  const company = buildCompany();
  await openWindow(page, {
    agents: company.agents,
    archivedAgents: buildArchivedCompany(),
    projects: PROJECTS,
    hierarchy: company.hierarchy,
    needsYou: [item("agent-7", "bell", SECOND_MS)],
  });
  await openView(page, "Organization");
  await expect(agentTreeRow(page, "Agent 07")).toBeVisible();

  // 0036/FR-001 as 0040 modified it: no app shortcut opens an agent by its position.
  for (const key of POSITION_KEYS) await page.keyboard.press(key);
  await expect(agentHeading(page)).toHaveText(NO_AGENT_HEADING);

  // The switcher takes the first match of a name that an archived agent has, and finds none.
  await page.keyboard.press(SWITCHER_KEY);
  await page.keyboard.type("Gone");
  await expect(
    dialog(page, "Find an agent").getByText("No agent matches."),
  ).toBeVisible();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await expect(agentHeading(page)).toHaveText(NO_AGENT_HEADING);

  // The jump opens the active agent that waits on the person.
  await page.keyboard.press(JUMP_KEY);
  await expect(agentHeading(page)).toHaveText("Agent 07");
});

// ---- The empty state --------------------------------------------------------

test("0044/SC-005 state 3, FR-005: an office with no archived agent shows no Archived group, and none shows after the last archived agent is restored by keys", async ({
  page,
}) => {
  await openWebOffice(page);

  await expect(agentTreeRow(page, "Ada")).toBeVisible();
  await expect(group(page)).toHaveCount(0);
  await expect(organizationTree(page).getByText(/archived/i)).toHaveCount(0);
  await expectNoViolations(page);

  await page.evaluate(() =>
    window.__mockCore.archive.archiveElsewhere("agent-eve"),
  );
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");
  await countPointerActions(page);
  await openGroupByKeys(page);
  await pickFromMenuByKeys(page, "Eve", "Restore");
  await answerByKeys(page, dialog(page, "Restore Eve?"), "Restore");

  await expect(group(page)).toHaveCount(0);
  await expect(agentTreeRow(page, "Eve")).toBeVisible();
  await expectNoPointerActions(page);
});

// ---- SC-005: the 9 visible states, by keys ------------------------------------

test("0044/SC-005 states 1 and 2: the Archive question names the agents, the team, and the restore, and its refusals show the failed stop and the changed set, with 0 pointer actions", async ({
  page,
}) => {
  await openWebOffice(page);
  await countPointerActions(page);

  await agentTreeRow(page, "Bo").focus();
  await page.keyboard.press("Delete");
  const box = dialog(page, "Archive Bo?");
  await expect(box).toContainText(
    "Bo and 2 agents below it go to the archive, 3 agents in all.",
  );
  await expect(box).toContainText(
    "The team Web goes to the archive with its lead.",
  );
  await expect(box).toContainText("You can restore them.");
  await expect(box).not.toContainText("worktree");

  await page.evaluate(() => window.__mockCore.archive.failStopOf("agent-cy"));
  await answerByKeys(page, box, "Archive");
  await expect(box.getByRole("alert")).toHaveText(
    "Bo was not archived because Cy did not stop. Bo and Dee are stopped. Every agent stays active.",
  );
  await expect(group(page)).toHaveCount(0);

  await page.evaluate(() => window.__mockCore.archive.healStopOf("agent-cy"));
  await page.evaluate(() =>
    window.__mockCore.archive.archiveElsewhere("agent-dee"),
  );
  await answerByKeys(page, box, "Archive");
  await expect(box.getByRole("status")).toHaveText(
    "The agents changed. The question shows the current ones.",
  );
  await expect(box).toContainText(
    "Bo and 1 agent below it go to the archive, 2 agents in all.",
  );

  await page.keyboard.press("Escape");
  await expect(box).toHaveCount(0);
  await expect(agentTreeRow(page, "Bo")).toBeFocused();
  await expectNoPointerActions(page);
});

test("0044/SC-005 state 4: Archive by keys takes the agent out of the tree, and the Archived group shows last, collapsed, with its number as text and 'archived' on its rows", async ({
  page,
}) => {
  await openWebOffice(page);
  await countPointerActions(page);

  await pickFromMenuByKeys(page, "Eve", "Archive");
  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");

  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);
  await expect(spoken(page)).toHaveText("Eve was archived.");
  expect((await treeLabels(page)).at(-1)).toBe("Archived, 1 agent");
  await expect(group(page)).toHaveAttribute("aria-expanded", "false");
  await expect(group(page)).toContainText("1 agent");
  await expect(organizationTree(page).getByText("Eve")).toHaveCount(0);

  await openGroupByKeys(page);
  await expect(agentTreeRow(page, "Eve")).toHaveAccessibleName(
    /^Eve, archived, was in No team, project: Site, archived \d{1,2} \w{3} \d{4}/,
  );
  await expectNoPointerActions(page);
});

test("0044/SC-005 state 5: an archived agent opens with its Details and Terminal tabs read only, its task sessions without Continue, and Restore and Delete permanently, with 0 pointer actions", async ({
  page,
}) => {
  await openWebOffice(page, {
    archivedAgents: [ARCHIVED_ZED],
    sessions: { [ZED_ID]: ZED_SESSIONS },
  });
  await countPointerActions(page);
  await openGroupByKeys(page);

  await openRowByKeys(page, "Zed");
  const region = agentRegion(page);
  await expect(
    region.getByRole("group", { name: "Archived agent Zed" }),
  ).toBeVisible();
  await expect(region.getByRole("tab")).toHaveText(["Terminal", "Details"]);
  await expect(region.getByText("The terminal takes no input.")).toBeVisible();
  for (const name of ["Start agent", "Wake", "Stop agent", "Hold agent"]) {
    await expect(region.getByRole("button", { name })).toHaveCount(0);
  }

  await showDetailsByKeys(page);
  const sessions = region.getByRole("region", { name: "Sessions" });
  await expect(sessions.getByRole("listitem")).toHaveCount(2);
  for (const task of TASKS) {
    const line = sessions
      .getByRole("listitem")
      .filter({ hasText: `web ${task.name} ${task.id}` });
    await expect(line).toContainText(`task ${task.id}`);
    await expect(line).toContainText("Started ");
    await expect(line).toContainText("Last used ");
  }
  await expect(region.getByRole("button", { name: /Continue/ })).toHaveCount(0);
  await expect(sessions).toContainText(
    "Sessions of an archived agent cannot be continued. Restore the agent first.",
  );
  await expect(region.getByRole("button", { name: "Restore" })).toBeVisible();
  await expect(
    region.getByRole("button", { name: "Delete permanently" }),
  ).toBeVisible();
  await expectNoPointerActions(page);
});

test("0044/SC-005 states 6 and 7: the Restore question names what comes back and why, its result is said, and a second CEO is refused in the question, with 0 pointer actions", async ({
  page,
}) => {
  await openWebOffice(page, {
    archivedAgents: [ARCHIVED_ORLA, ARCHIVED_CAI, ...ARCHIVED_OPS],
    archivedTeams: [OPS_TEAM],
  });
  await countPointerActions(page);
  await openGroupByKeys(page);

  await pickFromMenuByKeys(page, "Orla", "Restore");
  const orla = dialog(page, "Restore Orla?");
  await expect(orla).toContainText(
    "Orla: no team, because its team is not active.",
  );
  await answerByKeys(page, orla, "Restore");
  const orlaResult =
    "Orla was restored. Orla is now an agent without a role in No team, because its lead is not active.";
  await expect(result(page)).toHaveText(orlaResult);
  await expect(spoken(page)).toHaveText(orlaResult);

  await pickFromMenuByKeys(page, "Lia", "Restore");
  const lia = dialog(page, "Restore Lia?");
  await expect(lia).toContainText(
    "Lia and 2 agents of its archive come back, 3 agents in all.",
  );
  await expect(lia).toContainText("The team Ops comes back with its lead.");
  await answerByKeys(page, lia, "Restore");
  await expect(result(page)).toHaveText("Lia and 2 agents were restored.");
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Team Ops,/ }),
  ).toBeVisible();

  await pickFromMenuByKeys(page, "Cai", "Restore");
  const cai = dialog(page, "Restore Cai?");
  await answerByKeys(page, cai, "Restore");
  await expect(cai.getByRole("alert")).toHaveText(
    "The office already has a CEO.",
  );
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");
  await page.keyboard.press("Escape");
  await expect(cai).toHaveCount(0);
  await expectNoPointerActions(page);
});

test("0044/SC-005 state 8: the permanent delete asks the count, the worktree, and that it cannot be undone, and the answers by keys remove the agents, with 0 pointer actions", async ({
  page,
}) => {
  await openWebOffice(page, {
    archivedAgents: ARCHIVED_OPS,
    archivedTeams: [OPS_TEAM],
  });
  await countPointerActions(page);
  await pickFromMenuByKeys(page, "Eve", "Archive");
  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");
  await openGroupByKeys(page);

  await agentTreeRow(page, "Eve").focus();
  await page.keyboard.press("Delete");
  const worktree = dialog(page, "Delete Eve permanently?");
  await expect(worktree).toContainText("This cannot be undone.");
  await expect(worktree).toContainText("3 changed files");
  await expect(worktree).toContainText(EVE_WORKTREE.branch);
  await expect(
    worktree.getByRole("button", { name: "Keep worktrees" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(worktree).toHaveCount(0);
  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);

  await pickFromMenuByKeys(page, "Lia", "Delete permanently");
  const lead = dialog(page, "Delete Lia permanently?");
  await expect(lead).toContainText("3 agents in all");
  await expect(lead).toContainText("The team Ops is removed with its lead.");
  await expect(lead).toContainText("This cannot be undone.");
  await expect(lead.getByRole("button", { name: "Cancel" })).toBeFocused();
  await answerByKeys(page, lead, "Delete permanently");

  await expect(group(page)).toHaveCount(0);
  await expect(result(page)).toHaveText("Lia and 2 agents were deleted.");
  await expectNoPointerActions(page);
});

const CONNECTION_STATES = [
  { status: "loading", heading: "Connecting" },
  { status: "not_reachable", heading: "The office server is not running" },
  { status: "not_authorized", heading: "The server did not accept this app" },
] as const;

for (const { status, heading } of CONNECTION_STATES) {
  test(`0044/SC-005 state 9: with the server in the state '${status}' the window shows that state of 0001, with no tree and no Archived group`, async ({
    page,
  }) => {
    await openWindow(
      page,
      {
        agents: WEB_AGENTS,
        archivedAgents: [ARCHIVED_ZED],
        hierarchy: WEB_TREE,
      },
      { initialState: { status } },
    );

    await expect(page.getByRole("heading", { name: heading })).toBeVisible();
    await expect(organizationTree(page)).toHaveCount(0);
    await expect(group(page)).toHaveCount(0);
  });
}

test("0044/SC-005 state 9: an archive that the server cannot take shows its failure as the notice and changes nothing", async ({
  page,
}) => {
  await openWebOffice(page);
  await pickFromMenuByKeys(page, "Eve", "Archive");
  await page.evaluate(() => {
    const internals = (
      window as unknown as {
        __TAURI_INTERNALS__: {
          invoke(command: string, args: { kind?: string }): Promise<unknown>;
        };
      }
    ).__TAURI_INTERNALS__;
    const send = internals.invoke.bind(internals);
    internals.invoke = (command, args) =>
      command === "send_request" && args.kind === "agent.archive"
        ? Promise.reject({
            code: "unavailable",
            message: "The office server did not answer.",
          })
        : send(command, args);
  });

  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");

  await expect(
    page.getByText("The office server did not answer."),
  ).toBeVisible();
  await expect(page.getByText("The hierarchy did not change.")).toBeVisible();
  await expect(agentTreeRow(page, "Eve")).toBeVisible();
  await expect(group(page)).toHaveCount(0);
});

test("0044/SC-005: Archive, Restore, and Delete permanently run from the row menu, the Details tab, and the Delete key with the keyboard alone, 0 pointer actions", async ({
  page,
}) => {
  await openWebOffice(page);
  await countPointerActions(page);

  // Archive from the row menu.
  await pickFromMenuByKeys(page, "Eve", "Archive");
  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");
  await expect(group(page)).toHaveAccessibleName("Archived, 1 agent");

  // Restore from the Details tab of the archived agent.
  await openGroupByKeys(page);
  await openRowByKeys(page, "Eve");
  await showDetailsByKeys(page);
  await pressRegionButton(page, "Restore");
  await answerByKeys(page, dialog(page, "Restore Eve?"), "Restore");
  await expect(group(page)).toHaveCount(0);
  await expect(agentTreeRow(page, "Eve")).toBeVisible();

  // Archive from the Details tab, then Delete permanently from the Details tab.
  await showDetailsByKeys(page);
  await pressRegionButton(page, "Archive");
  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");
  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Eve" }),
  ).toBeVisible();
  await pressRegionButton(page, "Delete permanently");
  const worktree = dialog(page, "Delete Eve permanently?");
  await answerByKeys(page, worktree, "Keep worktrees");

  await expect(worktree).toHaveCount(0);
  await expect(group(page)).toHaveCount(0);
  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);
  await expectNoPointerActions(page);
});

// ---- SC-006: axe --------------------------------------------------------------

test("0044/SC-006: axe finds 0 serious or critical violations with the Archived group expanded, an archived agent open on both tabs, and each of the three questions open", async ({
  page,
}) => {
  await openWebOffice(page, {
    archivedAgents: [ARCHIVED_ZED, ...ARCHIVED_OPS],
    archivedTeams: [OPS_TEAM],
    sessions: { [ZED_ID]: ZED_SESSIONS },
  });

  await openGroupByKeys(page);
  await expectNoViolations(page);

  await openRowByKeys(page, "Zed");
  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Zed" }),
  ).toBeVisible();
  await expectNoViolations(page);
  await showDetailsByKeys(page);
  await expectNoViolations(page);

  await agentTreeRow(page, "Bo").focus();
  await page.keyboard.press("Delete");
  await expect(dialog(page, "Archive Bo?")).toBeVisible();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");

  await pickFromMenuByKeys(page, "Lia", "Restore");
  await expect(dialog(page, "Restore Lia?")).toBeVisible();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");

  await pickFromMenuByKeys(page, "Lia", "Delete permanently");
  await expect(dialog(page, "Delete Lia permanently?")).toBeVisible();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");

  await pickFromMenuByKeys(page, "Eve", "Archive");
  await answerByKeys(page, dialog(page, "Archive Eve?"), "Archive");
  await agentTreeRow(page, "Eve").focus();
  await page.keyboard.press("Delete");
  await expect(dialog(page, "Delete Eve permanently?")).toBeVisible();
  await expectNoViolations(page);
});
