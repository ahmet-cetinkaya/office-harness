// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { openView } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

// The test browser hides its scroll bars unless it is told not to; without
// that they take width, as on a system without overlay scroll bars.
test.use({ launchOptions: { ignoreDefaultArgs: ["--hide-scrollbars"] } });

test("scroll bars that take width stay while a dialog is open, so the page does not move", async ({
  page,
}) => {
  await openWindow(page);
  await openView(page, "Organization");

  await page.getByRole("button", { name: "New agent" }).first().click();

  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
  await expect(page.getByRole("main")).toHaveCSS("scrollbar-width", "auto");
});
