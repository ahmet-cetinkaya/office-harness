// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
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

/** One region shows at a time below 960 CSS px (0033/FR-004). */
const ONE_REGION_VIEWPORT = { width: 800, height: 900 };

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

test("0040/US2 scenario 1: Space or a click on a team row shows the team detail and no terminal, with focus kept on the row", async ({
  page,
}) => {
  await openOrganization(page);
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("Space");

  await expect(agentHeading(page)).toHaveText("Team Web");
  await expect(team).toBeFocused();
  await expect(team).toHaveAttribute("aria-selected", "true");
  const detail = agentRegion(page);
  await expect(detail.getByText("Bo, stopped")).toBeVisible();
  await expect(detail.getByText("2 agents, 1 running")).toBeVisible();
  await expect(
    detail.getByRole("button", { name: "New member" }),
  ).toBeVisible();
  await expect(detail.getByRole("textbox", { name: /Terminal/ })).toHaveCount(
    0,
  );
  await expectNoViolations(page);

  await row(page, /^Bo,/).click();
  await team.click();
  await expect(agentHeading(page)).toHaveText("Team Web");
});

test("0040/US2 scenario 2: a project row shows the name, the folder, the counts, the teams, and the project actions", async ({
  page,
}) => {
  await openOrganization(page);

  await row(page, /^Project Site,/).click();

  const detail = agentRegion(page);
  await expect(agentHeading(page)).toHaveText("Project Site");
  await expect(detail.getByText("/work/site")).toBeVisible();
  await expect(detail.getByText("2 agents, 1 running")).toBeVisible();
  await expect(detail.getByText("Web", { exact: true })).toBeVisible();
  for (const action of ["New team", "New agent", "Delete project"]) {
    await expect(detail.getByRole("button", { name: action })).toBeVisible();
  }
});

test("0040/US2 scenario 3: Enter on a project or team row expands or collapses it and keeps the selected item", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Bo,/).click();
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("Enter");

  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(agentHeading(page)).toHaveText(/Bo/);
});

test("0040/US2 scenario 4: an agent opened while a team is selected replaces the team", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).click();
  await expect(agentHeading(page)).toHaveText("Team Web");

  await row(page, /^Cy,/).click();

  await expect(agentHeading(page)).toHaveText(/Cy/);
  await expect(row(page, /^Team Web,/)).toHaveAttribute(
    "aria-selected",
    "false",
  );
});

test("0040/US2 scenario 5: unsaved settings ask before a team replaces the agent, and Cancel keeps them", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Bo,/).click();
  const region = agentRegion(page);
  await region.getByRole("tab", { name: "Settings" }).click();
  await region.getByText("Edit additions").click();
  await region.getByLabel("Flags").fill("--verbose");

  await row(page, /^Team Web,/).click();
  const dialog = page.getByRole("dialog", { name: "Discard changes?" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();

  await expect(region.getByLabel("Flags")).toHaveValue("--verbose");
  await expect(region.getByRole("tab", { name: "Settings" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await row(page, /^Team Web,/).click();
  await page
    .getByRole("dialog", { name: "Discard changes?" })
    .getByRole("button", { name: "Discard changes" })
    .click();
  await expect(agentHeading(page)).toHaveText("Team Web");
});

test("0040/US2 scenario 6: in one region, Space on a team row shows its detail with Back and focus on the heading, and Back returns to the row", async ({
  page,
}) => {
  await page.setViewportSize(ONE_REGION_VIEWPORT);
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("Space");

  await expect(agentHeading(page)).toBeFocused();
  await expect(agentHeading(page)).toHaveText("Team Web");
  await agentRegion(page).getByRole("button", { name: "Back" }).click();
  await expect(row(page, /^Team Web,/)).toBeFocused();
});
