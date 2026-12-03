// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";

/** The navigation row of a middle view; its name may carry a count. */
export function navigationRow(page: Page, name: string | RegExp): Locator {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name });
}

/**
 * Opens the navigation drawer when the window shows one region at a time.
 * Waits for the layout to settle first: right after a resize neither the
 * drawer button nor the navigation list may be in place yet.
 */
async function revealNavigation(page: Page): Promise<void> {
  const opener = page.getByRole("button", { name: "Navigation", exact: true });
  const list = page.getByRole("navigation", { name: "Navigation" });
  await opener.or(list).first().waitFor();
  const isDrawerClosed =
    (await opener.isVisible()) &&
    (await opener.getAttribute("aria-expanded")) === "false";
  if (isDrawerClosed) await opener.click();
}

/** Shows a middle view by its navigation row, through the drawer if needed. */
export async function openView(
  page: Page,
  name: string | RegExp,
): Promise<void> {
  await revealNavigation(page);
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
