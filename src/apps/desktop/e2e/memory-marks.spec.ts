// SPDX-License-Identifier: AGPL-3.0-or-later

// The tabs of a project or team page, the memory line, and the memory mark of
// the tree (0101 US1, FR-006, MODIFIED 0040/FR-001, FR-003, and FR-008).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import {
  installMockMemory,
  type MemoryItemSeed,
  type MemorySeed,
} from "./support/mock-memory";
import { openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const SHOP = { id: "project-shop", name: "Shop", folder: "/work/shop" };
const WEB = { kind: "team", id: "team-web" } as const;

const TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: WEB.id,
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-lead", role: "lead" },
      members: [],
    },
  ],
  unassigned: [],
};

const NEW_ENTRIES: MemoryItemSeed[] = ["one", "two", "three"].map((name) => ({
  item_id: `entry-${name}`,
  title: `Entry ${name}`,
  marks: ["new"],
}));

const NARROW_VIEWPORT = { width: 360, height: 800 };

async function openOrganization(
  page: Page,
  memories: MemorySeed[] = [{ scope: WEB, items: NEW_ENTRIES }],
): Promise<void> {
  await installMockMemory(page, { memories });
  await openWindow(page, {
    agents: [agent("agent-lead", "Bo", "stopped", { project_id: SITE.id })],
    projects: [SITE, SHOP],
    hierarchy: TREE,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

const row = (page: Page, name: RegExp): Locator =>
  organizationTree(page).getByRole("treeitem", { name });
const teamRow = (page: Page): Locator => row(page, /^Team Web,/);
const mark = (treeRow: Locator): Locator =>
  treeRow.locator("[data-memory-mark]");
const tab = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("tab", { name, exact: true });

test("the tree and the Overview say what is new, and the tab takes the mark away in every window (0101/SC-001)", async ({
  page,
  context,
}) => {
  const second = await context.newPage();
  await openOrganization(page);
  await openOrganization(second);

  for (const window of [page, second]) {
    await expect(mark(teamRow(window))).toHaveText("memory: 3 new");
    await expect(teamRow(window)).toHaveAccessibleName(
      "Team Web, 1 agent, memory: 3 new",
    );
    await expect(mark(row(window, /^Project Shop,/))).toHaveCount(0);
  }

  await teamRow(page).click();
  await expect(tab(page, "Overview")).toHaveAttribute("aria-selected", "true");
  await expect(agentRegion(page)).toContainText("3 new, 0 waiting");
  await agentRegion(page)
    .getByRole("button", { name: "Open", exact: true })
    .click();

  await expect(tab(page, "Memory")).toBeFocused();
  await expect(agentRegion(page)).toContainText("Entry two");
  for (const window of [page, second]) {
    await expect(mark(teamRow(window))).toHaveCount(0, {
      timeout: ITEM_UPDATE_BUDGET_MS,
    });
  }
});

test("a waiting proposal keeps its mark after the tab was open (0101/FR-006)", async ({
  page,
}) => {
  await openOrganization(page, [
    {
      scope: { kind: "project", id: SITE.id },
      items: [
        {
          item_id: "proposal-1",
          title: "Port of the test server",
          item_kind: "proposed_entry",
          state: "proposed",
          marks: ["new", "waiting"],
        },
      ],
    },
  ]);
  const project = row(page, /^Project Site,/);
  await expect(mark(project)).toHaveText("memory: 1 new, 1 waiting");

  await project.click();
  await tab(page, "Memory").click();

  await expect(mark(project)).toHaveText("memory: 1 waiting", {
    timeout: ITEM_UPDATE_BUDGET_MS,
  });
});

test("the page opens on Overview for each place, and an entry that comes later shows in the open tab", async ({
  page,
}) => {
  await openOrganization(page);
  await teamRow(page).click();
  await tab(page, "Memory").click();
  await expect(agentRegion(page)).toContainText("Entry one");

  await page.evaluate(
    (scope) =>
      window.__mockMemory?.addAsAgent(scope, {
        item_id: "entry-late",
        title: "A late entry",
      }),
    WEB,
  );
  await expect(agentRegion(page)).toContainText("A late entry", {
    timeout: ITEM_UPDATE_BUDGET_MS,
  });

  await row(page, /^Project Shop,/).click();
  await expect(tab(page, "Overview")).toHaveAttribute("aria-selected", "true");
  await expect(agentRegion(page)).toContainText("0 new, 0 waiting");
});

test("the tabs are one tab stop, and the arrow keys change the tab", async ({
  page,
}) => {
  await openOrganization(page);
  await teamRow(page).click();
  await tab(page, "Overview").focus();

  await page.keyboard.press("ArrowRight");

  await expect(tab(page, "Memory")).toBeFocused();
  await expect(tab(page, "Memory")).toHaveAttribute("aria-selected", "true");
  await expect(tab(page, "Overview")).toHaveAttribute("tabindex", "-1");
  await expect(
    agentRegion(page).getByRole("tabpanel", { name: "Memory" }),
  ).toBeVisible();
  await expectNoViolations(page);
});

test("a narrow window shows the same tabs without a sideways scroll", async ({
  page,
}) => {
  await page.setViewportSize(NARROW_VIEWPORT);
  await openOrganization(page);
  await expect(mark(teamRow(page))).toHaveText("memory: 3 new");

  await teamRow(page).click();
  await page.locator("#place-tab-memory").click();

  await expect(page.getByText("Entry three")).toBeVisible();
  const isWider = await page.evaluate(
    () => document.documentElement.scrollWidth > window.innerWidth,
  );
  expect(isWider).toBe(false);
  await expectNoViolations(page);
});
