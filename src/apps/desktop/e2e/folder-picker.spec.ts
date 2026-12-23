// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { FolderPick, OfficeSeed } from "./support/mock-core";
import { openView, shownView } from "./support/navigation";
import {
  agent,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

// Spaces and letters outside ASCII, so the field shows the path unchanged.
const PICKED = "/home/person/my projects/çalışma";
const TYPED = "/work/typed";
const DIALOG_FAILURE: FolderPick = {
  failure: { code: "folder_pick_failed", message: "no folder dialog" },
};
const FAILURE_LEAD = "The folder dialog failed.";

const OFFICE: OfficeSeed = {
  agents: [agent("agent-ana", "Ana", "idle"), agent("agent-bo", "Bo", "idle")],
  projects: [{ id: "project-site", name: "Site", folder: "/work/site" }],
  // A temp of a schedule starts under a team lead, so the office has one.
  hierarchy: {
    ceo: null,
    teams: [
      {
        id: "team-core",
        name: "Core",
        project_id: null,
        created_at: 1_700_000_000_000,
        lead: { id: "agent-ana", role: "lead" },
        members: [{ id: "agent-bo", role: "member" }],
      },
    ],
    unassigned: [],
  },
};

/** One form with a folder field: how to open it, fill the rest, and send it. */
interface FolderForm {
  name: string;
  label: string;
  open: (page: Page) => Promise<Locator>;
  fillRest: (form: Locator) => Promise<void>;
  submit: string;
  requestKind: string;
}

async function openDialogFrom(
  page: Page,
  view: string,
  button: string,
  dialog: string,
): Promise<Locator> {
  await openView(page, view);
  await shownView(page, view)
    .getByRole("button", { name: button, exact: true })
    .first()
    .click();
  const form = page.getByRole("dialog", { name: dialog });
  await expect(form).toBeVisible();
  return form;
}

async function fillNameAndCommand(form: Locator): Promise<void> {
  await form.getByLabel("Name", { exact: true }).fill("Cy");
  await form.getByLabel("Command", { exact: true }).fill("claude");
}

const FORMS: FolderForm[] = [
  {
    name: "new agent",
    label: "Working folder",
    open: (page) =>
      openDialogFrom(page, "Organization", "New agent", "New agent"),
    fillRest: fillNameAndCommand,
    submit: "Create agent",
    requestKind: "agent.create",
  },
  {
    name: "new project",
    label: "Folder",
    open: (page) =>
      openDialogFrom(page, "Organization", "New project", "New project"),
    fillRest: (form) => form.getByLabel("Name", { exact: true }).fill("Web"),
    submit: "Create project",
    requestKind: "project.create",
  },
  {
    name: "hierarchy agent",
    label: "Working folder",
    open: (page) =>
      openDialogFrom(page, "Organization", "Create CEO", "New agent"),
    fillRest: fillNameAndCommand,
    submit: "Create agent",
    requestKind: "agent.create",
  },
  {
    name: "schedule temp",
    label: "Working folder",
    open: async (page) => {
      const form = await openDialogFrom(
        page,
        "Schedules",
        "New schedule",
        "New schedule",
      );
      await chooseOption(
        form.getByLabel("Target kind", { exact: true }),
        "new_temp",
      );
      return form;
    },
    fillRest: async (form) => {
      await form.getByLabel("Name", { exact: true }).fill("sweeper");
      await form.getByLabel("Text sent to the target").fill("go");
      await form.getByLabel("CLI command").fill("claude");
    },
    submit: "Save schedule",
    requestKind: "schedule.save",
  },
  {
    name: "template agent",
    label: "Agent: working folder",
    open: (page) =>
      openDialogFrom(page, "Templates", "New template", "New template"),
    fillRest: async (form) => {
      await form.getByLabel("Template name").fill("Solo");
      await form.getByLabel("Agent: name pattern").fill("solo-{n}");
      await form.getByLabel("Agent: command", { exact: true }).fill("claude");
    },
    submit: "Save template",
    requestKind: "template.save",
  },
];

async function openForm(
  page: Page,
  form: FolderForm,
  folderPicks: FolderPick[],
): Promise<Locator> {
  await openWindow(page, OFFICE, { folderPicks });
  return form.open(page);
}

function pickButton(dialog: Locator, form: FolderForm): Locator {
  return dialog.getByRole("button", {
    name: `Choose folder for ${form.label}`,
    exact: true,
  });
}

function folderField(dialog: Locator, form: FolderForm): Locator {
  return dialog.getByLabel(form.label, { exact: true });
}

async function sentFields(page: Page, kind: string): Promise<unknown[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields);
}

async function pickCount(page: Page): Promise<number> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.filter((call) => call.command === "pick_folder").length;
}

for (const form of FORMS) {
  test.describe(`the ${form.name} form`, () => {
    test("a picked folder fills the field and the form sends it", async ({
      page,
    }) => {
      const dialog = await openForm(page, form, [PICKED]);
      await form.fillRest(dialog);

      await pickButton(dialog, form).click();

      await expect(folderField(dialog, form)).toHaveValue(PICKED);
      await dialog.getByRole("button", { name: form.submit }).click();
      await expect
        .poll(async () =>
          JSON.stringify(await sentFields(page, form.requestKind)),
        )
        .toContain(JSON.stringify(PICKED));
    });

    test("a dialog closed without a pick keeps the value and says nothing", async ({
      page,
    }) => {
      const dialog = await openForm(page, form, [null, null]);
      const field = folderField(dialog, form);

      await pickButton(dialog, form).click();
      await expect.poll(() => pickCount(page)).toBe(1);
      await expect(field).toHaveValue("");

      await field.fill(TYPED);
      await pickButton(dialog, form).click();
      await expect.poll(() => pickCount(page)).toBe(2);
      await expect(field).toHaveValue(TYPED);
      await expect(dialog.getByText(FAILURE_LEAD)).toHaveCount(0);
    });

    test("a dialog failure keeps the value, says why, and goes on the next edit", async ({
      page,
    }) => {
      const dialog = await openForm(page, form, [DIALOG_FAILURE]);
      const field = folderField(dialog, form);
      await field.fill(TYPED);

      await pickButton(dialog, form).click();

      const reason = dialog
        .getByRole("alert")
        .filter({ hasText: FAILURE_LEAD });
      await expect(reason).toContainText("Type the path instead.");
      await expect(field).toHaveValue(TYPED);
      await field.fill(`${TYPED}/more`);
      await expect(reason).toHaveCount(0);
    });

    test("the keyboard reaches the button after the field, opens the dialog, and keeps focus on it", async ({
      page,
    }) => {
      const dialog = await openForm(page, form, [null, PICKED]);
      const button = pickButton(dialog, form);

      await folderField(dialog, form).focus();
      await page.keyboard.press("Tab");
      await expect(button).toBeFocused();
      await page.keyboard.press("Enter");
      await expect.poll(() => pickCount(page)).toBe(1);
      await expect(button).toBeFocused();
      await page.keyboard.press("Space");
      await expect(folderField(dialog, form)).toHaveValue(PICKED);
      await expect(button).toBeFocused();
      await expect(button).toHaveCSS("outline-style", "solid");
      await expectNoViolations(page);
    });
  });
}

test("a failure clears when the next pick works", async ({ page }) => {
  const dialog = await openForm(page, FORMS[0], [DIALOG_FAILURE, PICKED]);
  const button = pickButton(dialog, FORMS[0]);

  await button.click();
  await expect(dialog.getByText(FAILURE_LEAD)).toBeVisible();
  await button.click();

  await expect(folderField(dialog, FORMS[0])).toHaveValue(PICKED);
  await expect(dialog.getByText(FAILURE_LEAD)).toHaveCount(0);
});
