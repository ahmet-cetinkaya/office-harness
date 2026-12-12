// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };

const TREE: HierarchyTree = {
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

const AGENTS = [
  agent("agent-ceo", "Ada"),
  agent("agent-lead", "Bo", "stopped", { project_id: SITE.id }),
  agent("agent-member", "Cy", "waiting_for_input", { project_id: SITE.id }),
];

const tree = (page: Page): Locator =>
  page.getByRole("tree", { name: "Organization" });
const row = (page: Page, name: RegExp): Locator =>
  tree(page).getByRole("treeitem", { name });

async function openOrganization(page: Page): Promise<void> {
  await openWindow(page, {
    agents: AGENTS,
    projects: [SITE],
    hierarchy: TREE,
  });
  await openView(page, "Organization");
  await expect(tree(page)).toBeVisible();
}

test("0040 smoke: the tree shows the CEO, the project, the team, its lead, and its member", async ({
  page,
}) => {
  await openOrganization(page);

  const levels = await tree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map(
        (item) =>
          `${item.getAttribute("aria-level")} ${item.getAttribute("aria-label")?.split(",")[0]}`,
      ),
    );
  expect(levels).toEqual([
    "1 Ada",
    "1 Project Site",
    "2 Team Web",
    "3 Bo",
    "3 Cy",
  ]);
  await expect(
    row(page, /^Cy, waiting for input, member, parent Bo$/),
  ).toBeVisible();
  await expectNoViolations(page);
});

test("0040 smoke: a click on an agent row opens the agent and marks the row as selected", async ({
  page,
}) => {
  await openOrganization(page);

  await row(page, /^Bo,/).click();

  await expect(agentHeading(page)).toHaveText(/Bo/);
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-selected", "true");
});

test("0040 smoke: Enter opens the agent and Space selects one with focus kept on the row", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Ada,/).focus();

  await page.keyboard.press("End");
  await expect(row(page, /^Cy,/)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Space");
  await expect(row(page, /^Bo,/)).toBeFocused();
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-selected", "true");
  await expect(agentHeading(page)).toHaveText(/Bo/);

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(agentHeading(page)).toHaveText(/Cy/);
});

test("0040 smoke: Left collapses a team row and Right expands it again", async ({
  page,
}) => {
  await openOrganization(page);
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("ArrowLeft");
  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(row(page, /^Bo,/)).toHaveCount(0);
  await page.keyboard.press("ArrowRight");
  await expect(team).toHaveAttribute("aria-expanded", "true");
  await expect(row(page, /^Bo,/)).toBeVisible();
});
