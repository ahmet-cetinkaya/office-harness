// SPDX-License-Identifier: AGPL-3.0-or-later

// The app-styled choice fields (0046): names, keyboard, dialogs, and axe.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { installMockCore } from "./support/mock-core";
import { openView } from "./support/navigation";

const SERIOUS_IMPACTS = ["serious", "critical"];
const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };

async function openTasks(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { projects: [DOCS, SITE] },
  });
  await page.goto("/");
  await openView(page, "Tasks");
}

async function openNewCard(page: Page) {
  await openTasks(page);
  await page.getByRole("button", { name: "New card" }).click();
  return page.getByRole("dialog", { name: "New card" });
}

test("a labelled field is a combo box with its label, opens a named list box, and chooses by keyboard (0046/FR-002, FR-003, SC-003)", async ({
  page,
}) => {
  const dialog = await openNewCard(page);
  const column = dialog.getByRole("combobox", { name: "Column" });
  await expect(column).toHaveText("To do");
  await column.focus();

  await page.keyboard.press("Enter");
  const list = page.getByRole("listbox", { name: "Column" });
  await expect(list).toBeVisible();
  await expect(column).toHaveAttribute("aria-expanded", "true");
  await expect(list.getByRole("option", { name: "To do" })).toHaveAttribute(
    "aria-selected",
    "true",
  );

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(list).toHaveCount(0);
  await expect(column).toBeFocused();
  await expect(column).toHaveText("Doing");

  await page.keyboard.press("Space");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect(column).toHaveText("Done");

  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Home");
  await page.keyboard.press("Space");
  await expect(column).toHaveText("To do");

  await page.keyboard.press("ArrowDown");
  await page.keyboard.type("bl");
  await page.keyboard.press("Enter");
  await expect(column).toHaveText("Blocked");

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Tab");
  await expect(list).toHaveCount(0);
  await expect(column).toHaveText("Blocked");
});

test("Escape closes only the list in a dialog, and a second Escape closes the dialog (0046/FR-005, SC-002)", async ({
  page,
}) => {
  const dialog = await openNewCard(page);
  await dialog.getByLabel("Title").fill("Ship it");
  const column = dialog.getByRole("combobox", { name: "Column" });

  await column.click();
  const list = page.getByRole("listbox", { name: "Column" });
  await expect(list).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");

  await expect(list).toHaveCount(0);
  await expect(dialog).toBeVisible();
  await expect(column).toBeFocused();
  await expect(column).toHaveText("To do");
  await expect(dialog.getByLabel("Title")).toHaveValue("Ship it");

  // While a list is open, the page under it takes no pointer input, so the
  // click goes to the spot where the Title field is, as a person's click does.
  const titleBox = await dialog.getByLabel("Title").boundingBox();
  if (titleBox === null) throw new Error("the Title field has no box");
  await column.click();
  await expect(list).toBeVisible();
  await page.mouse.click(titleBox.x + 8, titleBox.y + titleBox.height / 2);
  await expect(list).toHaveCount(0);
  await expect(column).toHaveText("To do");
  await expect(dialog).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
});

test("the pointer chooses an option of a list that opens in front of its dialog (0046/FR-003, FR-005)", async ({
  page,
}) => {
  const dialog = await openNewCard(page);
  await dialog.getByRole("combobox", { name: "Project" }).click();
  await page.getByRole("option", { name: "Site" }).click();
  await expect(dialog.getByRole("combobox", { name: "Project" })).toHaveText(
    "Site",
  );
});

test("the project choice is a combo box named Project with a hidden label (0046/FR-002, SC-003)", async ({
  page,
}) => {
  await openTasks(page);
  const project = page.getByRole("combobox", { name: "Project", exact: true });
  await expect(project).toHaveText("All projects");

  await project.focus();
  await page.keyboard.press("ArrowDown");
  const list = page.getByRole("listbox", { name: "Project" });
  await expect(list.getByRole("option")).toHaveText([
    "All projects",
    "Docs",
    "Site",
  ]);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");

  await expect(project).toBeFocused();
  await expect(project).toHaveText("Docs");
});

for (const colorScheme of ["dark", "light"] as const) {
  test(`an open list in a dialog has no serious accessibility violation, ${colorScheme} theme (0046/SC-004)`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme });
    const dialog = await openNewCard(page);
    await dialog.getByRole("combobox", { name: "Column" }).click();
    await expect(page.getByRole("listbox", { name: "Column" })).toBeVisible();

    const report = await new AxeBuilder({ page }).analyze();
    expect(
      report.violations.filter((found) =>
        SERIOUS_IMPACTS.includes(found.impact ?? ""),
      ),
    ).toEqual([]);
  });
}
