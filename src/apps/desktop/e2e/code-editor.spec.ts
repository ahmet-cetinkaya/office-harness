// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import {
  installMockCore,
  MISSING_EDITOR,
  type OfficeSeed,
} from "./support/mock-core";
import { navigationRow, openFilesAction, openView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const KEY = "code_editor";
const PROJECT_FOLDER = "/work/site";
const AGENT_ROOT = "/work/ada";
const NOT_SET_HINT = "Choose a code editor in Settings to open this folder.";

function agent(projectId: string | null): Agent {
  return {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: projectId === null ? AGENT_ROOT : null,
    project_id: projectId,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
  };
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

async function openSettings(page: Page, office: OfficeSeed = {}) {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office,
  });
  await page.goto("/");
  await navigationRow(page, "Settings").focus();
  await page.keyboard.press("Enter");
  return page.getByRole("region", { name: "Code editor" });
}

/** Opens the workspace tab of Ada, with or without a project. */
async function openFiles(
  page: Page,
  office: OfficeSeed,
  projectId: string | null,
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [agent(projectId)],
      projects:
        projectId === null
          ? []
          : [{ id: projectId, name: "Site", folder: PROJECT_FOLDER }],
      ...office,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openFilesAction(page);
  const files = page.getByRole("region", { name: "Files" });
  await expect(files).toBeVisible();
  return files;
}

async function editorCalls(page: Page): Promise<unknown[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => call.command === "open_in_editor")
    .map((call) => call.args);
}

async function storedEditor(page: Page): Promise<unknown[]> {
  const settings = await page.evaluate(() => window.__mockCore.settings);
  return settings
    .filter((setting) => setting.key === KEY)
    .map((setting) => setting.value);
}

test.describe("the Code editor setting (0043)", () => {
  test("saves a preset and another program", async ({ page }) => {
    const section = await openSettings(page);
    const editor = section.getByLabel("Code editor", { exact: true });
    await expect(editor).toHaveAttribute("data-value", "");

    await chooseOption(editor, "zed");
    await section.getByRole("button", { name: "Save" }).click();
    await expect(section.getByText("Code editor was saved.")).toBeVisible();

    await chooseOption(editor, "custom");
    await section.getByLabel("Program").fill("/opt/edit/bin/edit");
    await section.getByRole("button", { name: "Save" }).click();
    await expect(section.getByText("Code editor was saved.")).toBeVisible();
    expect(await storedEditor(page)).toEqual(["zed", "/opt/edit/bin/edit"]);
    await expectNoSeriousViolations(page);
  });

  test("shows a stored program that is not a preset as another program", async ({
    page,
  }) => {
    const section = await openSettings(page, {
      codeEditor: "/opt/edit/bin/edit",
    });
    await expect(
      section.getByLabel("Code editor", { exact: true }),
    ).toHaveAttribute("data-value", "custom");
    await expect(section.getByLabel("Program")).toHaveValue(
      "/opt/edit/bin/edit",
    );
  });
});

test.describe("Open with editor (0043)", () => {
  test("is off with a hint while no editor is set", async ({ page }) => {
    const files = await openFiles(page, {}, "project-site");
    const button = files.getByRole("button", { name: "Open with editor" });
    await expect(button).toBeDisabled();
    await expect(files.getByText(NOT_SET_HINT)).toBeVisible();
    await expect(button).toHaveAccessibleDescription(NOT_SET_HINT);
    expect(await editorCalls(page)).toEqual([]);
  });

  test("opens the project folder for an agent with its own folder", async ({
    page,
  }) => {
    const withOwnFolder = {
      ...agent("project-site"),
      working_folder: AGENT_ROOT,
    };
    const files = await openFiles(
      page,
      { codeEditor: "zed", agents: [withOwnFolder] },
      "project-site",
    );
    await files.getByRole("button", { name: "Open with editor" }).click();
    await expect(
      files.getByText("The folder opened in the code editor."),
    ).toBeVisible();
    expect(await editorCalls(page)).toEqual([{ folder: PROJECT_FOLDER }]);
    await expectNoSeriousViolations(page);
  });

  test("opens the shown folder for an agent that starts in the project folder", async ({
    page,
  }) => {
    // The session started before the project got its folder of now (0097).
    const files = await openFiles(page, { codeEditor: "zed" }, "project-site");
    await expect(files.getByText(AGENT_ROOT)).toBeVisible();
    await files.getByRole("button", { name: "Open with editor" }).click();
    expect(await editorCalls(page)).toEqual([{ folder: AGENT_ROOT }]);
  });

  test("opens the agent's folder when it has no project", async ({ page }) => {
    const files = await openFiles(page, { codeEditor: "zed" }, null);
    await expect(files.getByText(AGENT_ROOT)).toBeVisible();
    await files.getByRole("button", { name: "Open with editor" }).click();
    expect(await editorCalls(page)).toEqual([{ folder: AGENT_ROOT }]);
  });

  test("says why when the program is not found", async ({ page }) => {
    const files = await openFiles(
      page,
      { codeEditor: MISSING_EDITOR },
      "project-site",
    );
    await files.getByRole("button", { name: "Open with editor" }).click();
    await expect(files.getByRole("alert")).toContainText(
      "the code editor program was not found",
    );
  });
});
