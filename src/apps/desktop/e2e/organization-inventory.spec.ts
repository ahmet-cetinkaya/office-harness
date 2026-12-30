// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Session } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { chooseOption } from "./support/choice-field";
import type { MockCoreOptions, OfficeSeed } from "./support/mock-core";
import {
  navigationRow,
  openAgentTab,
  openView,
  shownView,
} from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  item,
  officeScene,
  openWindow,
  organizationTree,
  projectSwitcher,
  searchField,
  SECOND_MS,
  shortList,
} from "./support/window-fixtures";

// Every test of this file shows one row of the capability table of
// specs/changes/archive/0040-organization-screen/inventory.md in the place that the
// last column of the row names (0040/SC-001).

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const ALPHA = { id: "project-alpha", name: "Alpha", folder: "/work/alpha" };
const BETA = { id: "project-beta", name: "Beta", folder: "/work/beta" };

/** The CEO, and the team Web of project Site with its lead Bo and member Cy. */
const WEB_TREE: HierarchyTree = {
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
  unassigned: [],
};

const WEB_AGENTS = [
  agent("agent-ceo", "Ada"),
  agent("agent-lead", "Bo", "stopped", { project_id: SITE.id }),
  agent("agent-member", "Cy", "waiting_for_input", { project_id: SITE.id }),
];

const TYPEAHEAD_RESET_MS = 500;

const CY_WAITS = item("agent-member", "waiting_for_input", 10 * SECOND_MS);

/** Web plus the team API of lead Eve, Di without a role, and Tim, a temp of Bo. */
const PLACES_TREE: HierarchyTree = {
  ...WEB_TREE,
  teams: [
    ...WEB_TREE.teams,
    {
      id: "team-api",
      name: "API",
      project_id: SITE.id,
      created_at: 2,
      lead: { id: "agent-eve", role: "lead" },
      members: [],
    },
  ],
  unassigned: [{ id: "agent-di", role: null }],
};

const PLACES_AGENTS = [
  ...WEB_AGENTS,
  agent("agent-eve", "Eve", "working", { project_id: SITE.id }),
  agent("agent-di", "Di", "stopped", { project_id: SITE.id }),
  agent("agent-tim", "Tim", "working", {
    project_id: SITE.id,
    temp: { objective: "Check", creator: "agent-lead" },
  }),
];

const row = (page: Page, name: RegExp): Locator =>
  organizationTree(page).getByRole("treeitem", { name });

async function openOrganization(
  page: Page,
  office: OfficeSeed = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await openWindow(
    page,
    { agents: WEB_AGENTS, projects: [SITE], hierarchy: WEB_TREE, ...office },
    options,
  );
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

async function openRowMenu(page: Page, name: RegExp): Promise<void> {
  await row(page, name).focus();
  await page.keyboard.press("Shift+F10");
}

async function pickFromMenu(
  page: Page,
  name: RegExp,
  action: string,
): Promise<void> {
  await openRowMenu(page, name);
  await page.getByRole("menuitem", { name: action, exact: true }).click();
}

/** The fields of every request of this kind that the window sent. */
async function sentFields(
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

const placeResult = (page: Page): Locator =>
  page.locator("[data-place-result]");

/** The names of the tree rows, in order, as far as the first comma. */
const rowNames = (page: Page): Promise<(string | undefined)[]> =>
  organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((entry) => entry.getAttribute("aria-label")?.split(",")[0]),
    );

test("0040/SC-001 inventory Agents 1: the Organization row shows the number of agents of the project choice", async ({
  page,
}) => {
  await openWindow(page, {
    agents: [
      agent("agent-ada", "Ada", "working", { project_id: ALPHA.id }),
      agent("agent-bo", "Bo", "working", { project_id: ALPHA.id }),
      agent("agent-cy", "Cy", "working", { project_id: BETA.id }),
      agent("agent-di", "Di"),
    ],
    projects: [ALPHA, BETA],
  });
  await openView(page, "Organization");

  await expect(navigationRow(page, /^Organization/)).toHaveAccessibleName(
    "Organization 4",
  );
  await chooseOption(projectSwitcher(page), { label: ALPHA.name });
  await expect(navigationRow(page, /^Organization/)).toHaveAccessibleName(
    "Organization 2",
  );
  await chooseOption(projectSwitcher(page), { label: BETA.name });
  await expect(navigationRow(page, /^Organization/)).toHaveAccessibleName(
    "Organization 1",
  );
});

test("0040/SC-001 inventory Team 1: the navigation has the Organization row in place of an Agents row and a Team row", async ({
  page,
}) => {
  await openWindow(page, { agents: WEB_AGENTS, hierarchy: WEB_TREE });
  await openView(page, "Organization");

  const names = await page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .evaluateAll((links) =>
      links.map((link) =>
        (link.textContent ?? "")
          .replace(/\s+/g, " ")
          .replace(/\s*\d+\s*$/, "")
          .trim(),
      ),
    );
  expect(names.slice(0, 8)).toEqual([
    "Office",
    "Organization",
    "Needs you",
    "Tasks",
    "Memory",
    "Templates",
    "Temps",
    "Schedules",
  ]);
  expect(names).not.toContain("Agents");
  expect(names).not.toContain("Team");
  const tabs = page.getByRole("list", { name: "Open views" });
  await expect(
    tabs.getByRole("button", { name: "Organization", exact: true }),
  ).toBeVisible();
  await expect(
    tabs.getByRole("button", { name: /^(Agents|Team)$/ }),
  ).toHaveCount(0);
});

test("0040/SC-001 inventory Agents 2: the Organization view tab has a close control that shows the Office view", async ({
  page,
}) => {
  await openOrganization(page);
  const tabs = page.getByRole("list", { name: "Open views" });
  await expect(
    tabs.getByRole("button", { name: "Organization", exact: true }),
  ).toHaveAttribute("aria-current", "page");

  await page.getByRole("button", { name: "Close Organization" }).click();

  await expect(organizationTree(page)).toHaveCount(0);
  await expect(officeScene(page)).toBeVisible();
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/]);
  await expect(
    tabs.getByRole("button", { name: "Office", exact: true }),
  ).toHaveAttribute("aria-current", "page");
});

test("0040/SC-001 inventory Agents 8: a row shows its project only when it differs from the project of its team", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [
      ...WEB_AGENTS.slice(0, 2).map((known) =>
        known.id === "agent-lead" ? { ...known, project_id: DOCS.id } : known,
      ),
      agent("agent-member", "Cy", "working", { project_id: SITE.id }),
      agent("agent-eve", "Eve", "working"),
      agent("agent-di", "Di", "stopped", { project_id: SITE.id }),
    ],
    projects: [SITE, DOCS],
    hierarchy: {
      ...WEB_TREE,
      teams: [
        {
          ...WEB_TREE.teams[0],
          members: [
            { id: "agent-member", role: "member" },
            { id: "agent-eve", role: "member" },
          ],
        },
      ],
      unassigned: [{ id: "agent-di", role: null }],
    },
  });

  await expect(row(page, /^Bo,/)).toHaveAccessibleName(
    /^Bo, lead, project: Docs, stopped/,
  );
  await expect(row(page, /^Bo,/).getByText("project: Docs")).toBeVisible();
  await expect(row(page, /^Eve,/)).toHaveAccessibleName(
    /^Eve, project: No project, working/,
  );
  for (const sameProject of ["Cy", "Di"]) {
    await expect(
      row(page, new RegExp(`^${sameProject},`)),
    ).not.toHaveAccessibleName(/project:/);
    await expect(
      row(page, new RegExp(`^${sameProject},`)).getByText(/^project:/),
    ).toHaveCount(0);
  }
});

test("0040/SC-001 inventory Agents 11: an agent opened by another route shows as selected with its collapsed rows above it expanded and in view", async ({
  page,
}) => {
  const fillers = Array.from({ length: 50 }, (_, index) =>
    agent(`agent-filler-${index}`, `Filler${index}`, "stopped", {
      project_id: ALPHA.id,
    }),
  );
  await openOrganization(page, {
    agents: [...WEB_AGENTS, ...fillers],
    projects: [ALPHA, SITE],
    needsYou: [CY_WAITS],
  });
  await expect(row(page, /^Cy,/)).not.toBeInViewport();
  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("ArrowLeft");
  await row(page, /^Project Site,/).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(row(page, /^Cy,/)).toHaveCount(0);

  await shortList(page).getByRole("button", { name: /^Cy,/ }).click();

  await expect(row(page, /^Cy,/)).toHaveAttribute("aria-selected", "true");
  await expect(row(page, /^Team Web,/)).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  await expect(row(page, /^Project Site,/)).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  await expect(row(page, /^Cy,/)).toBeInViewport();
});

test("0040/SC-001 inventory Agents 12: the status filter shows All, Running, and Needs you with their counts and the search that they show", async ({
  page,
}) => {
  await openOrganization(page, { needsYou: [CY_WAITS] });
  const filters = page.getByRole("group", { name: "Status filter" });

  await expect(filters.getByRole("button")).toHaveText([
    "All 3",
    "Running 2",
    "Needs you 1",
  ]);
  await expect(filters.getByRole("button", { name: "All 3" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );

  await searchField(page).fill("c");
  await expect(filters.getByRole("button")).toHaveText([
    "All 1",
    "Running 1",
    "Needs you 1",
  ]);

  await searchField(page).fill("");
  await filters.getByRole("button", { name: "Running 2" }).click();
  await expect(
    filters.getByRole("button", { name: "Running 2" }),
  ).toHaveAttribute("aria-pressed", "true");
  await expect(row(page, /^Cy,/)).toBeVisible();
  await expect(row(page, /^Ada,/)).toBeVisible();
  await expect(row(page, /^Bo,/)).toHaveCount(0);
});

test("0040/SC-001 inventory Agents 15: with no match for the search or the filter, the view says so and one action shows every agent again", async ({
  page,
}) => {
  await openOrganization(page);
  const filters = page.getByRole("group", { name: "Status filter" });

  await filters.getByRole("button", { name: "Needs you 0" }).click();
  await expect(
    page.getByText("No agent matches the search or the filter."),
  ).toBeVisible();
  await expect(organizationTree(page)).toHaveCount(0);
  await page.getByRole("button", { name: "Show all agents" }).click();
  await expect(filters.getByRole("button", { name: "All 3" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await expect(organizationTree(page)).toBeVisible();

  await searchField(page).fill("no such agent");
  await expect(
    page.getByText("No agent matches the search or the filter."),
  ).toBeVisible();
  await page.getByRole("button", { name: "Show all agents" }).click();
  await expect(searchField(page)).toHaveValue("");
  await expect(row(page, /^Cy,/)).toBeVisible();
});

test("0040/SC-001 inventory Agents 14: a project without a team or an agent shows as a row with its detail, where an agent is created in the project", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
  });
  const project = row(page, /^Project Site, 0 agents$/);
  await expect(project).not.toHaveAttribute("aria-expanded");

  await project.click();
  const detail = agentRegion(page);
  await expect(agentHeading(page)).toHaveText("Project Site");
  await expect(detail.getByText("0 agents")).toBeVisible();
  await expect(detail.getByText("none", { exact: true })).toBeVisible();
  await detail.getByRole("button", { name: "New agent" }).click();

  const dialog = page.getByRole("dialog", { name: "New agent" });
  await expect(
    dialog.getByRole("combobox", { name: "Project", exact: true }),
  ).toHaveText("Site");
  await dialog.getByLabel("Name", { exact: true }).fill("Fay");
  await dialog.getByRole("button", { name: "Create agent" }).click();
  await expect(dialog).toHaveCount(0);
  const [created] = await sentFields(page, "agent.create");
  expect(created).toMatchObject({ name: "Fay", project_id: SITE.id });
  await expect(row(page, /^Project Site,/)).toHaveAccessibleName(
    "Project Site, 1 agent",
  );
});

test("0040/SC-001 inventory Agents 16 and Team 22: the Organization view shows the loading state while the office loads", async ({
  page,
}) => {
  await openWindow(page, {
    agents: WEB_AGENTS,
    projects: [SITE],
    hierarchy: WEB_TREE,
    agentListDelayMs: 1_500,
  });
  await openView(page, "Organization");

  await expect(
    page.getByRole("status").filter({ hasText: "Loading the office." }),
  ).toBeVisible();
  await expect(organizationTree(page)).toHaveCount(0);
  await expect(organizationTree(page)).toBeVisible();
  await expect(page.getByText("Loading the office.")).toHaveCount(0);
});

test("0040/SC-001 inventory Agents 16: a refused request shows as the office notice above the tree", async ({
  page,
}) => {
  await openOrganization(page, {
    refusals: {
      "agent.start": { code: "conflict", message: "no CLI can start now" },
    },
  });

  await pickFromMenu(page, /^Bo,/, "Start");

  const notice = page.getByRole("alert");
  await expect(notice).toContainText("The agent did not start.");
  await expect(notice).toContainText("no CLI can start now");
  await expect(row(page, /^Bo,/)).toBeVisible();
});

test("0040/SC-001 inventory Agents 18: New agent in a project row's menu opens the agent form with the project filled in and the temp choice", async ({
  page,
}) => {
  await openOrganization(page, { projects: [SITE, DOCS] });

  await pickFromMenu(page, /^Project Site,/, "New agent");

  const dialog = page.getByRole("dialog", { name: "New agent" });
  await expect(
    dialog.getByRole("combobox", { name: "Project", exact: true }),
  ).toHaveText("Site");
  await dialog.getByLabel("Temporary agent (one job)").check();
  await expect(dialog.getByLabel("Objective")).toBeVisible();
});

test("0040/SC-001 inventory Agents 20: deleting a project that agents and a team use is refused and names both", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(page, /^Project Site,/, "Delete project");
  await page
    .getByRole("dialog", { name: "Delete project Site?" })
    .getByRole("button", { name: "Delete project" })
    .click();

  await expect(
    page.getByText(/still used by the agents Bo, Cy and the teams Web/),
  ).toBeVisible();
  await expect(row(page, /^Project Site,/)).toBeVisible();
});

test('0040/SC-001 inventory Team 17: a refused team delete and a refused move show "The hierarchy did not change." with the office\'s reason', async ({
  page,
}) => {
  const reason = "invalid: the office refused the change";
  await openOrganization(page, {
    refusals: {
      "team.delete": { code: "invalid", message: reason },
      "agent.move": { code: "invalid", message: reason },
    },
  });

  await pickFromMenu(page, /^Team Web,/, "Delete team");
  await page
    .getByRole("dialog", { name: "Delete team Web?" })
    .getByRole("button", { name: "Delete team" })
    .click();
  const notice = page.getByRole("alert").filter({ hasText: reason });
  await expect(notice).toContainText("The hierarchy did not change.");
  await expect(row(page, /^Team Web,/)).toBeVisible();

  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await dialog.getByRole("radio").first().check();
  await dialog.getByRole("button", { name: "Move" }).click();
  await expect(dialog).toContainText("The hierarchy did not change.");
  await expect(dialog).toContainText(
    "The hierarchy did not change. Invalid: the office refused the change",
  );
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/member, parent Bo$/);
});

test("0040/SC-001 inventory Agents 23: an agent opened from a desk is the marked row of the tree", async ({
  page,
}) => {
  await openWindow(page, {
    agents: WEB_AGENTS,
    projects: [SITE],
    hierarchy: WEB_TREE,
  });
  await officeScene(page).getByRole("button", { name: /^Cy,/ }).click();
  await expect(agentHeading(page)).toHaveText(/Cy/);

  await openView(page, "Organization");

  await expect(row(page, /^Cy,/)).toHaveAttribute("aria-selected", "true");
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-selected", "false");
});

test("0040/SC-001 inventory Agents 25: the agent region header says Stopping while a stop runs", async ({
  page,
}) => {
  await openOrganization(
    page,
    { agents: [...WEB_AGENTS.slice(0, 2), agent("agent-member", "Cy")] },
    { stopDelayMs: 1_500 },
  );
  await row(page, /^Cy,/).click();

  await agentRegion(page).getByRole("button", { name: "Stop agent" }).click();
  await page
    .getByRole("dialog", { name: "Stop Cy?" })
    .getByRole("button", { name: "Stop agent" })
    .click();

  await expect(
    agentRegion(page).getByRole("status").filter({ hasText: "Stopping" }),
  ).toBeVisible();
  await expect(
    agentRegion(page).getByRole("button", { name: "Stop agent" }),
  ).toBeDisabled();
  await expect(
    agentRegion(page).getByRole("status").filter({ hasText: "stopped" }),
  ).toBeVisible();
});

test("0040/SC-001 inventory Agents 28: Continue in the Details tab of an agent opened from the tree continues its session", async ({
  page,
}) => {
  const lastSession: Session = {
    id: "session-last",
    agent_id: "agent-lead",
    cli_session_id: "cli-1",
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: 1_700_000_000_000,
    ended_at: 1_700_000_600_000,
    exit_result: "0",
    can_continue: true,
  };
  await openOrganization(page, {
    sessions: { "agent-lead": [lastSession] },
  });
  await row(page, /^Bo,/).click();
  await openAgentTab(page, "Details");

  await agentRegion(page)
    .getByRole("button", { name: /^Continue session from/ })
    .click();

  expect(await sentFields(page, "session.continue")).toEqual([
    { session_id: "session-last" },
  ]);
});

test("0040/SC-001 inventory Team 3: a team row shows the number of agents, of running agents, and of agents that need the person", async ({
  page,
}) => {
  await openOrganization(page, { needsYou: [CY_WAITS] });

  await expect(row(page, /^Team Web,/)).toHaveAccessibleName(
    "Team Web, 2 agents, 1 running, 1 needs you",
  );
  await expect(row(page, /^Project Site,/)).toHaveAccessibleName(
    "Project Site, 2 agents, 1 running, 1 needs you",
  );
  await expect(
    row(page, /^Team Web,/).getByText("2 agents, 1 running, 1 needs you"),
  ).toBeVisible();
  await expect(row(page, /^Cy,/).getByText("needs you")).toBeVisible();
});

test("0040/SC-001 inventory Team 7: each agent row shows its status as a glyph and as text, never the color alone", async ({
  page,
}) => {
  const statuses = [
    "working",
    "waiting_for_input",
    "stopped",
    "exited",
    "failed",
  ];
  const texts = ["working", "waiting for input", "stopped", "exited", "failed"];
  await openOrganization(page, {
    agents: statuses.map((status, index) =>
      agent(`agent-${status}`, `Agent${index}`, status),
    ),
    projects: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
  });

  const glyphs: (string | null)[] = [];
  for (const [index, text] of texts.entries()) {
    const status = row(page, new RegExp(`^Agent${index},`));
    await expect(status).toContainText(text);
    const glyph = status.locator("svg[aria-hidden='true'] path");
    await expect(glyph).toHaveCount(1);
    glyphs.push(await glyph.getAttribute("d"));
  }
  expect(glyphs.every((path) => path !== null && path !== "")).toBe(true);
  expect(new Set(glyphs).size).toBe(statuses.length);
});

test("0040/SC-001 inventory Team 5: the character drawing of an agent row is drawn only and hidden from assistive technology", async ({
  page,
}) => {
  await openOrganization(page);

  for (const name of ["Ada", "Bo", "Cy"]) {
    const agentRow = row(page, new RegExp(`^${name},`));
    const drawing = agentRow.locator(".character");
    await expect(drawing).toHaveCount(1);
    await expect(drawing).toHaveAttribute("aria-hidden", "true");
    expect(await drawing.evaluate((node) => node.textContent?.trim())).toBe("");
    await expect(agentRow.getByRole("img")).toHaveCount(0);
    await expect(agentRow).not.toHaveAccessibleName(/character/i);
  }
  await expectNoViolations(page);
});

test("0040/SC-001 inventory Team 11: the header create actions do not follow the selected team or project", async ({
  page,
}) => {
  await openOrganization(page);
  const header = shownView(page, "Organization");

  await row(page, /^Team Web,/).click();
  await expect(agentHeading(page)).toHaveText("Team Web");
  await expect(
    agentRegion(page).getByRole("button", { name: "Add member" }),
  ).toBeVisible();
  await header.getByRole("button", { name: "New team", exact: true }).click();
  const teamForm = page.getByRole("dialog", { name: "New team" });
  await expect(
    teamForm.getByRole("combobox", { name: "Project", exact: true }),
  ).toHaveText("No project");
  await page.keyboard.press("Escape");

  await row(page, /^Project Site,/).click();
  await expect(agentHeading(page)).toHaveText("Project Site");
  await header.getByRole("button", { name: "New agent", exact: true }).click();
  const agentForm = page.getByRole("dialog", { name: "New agent" });
  await expect(
    agentForm.getByRole("combobox", { name: "Project", exact: true }),
  ).toHaveText("No project");
});

test("0040/SC-001 inventory Team 16: the text of the branches and folders that a delete kept shows after a delete from a row menu", async ({
  page,
}) => {
  const repository = "/work/repo";
  // Ada is archived: the delete of today is the permanent delete (0044/FR-007).
  const worktreeAgent = {
    ...agent("agent-ada", "Ada", "stopped", {
      working_folder: repository,
      worktree: {
        repository,
        base: "main",
        branch: "office-harness/ada",
        folder: "/data/worktrees/agent-ada",
      },
    }),
    archive: {
      at: 1,
      by: "user",
      set_id: "set-ada",
      last_place: {
        role: null,
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: null,
      },
    },
  };
  await openOrganization(page, {
    agents: [],
    archivedAgents: [worktreeAgent],
    projects: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
    repositories: {
      [repository]: {
        base: "main",
        branches: ["main"],
        branchName: "office-harness/ada",
      },
    },
    worktreeStates: { "agent-ada": { changedFiles: 3 } },
  });

  await page.getByRole("treeitem", { name: /^Archived,/ }).focus();
  await page.keyboard.press("Enter");
  await pickFromMenu(page, /^Ada,/, "Delete permanently");
  await page
    .getByRole("dialog", { name: "Delete Ada permanently?" })
    .getByRole("button", { name: "Keep worktrees" })
    .click();

  await expect(placeResult(page)).toContainText(
    "Kept branches: office-harness/ada.",
  );
  await expect(placeResult(page)).toContainText(
    "Kept folders: /data/worktrees/agent-ada.",
  );
  await expect(row(page, /^Ada,/)).toHaveCount(0);
});

test("0040/SC-001 inventory Team 18: the row menu of a temp says End temp and asks the End temp question", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: PLACES_AGENTS,
    hierarchy: PLACES_TREE,
  });

  await openRowMenu(page, /^Tim,/);
  const menu = page.getByRole("menu", { name: "Actions for agent Tim" });
  await expect(menu.getByRole("menuitem", { name: "End temp" })).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "Stop" })).toHaveCount(0);
  await menu.getByRole("menuitem", { name: "End temp" }).click();

  const question = page.getByRole("dialog", { name: "End Tim?" });
  await question.getByRole("button", { name: "End temp" }).click();
  await expect(question).toHaveCount(0);
  expect(await sentFields(page, "agent.stop")).toMatchObject([
    { agent_id: "agent-tim" },
  ]);
});

test("0040/SC-001 inventory Team 19: typing moves focus to the next row whose name starts with the typed text", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Ada,/).focus();

  await page.keyboard.type("w");
  await expect(row(page, /^Team Web,/)).toBeFocused();

  // Typed characters join into one text only within this time.
  await page.waitForTimeout(TYPEAHEAD_RESET_MS * 2);
  await page.keyboard.type("Cy");
  await expect(row(page, /^Cy,/)).toBeFocused();
});

test("0040/SC-001 inventory Team 20: the tree has one tab stop, and Tab leaves it in one press", async ({
  page,
}) => {
  await openOrganization(page);
  const tabStops = organizationTree(page).locator(
    "[role='treeitem'][tabindex='0']",
  );
  await expect(tabStops).toHaveCount(1);

  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("ArrowDown");
  await expect(row(page, /^Bo,/)).toBeFocused();
  await expect(tabStops).toHaveCount(1);
  await expect(tabStops).toHaveAccessibleName(/^Bo,/);

  await page.keyboard.press("Tab");
  expect(
    await organizationTree(page).evaluate(
      (tree) => !tree.contains(document.activeElement),
    ),
  ).toBe(true);
});

test("0040/SC-001 inventory Team 23: a change of the hierarchy shows in the tree within 2 seconds", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: PLACES_AGENTS,
    projects: [SITE],
    hierarchy: PLACES_TREE,
  });
  const budget = { timeout: ITEM_UPDATE_BUDGET_MS };

  await page.evaluate(() =>
    window.__mockCore.renameTeamElsewhere("team-web", "Platform"),
  );
  await expect(row(page, /^Team Platform,/)).toBeVisible(budget);

  await page.evaluate(() =>
    window.__mockCore.moveAgentElsewhere("agent-member", "team-api"),
  );
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/parent Eve$/, budget);

  await page.evaluate(() =>
    window.__mockCore.setAgentStatus("agent-lead", "working"),
  );
  await expect(row(page, /^Bo,/)).toHaveAccessibleName(/working/, budget);

  await page.evaluate(() => window.__mockCore.deleteTeamElsewhere("team-api"));
  await expect(row(page, /^Team API,/)).toHaveCount(0, budget);
  await expect(row(page, /^Eve,/)).toHaveAccessibleName(/no role/, budget);
  expect(await rowNames(page)).not.toContain("Team API");
});

test("0040/SC-001 inventory Gaps 4: Start and Wake in a row menu run the agent", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [
      ...WEB_AGENTS.slice(0, 2),
      agent("agent-member", "Cy", "asleep", { project_id: SITE.id }),
    ],
  });

  await pickFromMenu(page, /^Bo,/, "Start");
  await expect(row(page, /^Bo, lead, starting/)).toBeVisible();
  expect(await sentFields(page, "agent.start")).toEqual([
    { agent_id: "agent-lead" },
  ]);

  await pickFromMenu(page, /^Cy,/, "Wake");
  await expect(row(page, /^Cy, (?:starting|working)/)).toBeVisible();
  expect(await sentFields(page, "wake.start")).toEqual([
    { agent_id: "agent-member" },
  ]);
});
