// SPDX-License-Identifier: AGPL-3.0-or-later

// 0097: another folder for a project, from its detail region and as a request
// of a CEO in Needs you.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { MockCoreOptions, OfficeSeed } from "./support/mock-core";
import { openFilesAction, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";
import { needsYouDetail } from "./support/needs-you";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const NEW_FOLDER = "/work/site-new";
const MISSING_TEXT = "This folder does not exist on this machine.";
const IN_SITE = { project_id: SITE.id, working_folder: null };

const OFFICE: OfficeSeed = {
  projects: [SITE],
  agents: [
    agent("agent-ada", "Ada"),
    agent("agent-bo", "Bo", "working", IN_SITE),
    agent("agent-cy", "Cy", "stopped", IN_SITE),
    agent("agent-ed", "Ed", "asleep", IN_SITE),
    agent("agent-own", "Own", "stopped", {
      project_id: SITE.id,
      working_folder: "/work/own",
    }),
  ],
};

const changeButton = (page: Page): Locator =>
  agentRegion(page).getByRole("button", { name: "Change folder" });
const dialog = (page: Page): Locator =>
  page.getByRole("dialog", { name: "Change folder of Site" });
const folderField = (page: Page): Locator =>
  dialog(page).getByLabel("Folder", { exact: true });
const saveButton = (page: Page): Locator =>
  dialog(page).getByRole("button", { name: "Save folder" });

async function openSite(
  page: Page,
  office: OfficeSeed = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await openWindow(page, { ...OFFICE, ...office }, options);
  await openView(page, "Organization");
  await organizationTree(page)
    .getByRole("treeitem", { name: /^Project Site/ })
    .click();
  await expect(agentRegion(page).getByText(SITE.folder)).toBeVisible();
}

function folderReads(page: Page): Promise<number> {
  return page.evaluate(
    () =>
      window.__mockCore.calls.filter(
        (call) => call.args.kind === "agent.files.list",
      ).length,
  );
}

function sentFolders(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    window.__mockCore.calls
      .filter((call) => call.args.kind === "project.set_folder")
      .map((call) => call.args.fields),
  );
}

test("the dialog names the agents and changes the folder with the keyboard alone", async ({
  page,
}) => {
  await openSite(page);
  await changeButton(page).focus();
  await page.keyboard.press("Enter");

  const agents = dialog(page).getByRole("list", {
    name: "Agents that start in this folder",
  });
  await expect(agents.getByRole("listitem")).toHaveText([
    /Bo\s*, working\s*keeps the old folder until its next start/,
    /Cy\s*, stopped/,
    /Ed\s*, asleep\s*the next wake, also by a directive, starts a new session/,
  ]);
  await expect(
    dialog(page).getByText("3 agents start in this folder:"),
  ).toBeVisible();
  await expect(
    dialog(page).getByText(
      "Agents with their own folder or worktree do not change. No file is moved.",
    ),
  ).toBeVisible();
  await expectNoViolations(page);

  await expect(folderField(page)).toHaveValue(SITE.folder);
  await folderField(page).focus();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(NEW_FOLDER);
  await page.keyboard.press("Enter");

  await expect(dialog(page)).toBeHidden();
  await expect(agentRegion(page).getByText(NEW_FOLDER)).toBeVisible();
  await expect(page.locator("[data-place-result]")).toHaveText(
    "Folder of Site changed.",
  );
  await expect(changeButton(page)).toBeFocused();
  expect(await sentFolders(page)).toEqual([
    {
      project_id: SITE.id,
      folder: NEW_FOLDER,
      expected_folder: SITE.folder,
    },
  ]);
});

test("a picked folder is saved, and the folder of now closes with no message", async ({
  page,
}) => {
  await openSite(page, {}, { folderPicks: [NEW_FOLDER] });

  await changeButton(page).click();
  await saveButton(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(page.locator("[data-place-result]")).toHaveCount(0);

  await changeButton(page).click();
  await dialog(page)
    .getByRole("button", { name: "Choose folder for Folder" })
    .click();
  await expect(folderField(page)).toHaveValue(NEW_FOLDER);
  await saveButton(page).click();
  await expect(agentRegion(page).getByText(NEW_FOLDER)).toBeVisible();
});

test("a refused folder keeps the dialog open with the reason at the field", async ({
  page,
}) => {
  await openSite(page, { missingFolders: ["/work/gone"] });
  await changeButton(page).click();

  for (const [folder, reason] of [
    ["site", "the folder must be an absolute path"],
    ["/work/gone", "this folder does not exist on this machine"],
  ]) {
    await folderField(page).fill(folder);
    await saveButton(page).click();
    await expect(dialog(page).getByRole("alert")).toContainText(reason);
    await expect(folderField(page)).toHaveAccessibleDescription(
      new RegExp(reason),
    );
  }
  await expectNoViolations(page);
  await dialog(page).getByRole("button", { name: "Cancel" }).click();
  await expect(agentRegion(page).getByText(SITE.folder)).toBeVisible();
});

test("a folder that another window changed is refused once and named", async ({
  page,
}) => {
  await openSite(page);
  await changeButton(page).click();
  await page.evaluate(
    (id) => window.__mockCore.board.moveProjectElsewhere(id, "/work/elsewhere"),
    SITE.id,
  );

  await folderField(page).fill(NEW_FOLDER);
  await saveButton(page).click();
  await expect(dialog(page).getByRole("alert")).toContainText(
    "the folder of the project is now /work/elsewhere",
  );

  await saveButton(page).click();
  await expect(dialog(page)).toBeHidden();
  await expect(agentRegion(page).getByText(NEW_FOLDER)).toBeVisible();
});

test("a project that another window deletes closes the dialog and says so", async ({
  page,
}) => {
  await openSite(page, { agents: [agent("agent-ada", "Ada")] });
  await changeButton(page).click();
  await expect(
    dialog(page).getByText("No agent starts in this folder."),
  ).toBeVisible();

  await page.evaluate(
    (id) => window.__mockCore.board.deleteProjectElsewhere(id),
    SITE.id,
  );

  await expect(dialog(page)).toBeHidden();
  await expect(
    page.getByText("Project Site was deleted in another window."),
  ).toBeAttached();
});

test("a missing folder is told beside it until the project gets another one", async ({
  page,
}) => {
  await openSite(page, { missingFolders: [SITE.folder] });

  await expect(agentRegion(page).getByText(MISSING_TEXT)).toBeVisible();
  await expect(changeButton(page)).toHaveAccessibleDescription(MISSING_TEXT);
  await expectNoViolations(page);

  await changeButton(page).click();
  await folderField(page).fill(NEW_FOLDER);
  await saveButton(page).click();
  await expect(agentRegion(page).getByText(NEW_FOLDER)).toBeVisible();
  await expect(agentRegion(page).getByText(MISSING_TEXT)).toHaveCount(0);
});

// A stop shows the new folder, and a restart of a running agent goes from
// "working" to "starting" with no stop between them.
for (const nextStatus of ["stopped", "starting"]) {
  test(`the file view follows a working agent that is ${nextStatus} into the new folder`, async ({
    page,
  }) => {
    await openSite(page);
    await organizationTree(page).getByRole("treeitem", { name: /^Bo/ }).click();
    await openFilesAction(page);
    const files = page.getByRole("region", { name: "Files" });
    await expect(files.getByText("/work/ada")).toBeVisible();
    const readsBefore = await folderReads(page);
    await page.evaluate(
      ([id, folder]) =>
        window.__mockCore.board.moveProjectElsewhere(id, folder),
      [SITE.id, NEW_FOLDER],
    );
    await expect.poll(() => folderReads(page)).toBeGreaterThan(readsBefore);
    await expect(files.getByText("/work/ada")).toBeVisible();

    await page.evaluate(
      ([folder, status]) => {
        window.__mockCore.setFilesRoot(folder);
        window.__mockCore.setAgentStatus("agent-bo", status);
      },
      [NEW_FOLDER, nextStatus],
    );

    await expect(files.getByText(NEW_FOLDER)).toBeVisible();
  });
}

test("the request of a CEO shows both folders and the agents in Needs you", async ({
  page,
}) => {
  await openWindow(page, {
    ...OFFICE,
    confirmations: [
      {
        kind: "confirmation",
        item_id: "confirmation-folder",
        asker_id: "agent-ada",
        asker_name: "Ada",
        action: "change_project_folder",
        state: "open",
        created_at: Date.now() - 60_000,
        target_kind: "project",
        target_id: SITE.id,
        target_name: SITE.name,
        current_folder: SITE.folder,
        new_folder: NEW_FOLDER,
        expected_agent_ids: ["agent-bo", "agent-cy"],
      },
    ],
  });
  await openView(page, /^Needs you/);

  const section = needsYouDetail(page);
  await expect(
    section.getByText("asks to change the folder of project Site"),
  ).toBeVisible();
  await expect(
    section.getByText("Affects agents: Bo (working), Cy (stopped)"),
  ).toBeVisible();
  await expect(section.getByText(SITE.folder, { exact: true })).toBeVisible();
  await expect(section.getByText(NEW_FOLDER, { exact: true })).toBeVisible();
  await expect(section.getByRole("button", { name: /Accept/ })).toBeVisible();
  await expectNoViolations(page);
});
