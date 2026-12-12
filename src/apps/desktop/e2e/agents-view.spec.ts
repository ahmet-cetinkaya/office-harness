// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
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
  agentTreeRow,
  officeScene,
  organizationTree,
  openWindow,
  projectSwitcher,
  searchField,
  terminalInput,
} from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

const ALPHA = { id: "project-alpha", name: "Alpha", folder: "/work/alpha" };
const BETA = { id: "project-beta", name: "Beta", folder: "/work/beta" };
const SWITCH_COUNT = 20;
const ROUND_TRIPS = 20;

const SHARED_AGENTS = [
  agent("agent-ada", "Ada", "working", { project_id: ALPHA.id }),
  agent("agent-bo", "Bo", "working", { project_id: BETA.id }),
  agent("agent-bea", "Bea", "working", { project_id: BETA.id }),
  agent("agent-cy", "Cy"),
];

/** Views between the browse views of the switches; Tasks has the switcher too. */
const OTHER_VIEWS = [
  "Needs you",
  "Tasks",
  "Temps",
  "Templates",
  "Temps",
  "Schedules",
  "Notifications",
  "Settings",
  "Tasks",
  "Templates",
];
const BROWSE_VIEWS = ["Office", "Organization"] as const;
const VIEWS_WITH_THE_PROJECT_SWITCHER = ["Office", "Organization", "Tasks"];
const SEARCH_TEXT = "b";

async function chooseBeta(page: Page): Promise<void> {
  await chooseOption(projectSwitcher(page), { label: BETA.name });
}

/** Beta chosen, the search "b", and Bea selected with Space on the Details tab. */
async function prepareKeptValues(page: Page): Promise<void> {
  await openView(page, "Organization");
  await chooseBeta(page);
  await searchField(page).fill(SEARCH_TEXT);
  const row = agentTreeRow(page, "Bea");
  await row.focus();
  await page.keyboard.press("Space");
  await openAgentTab(page, "Details");
}

async function expectKeptValues(page: Page, view: string): Promise<void> {
  await expect(agentHeading(page)).toHaveText(/Bea/);
  await expect(
    agentRegion(page).getByRole("tab", { name: "Details" }),
  ).toHaveAttribute("aria-selected", "true");
  if (VIEWS_WITH_THE_PROJECT_SWITCHER.includes(view)) {
    await expect(projectSwitcher(page)).toHaveAttribute("data-value", BETA.id);
  }
  if (BROWSE_VIEWS.some((browse) => browse === view)) {
    await expect(searchField(page)).toHaveValue(SEARCH_TEXT);
  }
}

test("0031/SC-003: over 20 switches between middle views the project, the search, the selected agent, and its tab keep their values", async ({
  page,
}) => {
  await openWindow(page, {
    agents: SHARED_AGENTS,
    projects: [ALPHA, BETA],
    board: [],
  });
  await prepareKeptValues(page);

  for (let step = 0; step < SWITCH_COUNT / 2; step += 1) {
    const other = OTHER_VIEWS[step];
    await openView(page, other);
    await expect(shownView(page, other)).toBeVisible();
    await expectKeptValues(page, other);

    const browse = BROWSE_VIEWS[step % BROWSE_VIEWS.length];
    await openView(page, browse);
    await expect(shownView(page, browse)).toBeVisible();
    await expectKeptValues(page, browse);
  }
});

test("0005/SC-005 as modified: with only the keyboard, the Organization view, the Office view, a desk, the Organization view, and Space on a row keep focus on the row", async ({
  page,
}) => {
  await openWindow(page, { agents: SHARED_AGENTS, projects: [ALPHA, BETA] });
  await page.evaluate(() => {
    const pointerEvents: string[] = [];
    for (const type of ["pointerdown", "mousedown"]) {
      window.addEventListener(type, () => pointerEvents.push(type), true);
    }
    window.addEventListener(
      "click",
      (event) => {
        if (event.detail > 0) pointerEvents.push("click");
      },
      true,
    );
    Object.assign(window, { pointerEvents });
  });
  const pressOnRow = async (name: string) => {
    await navigationRow(page, name).focus();
    await page.keyboard.press("Enter");
  };

  await pressOnRow("Organization");
  await expect(organizationTree(page)).toBeVisible();
  await pressOnRow("Office");
  await expect(officeScene(page)).toBeVisible();
  const desk = officeScene(page).getByRole("button", { name: /^Ada,/ });
  await desk.focus();
  await page.keyboard.press("Enter");
  await expect(terminalInput(page, "Ada")).toBeFocused();
  await pressOnRow("Organization");
  await expect(organizationTree(page)).toBeVisible();
  const row = agentTreeRow(page, "Bo");
  await row.focus();
  await page.keyboard.press("Space");

  await expect(row).toBeFocused();
  await expect(row).toHaveAttribute("aria-selected", "true");
  await expect(agentHeading(page)).toHaveText(/Bo/);
  const pointerEvents = await page.evaluate(
    () => (window as unknown as { pointerEvents: string[] }).pointerEvents,
  );
  expect(pointerEvents).toEqual([]);
});

test("0005/SC-006 as modified: after 20 round trips from the Organization view to the Office view and back the project choice and the selected agent equal their earlier values", async ({
  page,
}) => {
  await openWindow(page, { agents: SHARED_AGENTS, projects: [ALPHA, BETA] });
  await openView(page, "Organization");
  await chooseBeta(page);
  const row = agentTreeRow(page, "Bo");
  await row.focus();
  await page.keyboard.press("Space");

  for (let trip = 0; trip < ROUND_TRIPS; trip += 1) {
    await openView(page, "Office");
    await expect(officeScene(page)).toBeVisible();
    await openView(page, "Organization");

    await expect(organizationTree(page)).toBeVisible();
    await expect(projectSwitcher(page)).toHaveAttribute("data-value", BETA.id);
    await expect(row).toHaveAttribute("aria-selected", "true");
    await expect(agentHeading(page)).toHaveText(/Bo/);
  }
});

/** The agent items of a view: its tree rows or its desks. */
interface AgentItems {
  named: (name: string) => Locator;
  /** The attribute that marks the selected item. */
  selectedAttribute: "aria-current" | "aria-selected";
}

/** A check of one function, run on the agent items of a view. */
type FunctionCheck = (page: Page, items: AgentItems) => Promise<void>;

function organizationItems(page: Page): AgentItems {
  return {
    named: (name) => agentTreeRow(page, name),
    selectedAttribute: "aria-selected",
  };
}

function officeItems(page: Page): AgentItems {
  return {
    named: (name) =>
      officeScene(page).getByRole("button", { name: new RegExp(`^${name},`) }),
    selectedAttribute: "aria-current",
  };
}

const FUNCTION_TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-ada", role: "lead" },
      members: [],
    },
  ],
  unassigned: [],
};

const ITEM_FUNCTIONS: Record<string, FunctionCheck> = {
  "choose a project": async (page, items) => {
    await chooseOption(projectSwitcher(page), { label: BETA.name });
    await expect(items.named("Bo")).toBeVisible();
    await expect(items.named("Ada")).toHaveCount(0);
  },
  "search an agent by name": async (page, items) => {
    await searchField(page).fill("bo");
    await expect(items.named("Bo")).toBeVisible();
    await expect(items.named("Ada")).toHaveCount(0);
  },
  "open an agent": async (page, items) => {
    await items.named("Ada").click();
    await expect(terminalInput(page, "Ada")).toBeFocused();
    await expect(agentHeading(page)).toHaveText(/Ada/);
  },
  "select an agent without opening it": async (page, items) => {
    const item = items.named("Ada");
    await item.focus();
    await page.keyboard.press("Space");
    await expect(item).toBeFocused();
    await expect(item).toHaveAttribute(items.selectedAttribute, "true");
    await expect(agentHeading(page)).toHaveText(/Ada/);
  },
};

/** The functions of the Office view, each by the name of the same function of the Organization view. */
const OFFICE_FUNCTIONS = [
  "choose a project",
  "search an agent by name",
  "open an agent",
  "select an agent without opening it",
];

const AGENTS_ONLY_FUNCTIONS: Record<string, (page: Page) => Promise<void>> = {
  "show the name, role, project, status, task, last line, and team of each agent":
    async (page) => {
      const row = agentTreeRow(page, "Ada");
      await expect(row).toHaveAccessibleName(
        /^Ada, lead, project: Alpha, working, Task given \d+ min ago: Fix the login form · compiling the parser$/,
      );
      // The team is the row right above the lead, one tree level up.
      const rows = organizationTree(page).getByRole("treeitem");
      const names = await rows.evaluateAll((items) =>
        items.map((item) => item.getAttribute("aria-label") ?? ""),
      );
      const teamIndex = names.findIndex((name) =>
        name.startsWith("Team Backend,"),
      );
      expect(teamIndex).toBeGreaterThanOrEqual(0);
      expect(names[teamIndex + 1]).toMatch(/^Ada, lead,/);
      const team = rows.nth(teamIndex);
      const teamLevel = Number(await team.getAttribute("aria-level"));
      await expect(row).toHaveAttribute("aria-level", String(teamLevel + 1));
    },
  "create an agent": async (page) => {
    await page.getByRole("button", { name: "New agent" }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
  },
  "create a project": async (page) => {
    await page.getByRole("button", { name: "New project" }).click();
    await expect(page.getByRole("dialog")).toBeVisible();
  },
};

const FUNCTION_AGENTS = [
  agent("agent-ada", "Ada", "working", {
    project_id: ALPHA.id,
    last_line: "compiling the parser",
    task: {
      text: "Fix the login form",
      set_at: Date.now(),
      source: "directive",
    },
  }),
  agent("agent-bo", "Bo", "working", { project_id: BETA.id }),
];

async function openFunctionWindow(page: Page, view: string): Promise<void> {
  await openWindow(page, {
    agents: FUNCTION_AGENTS,
    projects: [ALPHA, BETA],
    hierarchy: FUNCTION_TREE,
  });
  await openView(page, view);
}

test.describe("0005/PB-2 as changed: the Organization view keeps every function of the agent list, and the Office view adds none that it lacks", () => {
  test("every function of the Office view is a function of the Organization view", () => {
    for (const name of OFFICE_FUNCTIONS) {
      expect(Object.keys(ITEM_FUNCTIONS)).toContain(name);
    }
  });

  for (const [name, check] of Object.entries(ITEM_FUNCTIONS)) {
    test(`the Organization view can ${name}`, async ({ page }) => {
      await openFunctionWindow(page, "Organization");
      await check(page, organizationItems(page));
    });
  }

  for (const name of OFFICE_FUNCTIONS) {
    test(`the Office view can ${name}, as the Organization view does`, async ({
      page,
    }) => {
      await openFunctionWindow(page, "Office");
      await ITEM_FUNCTIONS[name](page, officeItems(page));
    });
  }

  for (const [name, check] of Object.entries(AGENTS_ONLY_FUNCTIONS)) {
    test(`the Organization view can ${name}`, async ({ page }) => {
      await openFunctionWindow(page, "Organization");
      await check(page);
    });
  }
});
