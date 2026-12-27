// SPDX-License-Identifier: AGPL-3.0-or-later

// The number of memory entries in the question before a delete (0100 US4,
// FR-007, 0040/FR-007, 0044/FR-007, 0074/FR-005).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import type { OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const EMPTY = { id: "project-empty", name: "Empty", folder: "/work/empty" };
const WEB_ID = "team-web";
const LEAD_ID = "agent-lead";
const OLD_ID = "agent-old";
const COUNTS = { [WEB_ID]: 12, [EMPTY.id]: 1, [OLD_ID]: 3 };

const TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: WEB_ID,
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: LEAD_ID, role: "lead" },
      members: [],
    },
  ],
  unassigned: [],
};

async function openOrganization(
  page: Page,
  office: Partial<OfficeSeed> = {},
): Promise<void> {
  await openWindow(page, {
    agents: [agent(LEAD_ID, "Bo", "stopped", { project_id: SITE.id })],
    projects: [SITE, EMPTY],
    hierarchy: TREE,
    memoryEntryCounts: COUNTS,
    ...office,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

const row = (page: Page, name: RegExp): Locator =>
  organizationTree(page).getByRole("treeitem", { name });
const question = (page: Page, name: string): Locator =>
  page.getByRole("dialog", { name });
const openQuestions = (page: Page) =>
  page.evaluate(() => window.__mockCore.openDeleteQuestions());

async function askDelete(page: Page, name: RegExp): Promise<void> {
  await row(page, name).focus();
  await page.keyboard.press("Delete");
}

test("the question of a team names its 12 entries, and Cancel frees the memory (0100/US4 scenario 2)", async ({
  page,
}) => {
  await openOrganization(page);
  await askDelete(page, /^Team Web,/);
  const box = question(page, "Delete team Web?");
  await expect(box.getByRole("status")).toHaveText(
    "12 memory entries are deleted with it",
  );
  expect(await openQuestions(page)).toEqual([WEB_ID]);
  await expectNoViolations(page);

  await box.getByRole("button", { name: "Cancel" }).click();
  expect(await openQuestions(page)).toEqual([]);

  await askDelete(page, /^Team Web,/);
  await box.getByRole("button", { name: "Delete team" }).click();
  await expect(row(page, /^Team Web,/)).toHaveCount(0);
  await expect.poll(() => openQuestions(page)).toEqual([]);
});

test("a number that changed after the question asks again with the new one", async ({
  page,
}) => {
  await openOrganization(page);
  for (const { name, title, id, action } of [
    {
      name: /^Team Web,/,
      title: "Delete team Web?",
      id: WEB_ID,
      action: "Delete team",
    },
    {
      name: /^Project Empty,/,
      title: "Delete project Empty?",
      id: EMPTY.id,
      action: "Delete project",
    },
  ]) {
    await askDelete(page, name);
    const box = question(page, title);
    await expect(box.getByRole("button", { name: action })).toBeEnabled();
    await page.evaluate(
      (memoryId) => window.__mockCore.setMemoryEntryCount(memoryId, 20),
      id,
    );

    await box.getByRole("button", { name: action }).click();

    await expect(box.getByRole("status")).toHaveText(
      "The number of memory entries changed. 20 memory entries are deleted with it",
    );
    await expect(row(page, name)).toHaveCount(1);
    await box.getByRole("button", { name: action }).click();
    await expect(row(page, name)).toHaveCount(0);
  }
  await expect.poll(() => openQuestions(page)).toEqual([]);
});

test("the delete waits for the number, and a failed count offers none", async ({
  page,
  context,
}) => {
  await openOrganization(page, { memoryCountDelayMs: 1500 });
  await askDelete(page, /^Team Web,/);
  const box = question(page, "Delete team Web?");
  await expect(box.getByRole("status")).toHaveText(
    "Counting the memory entries",
  );
  await expect(box.getByRole("button", { name: "Delete team" })).toBeDisabled();
  await expect(box.getByRole("button", { name: "Delete team" })).toBeEnabled();

  const failing = await context.newPage();
  await openOrganization(failing, { memoryCountFailure: "the disk is full" });
  await askDelete(failing, /^Project Empty,/);
  const failed = question(failing, "Delete project Empty?");
  await expect(failed).toContainText("could not be counted");
  await expect(failed).toContainText("the disk is full");
  await expect(
    failed.getByRole("button", { name: "Delete project" }),
  ).toHaveCount(0);
  await expect(failed.getByRole("button", { name: "Cancel" })).toBeVisible();
});

const ARCHIVED = {
  archivedAgents: [
    {
      ...agent(OLD_ID, "Lia", "stopped", { project_id: SITE.id }),
      archive: {
        at: 1,
        by: "user" as const,
        set_id: "set-1",
        last_place: {
          role: "lead" as const,
          parent_id: null,
          parent_name: null,
          team_id: "team-ops",
          team_name: "Ops",
          project_id: SITE.id,
        },
      },
    },
  ],
};

async function askPermanentDelete(page: Page): Promise<Locator> {
  await row(page, /^Archived,/).focus();
  await page.keyboard.press("ArrowRight");
  await askDelete(page, /^Lia,/);
  return question(page, "Delete Lia permanently?");
}

test("a permanent delete names the entries of the team, and asks again after a change (0044/FR-007)", async ({
  page,
}) => {
  await openOrganization(page, ARCHIVED);
  const box = await askPermanentDelete(page);
  await expect(box).toContainText("3 memory entries are deleted with it");
  await page.evaluate(
    (id) => window.__mockCore.setMemoryEntryCount(id, 4),
    OLD_ID,
  );

  await box.getByRole("button", { name: "Delete permanently" }).click();
  await expect(box).toContainText(
    "The number of memory entries changed. 4 memory entries are deleted with it",
  );
  expect(await openQuestions(page)).toEqual([OLD_ID]);
  await box.getByRole("button", { name: "Delete permanently" }).click();

  await expect(row(page, /^Lia,/)).toHaveCount(0);
  await expect.poll(() => openQuestions(page)).toEqual([]);
});

test("a permanent delete whose entries cannot be counted offers no delete", async ({
  page,
}) => {
  await openOrganization(page, {
    ...ARCHIVED,
    memoryCountFailure: "the disk is full",
  });
  const box = await askPermanentDelete(page);
  await expect(box).toContainText("the disk is full");
  await expect(
    box.getByRole("button", { name: "Delete permanently" }),
  ).toHaveCount(0);
});
