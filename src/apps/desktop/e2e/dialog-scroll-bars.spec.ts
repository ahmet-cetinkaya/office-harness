// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  openWindow,
} from "./support/window-fixtures";

const pageScroller = (page: Page) => page.getByRole("main");
const dialogBody = (page: Page) => page.locator("[data-dialog-body]");

async function openDialog(page: Page): Promise<void> {
  await page.getByRole("button", { name: "New agent" }).first().click();
  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
}

test("overlay scroll bars of the page are hidden while a dialog is open and come back after it", async ({
  page,
}) => {
  await openWindow(page);
  await openView(page, "Organization");
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "auto");

  await openDialog(page);

  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "none");
  await expect(dialogBody(page)).toHaveCSS("scrollbar-width", "auto");

  await page.keyboard.press("Escape");
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "auto");
});

test("the bars stay hidden until the last of two dialogs closes", async ({
  page,
}) => {
  await openWindow(page);
  await openView(page, "Organization");
  await openDialog(page);
  const agentForm = page.getByRole("dialog", { name: "New agent" });
  const projectForm = page.getByRole("dialog", { name: "New project" });

  await agentForm
    .getByRole("combobox", { name: "Project", exact: true })
    .click();
  await agentForm.getByRole("option", { name: "Add project…" }).click();
  await expect(projectForm).toBeVisible();
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "none");

  await page.keyboard.press("Escape");
  await expect(projectForm).toHaveCount(0);
  await expect(agentForm).toBeVisible();
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "none");

  await page.keyboard.press("Escape");
  await expect(agentForm).toHaveCount(0);
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "auto");
});

test("the bars come back when the page takes the dialog away and nobody closed it", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-ada", "Ada", "working")] });
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Details");
  await agentRegion(page).getByRole("button", { name: "Stop" }).click();
  const question = page.getByRole("dialog", { name: "Stop Ada?" });
  await expect(question).toBeVisible();
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "none");

  await page.evaluate(() =>
    window.__mockCore.archive.archiveElsewhere("agent-ada"),
  );

  await expect(question).toHaveCount(0);
  await expect(pageScroller(page)).toHaveCSS("scrollbar-width", "auto");
});
