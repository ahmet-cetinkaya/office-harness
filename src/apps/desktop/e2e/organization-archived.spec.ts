// SPDX-License-Identifier: AGPL-3.0-or-later

// The Archived group of the Organization tree and the row action menus of
// 0044 (FR-005, MODIFIED 0040/FR-001 and 0040/FR-007). The questions that
// the actions open are covered with the questions (plan T13).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { ArchiveMark } from "../src/modules/agent/models/archive";
import type { HierarchyTree } from "../src/modules/hierarchy";
import type { SeededArchivedAgent } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentTreeRow,
  expectNoViolations,
  openWindow,
  organizationTree,
  searchField,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };

const TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-lead", role: "lead" },
      members: [],
    },
  ],
  unassigned: [{ id: "agent-free", role: null }],
};

const ARCHIVED_AT = Date.UTC(2026, 11, 12, 10, 0, 0);

function archivedAgent(
  id: string,
  name: string,
  teamName: string | null,
  extra: Partial<SeededArchivedAgent> = {},
): SeededArchivedAgent {
  const archive: ArchiveMark = {
    at: ARCHIVED_AT,
    by: "user",
    set_id: "set-1",
    last_place: {
      role: teamName === null ? null : "member",
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: teamName,
      project_id: SITE.id,
    },
  };
  return {
    ...agent(id, name, "stopped", { project_id: SITE.id, last_line: "done" }),
    archive,
    ...extra,
  };
}

const ARCHIVED = [
  archivedAgent("agent-zed", "Zed", "Web"),
  archivedAgent("agent-ann", "ann", null),
  archivedAgent("agent-bo", "Bo", "Web"),
];

const ACTIVE = [
  agent("agent-lead", "Lea", "working", { project_id: SITE.id }),
  agent("agent-free", "Fay", "stopped", { project_id: SITE.id }),
  agent("agent-temp", "Tim", "working", {
    project_id: SITE.id,
    temp: { objective: "check", creator: "agent-free" },
  }),
];

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });

async function openOrganization(
  page: Page,
  archivedAgents: SeededArchivedAgent[] = ARCHIVED,
): Promise<void> {
  await openWindow(page, {
    agents: ACTIVE,
    archivedAgents,
    projects: [SITE],
    hierarchy: TREE,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

async function menuItems(page: Page, row: Locator): Promise<string[]> {
  await row.focus();
  await page.keyboard.press("Shift+F10");
  const items = page.getByRole("menu").getByRole("menuitem");
  await expect(items.first()).toBeVisible();
  const labels = await items.allTextContents();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("menu")).toHaveCount(0);
  return labels.map((label) => label.trim());
}

test("0044/FR-005: no Archived group shows while nothing is archived", async ({
  page,
}) => {
  await openOrganization(page, []);

  await expect(agentTreeRow(page, "Lea")).toBeVisible();
  await expect(group(page)).toHaveCount(0);
});

test("0044/US2 scenario 1: the Archived group shows last, collapsed, with its number as text, and no count includes the archived agents", async ({
  page,
}) => {
  await openOrganization(page);

  const rows = organizationTree(page).getByRole("treeitem");
  await expect(rows.last()).toHaveAccessibleName("Archived, 3 agents");
  await expect(group(page)).toHaveAttribute("aria-expanded", "false");
  await expect(group(page)).toHaveAttribute("aria-level", "1");
  await expect(group(page)).toContainText("3 agents");
  await expect(agentTreeRow(page, "Zed")).toHaveCount(0);
  await expect(
    organizationTree(page).getByRole("treeitem", { name: /^Project Site,/ }),
  ).toHaveAccessibleName("Project Site, 3 agents, 2 running");
  await expect(page.getByRole("button", { name: /^All 3$/ })).toBeVisible();
  await expect(page.getByRole("button", { name: /^Running 2$/ })).toBeVisible();
});

test("0044/FR-005: the open group lists its agents by name without regard to case, with 'archived', the last place, and the date as text", async ({
  page,
}) => {
  await openOrganization(page);

  await group(page).focus();
  await page.keyboard.press("Enter");

  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
  const names = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => item.getAttribute("aria-label") ?? ""),
    );
  const archivedNames = names.slice(names.indexOf("Archived, 3 agents") + 1);
  expect(archivedNames.map((name) => name.split(",")[0])).toEqual([
    "ann",
    "Bo",
    "Zed",
  ]);
  expect(archivedNames[0]).toMatch(
    /^ann, archived, was in No team, project: Site, archived 12 Dec 2026, [^,]+, done$/,
  );
  expect(archivedNames[1]).toMatch(
    /^Bo, archived, was in Team Web, project: Site, archived 12 Dec 2026,/,
  );
  await expect(agentTreeRow(page, "Bo")).toHaveAttribute("aria-level", "2");
  await expect(agentTreeRow(page, "Bo")).toContainText("archived");
  await expectNoViolations(page);
});

test("0044/US2 scenario 2: a search that an archived name holds expands the group and shows that agent", async ({
  page,
}) => {
  await openOrganization(page);

  await searchField(page).fill("zED");

  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
  await expect(agentTreeRow(page, "Zed")).toBeVisible();
  await expect(agentTreeRow(page, "Bo")).toHaveCount(0);
  await expect(page.getByText("No agent matches")).toHaveCount(0);

  await searchField(page).fill("nobody");
  await expect(page.getByText("No agent matches")).toBeVisible();
});

test("0044/FR-005: the filters Running and Needs you hide the group", async ({
  page,
}) => {
  await openOrganization(page);

  await page.getByRole("button", { name: /^Running/ }).click();
  await expect(agentTreeRow(page, "Lea")).toBeVisible();
  await expect(group(page)).toHaveCount(0);

  await page.getByRole("button", { name: /^Needs you/ }).click();
  await expect(group(page)).toHaveCount(0);

  await page.getByRole("button", { name: /^All/ }).click();
  await expect(group(page)).toBeVisible();
});

test("0044/FR-005, 0040/FR-007: the menu of an archived agent offers Open, Restore, and Delete permanently, and the Archived group has none", async ({
  page,
}) => {
  await openOrganization(page);
  await group(page).focus();
  await page.keyboard.press("Enter");

  expect(await menuItems(page, agentTreeRow(page, "Zed"))).toEqual([
    "Open",
    "Restore",
    "Delete permanently",
  ]);

  await group(page).focus();
  await page.keyboard.press("Shift+F10");
  await expect(page.getByRole("menu")).toHaveCount(0);
});

test("0044/US3 scenarios 1 and 4: an active agent offers Archive and not Delete permanently, and a temp offers End temp and not Archive", async ({
  page,
}) => {
  await openOrganization(page);

  const lead = await menuItems(page, agentTreeRow(page, "Lea"));
  expect(lead).toContain("Archive");
  expect(lead).not.toContain("Delete permanently");
  expect(lead).not.toContain("Delete");

  const temp = await menuItems(page, agentTreeRow(page, "Tim"));
  expect(temp).toContain("End temp");
  expect(temp).not.toContain("Archive");
});

test("0044/FR-005: the group shows while only archived agents are in the office, and F2 on an archived row opens no rename field", async ({
  page,
}) => {
  await openWindow(page, {
    agents: [],
    archivedAgents: ARCHIVED,
    projects: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
  });
  await openView(page, "Organization");

  await expect(group(page)).toHaveAccessibleName("Archived, 3 agents");
  await expect(page.getByText("The office is empty")).toHaveCount(0);
  await group(page).focus();
  await page.keyboard.press("Enter");
  await agentTreeRow(page, "Zed").focus();
  await page.keyboard.press("F2");
  await expect(
    page.getByRole("textbox", { name: /^New name for/ }),
  ).toHaveCount(0);
});
