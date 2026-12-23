// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import { openView } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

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
