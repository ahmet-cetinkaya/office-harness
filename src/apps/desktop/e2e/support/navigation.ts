// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";

/** The navigation row of a middle view; its name may carry a count. */
export function navigationRow(page: Page, name: string | RegExp): Locator {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name });
}

/** Shows a middle view by its navigation row. */
export async function openView(
  page: Page,
  name: string | RegExp,
): Promise<void> {
  await navigationRow(page, name).click();
}

/** The middle region while the view of this name shows. */
export function shownView(page: Page, name: string): Locator {
  return page.getByRole("main", { name, exact: true });
}

/** Shows a tab of the selected agent in the agent region. */
export async function openAgentTab(
  page: Page,
  name: "Terminal" | "Details" | "Settings" | "Files",
): Promise<void> {
  await page
    .getByRole("tablist", { name: "Agent parts" })
    .getByRole("tab", { name })
    .click();
}
