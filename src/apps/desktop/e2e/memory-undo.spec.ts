// SPDX-License-Identifier: AGPL-3.0-or-later

// Undo an agent, and the export of a memory (0101 US4, FR-004, FR-005).

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { UndoPreview } from "../src/modules/memory/models/memory-undo";
import { chooseOption } from "./support/choice-field";
import type { MockCoreOptions } from "./support/mock-core";
import { installMockMemory } from "./support/mock-memory";
import { openView } from "./support/navigation";
import {
  agentRegion,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const SCOPE = { kind: "project", id: SITE.id } as const;
const FOLDER = "/home/person/notes/project-site-2026-12-27";
const NARROW_VIEWPORT = { width: 360, height: 800 };

const UNDO: UndoPreview = {
  writers: [
    { agent_id: "agent-bo", name: "Bo", kind: "agent" },
    { agent_id: "temp-gone", name: "Old temp", kind: "temp" },
  ],
  plan_id: "plan-1",
  archived: [
    { entry_id: "entry-one", title: "Run the browser tests alone" },
    { entry_id: "entry-two", title: "Use the short name" },
  ],
  reverted: [{ entry_id: "entry-port", title: "Port of the test server" }],
  rejected: [],
  kept: [
    {
      entry_id: "entry-utc",
      title: "Dates are stored in UTC",
      reason: "changed_later",
      changed_by: { kind: "agent", id: "lead", name: "Cy" },
    },
  ],
};
const ITEMS = [
  { item_id: "entry-one", title: "Run the browser tests alone" },
  { item_id: "entry-two", title: "Use the short name" },
  { item_id: "entry-port", title: "Port of the test server" },
  { item_id: "entry-utc", title: "Dates are stored in UTC" },
];

async function openMemory(
  page: Page,
  undo: UndoPreview = UNDO,
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await installMockMemory(page, {
    memories: [{ scope: SCOPE, items: ITEMS }],
    undo,
  });
  await openWindow(
    page,
    {
      projects: [SITE],
      hierarchy: { ceo: null, teams: [], unassigned: [] },
    },
    options,
  );
  await openView(page, "Organization");
  await organizationTree(page)
    .getByRole("treeitem", { name: /^Project Site,/ })
    .click();
  await page.locator("#place-tab-memory").click();
}

const more = (page: Page): Locator =>
  agentRegion(page).getByRole("button", { name: "More", exact: true });
const dialog = (page: Page): Locator =>
  page.getByRole("dialog", { name: "Undo an agent" });
const undoButton = (page: Page): Locator =>
  dialog(page).getByRole("button", { name: /^Undo/ });

async function pickFromMore(page: Page, name: string): Promise<void> {
  await more(page).click();
  await page.getByRole("menuitem", { name }).click();
}

const itemStates = async (page: Page) =>
  Object.fromEntries(
    await page.evaluate(
      (scope) =>
        (window.__mockMemory?.items(scope) ?? []).map(
          (item) => [item.item_id, item.state] as const,
        ),
      SCOPE,
    ),
  );

test("the list says what the undo does before anything changes, and the undo does that (0101/US4 scenario 1)", async ({
  page,
}) => {
  await openMemory(page);
  await pickFromMore(page, "Undo an agent");
  await expect(undoButton(page)).toBeDisabled();
  await chooseOption(dialog(page).getByLabel("Agent"), {
    label: "Bo (agent)",
  });

  for (const text of [
    "2 entries are archived",
    "Use the short name",
    "1 entry gets its earlier text",
    "1 entry stays: Cy (agent) changed it later",
    "Dates are stored in UTC",
  ]) {
    await expect(dialog(page)).toContainText(text);
  }
  await expect(undoButton(page)).toHaveText("Undo 3 changes");
  expect((await itemStates(page))["entry-one"]).toBe("active");
  await expectNoViolations(page);

  await undoButton(page).click();
  await expect(agentRegion(page)).toContainText("3 changes of Bo were undone.");
  await expect(more(page)).toBeFocused();
  expect(await itemStates(page)).toMatchObject({
    "entry-one": "archived",
    "entry-two": "archived",
    "entry-utc": "active",
  });
});

test("an entry of the list that changed meanwhile shows the new list and undoes nothing", async ({
  page,
}) => {
  await openMemory(page);
  await pickFromMore(page, "Undo an agent");
  await chooseOption(dialog(page).getByLabel("Agent"), {
    label: "Bo (agent)",
  });
  await expect(undoButton(page)).toHaveText("Undo 3 changes");
  const next = { ...UNDO, plan_id: "plan-2", archived: [UNDO.archived[0]] };
  await page.evaluate((undo) => window.__mockMemory?.setUndo(undo), next);

  await undoButton(page).click();

  await expect(dialog(page)).toContainText("so nothing was undone");
  await expect(undoButton(page)).toHaveText("Undo 2 changes");
  expect((await itemStates(page))["entry-one"]).toBe("active");
  await undoButton(page).click();
  await expect(agentRegion(page)).toContainText("2 changes of Bo were undone.");
});

test("with nothing to undo, a time that is none, or no writer the undo is unavailable", async ({
  page,
  context,
}) => {
  const nothing = {
    ...UNDO,
    plan_id: null,
    archived: [],
    reverted: [],
    kept: [],
  };
  await openMemory(page, nothing);
  await pickFromMore(page, "Undo an agent");
  await chooseOption(dialog(page).getByLabel("Agent"), {
    label: "Old temp (temp)",
  });
  await expect(dialog(page)).toContainText("There is nothing to undo");
  await expect(undoButton(page)).toBeDisabled();
  await dialog(page).getByLabel("Since, time").fill("25:00");
  await expect(dialog(page)).toContainText("Type a real date and time.");

  const other = await context.newPage();
  await openMemory(other, { ...nothing, writers: [] });
  await pickFromMore(other, "Undo an agent");
  await expect(dialog(other)).toContainText("No agent wrote in this memory.");
  await expect(undoButton(other)).toBeDisabled();
});

test("the undo works with the keyboard alone, and in a narrow window", async ({
  page,
}) => {
  await page.setViewportSize(NARROW_VIEWPORT);
  await openMemory(page);
  await page.getByRole("button", { name: "More", exact: true }).focus();
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("menuitem", { name: "Undo an agent" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");

  await dialog(page).getByLabel("Agent").focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("listbox")).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(undoButton(page)).toHaveText("Undo 3 changes");
  await expectNoViolations(page);
  const isWider = await page.evaluate(
    () => document.documentElement.scrollWidth > window.innerWidth,
  );
  expect(isWider).toBe(false);

  await page.keyboard.press("Escape");
  await expect(dialog(page)).toHaveCount(0);
  expect((await itemStates(page))["entry-one"]).toBe("active");
});

test("the export says how many files it wrote, where, and what is not in them (0101/FR-005)", async ({
  page,
}) => {
  await openMemory(page, UNDO, {
    memoryExport: { folder: FOLDER, file_count: 4 },
  });
  await pickFromMore(page, "Export to a folder");

  await expect(agentRegion(page)).toContainText(
    `4 files written to ${FOLDER}. Proposals, archived entries, and earlier versions are not in them.`,
  );
  const calls = await page.evaluate(() => window.__mockCore.calls);
  expect(
    calls.find((call) => call.command === "export_memory_folder")?.args,
  ).toEqual({ scope: SCOPE });
});

test("an export that fails says why, and a closed folder dialog says nothing", async ({
  page,
  context,
}) => {
  await openMemory(page, UNDO, {
    memoryExport: {
      failure: {
        code: "memory_export_failed",
        message: "the files were not written, and none is left: disk full",
      },
    },
  });
  await pickFromMore(page, "Export to a folder");
  await expect(agentRegion(page).getByRole("alert")).toContainText("disk full");

  const other = await context.newPage();
  await openMemory(other);
  await pickFromMore(other, "Export to a folder");
  await expect(agentRegion(other)).not.toContainText("written to");
  await expect(agentRegion(other).getByRole("alert")).toHaveCount(0);
});
