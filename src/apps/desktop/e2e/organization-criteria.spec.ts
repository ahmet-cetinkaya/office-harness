// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent, Project } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { sentTerminalInputs, type TemplateSeed } from "./support/mock-core";
import { openView, shownView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentTreeRow,
  agentTreeRowWithStatus,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  item,
  officeScene,
  openWindow,
  organizationTree,
  searchField,
  SECOND_MS,
  statusBar,
  terminalInput,
} from "./support/window-fixtures";

// The success criteria of 0040 that the other Organization suites leave open.

const OPEN_TOP_AGENT_BUDGET_MS = 5_000;
const SEARCH_AND_FILTER_BUDGET_MS = 1_000;
const ARROW_FOCUS_BUDGET_MS = 100;
const BUILD_HIERARCHY_BUDGET_MS = 10 * 60 * 1_000;
const TRIAL_COUNT = 20;
const LEAD_CHANGE_COUNT = 10;
const HELD_LEAD_CHANGE_COUNT = 5;
const LONG_TEST_TIMEOUT_MS = 180_000;
const FIRST_CREATED_AT = 1_700_000_000_000;

const RUNNING_STATUSES = ["starting", "working", "waiting_for_input"];
const STATUS_WORDS: Record<string, string> = {
  waiting_for_input: "waiting for input",
};
/** The requests that start, stop, restart, or remove an agent. */
const LIFECYCLE_KINDS = [
  "agent.start",
  "agent.stop",
  "agent.new_task",
  "session.continue",
  "wake.start",
  "resume.start",
  "temp.end",
  "agent.archive",
  "agent.restore",
  "agent.delete",
];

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

const statusWord = (status: string): string => STATUS_WORDS[status] ?? status;
const isRunning = (status: string): boolean =>
  RUNNING_STATUSES.includes(status);
const padded = (number: number, width = 3): string =>
  String(number).padStart(width, "0");

/** The agent rows of the tree, in tree order. */
const agentRows = (page: Page): Locator =>
  organizationTree(page).locator('[data-row-key^="agent:"]');
const rowByKey = (page: Page, key: string): Locator =>
  organizationTree(page).locator(`[data-row-key="${key}"]`);
const agentRowKey = (agentId: string): string => `agent:${agentId}`;

async function openOrganization(
  page: Page,
  office: Parameters<typeof openWindow>[1],
): Promise<void> {
  await openWindow(page, office);
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

/** The requests of one kind that the window sent to the mock core. */
async function requestsOfKinds(
  page: Page,
  kinds: readonly string[],
): Promise<{ kind: string; fields: Record<string, unknown> }[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" &&
        kinds.includes(String(call.args.kind)),
    )
    .map((call) => ({
      kind: String(call.args.kind),
      fields: (call.args.fields ?? {}) as Record<string, unknown>,
    }));
}

const lifecycleRequests = (page: Page) =>
  requestsOfKinds(page, LIFECYCLE_KINDS);

/** The text of every agent row's accessible name, in tree order. */
const agentRowNames = (page: Page): Promise<string[]> =>
  agentRows(page).evaluateAll((rows) =>
    rows.map((row) => row.getAttribute("aria-label") ?? ""),
  );

// ---- A generated office -----------------------------------------------

interface OfficeShape {
  projectCount: number;
  teamCount: number;
  membersPerTeam: number;
  unassignedCount: number;
}

interface BuiltOffice {
  agents: Agent[];
  projects: Project[];
  hierarchy: HierarchyTree;
}

const STATUS_BY_RESIDUE = ["working", "stopped", "waiting_for_input"];

/** One CEO, teams of a lead and members spread over the projects, and agents without a role. */
function buildOffice(shape: OfficeShape): BuiltOffice {
  const projects: Project[] = Array.from(
    { length: shape.projectCount },
    (_, index) => ({
      id: `project-${index}`,
      name: `Site${index}`,
      folder: `/work/site${index}`,
    }),
  );
  const agents: Agent[] = [];
  const makeAgent = (projectId: string | null): Agent => {
    const number = agents.length;
    const made = agent(
      `agent-${number}`,
      `Agent ${padded(number)}`,
      STATUS_BY_RESIDUE[number % STATUS_BY_RESIDUE.length],
      { project_id: projectId, created_at: FIRST_CREATED_AT + number },
    );
    agents.push(made);
    return made;
  };
  const ceo = makeAgent(null);
  const teams = Array.from({ length: shape.teamCount }, (_, index) => {
    const projectId = projects[index % shape.projectCount].id;
    const lead = makeAgent(projectId);
    const members = Array.from({ length: shape.membersPerTeam }, () =>
      makeAgent(projectId),
    );
    return {
      id: `team-${index}`,
      name: `Crew${index}`,
      project_id: projectId,
      created_at: index + 1,
      lead: { id: lead.id, role: "lead" },
      members: members.map(({ id }) => ({ id, role: "member" })),
    };
  });
  const unassigned = Array.from({ length: shape.unassignedCount }, (_, index) =>
    makeAgent(projects[index % shape.projectCount].id),
  ).map(({ id }) => ({ id, role: null }));
  return {
    agents,
    projects,
    hierarchy: { ceo: { id: ceo.id, role: "ceo" }, teams, unassigned },
  };
}

// ---- The status filter --------------------------------------------------

const statusFilterGroup = (page: Page): Locator =>
  page.getByRole("group", { name: "Status filter" });

interface FilterCounts {
  all: number;
  running: number;
  needsYou: number;
}

/** The numbers that the three filter buttons show as text. */
async function filterCounts(page: Page): Promise<FilterCounts> {
  const texts = await statusFilterGroup(page)
    .getByRole("button")
    .allInnerTexts();
  const [all, running, needsYou] = texts.map((text) =>
    Number(text.match(/(\d+)\s*$/)?.[1] ?? Number.NaN),
  );
  return { all, running, needsYou };
}

async function statusBarAgentCount(page: Page): Promise<number> {
  const text = (await statusBar(page).innerText()).replaceAll("\n", " ");
  return Number(text.match(/(\d+) agents?/)?.[1] ?? Number.NaN);
}

async function needsYouViewItemCount(page: Page): Promise<number> {
  const heading = await shownView(page, "Needs you")
    .getByRole("heading", { level: 1 })
    .first()
    .innerText();
  return Number(heading.match(/\((\d+)\)/)?.[1] ?? Number.NaN);
}

// ---- Keyboard helpers ---------------------------------------------------

interface PointerTally {
  count: number;
}
declare global {
  interface Window {
    __pointerTally?: PointerTally;
  }
}

/** Counts every pointer press in the page, so a keyboard run can show 0. */
async function countPointerActions(page: Page): Promise<void> {
  await page.evaluate(() => {
    const tally: PointerTally = { count: 0 };
    window.__pointerTally = tally;
    const count = () => (tally.count += 1);
    window.addEventListener("pointerdown", count, true);
    window.addEventListener("mousedown", count, true);
    // A pointer click has a click count; a key press that activates a button has none.
    window.addEventListener(
      "click",
      (event) => {
        if (event.detail > 0) count();
      },
      true,
    );
  });
}

const pointerActionCount = (page: Page): Promise<number> =>
  page.evaluate(() => window.__pointerTally?.count ?? -1);

/** Opens the row action menu of a row with the keys, then picks one action with the arrow keys and Enter. */
async function runMenuAction(
  page: Page,
  row: Locator,
  menuName: string,
  label: string,
  openKey = "Shift+F10",
): Promise<void> {
  await row.focus();
  await page.keyboard.press(openKey);
  const menu = page.getByRole("menu", { name: menuName });
  await expect(menu).toBeVisible();
  const labels = await menu.getByRole("menuitem").allInnerTexts();
  const index = labels.map((text) => text.trim()).indexOf(label);
  expect(index, `${menuName} offers ${label}`).toBeGreaterThanOrEqual(0);
  for (let step = 0; step < index; step += 1) {
    await page.keyboard.press("ArrowDown");
  }
  await expect(
    menu.getByRole("menuitem", { name: label, exact: true }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
}

async function menuLabels(
  page: Page,
  row: Locator,
  menuName: string,
): Promise<string[]> {
  await row.focus();
  await page.keyboard.press("Shift+F10");
  const menu = page.getByRole("menu", { name: menuName });
  await expect(menu).toBeVisible();
  const labels = (await menu.getByRole("menuitem").allInnerTexts()).map(
    (text) => text.trim(),
  );
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  return labels;
}

// =========================================================================
// FR-002: the status filter and the search that matches nothing.
// =========================================================================

const FILTER_AGENTS = [
  agent("agent-ana", "Ana", "working"),
  agent("agent-bea", "Bea", "waiting_for_input"),
  agent("agent-cyd", "Cyd", "stopped"),
  agent("agent-dex", "Dex", "exited"),
  agent("agent-eve", "Eve", "working"),
  agent("agent-fay", "Fay", "stopped"),
];
const FILTER_ITEMS = [
  item("agent-eve", "bell", SECOND_MS),
  item("agent-fay", "bell", SECOND_MS),
];

const NO_MATCH_TEXT = "No agent matches the search or the filter.";

test("0040/FR-002: the filter offers All, Running, and Needs you with their counts as text, and the counts follow the search", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: FILTER_AGENTS,
    needsYou: FILTER_ITEMS,
  });
  const buttons = statusFilterGroup(page).getByRole("button");

  await expect(buttons).toHaveText(["All 6", "Running 3", "Needs you 2"]);
  await expect(page.getByRole("button", { name: "All 6" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(agentRows(page)).toHaveCount(6);

  await page.getByRole("button", { name: "Running 3" }).click();
  await expect(page.getByRole("button", { name: "Running 3" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(page.getByRole("button", { name: "All 6" })).toHaveAttribute(
    "aria-pressed",
    "false",
  );
  await expect(agentRows(page)).toHaveCount(3);
  await expect(agentTreeRow(page, "Ana")).toBeVisible();
  await expect(agentTreeRow(page, "Cyd")).toHaveCount(0);

  await page.getByRole("button", { name: "Needs you 2" }).click();
  await expect(agentRows(page)).toHaveCount(2);
  await expect(agentTreeRow(page, "Fay")).toBeVisible();

  // Each count is the number of agents that the choice shows with the search.
  await searchField(page).fill("Fay");
  await expect(buttons).toHaveText(["All 1", "Running 0", "Needs you 1"]);
  await searchField(page).fill("ve");
  await expect(buttons).toHaveText(["All 1", "Running 1", "Needs you 1"]);
  await expectNoViolations(page);
});

test("0040/FR-002: a filter that matches nothing says so and offers one action that clears the search and sets All", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: FILTER_AGENTS,
    needsYou: FILTER_ITEMS,
  });
  await searchField(page).fill("Fay");
  await page.getByRole("button", { name: "Running 0" }).click();

  const message = page.getByText(NO_MATCH_TEXT);
  await expect(message).toBeVisible();
  await expect(organizationTree(page)).toHaveCount(0);
  const offer = message.locator("..");
  await expect(offer.getByRole("button")).toHaveCount(1);
  await expectNoViolations(page);

  await offer.getByRole("button").click();

  await expect(searchField(page)).toHaveValue("");
  await expect(page.getByRole("button", { name: "All 6" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(message).toHaveCount(0);
  await expect(agentRows(page)).toHaveCount(6);
});

test("0040/FR-002: the filter stays for the window across a switch of middle view", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: FILTER_AGENTS,
    needsYou: FILTER_ITEMS,
  });
  await page.getByRole("button", { name: "Needs you 2" }).click();

  await openView(page, "Templates");
  await openView(page, "Organization");

  await expect(
    page.getByRole("button", { name: "Needs you 2" }),
  ).toHaveAttribute("aria-pressed", "true");
  await expect(agentRows(page)).toHaveCount(2);
});

// =========================================================================
// SC-002: Needs you in 2 actions, and counts that equal the status bar.
// =========================================================================

const THIRTY_AGENTS = buildOffice({
  projectCount: 3,
  teamCount: 6,
  membersPerTeam: 3,
  unassignedCount: 5,
});
const THIRTY_AGENT_COUNT = THIRTY_AGENTS.agents.length;
const ITEM_AGENT_NUMBERS = [3, 9, 14, 22];

const thirtyAgentOffice = () => ({
  agents: THIRTY_AGENTS.agents,
  projects: THIRTY_AGENTS.projects,
  hierarchy: THIRTY_AGENTS.hierarchy,
  needsYou: ITEM_AGENT_NUMBERS.map((number) =>
    item(`agent-${number}`, "bell", SECOND_MS),
  ),
});

test("0040/SC-002: from Office, Needs you and the top agent open in 2 actions within 5 s, 20 of 20 trials", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  expect(THIRTY_AGENT_COUNT).toBe(30);
  await openWindow(page, thirtyAgentOffice());

  for (let trial = 0; trial < TRIAL_COUNT; trial += 1) {
    await page.reload();
    await openView(page, "Office");
    await openView(page, "Organization");
    await expect(organizationTree(page)).toBeVisible();

    const startedAt = Date.now();
    await page.getByRole("button", { name: /^Needs you \d+$/ }).click();
    const topRow = agentRows(page).first();
    const label = (await topRow.getAttribute("aria-label")) ?? "";
    await topRow.click();
    const name = label.split(",")[0];
    await expect(agentHeading(page)).toHaveText(new RegExp(name));
    const elapsed = Date.now() - startedAt;

    expect(label, `trial ${trial} opened an agent with an item`).toContain(
      "needs you",
    );
    expect(elapsed, `trial ${trial}`).toBeLessThan(OPEN_TOP_AGENT_BUDGET_MS);
  }
});

const STATUS_CYCLE = ["waiting_for_input", "working", "stopped", "exited"];
/** These statuses end an agent's attention in the faked office, as in the real one. */
const ITEM_CLEARING_STATUSES = ["starting", "working", "stopped"];
const ITEM_EVERY_SAMPLES = 3;

test("0040/SC-002: in 20 samples the filter counts equal the status bar and the Needs you view within 2 s while statuses and items change", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  await openOrganization(page, thirtyAgentOffice());
  const statuses = new Map(
    THIRTY_AGENTS.agents.map(({ id, status }) => [id, status]),
  );
  const itemAgents = new Set(
    ITEM_AGENT_NUMBERS.map((number) => `agent-${number}`),
  );

  for (let sample = 0; sample < TRIAL_COUNT; sample += 1) {
    const changed = `agent-${(sample * 7 + 1) % THIRTY_AGENT_COUNT}`;
    const status = STATUS_CYCLE[sample % STATUS_CYCLE.length];
    statuses.set(changed, status);
    if (ITEM_CLEARING_STATUSES.includes(status)) itemAgents.delete(changed);
    const added =
      sample % ITEM_EVERY_SAMPLES === 0
        ? `agent-${(sample * 5 + 2) % THIRTY_AGENT_COUNT}`
        : null;
    if (added !== null) itemAgents.add(added);
    await page.evaluate(
      ([agentId, nextStatus, itemId]) => {
        window.__mockCore.setAgentStatus(agentId, nextStatus);
        if (itemId !== null) {
          window.__mockCore.attention(itemId, "bell", "5000");
        }
      },
      [changed, status, added] as const,
    );

    const expected = {
      all: THIRTY_AGENT_COUNT,
      running: [...statuses.values()].filter(isRunning).length,
      needsYou: itemAgents.size,
    };
    await expect
      .poll(
        async () => ({
          ...(await filterCounts(page)),
          statusBar: await statusBarAgentCount(page),
        }),
        { timeout: ITEM_UPDATE_BUDGET_MS, message: `sample ${sample}` },
      )
      .toEqual({ ...expected, statusBar: THIRTY_AGENT_COUNT });

    await openView(page, "Needs you");
    await expect
      .poll(() => needsYouViewItemCount(page), {
        timeout: ITEM_UPDATE_BUDGET_MS,
        message: `sample ${sample}`,
      })
      .toBe(expected.needsYou);
    await openView(page, "Organization");
  }
});

// =========================================================================
// SC-003: the hierarchy of 0002/SC-001 from the Organization view, by keyboard.
// =========================================================================

const TEAM_LEADS = ["Lead A", "Lead B"];
const MEMBERS_PER_TEAM = 6;
const CEO_NAME = "Ada";
const CLI_COMMAND = "claude";

/** Types into each labelled field with the keys, and sends the form with Enter in the last one. */
async function fillDialogByKeys(
  page: Page,
  dialogName: string,
  fields: readonly (readonly [label: string, text: string])[],
): Promise<void> {
  const dialog = page.getByRole("dialog", { name: dialogName });
  await expect(dialog).toBeVisible();
  for (const [label, text] of fields) {
    await dialog.getByLabel(label, { exact: true }).focus();
    await page.keyboard.type(text);
  }
  await page.keyboard.press("Enter");
  await expect(dialog).toHaveCount(0);
}

async function pressHeaderButtonByKeys(
  page: Page,
  name: string,
): Promise<void> {
  await shownView(page, "Organization")
    .getByRole("button", { name, exact: true })
    .first()
    .focus();
  await page.keyboard.press("Enter");
}

test("0040/SC-003: 1 CEO, 2 team leads, and 12 members are built from the Organization view by keyboard in under 10 minutes", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  await openWindow(page, { agents: [], projects: [] });
  await openView(page, "Organization");
  await countPointerActions(page);
  const startedAt = Date.now();

  await pressHeaderButtonByKeys(page, "Create CEO");
  await fillDialogByKeys(page, "New CEO", [
    ["Name", CEO_NAME],
    ["Command", CLI_COMMAND],
  ]);
  for (const leadName of TEAM_LEADS) {
    await pressHeaderButtonByKeys(page, "New team");
    await fillDialogByKeys(page, "New team", [
      ["Team name", `Team ${leadName}`],
      ["Team lead name", leadName],
      ["Team lead command", CLI_COMMAND],
    ]);
  }
  for (const leadName of TEAM_LEADS) {
    const team = organizationTree(page).getByRole("treeitem", {
      name: new RegExp(`^Team Team ${leadName},`),
    });
    for (let member = 1; member <= MEMBERS_PER_TEAM; member += 1) {
      await runMenuAction(
        page,
        team,
        `Actions for team Team ${leadName}`,
        "New member",
      );
      await fillDialogByKeys(page, `New member of team Team ${leadName}`, [
        ["Name", `${leadName} member ${member}`],
        ["Command", CLI_COMMAND],
      ]);
    }
  }
  const elapsed = Date.now() - startedAt;

  const names = await agentRowNames(page);
  expect(names).toHaveLength(1 + TEAM_LEADS.length * (1 + MEMBERS_PER_TEAM));
  expect(
    names.filter((name) => name.startsWith(`${CEO_NAME}, CEO,`)),
  ).toHaveLength(1);
  for (const leadName of TEAM_LEADS) {
    const leads = names.filter((name) => name.startsWith(`${leadName}, lead,`));
    expect(leads).toHaveLength(1);
    expect(leads[0]).toMatch(new RegExp(`parent ${CEO_NAME}$`));
    const members = names.filter((name) =>
      name.endsWith(`, member, parent ${leadName}`),
    );
    expect(members).toHaveLength(MEMBERS_PER_TEAM);
  }
  expect(await pointerActionCount(page)).toBe(0);
  expect(elapsed).toBeLessThan(BUILD_HIERARCHY_BUDGET_MS);
});

// =========================================================================
// SC-006: each row action on each row kind with the keyboard alone.
// =========================================================================

const KEYBOARD_PROJECT_SITE_ROW = "project:project-site";
const KEYBOARD_TEAM_ROW = "team:team-web";

const KEYBOARD_TREE: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-lead", role: "lead" },
      members: [{ id: "agent-member", role: "member" }],
    },
  ],
  unassigned: [{ id: "agent-loose", role: null }],
};

const KEYBOARD_AGENTS = [
  agent("agent-ceo", "Ada", "working"),
  agent("agent-lead", "Bo", "stopped", { project_id: SITE.id }),
  agent("agent-member", "Cy", "working", { project_id: SITE.id }),
  agent("agent-loose", "Di", "stopped", { project_id: SITE.id }),
  agent("agent-temp", "Tim", "working", {
    project_id: SITE.id,
    temp: { objective: "Check", creator: "agent-member" },
  }),
];

const PLAIN_TEMPLATE: TemplateSeed = {
  id: "template-plain",
  name: "Plain",
  kind: "agent",
  body: {
    body_version: 1,
    name_pattern: "keyed-{n}",
    command: "claude",
    working_folder: "/work/office",
    additions: { flags: [], env: [], startup_prompt: null },
    role: null,
    own_worktree: false,
  },
};

const SPARE: Project = {
  id: "project-spare",
  name: "Spare",
  folder: "/w/spare",
};
const SPARE_TOO: Project = {
  id: "project-spare-too",
  name: "Spare too",
  folder: "/w/spare-too",
};

const ACTION_TREE: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: SITE.id,
      created_at: 2,
      lead: { id: "agent-bo", role: "lead" },
      members: [
        { id: "agent-cy", role: "member" },
        { id: "agent-ned", role: "member" },
      ],
    },
    {
      id: "team-api",
      name: "API",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-eve", role: "lead" },
      members: [{ id: "agent-fay", role: "member" }],
    },
  ],
  unassigned: ["di", "gus", "hal", "sol"].map((name) => ({
    id: `agent-${name}`,
    role: null,
  })),
};

const siteAgent = (name: string, status: string, extra: Partial<Agent> = {}) =>
  agent(`agent-${name.toLowerCase()}`, name, status, {
    project_id: SITE.id,
    ...extra,
  });

const ACTION_AGENTS = [
  agent("agent-ceo", "Ada", "working"),
  siteAgent("Bo", "stopped"),
  siteAgent("Cy", "working"),
  siteAgent("Ned", "stopped"),
  siteAgent("Eve", "working"),
  siteAgent("Fay", "working"),
  siteAgent("Di", "stopped"),
  siteAgent("Gus", "stopped"),
  siteAgent("Hal", "stopped"),
  siteAgent("Sol", "asleep"),
  siteAgent("Tim", "working", {
    temp: { objective: "Check", creator: "agent-cy" },
  }),
  siteAgent("Tom", "stopped", {
    temp: { objective: "Look", creator: "agent-cy" },
  }),
];

async function openActionOffice(page: Page): Promise<void> {
  await openOrganization(page, {
    agents: ACTION_AGENTS,
    projects: [SITE, DOCS, SPARE, SPARE_TOO],
    hierarchy: ACTION_TREE,
    templates: [PLAIN_TEMPLATE],
  });
  await countPointerActions(page);
}

/** One tree row that a keyboard test works on: its key, kind word, and name. */
interface RowTarget {
  page: Page;
  key: string;
  kind: "agent" | "project" | "team";
  name: string;
}

const agentTarget = (
  page: Page,
  name: string,
  id = `agent-${name.toLowerCase()}`,
): RowTarget => ({
  page,
  key: agentRowKey(id),
  kind: "agent",
  name,
});
const projectTarget = (page: Page, project: Project): RowTarget => ({
  page,
  key: `project:${project.id}`,
  kind: "project",
  name: project.name,
});
const teamTarget = (page: Page, id: string, name: string): RowTarget => ({
  page,
  key: `team:${id}`,
  kind: "team",
  name,
});

const rowOf = (target: RowTarget): Locator => rowByKey(target.page, target.key);
const menuNameOf = (target: RowTarget): string =>
  `Actions for ${target.kind} ${target.name}`;
const pick = (target: RowTarget, label: string): Promise<void> =>
  runMenuAction(target.page, rowOf(target), menuNameOf(target), label);

/** The accessible name that starts a row's name. */
function rowNameStart(kind: RowTarget["kind"], name: string): RegExp {
  const prefix =
    kind === "agent" ? "" : `${kind === "team" ? "Team" : "Project"} `;
  return new RegExp(`^${escapeRegExp(prefix + name)},`);
}

const escapeRegExp = (text: string): string =>
  text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

async function expectMenuOffers(
  target: RowTarget,
  labels: readonly string[],
): Promise<void> {
  const offered = await menuLabels(
    target.page,
    rowOf(target),
    menuNameOf(target),
  );
  expect(offered.sort()).toEqual([...labels].sort());
}

/** Presses the button of an open dialog with the keys and waits for the dialog to close. */
async function confirmByKeys(
  page: Page,
  dialogName: string,
  button: string | RegExp,
): Promise<void> {
  const dialog = page.getByRole("dialog", { name: dialogName });
  await expect(dialog).toBeVisible();
  const confirm = dialog.getByRole("button", {
    name: button,
    exact: typeof button === "string",
  });
  await confirm.focus();
  await page.keyboard.press("Enter");
  await expect(dialog).toHaveCount(0);
}

async function typeNewName(page: Page, fieldName: string, text: string) {
  const field = page.getByRole("textbox", { name: fieldName });
  await expect(field).toBeFocused();
  await page.keyboard.press("Control+A");
  await page.keyboard.type(text);
  await page.keyboard.press("Enter");
  await expect(field).toHaveCount(0);
}

/** Rename in the row menu, then back with F2: both ways of FR-005 with the keys. */
async function renameAndRestore(target: RowTarget): Promise<void> {
  const renamed = `${target.name} two`;
  await pick(target, "Rename");
  await typeNewName(
    target.page,
    `New name for ${target.kind} ${target.name}`,
    renamed,
  );
  await expect(rowOf(target)).toHaveAccessibleName(
    rowNameStart(target.kind, renamed),
  );
  await rowOf(target).focus();
  await target.page.keyboard.press("F2");
  await typeNewName(
    target.page,
    `New name for ${target.kind} ${renamed}`,
    target.name,
  );
  await expect(rowOf(target)).toHaveAccessibleName(
    rowNameStart(target.kind, target.name),
  );
}

/** The menu key, F2, and Delete open the row's own menu, field, and question; Escape leaves each. */
async function expectKeysOpen(
  target: RowTarget,
  deleteQuestion: string,
): Promise<void> {
  const { page } = target;
  await rowOf(target).focus();
  await page.keyboard.press("ContextMenu");
  await expect(
    page.getByRole("menu", { name: menuNameOf(target) }),
  ).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(rowOf(target)).toBeFocused();
  await page.keyboard.press("F2");
  await expect(
    page.getByRole("textbox", {
      name: `New name for ${target.kind} ${target.name}`,
    }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(rowOf(target)).toBeFocused();
  // The Delete key of an active agent row asks the archive question (0044).
  await page.keyboard.press("Delete");
  const question = page.getByRole("dialog", { name: deleteQuestion });
  await expect(question).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(question).toHaveCount(0);
  await expect(rowOf(target)).toBeFocused();
}

async function openStep(target: RowTarget): Promise<void> {
  await pick(target, "Open");
  await expect(agentHeading(target.page)).toHaveText(new RegExp(target.name));
}

async function startStep(target: RowTarget): Promise<void> {
  await pick(target, "Start");
  await expect(
    agentTreeRowWithStatus(target.page, target.name, "starting"),
  ).toBeVisible();
}

async function stopStep(target: RowTarget): Promise<void> {
  await pick(target, "Stop");
  await confirmByKeys(target.page, `Stop ${target.name}?`, /^Stop/);
  await expect(
    agentTreeRowWithStatus(target.page, target.name, "stopped"),
  ).toBeVisible();
}

async function endTempStep(
  target: RowTarget,
  viaDeleteKey = false,
): Promise<void> {
  if (viaDeleteKey) {
    await rowOf(target).focus();
    await target.page.keyboard.press("Delete");
  } else {
    await pick(target, "End temp");
  }
  await confirmByKeys(target.page, `End ${target.name}?`, "End temp");
  // The app asks the office to stop the temp; the office ends it.
  const agentId = target.key.replace("agent:", "");
  await expect
    .poll(async () =>
      (await requestsOfKinds(target.page, ["agent.stop"])).map(
        (request) => request.fields.agent_id,
      ),
    )
    .toContain(agentId);
}

async function archiveStep(target: RowTarget): Promise<void> {
  await pick(target, "Archive");
  await confirmByKeys(target.page, `Archive ${target.name}?`, "Archive");
  await expect(rowOf(target)).toHaveCount(0);
}

const placeResultOf = (page: Page): Locator =>
  page.locator("[data-place-result]");

async function moveStep(target: RowTarget): Promise<void> {
  await pick(target, "Move to");
  const subject = target.kind === "team" ? `team ${target.name}` : target.name;
  await confirmByKeys(target.page, `Move ${subject}`, "Move");
  await expect(placeResultOf(target.page)).toContainText(
    `${target.kind === "team" ? "Team " : ""}${target.name} moved to`,
  );
}

async function changeLeadStep(
  target: RowTarget,
  dialogName: string,
  label: "Change lead" | "Make lead",
): Promise<void> {
  await pick(target, label);
  await confirmByKeys(target.page, dialogName, "Change lead");
  await expect(placeResultOf(target.page)).toContainText("is the lead of team");
}

async function createFromTemplateStep(
  target: RowTarget,
  dialog = "Create from template",
): Promise<void> {
  await pick(target, "From template");
  await confirmByKeys(target.page, dialog, "Create agent");
  await expect(
    organizationTree(target.page).getByRole("treeitem", { name: /^keyed/ }),
  ).toBeVisible();
}

async function expectNoPointerActions(page: Page): Promise<void> {
  expect(await pointerActionCount(page)).toBe(0);
}

test("0040/SC-006: every action of the CEO row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const ada = agentTarget(page, "Ada", "agent-ceo");
  await expectMenuOffers(ada, [
    "Open",
    "Stop",
    "Rename",
    "New team",
    "Archive",
  ]);
  await expectKeysOpen(ada, "Archive Ada?");

  await openStep(ada);
  await renameAndRestore(ada);
  await pick(ada, "New team");
  await fillDialogByKeys(page, "New team", [
    ["Team name", "Ops"],
    ["Team lead name", "Lia"],
    ["Team lead command", CLI_COMMAND],
  ]);
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Team Ops,/ }),
  ).toBeVisible();
  await stopStep(ada);
  await startStep(ada);
  await archiveStep(ada);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a project row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const docs = projectTarget(page, DOCS);
  await expectMenuOffers(docs, [
    "Rename",
    "New team",
    "New agent",
    "From template",
    "Delete project",
  ]);
  await expectKeysOpen(docs, "Delete project Docs?");

  await renameAndRestore(docs);
  await pick(docs, "New team");
  await fillDialogByKeys(page, "New team", [
    ["Team name", "Docs crew"],
    ["Team lead name", "Dora"],
    ["Team lead command", CLI_COMMAND],
  ]);
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Team Docs crew,/ }),
  ).toBeVisible();
  await pick(docs, "New agent");
  await fillDialogByKeys(page, "New agent", [["Name", "Docs agent"]]);
  await expect(agentTreeRow(page, "Docs agent")).toBeVisible();
  await createFromTemplateStep(docs);

  const spare = projectTarget(page, SPARE);
  await pick(spare, "Delete project");
  await confirmByKeys(page, "Delete project Spare?", "Delete project");
  await expect(rowOf(spare)).toHaveCount(0);
  const spareToo = projectTarget(page, SPARE_TOO);
  await rowOf(spareToo).focus();
  await page.keyboard.press("Delete");
  await confirmByKeys(page, "Delete project Spare too?", "Delete project");
  await expect(rowOf(spareToo)).toHaveCount(0);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a team row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const web = teamTarget(page, "team-web", "Web");
  await expectMenuOffers(web, [
    "Rename",
    "Move to",
    "Change lead",
    "New member",
    "From template",
    "Delete team",
  ]);
  await expectKeysOpen(web, "Delete team Web?");

  await renameAndRestore(web);
  await moveStep(web);
  await changeLeadStep(web, "Change the lead of team Web", "Change lead");
  await pick(web, "New member");
  await fillDialogByKeys(page, "New member of team Web", [
    ["Name", "Newcomer"],
    ["Command", CLI_COMMAND],
  ]);
  await expect(agentTreeRow(page, "Newcomer")).toBeVisible();
  await createFromTemplateStep(web);
  await pick(web, "Delete team");
  await confirmByKeys(page, "Delete team Web?", "Delete team");
  await expect(rowOf(web)).toHaveCount(0);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a lead row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const bo = agentTarget(page, "Bo");
  const eve = agentTarget(page, "Eve");
  await expectMenuOffers(bo, [
    "Open",
    "Start",
    "Rename",
    "Change lead",
    "Archive",
  ]);
  await expectKeysOpen(bo, "Archive Bo?");

  await openStep(bo);
  await renameAndRestore(bo);
  await changeLeadStep(eve, "Change the lead of team API", "Change lead");
  await startStep(bo);
  await stopStep(bo);
  await archiveStep(bo);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a member row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const cy = agentTarget(page, "Cy");
  await expectMenuOffers(cy, [
    "Open",
    "Stop",
    "Rename",
    "Move to",
    "Make lead",
    "Archive",
  ]);
  await expectKeysOpen(cy, "Archive Cy?");

  await openStep(cy);
  await renameAndRestore(cy);
  await moveStep(agentTarget(page, "Fay"));
  await changeLeadStep(
    agentTarget(page, "Ned"),
    "Make Ned a lead",
    "Make lead",
  );
  await stopStep(cy);
  await startStep(cy);
  await archiveStep(cy);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a row of an agent without a role runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const di = agentTarget(page, "Di");
  await expectMenuOffers(di, [
    "Open",
    "Start",
    "Rename",
    "Move to",
    "Make lead",
    "Archive",
  ]);
  await expectMenuOffers(agentTarget(page, "Sol"), [
    "Open",
    "Wake",
    "Rename",
    "Move to",
    "Make lead",
    "Archive",
  ]);
  await expectKeysOpen(di, "Archive Di?");

  await openStep(di);
  await renameAndRestore(di);
  await moveStep(agentTarget(page, "Gus"));
  await changeLeadStep(
    agentTarget(page, "Hal"),
    "Make Hal a lead",
    "Make lead",
  );
  await pick(agentTarget(page, "Sol"), "Wake");
  await expect
    .poll(async () => (await requestsOfKinds(page, ["wake.start"])).length)
    .toBe(1);
  await startStep(di);
  await stopStep(di);
  await archiveStep(di);

  await expectNoPointerActions(page);
});

test("0040/SC-006: every action of a temp row runs with the keys alone and 0 pointer actions", async ({
  page,
}) => {
  await openActionOffice(page);
  const tom = agentTarget(page, "Tom");
  const tim = agentTarget(page, "Tim");
  await expectMenuOffers(tom, ["Open", "Start", "Rename"]);
  await expectMenuOffers(tim, ["Open", "End temp", "Rename"]);
  await expectKeysOpen(tim, "End Tim?");

  await openStep(tom);
  await renameAndRestore(tom);
  await startStep(tom);
  await endTempStep(tom);
  await endTempStep(tim, true);

  await expectNoPointerActions(page);
});

// =========================================================================
// SC-007: an accessibility scan in the six states.
// =========================================================================

const SCAN_TREE: HierarchyTree = {
  ...KEYBOARD_TREE,
  unassigned: [
    { id: "agent-loose", role: null },
    { id: "agent-stray", role: null },
  ],
};

test("0040/SC-007: axe finds 0 serious or critical violations with every row kind, no match, the project detail, the team detail, the row menu, and the Move to choice", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [...KEYBOARD_AGENTS, agent("agent-stray", "Zed", "stopped")],
    projects: [SITE, DOCS],
    hierarchy: SCAN_TREE,
  });

  // Every row kind: CEO, project, team, lead, member, agent without a role, temp, and both groups.
  await expect(organizationTree(page).getByRole("treeitem")).toHaveCount(12);
  await expect(rowByKey(page, "no-project")).toBeVisible();
  await expect(rowByKey(page, "no-team:project-site")).toBeVisible();
  await expect(agentTreeRow(page, "Tim")).toBeVisible();
  await expectNoViolations(page);

  // A filter that matches nothing.
  await page.getByRole("button", { name: /^Needs you 0$/ }).click();
  await expect(page.getByText(NO_MATCH_TEXT)).toBeVisible();
  await expectNoViolations(page);
  await page.getByRole("button", { name: "Show all agents" }).click();

  // The project detail and the team detail.
  await rowByKey(page, KEYBOARD_PROJECT_SITE_ROW).click();
  await expect(agentHeading(page)).toHaveText("Project Site");
  await expectNoViolations(page);
  await rowByKey(page, KEYBOARD_TEAM_ROW).click();
  await expect(agentHeading(page)).toHaveText("Team Web");
  await expectNoViolations(page);

  // The row action menu.
  await agentTreeRow(page, "Cy").focus();
  await page.keyboard.press("Shift+F10");
  await expect(
    page.getByRole("menu", { name: "Actions for agent Cy" }),
  ).toBeVisible();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");

  // The Move to choice.
  await runMenuAction(
    page,
    agentTreeRow(page, "Cy"),
    "Actions for agent Cy",
    "Move to",
  );
  await expect(page.getByRole("dialog", { name: "Move Cy" })).toBeVisible();
  await expectNoViolations(page);
});

// =========================================================================
// SC-008: 200 agents in 20 teams and 10 projects.
// =========================================================================

const LARGE_OFFICE = buildOffice({
  projectCount: 10,
  teamCount: 20,
  membersPerTeam: 8,
  unassignedCount: 19,
});
const LARGE_ITEM_AGENT_IDS = Array.from(
  { length: 8 },
  (_, index) => `agent-${index * 23 + 4}`,
);

async function openLargeOffice(page: Page): Promise<void> {
  await openOrganization(page, {
    agents: LARGE_OFFICE.agents,
    projects: LARGE_OFFICE.projects,
    hierarchy: LARGE_OFFICE.hierarchy,
    needsYou: LARGE_ITEM_AGENT_IDS.map((id) => item(id, "bell", SECOND_MS)),
  });
  await expect(agentRows(page)).toHaveCount(LARGE_OFFICE.agents.length);
}

test("0040/SC-008: with 200 agents in 20 teams and 10 projects a search and a filter change show within 1 s, 20 of 20 trials each", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  expect(LARGE_OFFICE.agents).toHaveLength(200);
  await openLargeOffice(page);
  const running = LARGE_OFFICE.agents.filter(({ status }) =>
    isRunning(status),
  ).length;
  const filters = [
    { button: /^Running \d+$/, shown: running },
    { button: /^Needs you \d+$/, shown: LARGE_ITEM_AGENT_IDS.length },
  ];

  for (let trial = 0; trial < TRIAL_COUNT; trial += 1) {
    const text = `Agent ${padded(trial, 2)}`;
    const matching = LARGE_OFFICE.agents.filter(({ name }) =>
      name.includes(text),
    ).length;
    let startedAt = Date.now();
    await searchField(page).fill(text);
    await expect(agentRows(page)).toHaveCount(matching, {
      timeout: SEARCH_AND_FILTER_BUDGET_MS,
    });
    expect(Date.now() - startedAt, `search trial ${trial}`).toBeLessThan(
      SEARCH_AND_FILTER_BUDGET_MS,
    );
    await searchField(page).fill("");
    await expect(agentRows(page)).toHaveCount(LARGE_OFFICE.agents.length);

    const filter = filters[trial % filters.length];
    startedAt = Date.now();
    await page.getByRole("button", { name: filter.button }).click();
    await expect(agentRows(page)).toHaveCount(filter.shown, {
      timeout: SEARCH_AND_FILTER_BUDGET_MS,
    });
    expect(Date.now() - startedAt, `filter trial ${trial}`).toBeLessThan(
      SEARCH_AND_FILTER_BUDGET_MS,
    );
    await page.getByRole("button", { name: /^All \d+$/ }).click();
    await expect(agentRows(page)).toHaveCount(LARGE_OFFICE.agents.length);
  }
});

const CHANGED_STATUSES = ["exited", "failed"];

test("0040/SC-008: with 200 agents a status change shows on its row within 2 s, 20 of 20 trials", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  await openLargeOffice(page);

  for (let trial = 0; trial < TRIAL_COUNT; trial += 1) {
    const target = LARGE_OFFICE.agents[(trial * 9 + 5) % 200];
    const status = CHANGED_STATUSES[trial % CHANGED_STATUSES.length];

    const startedAt = Date.now();
    await page.evaluate(
      ([agentId, nextStatus]) =>
        window.__mockCore.pushEvent({
          type: "agent.status",
          agent_id: agentId,
          status: nextStatus,
        } as never),
      [target.id, status],
    );
    await expect(
      agentTreeRowWithStatus(page, target.name, statusWord(status)),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });

    expect(Date.now() - startedAt, `trial ${trial}`).toBeLessThan(
      ITEM_UPDATE_BUDGET_MS,
    );
  }
});

interface ArrowLatency {
  keydownAt: number | null;
  deltas: number[];
}
declare global {
  interface Window {
    __arrowLatency?: ArrowLatency;
  }
}

test("0040/SC-008: with 200 agents an arrow key moves the focus to the next row within 100 ms, 20 of 20 trials", async ({
  page,
}) => {
  await openLargeOffice(page);
  const keys = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((rows) => rows.map((row) => row.getAttribute("data-row-key")));
  await organizationTree(page).getByRole("treeitem").first().focus();
  // The delay is read in the page, from the key press to the focus on the row.
  await page.evaluate(() => {
    const latency: ArrowLatency = { keydownAt: null, deltas: [] };
    window.__arrowLatency = latency;
    document.addEventListener(
      "keydown",
      () => (latency.keydownAt = Date.now()),
      true,
    );
    document.addEventListener(
      "focusin",
      (event) => {
        const target = event.target;
        const isRow =
          target instanceof HTMLElement && target.dataset.rowKey !== undefined;
        if (latency.keydownAt === null || !isRow) return;
        latency.deltas.push(Date.now() - latency.keydownAt);
        latency.keydownAt = null;
      },
      true,
    );
  });

  for (let trial = 0; trial < TRIAL_COUNT; trial += 1) {
    await page.keyboard.press("ArrowDown");
    await expect
      .poll(() =>
        page.evaluate(() =>
          document.activeElement?.getAttribute("data-row-key"),
        ),
      )
      .toBe(keys[trial + 1]);
  }

  const deltas = await page.evaluate(() => window.__arrowLatency?.deltas ?? []);
  expect(deltas).toHaveLength(TRIAL_COUNT);
  for (const [trial, delta] of deltas.entries()) {
    expect(delta, `trial ${trial}`).toBeLessThan(ARROW_FOCUS_BUDGET_MS);
  }
});

// =========================================================================
// SC-009: temps 3 deep show at levels 4, 5, and 6.
// =========================================================================

test("0040/SC-009: temps 3 deep under a member show under their parents at aria-level 4, 5, and 6", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [
      agent("agent-ceo", "Ada"),
      agent("agent-lead", "Bo", "working", { project_id: SITE.id }),
      agent("agent-member", "Cy", "working", { project_id: SITE.id }),
      agent("agent-t1", "Tim", "working", {
        project_id: SITE.id,
        created_at: FIRST_CREATED_AT + 1,
        temp: { objective: "One", creator: "agent-member" },
      }),
      agent("agent-t2", "Tam", "working", {
        project_id: SITE.id,
        created_at: FIRST_CREATED_AT + 2,
        temp: { objective: "Two", creator: "agent-t1" },
      }),
      agent("agent-t3", "Tom", "working", {
        project_id: SITE.id,
        created_at: FIRST_CREATED_AT + 3,
        temp: { objective: "Three", creator: "agent-t2" },
      }),
    ],
    projects: [SITE],
    hierarchy: {
      ...KEYBOARD_TREE,
      unassigned: [],
    },
  });

  const rows = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => ({
        level: item.getAttribute("aria-level"),
        label: item.getAttribute("aria-label") ?? "",
      })),
    );
  const memberIndex = rows.findIndex(({ label }) => label.startsWith("Cy,"));
  const below = rows.slice(memberIndex, memberIndex + 4);

  expect(below.map(({ level }) => level)).toEqual(["3", "4", "5", "6"]);
  expect(below.map(({ label }) => label.split(",")[0])).toEqual([
    "Cy",
    "Tim",
    "Tam",
    "Tom",
  ]);
  expect(below.slice(1).map(({ label }) => label.split(", temp")[1])).toEqual([
    ", working, parent Cy",
    ", working, parent Tim",
    ", working, parent Tam",
  ]);
});

// =========================================================================
// SC-010: deleting a team with 5 running agents.
// =========================================================================

const DELETED_TEAM_MEMBER_COUNT = 4;

function teamOfFiveRunning(): {
  agents: Agent[];
  hierarchy: HierarchyTree;
} {
  const members = Array.from(
    { length: DELETED_TEAM_MEMBER_COUNT },
    (_, index) =>
      agent(`agent-m${index}`, `Member${index}`, "working", {
        project_id: SITE.id,
      }),
  );
  return {
    agents: [
      agent("agent-ceo", "Ada"),
      agent("agent-lead", "Bo", "working", { project_id: SITE.id }),
      ...members,
    ],
    hierarchy: {
      ...KEYBOARD_TREE,
      teams: [
        {
          ...KEYBOARD_TREE.teams[0],
          members: members.map(({ id }) => ({ id, role: "member" })),
        },
      ],
      unassigned: [],
    },
  };
}

const TEAM_AGENT_NAMES = [
  "Bo",
  ...Array.from(
    { length: DELETED_TEAM_MEMBER_COUNT },
    (_, index) => `Member${index}`,
  ),
];

async function openTeamOfFive(page: Page): Promise<void> {
  const { agents, hierarchy } = teamOfFiveRunning();
  await openOrganization(page, { agents, projects: [SITE], hierarchy });
  await expect(agentRows(page)).toHaveCount(agents.length);
}

/** The agent rows that sit right under the No team group of the Site project, as the tree shows them. */
async function noTeamGroupMembers(page: Page): Promise<string[]> {
  const rows = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((row) => ({
        key: row.getAttribute("data-row-key") ?? "",
        level: Number(row.getAttribute("aria-level")),
        label: row.getAttribute("aria-label") ?? "",
      })),
    );
  const groupIndex = rows.findIndex(
    ({ key }) => key === "no-team:project-site",
  );
  if (groupIndex === -1) return [];
  const below: string[] = [];
  for (const row of rows.slice(groupIndex + 1)) {
    if (row.level <= rows[groupIndex].level) break;
    below.push(row.label);
  }
  return below;
}

test("0040/SC-010: a deleted team of 5 running agents leaves them running without a restart in the No team group within 2 s", async ({
  page,
}) => {
  await openTeamOfFive(page);
  await rowByKey(page, KEYBOARD_TEAM_ROW).focus();
  await page.keyboard.press("Delete");
  const question = page.getByRole("dialog", { name: "Delete team Web?" });
  await expect(question).toContainText("5 agents lose their team");

  const startedAt = Date.now();
  await question.getByRole("button", { name: "Delete team" }).click();
  await expect
    .poll(async () => (await noTeamGroupMembers(page)).length, {
      timeout: ITEM_UPDATE_BUDGET_MS,
    })
    .toBe(TEAM_AGENT_NAMES.length);
  expect(Date.now() - startedAt).toBeLessThan(ITEM_UPDATE_BUDGET_MS);

  const shown = await noTeamGroupMembers(page);
  for (const name of TEAM_AGENT_NAMES) {
    expect(
      shown.filter((label) => label.startsWith(`${name}, working, no role`)),
      `${name} is running without a role`,
    ).toHaveLength(1);
  }
  await expect(rowByKey(page, KEYBOARD_TEAM_ROW)).toHaveCount(0);
  expect(await lifecycleRequests(page)).toEqual([]);
  expect(await requestsOfKinds(page, ["team.delete"])).toHaveLength(1);
});

test("0040/SC-010: cancelling the delete of a team of 5 running agents changes nothing", async ({
  page,
}) => {
  await openTeamOfFive(page);
  const before = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) => items.map((row) => row.getAttribute("aria-label")));
  await rowByKey(page, KEYBOARD_TEAM_ROW).focus();
  await page.keyboard.press("Delete");
  const question = page.getByRole("dialog", { name: "Delete team Web?" });
  await expect(question).toBeVisible();

  await question.getByRole("button", { name: "Cancel" }).click();

  await expect(question).toHaveCount(0);
  await expect(rowByKey(page, KEYBOARD_TEAM_ROW)).toBeFocused();
  const after = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) => items.map((row) => row.getAttribute("aria-label")));
  expect(after).toEqual(before);
  expect(await requestsOfKinds(page, ["team.delete"])).toEqual([]);
  expect(await lifecycleRequests(page)).toEqual([]);
});

// =========================================================================
// SC-012: lead changes of a team with running agents.
// =========================================================================

const LEAD_TEAM_NAMES = ["Bo", "Cy", "Di", "Eve"];
const LEAD_CHANGE_DIALOG = "Change the lead of team Web";

const LEAD_TEAM_AGENTS = [
  agent("agent-ceo", "Ada"),
  agent("agent-lead", "Bo", "working", { project_id: SITE.id }),
  agent("agent-cy", "Cy", "working", { project_id: SITE.id }),
  agent("agent-di", "Di", "working", { project_id: SITE.id }),
  agent("agent-eve", "Eve", "working", { project_id: SITE.id }),
];

const LEAD_TEAM_TREE: HierarchyTree = {
  ...KEYBOARD_TREE,
  teams: [
    {
      ...KEYBOARD_TREE.teams[0],
      members: [
        { id: "agent-cy", role: "member" },
        { id: "agent-di", role: "member" },
        { id: "agent-eve", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

/** Picks the new lead by its place in the choice and confirms; returns its name. */
async function changeLeadTo(
  page: Page,
  candidateIndex: number,
): Promise<{ leadName: string; confirmedAt: number }> {
  await runMenuAction(
    page,
    rowByKey(page, KEYBOARD_TEAM_ROW),
    "Actions for team Web",
    "Change lead",
  );
  const dialog = page.getByRole("dialog", { name: LEAD_CHANGE_DIALOG });
  await expect(dialog).toBeVisible();
  const choice = dialog
    .getByRole("group", { name: "New lead" })
    .getByRole("radio")
    .nth(candidateIndex);
  const label =
    (await choice.evaluate(
      (input) => (input as HTMLInputElement).labels?.[0]?.textContent,
    )) ?? "";
  await choice.check();
  const confirmedAt = Date.now();
  await dialog.getByRole("button", { name: "Change lead" }).click();
  return { leadName: label.split(",")[0].trim(), confirmedAt };
}

/** The lead has the CEO as parent, and each member has the new lead as parent. */
async function expectLeadOf(page: Page, leadName: string): Promise<void> {
  const names = await agentRowNames(page);
  const teamRows = names.filter((name) =>
    LEAD_TEAM_NAMES.some((member) => name.startsWith(`${member},`)),
  );
  const leads = teamRows.filter((name) => name.includes(", lead,"));
  expect(leads).toHaveLength(1);
  expect(leads[0]).toMatch(new RegExp(`^${leadName}, lead, .*parent Ada$`));
  const members = teamRows.filter((name) => !name.includes(", lead,"));
  expect(members).toHaveLength(LEAD_TEAM_NAMES.length - 1);
  for (const member of members) {
    expect(member).toMatch(new RegExp(`, member, parent ${leadName}$`));
  }
}

test("0040/SC-012: 10 lead changes of a team with a running lead and 3 running members start, stop, and restart no agent and leave 1 lead under the CEO", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  await openOrganization(page, {
    agents: LEAD_TEAM_AGENTS,
    projects: [SITE],
    hierarchy: LEAD_TEAM_TREE,
  });

  for (let change = 0; change < LEAD_CHANGE_COUNT; change += 1) {
    const { leadName, confirmedAt } = await changeLeadTo(
      page,
      change % (LEAD_TEAM_NAMES.length - 1),
    );
    await expect(agentTreeRow(page, leadName)).toHaveAccessibleName(
      new RegExp(`^${leadName}, lead,`),
      { timeout: ITEM_UPDATE_BUDGET_MS },
    );
    const elapsed = Date.now() - confirmedAt;
    await expectLeadOf(page, leadName);
    expect(elapsed, `change ${change}`).toBeLessThan(ITEM_UPDATE_BUDGET_MS);
  }

  expect(await requestsOfKinds(page, ["team.change_lead"])).toHaveLength(
    LEAD_CHANGE_COUNT,
  );
  expect(await lifecycleRequests(page)).toEqual([]);
  expect(await sentTerminalInputs(page)).toEqual([]);
  for (const name of LEAD_TEAM_NAMES) {
    await expect(agentTreeRowWithStatus(page, name, "working")).toBeVisible();
  }
});

const HELD_LEAD_OFFICE = {
  agents: LEAD_TEAM_AGENTS,
  projects: [SITE],
  hierarchy: LEAD_TEAM_TREE,
  holds: {
    office: null,
    agents: [
      {
        agent_id: "agent-lead",
        set_by: "user" as const,
        reason: null,
        since: 1,
      },
    ],
  },
};

test("0040/SC-012: in 5 lead changes with the old lead on hold, the old lead and every agent that was held stay held", async ({
  context,
}) => {
  test.setTimeout(LONG_TEST_TIMEOUT_MS);
  const holdMark = /On hold|held by/;

  for (let trial = 0; trial < HELD_LEAD_CHANGE_COUNT; trial += 1) {
    const page = await context.newPage();
    await openOrganization(page, HELD_LEAD_OFFICE);
    for (const name of LEAD_TEAM_NAMES) {
      await expect(agentTreeRow(page, name)).toHaveAccessibleName(holdMark);
    }

    const { leadName } = await changeLeadTo(page, trial % 3);

    await expect(agentTreeRow(page, leadName)).toHaveAccessibleName(
      new RegExp(`^${leadName}, lead,`),
    );
    await expect(agentTreeRow(page, "Bo")).toHaveAccessibleName(/On hold/);
    for (const name of LEAD_TEAM_NAMES) {
      await expect(
        agentTreeRow(page, name),
        `trial ${trial}: ${name} is held`,
      ).toHaveAccessibleName(holdMark);
    }
    expect(await lifecycleRequests(page)).toEqual([]);
    await page.close();
  }
});

// =========================================================================
// SC-013: no shortcut opens an agent by its position.
// =========================================================================

const POSITION_DIGITS = Array.from({ length: 9 }, (_, index) => index + 1);
const POSITION_KEYS = POSITION_DIGITS.map((digit) => `Alt+${digit}`);
const MAC_POSITION_KEYS = POSITION_DIGITS.map((digit) => `Meta+${digit}`);
const MAC_PLATFORM = "MacIntel";
const SHORTCUT_TITLES = [
  "Leave the terminal",
  "Next region",
  "Previous region",
  "Switch agent",
  "Next that needs you",
  "Hold the office",
];
const POSITION_AGENTS = Array.from({ length: 10 }, (_, index) =>
  agent(`agent-${index + 1}`, `Agent ${index + 1}`, "working", {
    created_at: FIRST_CREATED_AT + index,
  }),
);
const STARTING_AGENT = "Agent 10";
const NO_AGENT_HEADING = "No agent selected";
/** The time that an agent opened by a key may need, after the next frame. */
const LATE_OPEN_SETTLE_MS = 500;
const ESCAPE_CHARACTER = "\u001b";

async function pressAll(page: Page, keys: string[]): Promise<void> {
  for (const key of keys) await page.keyboard.press(key);
}

/** Waits one frame and a settle time, so that an agent that opens late shows. */
async function waitForLateOpen(page: Page): Promise<void> {
  await page.evaluate(
    (settleMs) =>
      new Promise<void>((resolve) =>
        requestAnimationFrame(() => setTimeout(resolve, settleMs)),
      ),
    LATE_OPEN_SETTLE_MS,
  );
}

async function expectNoAgentOpened(page: Page): Promise<void> {
  await waitForLateOpen(page);
  await expect(agentHeading(page)).toHaveText(NO_AGENT_HEADING);
  await expect(page.getByLabel(/^Terminal of /)).toHaveCount(0);
}

async function openStartingTerminal(page: Page): Promise<void> {
  await officeScene(page)
    .getByRole("button", { name: new RegExp(`^${STARTING_AGENT},`) })
    .click();
  await expect(terminalInput(page, STARTING_AGENT)).toBeFocused();
}

async function expectStillOnStartingAgent(page: Page): Promise<void> {
  await waitForLateOpen(page);
  await expect(agentHeading(page)).toHaveText(new RegExp(STARTING_AGENT));
  await expect(page.getByLabel(/^Terminal of /)).toHaveCount(1);
  await expect(terminalInput(page, STARTING_AGENT)).toBeFocused();
}

test("0040/SC-013: Alt+1 to Alt+9 open no agent from the window or from a focused terminal, and the keys reach the CLI", async ({
  page,
}) => {
  await openWindow(page, { agents: POSITION_AGENTS });
  await expect(officeScene(page)).toBeVisible();

  await pressAll(page, POSITION_KEYS);
  await expectNoAgentOpened(page);
  expect(await sentTerminalInputs(page)).toEqual([]);

  await openStartingTerminal(page);
  await pressAll(page, POSITION_KEYS);

  await expectStillOnStartingAgent(page);
  // Each key is a plain terminal key now: the CLI gets Escape and the digit.
  await expect
    .poll(async () => (await sentTerminalInputs(page)).join(""))
    .toBe(
      POSITION_DIGITS.map((digit) => `${ESCAPE_CHARACTER}${digit}`).join(""),
    );
});

test("0040/SC-013: Cmd+1 to Cmd+9 on macOS open no agent from the window or from a focused terminal", async ({
  page,
}) => {
  await page.addInitScript((platform) => {
    Object.defineProperty(navigator, "platform", { get: () => platform });
  }, MAC_PLATFORM);
  await openWindow(page, { agents: POSITION_AGENTS });
  await expect(officeScene(page)).toBeVisible();

  await pressAll(page, MAC_POSITION_KEYS);
  await expectNoAgentOpened(page);

  await openStartingTerminal(page);
  await pressAll(page, MAC_POSITION_KEYS);

  await expectStillOnStartingAgent(page);
  expect(await sentTerminalInputs(page)).toEqual([]);

  // The app took the platform as macOS: its shortcut list shows Cmd keys,
  // and none of them is a position key.
  const section = await openShortcutList(page);
  await expect(
    section
      .getByRole("row")
      .filter({ has: page.getByRole("rowheader", { name: "Switch agent" }) }),
  ).toContainText("Cmd+K");
  await expect(section.getByText(/Cmd\+[1-9]/)).toHaveCount(0);
});

/** Opens the list of shortcuts in Settings. */
async function openShortcutList(page: Page): Promise<Locator> {
  await openView(page, "Settings");
  const section = page.getByRole("region", { name: "Shortcuts" });
  await expect(section).toBeVisible();
  await section.getByText(/^Show all shortcuts/).click();
  return section;
}

test("0040/SC-013: the Shortcuts section of Settings lists no open agent action", async ({
  page,
}) => {
  await openWindow(page, { agents: POSITION_AGENTS });

  const section = await openShortcutList(page);

  const titles = await section.getByRole("rowheader").allInnerTexts();
  expect(titles.map((title) => title.trim())).toEqual(SHORTCUT_TITLES);
  await expect(section.getByText(/open agent/i)).toHaveCount(0);
  await expect(section.getByText(/Alt\+[1-9]/)).toHaveCount(0);
});

test("0040/SC-013: a stored value with an open agent change loads with its other changes kept and Alt+3 opens nothing", async ({
  page,
}) => {
  await openWindow(page, {
    agents: POSITION_AGENTS,
    appShortcuts: '{"agent_3":"Alt+3","switcher":"Ctrl+Shift+P"}',
  });

  const section = await openShortcutList(page);

  const switcher = section
    .getByRole("row")
    .filter({ has: page.getByRole("rowheader", { name: "Switch agent" }) });
  await expect(switcher).toContainText("Ctrl+Shift+P");
  const titles = await section.getByRole("rowheader").allInnerTexts();
  expect(titles.map((title) => title.trim())).toEqual(SHORTCUT_TITLES);
  await page.keyboard.press("Alt+3");
  await waitForLateOpen(page);
  await expect(agentHeading(page)).toHaveText(NO_AGENT_HEADING);
  await expect(page.getByLabel(/^Terminal of /)).toHaveCount(0);
});
