// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import {
  installMockCore,
  type OfficeSeed,
  type SeededArchivedAgent,
} from "./support/mock-core";
import { navigationRow, openView } from "./support/navigation";

/** An agent row by its name and the role and status parts of its accessible name, in any order. */
function agentRowName(name: string, ...parts: string[]): RegExp {
  const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return new RegExp(
    `^${escape(name)},${parts.map((p) => `(?=.*\\b${escape(p)}\\b)`).join("")}`,
  );
}

const SERIOUS_IMPACTS = ["serious", "critical"];
/** More than any row menu has items, so a missing item fails instead of looping. */
const MENU_ITEM_LIMIT = 12;
/** More than the controls above the tree, so a missing button fails instead of looping. */
const TAB_BACK_LIMIT = 15;

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "agent-ceo",
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

/** The US1 tree: a CEO, two teams with a lead each, two members per team. */
const COMPANY_TREE: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: "project-site",
      created_at: 1,
      lead: { id: "agent-lead-bo", role: "lead" },
      members: [
        { id: "agent-member-cy", role: "member" },
        { id: "agent-member-dee", role: "member" },
      ],
    },
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-el", role: "lead" },
      members: [
        { id: "agent-member-fay", role: "member" },
        { id: "agent-member-gus", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

const COMPANY_AGENTS = [
  agent({ status: "working" }),
  agent({ id: "agent-lead-bo", name: "Bo", status: "stopped" }),
  agent({ id: "agent-member-cy", name: "Cy", status: "waiting_for_input" }),
  agent({ id: "agent-member-dee", name: "Dee", status: "exited" }),
  agent({ id: "agent-lead-el", name: "El", status: "working" }),
  agent({ id: "agent-member-fay", name: "Fay", status: "stopped" }),
  agent({ id: "agent-member-gus", name: "Gus", status: "working" }),
];

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office,
  });
  await page.goto("/");
  await openView(page, "Organization");
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

async function openCompany(page: Page): Promise<void> {
  await openOffice(page, {
    agents: COMPANY_AGENTS,
    projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
    hierarchy: COMPANY_TREE,
  });
}

/** Bo with Cy and Dee as the archive set of Bo's team, as an archive of Bo leaves them (0044/FR-007). */
function archivedBackend(): SeededArchivedAgent[] {
  const place = (
    role: "lead" | "member",
    parentId: string,
    parentName: string,
  ) => ({
    role,
    parent_id: parentId,
    parent_name: parentName,
    team_id: "team-backend",
    team_name: "Backend",
    project_id: "project-site",
  });
  const archived = (
    id: string,
    name: string,
    last_place: SeededArchivedAgent["archive"]["last_place"],
  ): SeededArchivedAgent => ({
    ...agent({ id, name, status: "stopped" }),
    archive: { at: 1, by: "user", set_id: "set-backend", last_place },
  });
  return [
    archived("agent-lead-bo", "Bo", place("lead", "agent-ceo", "Ada")),
    archived("agent-member-cy", "Cy", place("member", "agent-lead-bo", "Bo")),
    archived("agent-member-dee", "Dee", place("member", "agent-lead-bo", "Bo")),
  ];
}

/** Ada, El's team, and Bo's team in the archive: the delete of today is the permanent delete. */
async function openCompanyWithArchivedBackend(
  page: Page,
  office: OfficeSeed = {},
): Promise<void> {
  const activeIds = [
    "agent-ceo",
    "agent-lead-el",
    "agent-member-fay",
    "agent-member-gus",
  ];
  await openOffice(page, {
    agents: COMPANY_AGENTS.filter((known) => activeIds.includes(known.id)),
    archivedAgents: archivedBackend(),
    archivedTeams: [
      {
        id: "team-backend",
        name: "Backend",
        project_id: "project-site",
        lead_id: "agent-lead-bo",
        member_ids: ["agent-member-cy", "agent-member-dee"],
      },
    ],
    projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
    hierarchy: {
      ceo: COMPANY_TREE.ceo,
      teams: COMPANY_TREE.teams.filter((team) => team.id === "team-web"),
      unassigned: [],
    },
    ...office,
  });
}

/** Asks the permanent delete of Bo with the Delete key on his archived row. */
async function askPermanentDeleteOfBo(page: Page): Promise<void> {
  const group = page
    .getByRole("tree", { name: "Organization" })
    .getByRole("treeitem", { name: /^Archived,/ });
  await group.focus();
  await page.keyboard.press("Enter");
  await page
    .getByRole("tree", { name: "Organization" })
    .getByRole("treeitem", { name: /^Bo,/ })
    .focus();
  await page.keyboard.press("Delete");
}

async function openCompanyWithRunningBo(page: Page): Promise<void> {
  await openOffice(page, {
    agents: COMPANY_AGENTS.map((a) =>
      a.id === "agent-lead-bo" ? { ...a, status: "working" } : a,
    ),
    projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
    hierarchy: COMPANY_TREE,
  });
}

test("the tree shows each agent under its parent with role and status as text", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  await expect(tree).toBeVisible();

  const ceo = tree.getByRole("treeitem", {
    name: agentRowName("Ada", "CEO", "working"),
  });
  await expect(ceo).toBeVisible();
  await expect(ceo).toHaveAttribute("aria-level", "1");

  const project = tree.getByRole("treeitem", {
    name: "Project Site, 3 agents, 1 running",
  });
  await expect(project).toBeVisible();
  await expect(project).toHaveAttribute("aria-level", "1");
  await expect(project).toHaveAttribute("aria-expanded", "true");

  const team = tree.getByRole("treeitem", {
    name: "Team Backend, 3 agents, 1 running",
  });
  await expect(team).toBeVisible();
  await expect(team).toHaveAttribute("aria-level", "2");
  await expect(team).toHaveAttribute("aria-expanded", "true");

  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Bo", "lead", "stopped") }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Cy", "member", "waiting for input"),
    }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Gus", "member", "working"),
    }),
  ).toBeVisible();

  await expectNoSeriousViolations(page);
});

test("an office without a CEO shows a team without a project under the No project group", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent({ id: "agent-lead-bo", name: "Bo", status: "stopped" })],
    hierarchy: {
      ceo: null,
      teams: [
        {
          id: "team-backend",
          name: "Backend",
          project_id: null,
          created_at: 1,
          lead: { id: "agent-lead-bo", role: "lead" },
          members: [],
        },
      ],
      unassigned: [],
    },
  });

  const tree = page.getByRole("tree", { name: "Organization" });
  const group = tree.getByRole("treeitem", {
    name: "Group No project, 1 agent",
  });
  await expect(group).toBeVisible();
  await expect(group).toHaveAttribute("aria-level", "1");
  const team = tree.getByRole("treeitem", { name: "Team Backend, 1 agent" });
  await expect(team).toBeVisible();
  await expect(team).toHaveAttribute("aria-level", "2");
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Bo", "lead", "stopped") }),
  ).toBeVisible();
});

test("an office with no CEO and no team shows its agents without a role, not the empty state", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent({ id: "agent-float", name: "Dee", status: "stopped" })],
    hierarchy: {
      ceo: null,
      teams: [],
      unassigned: [{ id: "agent-float", role: null }],
    },
  });

  const tree = page.getByRole("tree", { name: "Organization" });
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Dee", "no role", "stopped"),
    }),
  ).toBeVisible();
  await expect(page.getByText("The office is empty")).toHaveCount(0);
});

test("agents without a role sit in their own group", async ({ page }) => {
  await openOffice(page, {
    agents: [agent({ id: "agent-float", name: "Dee", status: "stopped" })],
    hierarchy: {
      ceo: null,
      teams: [],
      unassigned: [{ id: "agent-float", role: null }],
    },
  });

  const tree = page.getByRole("tree", { name: "Organization" });
  await expect(
    tree.getByRole("treeitem", { name: "Group No team, 1 agent" }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Dee", "no role", "stopped"),
    }),
  ).toBeVisible();
});

test("Arrow keys walk the tree and Enter opens the agent", async ({ page }) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const first = tree.getByRole("treeitem", {
    name: agentRowName("Ada", "CEO", "working"),
  });
  await first.focus();
  await expect(first).toBeFocused();

  await page.keyboard.press("ArrowDown");
  const project = tree.getByRole("treeitem", {
    name: "Project Site, 3 agents, 1 running",
  });
  await expect(project).toBeFocused();

  await page.keyboard.press("ArrowDown");
  const team = tree.getByRole("treeitem", {
    name: "Team Backend, 3 agents, 1 running",
  });
  await expect(team).toBeFocused();

  // The team is expanded, so Right moves into its first row, the lead.
  await expect(team).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("ArrowRight");
  const lead = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "stopped"),
  });
  await expect(lead).toBeFocused();

  await page.keyboard.press("ArrowDown");
  const cy = tree.getByRole("treeitem", {
    name: agentRowName("Cy", "member", "waiting for input"),
  });
  await expect(cy).toBeFocused();

  // Left on a row with no rows below moves to its parent row, the team.
  await page.keyboard.press("ArrowLeft");
  await expect(team).toBeFocused();

  // Left on the expanded team folds it.
  await page.keyboard.press("ArrowLeft");
  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(lead).toHaveCount(0);

  // Right expands it and keeps the focus.
  await page.keyboard.press("ArrowRight");
  await expect(team).toBeFocused();
  await expect(team).toHaveAttribute("aria-expanded", "true");
  await expect(lead).toBeVisible();

  // Enter on an agent opens it.
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("heading", { name: /Bo/, exact: true }),
  ).toBeVisible();

  await expectNoSeriousViolations(page);
});

test("Home and End jump to the first and last visible rows", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  await tree.getByRole("treeitem").first().focus();
  await page.keyboard.press("End");

  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Gus", "member", "working"),
    }),
  ).toBeFocused();

  await page.keyboard.press("Home");
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Ada", "CEO", "working") }),
  ).toBeFocused();
});

test("a collapsed branch hides its members until it is expanded again", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const team = tree.getByRole("treeitem", {
    name: "Team Backend, 3 agents, 1 running",
  });
  await team.focus();
  await page.keyboard.press("Enter");
  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Bo", "lead", "stopped") }),
  ).toHaveCount(0);

  await page.keyboard.press("Enter");
  await expect(team).toHaveAttribute("aria-expanded", "true");
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Cy", "member", "waiting for input"),
    }),
  ).toBeVisible();
});

test("a failed tree read shows the failure, and Try again loads the tree", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: COMPANY_AGENTS,
      projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
      hierarchy: COMPANY_TREE,
    },
    hierarchyTreeFailure: {
      code: "internal",
      message: "the tree read broke",
    },
  });
  await page.goto("/");
  await openView(page, "Organization");

  await expect(page.getByText("The office did not load.")).toBeVisible();
  await expect(page.getByRole("tree", { name: "Organization" })).toHaveCount(0);
  await expect(page.getByText("the tree read broke")).toBeVisible();

  await page.getByRole("button", { name: "Try again" }).click();

  const tree = page.getByRole("tree", { name: "Organization" });
  await expect(tree).toBeVisible();
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Ada", "CEO", "working") }),
  ).toBeVisible();
});

/** The CEO-less tree the mock holds once another client deletes the CEO. */
const TREE_WITHOUT_CEO = {
  ceo: null,
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: "project-site" as const,
      created_at: 1,
      lead: { id: "agent-lead-bo", role: "lead" as const },
      members: [
        { id: "agent-member-cy", role: "member" as const },
        { id: "agent-member-dee", role: "member" as const },
      ],
    },
  ],
  unassigned: [],
};

/** Another client deletes the CEO and tells this view the tree changed. */
async function deleteCeo(page: Page): Promise<void> {
  await page.evaluate((tree) => {
    window.__mockCore.setHierarchy(tree);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "subtree.deleted",
    });
  }, TREE_WITHOUT_CEO);
}

test("deleting the active row from elsewhere leaves outside focus alone", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const ceoRow = tree.getByRole("treeitem", {
    name: agentRowName("Ada", "CEO", "working"),
  });
  await ceoRow.click();

  // The user then moves on to the navigation, say to open another view.
  const agentsButton = navigationRow(page, "Organization");
  await agentsButton.focus();
  await expect(agentsButton).toBeFocused();

  // Another client deletes the CEO; the teams remain, so a first row exists.
  await deleteCeo(page);

  const projectRow = tree.getByRole("treeitem", {
    name: "Project Site, 3 agents, 1 running",
  });
  await expect(projectRow).toBeVisible();
  await expect(agentsButton).toBeFocused();
});

test("deleting the focused team row from elsewhere hands focus to the next row of the tree", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const webRow = tree.getByRole("treeitem", { name: /^Team Web,/ });
  await webRow.focus();
  await expect(webRow).toBeFocused();

  const keysBefore = await tree
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => item.getAttribute("data-row-key")),
    );
  const webKey = await webRow.getAttribute("data-row-key");
  const nextKey = keysBefore[keysBefore.indexOf(webKey) + 1];
  expect(nextKey).toBeDefined();

  // Another window deletes the team while its row holds keyboard focus.
  await page.evaluate(() => window.__mockCore.deleteTeamElsewhere("team-web"));

  await expect(webRow).toHaveCount(0);
  await expect
    .poll(() =>
      page.evaluate(() => document.activeElement?.getAttribute("data-row-key")),
    )
    .toBe(nextKey);
});

/** The tree the mock holds once another client moves Cy from Backend to Web. */
const TREE_WITH_CY_IN_WEB: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: "project-site",
      created_at: 1,
      lead: { id: "agent-lead-bo", role: "lead" },
      members: [{ id: "agent-member-dee", role: "member" }],
    },
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-el", role: "lead" },
      members: [
        { id: "agent-member-fay", role: "member" },
        { id: "agent-member-gus", role: "member" },
        { id: "agent-member-cy", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

/** The tree with Cy in Web once another client deletes Cy. */
const TREE_WITHOUT_CY: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: "project-site",
      created_at: 1,
      lead: { id: "agent-lead-bo", role: "lead" },
      members: [{ id: "agent-member-dee", role: "member" }],
    },
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-el", role: "lead" },
      members: [
        { id: "agent-member-fay", role: "member" },
        { id: "agent-member-gus", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

test("a moved focused row keeps focus, and its later delete leaves outside focus alone", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const cyRow = tree.getByRole("treeitem", {
    name: agentRowName("Cy", "member", "waiting for input"),
  });
  await cyRow.focus();
  await expect(cyRow).toBeFocused();

  // Another client moves Cy to another team; the row is rebuilt under the
  // new parent, and keyboard focus follows the rebuilt element. No emitter
  // sends this cause, and the view ignores it, so the real path still runs.
  await page.evaluate((movedTree) => {
    window.__mockCore.setHierarchy(movedTree);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "agent.moved",
    });
  }, TREE_WITH_CY_IN_WEB);

  await expect(cyRow).toBeVisible();
  await expect(cyRow).toBeFocused();

  // The user then moves on to the navigation, say to open another view.
  const agentsButton = navigationRow(page, "Organization");
  await agentsButton.focus();
  await expect(agentsButton).toBeFocused();

  // Another client deletes Cy while the agents list holds focus.
  await page.evaluate((treeAfterDelete) => {
    window.__mockCore.setHierarchy(treeAfterDelete);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "subtree.deleted",
    });
  }, TREE_WITHOUT_CY);

  await expect(cyRow).toHaveCount(0);
  await expect(agentsButton).toBeFocused();
});

test("tabbing out of the tree keeps a later row delete from stealing focus", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const cyRow = tree.getByRole("treeitem", {
    name: agentRowName("Cy", "member", "waiting for input"),
  });
  await cyRow.focus();
  await expect(cyRow).toBeFocused();

  // Tab leaves the tree for the next tab stop.
  await page.keyboard.press("Tab");
  await expect(cyRow).not.toBeFocused();
  const outsideFocus = () =>
    page.evaluate(() => document.activeElement?.outerHTML);
  const focusedOutside = await outsideFocus();

  // Another client deletes Cy, whose row held focus until the tab-out;
  // the tree does not pull focus back from the agents list.
  await page.evaluate((treeAfterDelete) => {
    window.__mockCore.setHierarchy(treeAfterDelete);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "subtree.deleted",
    });
  }, TREE_WITHOUT_CY);

  await expect(cyRow).toHaveCount(0);
  expect(await outsideFocus()).toBe(focusedOutside);
});

test("a hierarchy.changed event re-renders the tree", async ({ page }) => {
  await openOffice(page, {
    agents: [agent()],
    hierarchy: {
      ceo: null,
      teams: [],
      unassigned: [{ id: "agent-ceo", role: null }],
    },
  });

  await expect(
    page.getByRole("treeitem", { name: "Group No team, 1 agent" }),
  ).toBeVisible();

  // Another client created a CEO: the mock now holds it, and the event
  // tells this view to read the tree again.
  await page.evaluate(() => {
    window.__mockCore.setHierarchy({
      ceo: { id: "agent-ceo", role: "ceo" },
      teams: [],
      unassigned: [],
    });
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "agent.placed",
    });
  });

  await expect(
    page
      .getByRole("tree", { name: "Organization" })
      .getByRole("treeitem", { name: agentRowName("Ada", "CEO", "working") }),
  ).toBeVisible();
});

test("a status event updates the tree name without a reload", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Fay", "member", "stopped"),
    }),
  ).toBeVisible();

  await page.evaluate(() =>
    window.__mockCore.pushEvent({
      type: "agent.status",
      agent_id: "agent-member-fay",
      status: "working",
    }),
  );

  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Fay", "member", "working"),
    }),
  ).toBeVisible();
  await expectNoSeriousViolations(page);
});

/** The seed for the create flows: an empty office with one project. */
const EMPTY_OFFICE_SEED: OfficeSeed = {
  projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
  hierarchy: { ceo: null, teams: [], unassigned: [] },
};

/** The kinds the webview asked the server for, in order. */
async function sentRequestKinds(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => call.command === "send_request")
    .map((call) => String(call.args.kind));
}

async function pressOn(page: Page, name: string): Promise<void> {
  const headerButton = page
    .locator("header")
    .getByRole("button", { name, exact: true });
  if ((await headerButton.count()) > 0) {
    await headerButton.focus();
  } else {
    await page.getByRole("button", { name, exact: true }).focus();
  }
  await page.keyboard.press("Enter");
}

/** Opens the row's action menu with Shift+F10 and picks the action with the arrow keys and Enter. */
async function pickRowAction(
  page: Page,
  row: Locator,
  action: string,
): Promise<void> {
  await row.focus();
  await page.keyboard.press("Shift+F10");
  const item = page.getByRole("menuitem", { name: action, exact: true });
  for (let step = 0; step < MENU_ITEM_LIMIT; step++) {
    const isFocused = await item.evaluate(
      (element) => element === document.activeElement,
    );
    if (isFocused) {
      await page.keyboard.press("Enter");
      return;
    }
    await page.keyboard.press("ArrowDown");
  }
  throw new Error(`The menu did not reach "${action}" with the arrow keys.`);
}

/** Moves focus back with Shift+Tab until the named button has it. */
async function tabBackTo(page: Page, name: string): Promise<void> {
  const button = page.getByRole("button", { name, exact: true });
  for (let step = 0; step < TAB_BACK_LIMIT; step++) {
    await page.keyboard.press("Shift+Tab");
    const isFocused = await button.evaluate(
      (element) => element === document.activeElement,
    );
    if (isFocused) return;
  }
  throw new Error(`Shift+Tab did not reach "${name}".`);
}

test("US1 builds a company from an empty office with the keyboard alone", async ({
  page,
}) => {
  await openOffice(page, EMPTY_OFFICE_SEED);

  const tree = page.getByRole("tree", { name: "Organization" });

  // 1. The CEO, from the empty office's own create actions.
  await pressOn(page, "Create CEO");
  await expect(page.getByRole("dialog", { name: "New CEO" })).toBeVisible();
  await expect(page.getByLabel("Name", { exact: true })).toBeFocused();
  await page.keyboard.type("Ada");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await page.keyboard.press("Tab");
  // Past the working folder and its choose-folder button.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await expect(
    page.getByRole("button", { name: "Create agent" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);

  const ceoRow = tree.getByRole("treeitem", {
    name: agentRowName("Ada", "CEO", "stopped"),
  });
  await expect(ceoRow).toBeVisible();

  // 2. Two teams with a lead each, one request per team (FR-002).
  // Using row menu or header buttons.
  await page.getByRole("button", { name: "New team" }).focus();
  for (const teamName of ["Backend", "Web"]) {
    await pressOn(page, "New team");
    await expect(page.getByRole("dialog", { name: "New team" })).toBeVisible();
    await expect(page.getByLabel("Team name")).toBeFocused();
    await page.keyboard.type(teamName);
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.type(teamName === "Backend" ? "Bo" : "El");
    await page.keyboard.press("Tab");
    await page.keyboard.type("claude");
    await page.keyboard.press("Tab");
    // Past the lead's working folder and its choose-folder button.
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await expect(
      page.getByRole("button", { name: "Create team", exact: true }),
    ).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Bo", "lead", "stopped") }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("El", "lead", "stopped") }),
  ).toBeVisible();

  // 3. Two members under each team using row menus.
  const members = [
    { name: "Cy", teamName: /^Team Backend/ },
    { name: "Dee", teamName: /^Team Backend/ },
    { name: "Fay", teamName: /^Team Web/ },
    { name: "Gus", teamName: /^Team Web/ },
  ];
  for (const member of members) {
    const tRow = tree.getByRole("treeitem", { name: member.teamName });
    await pickRowAction(page, tRow, "New member");
    await expect(
      page.getByRole("dialog", { name: /New member/ }),
    ).toBeVisible();
    await expect(page.getByLabel("Name", { exact: true })).toBeFocused();
    await page.keyboard.type(member.name);
    await page.keyboard.press("Tab");
    await page.keyboard.type("claude");
    await page.keyboard.press("Tab");
    // Past the working folder and its choose-folder button.
    await page.keyboard.press("Tab");
    await page.keyboard.press("Tab");
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }

  // The company stands: each team holds its lead and two members.
  for (const teamName of ["Backend", "Web"]) {
    await expect(
      tree.getByRole("treeitem", { name: `Team ${teamName}, 3 agents` }),
    ).toBeVisible();
  }
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Cy", "member", "stopped"),
    }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Dee", "member", "stopped"),
    }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Fay", "member", "stopped"),
    }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Gus", "member", "stopped"),
    }),
  ).toBeVisible();
  await expect(ceoRow).toBeVisible();

  const calls = await page.evaluate(() => window.__mockCore.calls);
  const memberRoles = calls
    .filter(
      (call) =>
        call.command === "send_request" &&
        call.args.kind === "agent.create" &&
        (call.args.fields as { role?: { kind?: string } }).role?.kind ===
          "member",
    )
    .map(
      (call) =>
        (call.args.fields as { role: { parent_agent_id: string } }).role
          .parent_agent_id,
    );
  expect(memberRoles).toHaveLength(4);
  expect(memberRoles[0]).toBe(memberRoles[1]);
  expect(memberRoles[2]).toBe(memberRoles[3]);
  expect(memberRoles[0]).not.toBe(memberRoles[2]);
  expect(await sentRequestKinds(page)).toContain("team.create");
  await expectNoSeriousViolations(page);
});

test("New team without a project sends the lead's working folder", async ({
  page,
}) => {
  await openOffice(page, EMPTY_OFFICE_SEED);

  await pressOn(page, "New team");
  const dialog = page.getByRole("dialog", { name: "New team" });
  await dialog.getByLabel("Team name").fill("Ops");
  await dialog.getByLabel("Team lead name").fill("Lu");
  await dialog.getByLabel("Team lead command").fill("claude");
  await dialog.getByLabel("Team lead working folder").fill("/work/ops");
  await dialog.getByRole("button", { name: "Create team" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);

  const calls = await page.evaluate(() => window.__mockCore.calls);
  const teamFields = calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "team.create",
    )
    .map((call) => call.args.fields);
  expect(teamFields).toEqual([
    {
      name: "Ops",
      lead: { name: "Lu", command: "claude", working_folder: "/work/ops" },
    },
  ]);
});

test("the permanent delete confirmation states the counted descendants and cancel deletes 0", async ({
  page,
}) => {
  await openCompanyWithArchivedBackend(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  await askPermanentDeleteOfBo(page);

  const dialog = page.getByRole("dialog", { name: "Delete Bo permanently?" });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("2 agents below Bo");
  await expect(dialog).toContainText("3 agents in all");
  await expect(dialog).toContainText("This cannot be undone.");

  // Cancel keeps every agent.
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  for (const name of ["Bo", "Cy", "Dee"]) {
    await expect(
      tree.getByRole("treeitem", { name: new RegExp(`^${name},`) }),
    ).toBeVisible();
  }
  const deletes = await page.evaluate(() => window.__mockCore.calls);
  expect(
    deletes.filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "agent.delete",
    ),
  ).toEqual([]);
});

test("a confirmed permanent delete of a lead removes the lead, its 2 members, and its team", async ({
  page,
}) => {
  await openCompanyWithArchivedBackend(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  await askPermanentDeleteOfBo(page);

  await page
    .getByRole("dialog", { name: "Delete Bo permanently?" })
    .getByRole("button", { name: "Delete permanently" })
    .click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  // Nothing stays archived, so the Archived group is gone with the 3 agents.
  await expect(tree.getByRole("treeitem", { name: /^Archived,/ })).toHaveCount(
    0,
  );
  for (const name of ["Bo", "Cy", "Dee"]) {
    await expect(
      tree.getByRole("treeitem", { name: new RegExp(`^${name},`) }),
    ).toHaveCount(0);
  }
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("Ada", "CEO", "working") }),
  ).toBeVisible();
  await expect(
    tree.getByRole("treeitem", { name: agentRowName("El", "lead", "working") }),
  ).toBeVisible();
  await expect(page.locator("[data-place-result]")).toHaveText(
    "Bo and 2 agents were deleted.",
  );

  const deletes = await page.evaluate(() => window.__mockCore.calls);
  const sent = deletes.find(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.delete",
  );
  expect(sent?.args.fields).toMatchObject({
    agent_id: "agent-lead-bo",
    include_descendants: true,
    descendant_count: 2,
  });
});

test("the stop confirmation offers only-this-agent and with-descendants choices", async ({
  page,
}) => {
  await openCompanyWithRunningBo(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const boRow = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "working"),
  });
  await pickRowAction(page, boRow, "Stop");

  const dialog = page.getByRole("dialog", { name: "Stop Bo?" });
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Only Bo stops");
  await expect(dialog).toContainText("2 agents below Bo keep running");
  await expect(dialog).toContainText("To stop them too in the same action");
  await expect(dialog).toContainText("The agents below stop in the same");
  const choices = dialog.getByRole("group", { name: "Stop Bo?" });
  await expect(
    choices.getByRole("radio", { name: /Stop only Bo/ }),
  ).toBeChecked();
  await expect(
    choices.getByRole("radio", { name: /Stop Bo and 2 agents/ }),
  ).not.toBeChecked();

  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const stops = await page.evaluate(() => window.__mockCore.calls);
  expect(
    stops.filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "agent.stop",
    ),
  ).toEqual([]);
});

test("a confirmed only-this-agent stop sends include_descendants false", async ({
  page,
}) => {
  await openCompanyWithRunningBo(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const boRow = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "working"),
  });
  await pickRowAction(page, boRow, "Stop");

  await page
    .getByRole("dialog", { name: "Stop Bo?" })
    .getByRole("button", { name: "Stop only Bo" })
    .click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const stops = await page.evaluate(() => window.__mockCore.calls);
  const sent = stops.find(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.stop",
  );
  expect(sent?.args.fields).toMatchObject({
    agent_id: "agent-lead-bo",
    include_descendants: false,
  });
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Cy", "member", "waiting for input"),
    }),
  ).toBeVisible();
});

test("a confirmed stop with descendants sends include_descendants", async ({
  page,
}) => {
  await openCompanyWithRunningBo(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const boRow = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "working"),
  });
  await pickRowAction(page, boRow, "Stop");

  const dialog = page.getByRole("dialog", { name: "Stop Bo?" });
  await dialog.getByRole("radio", { name: /Stop Bo and 2 agents/ }).check();
  await dialog.getByRole("button", { name: "Stop Bo and 2 agents" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const stops = await page.evaluate(() => window.__mockCore.calls);
  const sent = stops.find(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.stop",
  );
  expect(sent?.args.fields).toMatchObject({
    agent_id: "agent-lead-bo",
    include_descendants: true,
  });
});

test("a row menu offers only the create actions its place allows (FR-003)", async ({
  page,
}) => {
  await openCompany(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const team = tree.getByRole("treeitem", { name: /^Team Backend,/ });
  await team.focus();
  await page.keyboard.press("Shift+F10");
  const teamMenu = page.getByRole("menu", { name: "Actions for team Backend" });
  await expect(
    teamMenu.getByRole("menuitem", { name: "New member" }),
  ).toBeVisible();
  await expect(
    teamMenu.getByRole("menuitem", { name: "New team" }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");

  const project = tree.getByRole("treeitem", { name: /^Project Site,/ });
  await project.focus();
  await page.keyboard.press("Shift+F10");
  const projectMenu = page.getByRole("menu", {
    name: "Actions for project Site",
  });
  await expect(
    projectMenu.getByRole("menuitem", { name: "New team" }),
  ).toBeVisible();
  await expect(
    projectMenu.getByRole("menuitem", { name: "New member" }),
  ).toHaveCount(0);
  await page.keyboard.press("Escape");
});

test("the header offers Create CEO only while no CEO exists (FR-004)", async ({
  page,
}) => {
  await openCompany(page);
  await expect(page.getByRole("button", { name: "New team" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Create CEO" })).toHaveCount(0);

  await openOffice(page, {
    agents: [agent({ id: "agent-lead-bo", name: "Bo", status: "stopped" })],
    hierarchy: {
      ceo: null,
      teams: [
        {
          id: "team-backend",
          name: "Backend",
          project_id: null,
          created_at: 1,
          lead: { id: "agent-lead-bo", role: "lead" },
          members: [],
        },
      ],
      unassigned: [],
    },
  });
  const createCeo = page
    .locator("header")
    .getByRole("button", { name: "Create CEO" });
  await expect(createCeo).toHaveCount(1);
  await pressOn(page, "Create CEO");
  await expect(page.getByRole("dialog", { name: "New CEO" })).toBeVisible();
});

test("a refused create shows the server's refusal text (FR-003)", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [],
    projects: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
    refusals: {
      "agent.create": {
        code: "invalid",
        message: "invalid: the office already has a CEO: Chief",
      },
    },
  });

  await pressOn(page, "Create CEO");
  await expect(page.getByRole("dialog", { name: "New CEO" })).toBeVisible();
  await page.keyboard.type("Bo");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await page.keyboard.press("Tab");
  // Past the working folder and its choose-folder button.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");

  await expect(page.getByRole("alert")).toContainText(
    "Invalid: the office already has a CEO: Chief",
  );
  await expect(page.getByRole("dialog", { name: "New CEO" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

const agentRegion = (page: Page) =>
  page.getByRole("complementary", { name: "Agent" });

test("Archive in the agent region's Details asks with the count of agents below (0044/FR-001)", async ({
  page,
}) => {
  await openCompany(page);
  await page
    .getByRole("tree", { name: "Organization" })
    .getByRole("treeitem", { name: agentRowName("Bo", "lead", "stopped") })
    .click();
  await agentRegion(page).getByRole("tab", { name: "Details" }).click();
  await expect(
    agentRegion(page).getByRole("button", { name: "Delete agent" }),
  ).toHaveCount(0);

  await agentRegion(page).getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByRole("dialog", { name: "Archive Bo?" });
  await expect(dialog).toContainText("Bo and 2 agents below it");
  await expect(dialog).toContainText("3 agents in all");
  await dialog.getByRole("button", { name: "Archive", exact: true }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const calls = await page.evaluate(() => window.__mockCore.calls);
  const archives = calls.filter(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.archive",
  );
  expect(archives).toHaveLength(1);
  expect(archives[0]?.args.fields).toMatchObject({
    agent_id: "agent-lead-bo",
    expected_team_ids: ["team-backend"],
  });
  expect(
    (archives[0]?.args.fields as { expected_agent_ids: string[] })
      .expected_agent_ids,
  ).toHaveLength(3);
});

test("Stop in the agent header offers to stop the descendants too (0002/FR-007)", async ({
  page,
}) => {
  await openCompany(page);
  await page
    .getByRole("tree", { name: "Organization" })
    .getByRole("treeitem", { name: agentRowName("El", "lead", "working") })
    .click();

  await agentRegion(page).getByRole("button", { name: "Stop agent" }).click();
  const dialog = page.getByRole("dialog", { name: "Stop El?" });
  await dialog.getByRole("radio", { name: /Stop El and 2 agents/ }).check();
  await dialog.getByRole("button", { name: "Stop El and 2 agents" }).click();

  await expect(page.getByRole("dialog")).toHaveCount(0);
  const calls = await page.evaluate(() => window.__mockCore.calls);
  const stops = calls.filter(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.stop",
  );
  expect(stops).toHaveLength(1);
  expect(stops[0]?.args.fields).toMatchObject({
    agent_id: "agent-lead-el",
    include_descendants: true,
  });
});

test("Stop in the agent header of an agent without descendants keeps the plain confirmation", async ({
  page,
}) => {
  await openCompany(page);
  await page
    .getByRole("tree", { name: "Organization" })
    .getByRole("treeitem", { name: agentRowName("Gus", "member", "working") })
    .click();

  await agentRegion(page).getByRole("button", { name: "Stop agent" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog.getByRole("radio")).toHaveCount(0);
  await dialog.getByRole("button", { name: /Stop/ }).last().click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("a stale counted permanent delete shows the server's recount refusal", async ({
  page,
}) => {
  await openCompanyWithArchivedBackend(page, {
    refusals: {
      "agent.delete": {
        code: "conflict",
        message: "the confirmation counted 2 descendants, but there are 3",
      },
    },
  });

  const tree = page.getByRole("tree", { name: "Organization" });
  await askPermanentDeleteOfBo(page);
  await page
    .getByRole("dialog", { name: "Delete Bo permanently?" })
    .getByRole("button", { name: "Delete permanently" })
    .click();

  await expect(page.getByRole("alert")).toContainText(
    "The confirmation counted 2 descendants, but there are 3",
  );
  await expect(
    tree.getByRole("treeitem", { name: /^Bo, lead, archived,/ }),
  ).toBeVisible();
});

/** The tree with Bo's members gone, as another client's stop would leave it. */
const TREE_WITHOUT_BO_MEMBERS: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-bo", role: "lead" },
      members: [],
    },
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-el", role: "lead" },
      members: [
        { id: "agent-member-fay", role: "member" },
        { id: "agent-member-gus", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

/** The tree with Bo gone, as another client's delete would leave it. */
const TREE_WITHOUT_BO: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-lead-el", role: "lead" },
      members: [
        { id: "agent-member-fay", role: "member" },
        { id: "agent-member-gus", role: "member" },
      ],
    },
  ],
  unassigned: [],
};

/** Another client changes the tree and tells this view about it. */
async function changeTreeFromElsewhere(
  page: Page,
  tree: HierarchyTree,
): Promise<void> {
  await page.evaluate((nextTree) => {
    window.__mockCore.setHierarchy(nextTree);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "agent.changed",
    });
  }, tree);
}

test("tree changes from elsewhere keep the refusal notice of the agent it is about", async ({
  page,
}) => {
  const tree = page.getByRole("tree", { name: "Organization" });
  const REFUSAL = "Conflict: the agent is stopping somewhere else";

  // Bo's stop refuses, and the message shows under the tree.
  await openOffice(page, {
    agents: COMPANY_AGENTS.map((a) =>
      a.id === "agent-lead-bo" ? { ...a, status: "working" } : a,
    ),
    hierarchy: COMPANY_TREE,
    refusals: { "agent.stop": { code: "conflict", message: REFUSAL } },
  });
  const boRow = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "working"),
  });
  await pickRowAction(page, boRow, "Stop");
  const dialog = page.getByRole("dialog", { name: "Stop Bo?" });
  await dialog.getByRole("button", { name: "Stop only Bo" }).click();
  await expect(page.getByRole("alert")).toContainText(REFUSAL);

  // Another client's change to a different agent reloads the tree; the
  // refusal of Bo stands, because it still describes Bo.
  await changeTreeFromElsewhere(page, TREE_WITHOUT_BO_MEMBERS);
  await expect(page.getByRole("alert")).toContainText(REFUSAL);

  // Bo loses his role but stays in the tree, so the refusal still
  // describes him.
  await changeTreeFromElsewhere(page, TREE_WITHOUT_BO);
  await expect(boRow).toHaveCount(0);
  await expect(page.getByRole("alert")).toContainText(REFUSAL);
});

test("the create flows run with the keyboard alone and axe stays clean", async ({
  page,
}) => {
  await openOffice(page, EMPTY_OFFICE_SEED);

  const tree = page.getByRole("tree", { name: "Organization" });

  // CEO by keyboard.
  await pressOn(page, "Create CEO");
  await expect(page.getByLabel("Name", { exact: true })).toBeFocused();
  await expectNoSeriousViolations(page);
  await page.keyboard.type("Ada");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await page.keyboard.press("Tab");
  // Past the working folder and its choose-folder button.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const ceoRow = tree.getByRole("treeitem", {
    name: agentRowName("Ada", "CEO", "stopped"),
  });
  await expect(ceoRow).toBeVisible();

  // Team with its lead by keyboard: Shift+Tab leaves the tree in one press
  // and walks back to the header's New team.
  await ceoRow.focus();
  await page.keyboard.press("Shift+Tab");
  await expect(tree.locator(":focus")).toHaveCount(0);
  await tabBackTo(page, "New team");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog", { name: "New team" })).toBeVisible();
  await expect(page.getByLabel("Team name")).toBeFocused();
  await expectNoSeriousViolations(page);
  await page.keyboard.type("Backend");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Bo");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);

  // Member under the team by keyboard via row menu
  const teamRow = tree.getByRole("treeitem", {
    name: /^Team Backend/,
  });
  await pickRowAction(page, teamRow, "New member");
  await expect(page.getByRole("dialog", { name: /New member/ })).toBeVisible();
  await expect(page.getByLabel("Name", { exact: true })).toBeFocused();
  await page.keyboard.type("Cy");
  await page.keyboard.press("Tab");
  await page.keyboard.type("claude");
  await page.keyboard.press("Tab");
  // Past the working folder and its choose-folder button.
  await page.keyboard.press("Tab");
  await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(
    tree.getByRole("treeitem", {
      name: agentRowName("Cy", "member", "stopped"),
    }),
  ).toBeVisible();

  await expectNoSeriousViolations(page);
});

test("the stop, archive, and permanent delete confirmations run axe clean while open", async ({
  page,
}) => {
  await openCompanyWithRunningBo(page);

  const tree = page.getByRole("tree", { name: "Organization" });
  const boRow = tree.getByRole("treeitem", {
    name: agentRowName("Bo", "lead", "working"),
  });

  // The two-choice stop confirmation.
  await pickRowAction(page, boRow, "Stop");
  await expect(page.getByRole("dialog", { name: "Stop Bo?" })).toBeVisible();
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Escape");

  // The counted archive confirmation.
  await pickRowAction(page, boRow, "Archive");
  await expect(page.getByRole("dialog", { name: "Archive Bo?" })).toBeVisible();
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("the counted permanent delete confirmation runs axe clean while open", async ({
  page,
}) => {
  await openCompanyWithArchivedBackend(page);

  await askPermanentDeleteOfBo(page);
  await expect(
    page.getByRole("dialog", { name: "Delete Bo permanently?" }),
  ).toBeVisible();
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
});
