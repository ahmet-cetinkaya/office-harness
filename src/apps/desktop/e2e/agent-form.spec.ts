// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Project } from "../src/modules/agent/models/agent";
import { chooseOption } from "./support/choice-field";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";

const SERIOUS_IMPACTS = ["serious", "critical"];
const REPOSITORY = "/work/repo";
const PI_CREATES = 10;
const SITE: Project = { id: "project-site", name: "Site", folder: REPOSITORY };
const DOCS: Project = {
  id: "project-docs",
  name: "Docs",
  folder: "/work/docs",
};
const PRESET_LABELS = [
  "Claude Code",
  "Codex",
  "Antigravity CLI",
  "OpenCode",
  "Pi",
  "Custom",
];

async function openForm(page: Page, office: OfficeSeed = {}): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      projects: [SITE, DOCS],
      repositories: {
        [REPOSITORY]: {
          base: "main",
          branches: ["main"],
          branchName: "office-harness/ada",
        },
      },
      ...office,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await page.getByRole("button", { name: "New agent", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "New agent" });
  await dialog.getByLabel("Name", { exact: true }).fill("Ada");
  return dialog;
}

async function createdAgent(page: Page): Promise<Record<string, unknown>> {
  await page.getByRole("button", { name: "Create agent" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const calls = await page.evaluate(() => window.__mockCore.calls);
  const created = calls.find(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.create",
  );
  return created?.args.fields as Record<string, unknown>;
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

/** The option names of the open project list, in order. */
async function projectOptions(dialog: Locator): Promise<string[]> {
  const options = dialog
    .getByRole("listbox", { name: "Projects" })
    .getByRole("option");
  return (await options.allInnerTexts()).map((text) => text.trim());
}

function projectField(dialog: Locator): Locator {
  return dialog.getByRole("combobox", { name: "Project", exact: true });
}

test.describe("command presets", () => {
  test("a new agent starts with Claude Code, and the program stays as the person adds arguments", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    const preset = dialog.getByLabel("Command preset");
    await expect(preset).toHaveAttribute("data-value", "claude");
    await preset.click();
    await expect(page.getByRole("listbox").getByRole("option")).toHaveText(
      PRESET_LABELS,
    );
    await page.keyboard.press("Escape");

    const command = dialog.getByLabel("Command", { exact: true });
    await expect(command).toHaveValue("");
    await expect(dialog.getByText("claude", { exact: true })).toBeVisible();
    await command.fill("--resume");

    expect(await createdAgent(page)).toMatchObject({
      command: "claude --resume",
    });
  });

  test("the program part cannot be deleted from the keyboard", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    const command = dialog.getByLabel("Command", { exact: true });
    await command.fill("-p");
    await command.press("End");
    for (let press = 0; press < 12; press += 1) {
      await command.press("Backspace");
    }
    await command.press("Home");
    await command.press("Delete");

    await expect(command).toHaveValue("");
    await expect(dialog.getByText("claude", { exact: true })).toBeVisible();
    expect(await createdAgent(page)).toMatchObject({ command: "claude" });
  });

  test("another preset keeps the arguments but the model, and swaps the program (0047/US1/S3)", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await dialog.getByLabel("Command", { exact: true }).fill("--x --model m1");
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Codex",
    });

    await expect(dialog.getByLabel("Command", { exact: true })).toHaveValue(
      "--x",
    );
    expect(await createdAgent(page)).toMatchObject({ command: "codex --x" });
  });

  test("Antigravity CLI starts agy (0066/SC-001)", async ({ page }) => {
    const dialog = await openForm(page);
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Antigravity CLI",
    });

    expect(await createdAgent(page)).toMatchObject({ command: "agy" });
  });

  for (let attempt = 1; attempt <= PI_CREATES; attempt += 1) {
    test(`0053/SC-008: the Pi preset with --x sends pi --x (${attempt} of ${PI_CREATES})`, async ({
      page,
    }) => {
      const dialog = await openForm(page);
      await chooseOption(dialog.getByLabel("Command preset"), { label: "Pi" });
      await dialog.getByLabel("Command", { exact: true }).fill("--x");
      expect(await createdAgent(page)).toMatchObject({ command: "pi --x" });
    });

    test(`0053/SC-008: the Pi preset with empty arguments sends pi (${attempt} of ${PI_CREATES})`, async ({
      page,
    }) => {
      const dialog = await openForm(page);
      await chooseOption(dialog.getByLabel("Command preset"), { label: "Pi" });
      await expect(dialog.getByLabel("Command", { exact: true })).toHaveValue(
        "",
      );
      expect(await createdAgent(page)).toMatchObject({ command: "pi" });
    });
  }

  test("a pasted full command does not repeat the program", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await dialog.getByLabel("Command", { exact: true }).fill("claude --resume");

    expect(await createdAgent(page)).toMatchObject({
      command: "claude --resume",
    });
  });

  test("Custom lets the person edit the whole command, program included", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await dialog.getByLabel("Command", { exact: true }).fill("--resume");
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Custom",
    });

    const command = dialog.getByLabel("Command", { exact: true });
    await expect(command).toHaveValue("claude --resume");
    await command.fill("my-cli --verbose");

    expect(await createdAgent(page)).toMatchObject({
      command: "my-cli --verbose",
    });
  });
  test("a plain shell shows what it does with the text of the office (0108/SC-002)", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Custom",
    });
    const command = dialog.getByLabel("Command", { exact: true });

    await command.fill("bash");
    await expect(command).toHaveAccessibleDescription(
      /It runs each message from the office as a command, even a plain sentence\./,
    );
    await command.fill("my-cli");
    await expect(command).not.toHaveAccessibleDescription(/shell/);
    await command.fill("bash");

    expect(await createdAgent(page)).toMatchObject({ command: "bash" });
  });

  test("a preset after Custom drops the custom program and keeps the arguments", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Custom",
    });
    await dialog
      .getByLabel("Command", { exact: true })
      .fill("my-cli --model m1");
    await chooseOption(dialog.getByLabel("Command preset"), {
      label: "Codex",
    });

    await expect(dialog.getByLabel("Command", { exact: true })).toHaveValue(
      "--model m1",
    );
    expect(await createdAgent(page)).toMatchObject({
      command: "codex --model m1",
    });
  });
});

test.describe("project combobox", () => {
  test("the person searches the projects and chooses one", async ({ page }) => {
    const dialog = await openForm(page);
    const field = projectField(dialog);
    await expect(field).toHaveText("No project");

    await field.click();
    await expect
      .poll(() => projectOptions(dialog))
      .toEqual(["No project", "Site", "Docs", "Add project…"]);
    await expectNoSeriousViolations(page);
    await dialog.getByRole("combobox", { name: "Search projects" }).fill("doc");
    await expect
      .poll(() => projectOptions(dialog))
      .toEqual(["Docs", "Add project…"]);
    await dialog.getByRole("combobox", { name: "Search projects" }).fill("zzz");
    await expect(dialog.getByText("No project matches.")).toBeVisible();
    await dialog.getByRole("combobox", { name: "Search projects" }).fill("DOC");
    await dialog.getByRole("option", { name: "Docs" }).click();

    await expect(field).toHaveText("Docs");
    await expect(field).toBeFocused();
    expect(await createdAgent(page)).toMatchObject({
      project_id: DOCS.id,
    });
  });

  test("the keyboard alone opens the list, searches, and chooses", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await projectField(dialog).focus();
    await page.keyboard.press("Enter");
    await expect(
      dialog.getByRole("combobox", { name: "Search projects" }),
    ).toBeFocused();
    await page.keyboard.type("site");
    await page.keyboard.press("Enter");

    await expect(projectField(dialog)).toHaveText("Site");
    await expect(projectField(dialog)).toBeFocused();
  });

  test("Escape closes the list and keeps the form open", async ({ page }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await expect(
      dialog.getByRole("combobox", { name: "Search projects" }),
    ).toBeVisible();
    await page.keyboard.press("Escape");

    await expect(
      dialog.getByRole("combobox", { name: "Search projects" }),
    ).toHaveCount(0);
    await expect(dialog).toBeVisible();
    await expect(dialog.getByLabel("Name", { exact: true })).toHaveValue("Ada");
  });

  test("No project takes the project choice back", async ({ page }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Site" }).click();
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "No project" }).click();

    await expect(projectField(dialog)).toHaveText("No project");
    expect(await createdAgent(page)).not.toHaveProperty("project_id");
  });

  test("a project named like the Add project action is a plain project option", async ({
    page,
  }) => {
    const namedLikeAction: Project = {
      id: "project-add",
      name: "Add project",
      folder: "/work/add",
    };
    const dialog = await openForm(page, { projects: [SITE, namedLikeAction] });
    await projectField(dialog).click();
    await expect
      .poll(() => projectOptions(dialog))
      .toEqual(["No project", "Site", "Add project", "Add project…"]);
    await dialog
      .getByRole("option", { name: "Add project", exact: true })
      .click();

    await expect(projectField(dialog)).toHaveText("Add project");
    await expect(page.getByRole("dialog", { name: "New project" })).toHaveCount(
      0,
    );
    expect(await createdAgent(page)).toMatchObject({
      project_id: namedLikeAction.id,
    });
  });

  test("Add project creates a project and chooses it, and the form keeps its fields", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Add project…" }).click();

    const projectForm = page.getByRole("dialog", { name: "New project" });
    await projectForm.getByLabel("Name", { exact: true }).fill("Blog");
    await projectForm.getByLabel("Folder", { exact: true }).fill("/work/blog");
    await projectForm.getByRole("button", { name: "Create project" }).click();

    await expect(projectForm).toHaveCount(0);
    await expect(projectField(dialog)).toHaveText("Blog");
    await expect(projectField(dialog)).toBeFocused();
    await expect(dialog.getByLabel("Name", { exact: true })).toHaveValue("Ada");
    const created = await createdAgent(page);
    expect(created.project_id).toMatch(/^project-/);
    expect(created.project_id).not.toBe(SITE.id);
  });

  test("a refused project says why, and Cancel goes back with no project", async ({
    page,
  }) => {
    const dialog = await openForm(page, {
      refusals: {
        "project.create": {
          code: "invalid",
          message: "folder must be an absolute path",
        },
      },
    });
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Add project…" }).click();
    const projectForm = page.getByRole("dialog", { name: "New project" });
    await projectForm.getByLabel("Name", { exact: true }).fill("Blog");
    await projectForm.getByRole("button", { name: "Create project" }).click();

    await expect(projectForm.getByRole("alert")).toContainText(
      "folder must be an absolute path",
    );
    await projectForm.getByRole("button", { name: "Cancel" }).click();
    await expect(projectForm).toHaveCount(0);
    await expect(projectField(dialog)).toHaveText("No project");
    await expect(projectField(dialog)).toBeFocused();
  });
});

test.describe("git isolation", () => {
  test("choosing a git project shows Git worktree isolation with its hint, base, and branch", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Site" }).click();

    const isolation = dialog.getByRole("checkbox", {
      name: "Git worktree isolation",
    });
    await expect(isolation).toBeVisible({ timeout: 1000 });
    await expect(isolation).not.toBeChecked();
    await expect(isolation).toHaveAccessibleDescription(
      "Works on its own worktree of the project.",
    );
    await expect(dialog.getByLabel("Base")).toHaveAttribute(
      "data-value",
      "main",
    );
    await expect(dialog.getByText("office-harness/ada")).toBeVisible();
    await expectNoSeriousViolations(page);

    await isolation.check();
    expect(await createdAgent(page)).toMatchObject({
      project_id: SITE.id,
      own_worktree: true,
      base: "main",
      branch_name: "office-harness/ada",
    });
  });

  test("Git worktree isolation comes right after the project field", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Site" }).click();
    await expect(
      dialog.getByRole("checkbox", { name: "Git worktree isolation" }),
    ).toBeVisible();

    await page.keyboard.press("Tab");
    await expect(
      dialog.getByRole("checkbox", { name: "Git worktree isolation" }),
    ).toBeFocused();
  });

  test("a project outside a git repository says why Git worktree isolation is missing", async ({
    page,
  }) => {
    const dialog = await openForm(page);
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Docs" }).click();

    await expect(
      dialog.getByText(
        "Git worktree isolation needs a git repository: the working folder, or the project folder when the working folder is empty.",
      ),
    ).toBeVisible();
    await expect(
      dialog.getByRole("checkbox", { name: "Git worktree isolation" }),
    ).toHaveCount(0);
  });

  test("a project added from the form shows Git worktree isolation when its folder is a repository", async ({
    page,
  }) => {
    const dialog = await openForm(page, { projects: [] });
    await projectField(dialog).click();
    await dialog.getByRole("option", { name: "Add project…" }).click();
    const projectForm = page.getByRole("dialog", { name: "New project" });
    await projectForm.getByLabel("Name", { exact: true }).fill("Repo");
    await projectForm.getByLabel("Folder", { exact: true }).fill(REPOSITORY);
    await projectForm.getByRole("button", { name: "Create project" }).click();

    await expect(
      dialog.getByRole("checkbox", { name: "Git worktree isolation" }),
    ).toBeVisible();
  });
});
