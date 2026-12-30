// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";

/** The navigation row of a middle view; its name may carry a count. */
export function navigationRow(page: Page, name: string | RegExp): Locator {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link", { name });
}

/** Below this window width the window shows one region at a time. */
const ONE_REGION_BELOW_PX = 960;

const navigationOpener = (page: Page): Locator =>
  page.getByRole("button", { name: "Navigation", exact: true });

const isOneRegion = (page: Page): boolean =>
  (page.viewportSize()?.width ?? Infinity) < ONE_REGION_BELOW_PX;

/**
 * Waits for the layout that the viewport asks for: right after a resize the
 * window still has the old layout, and it handles an event as that layout does.
 */
export async function waitForLayout(page: Page): Promise<void> {
  const signOfLayout = isOneRegion(page)
    ? navigationOpener(page)
    : page.getByRole("navigation", { name: "Navigation" });
  await signOfLayout.waitFor();
}

/**
 * Opens the navigation drawer when the window shows one region at a time.
 * A drawer button of the old layout is gone again before a click on it lands.
 */
async function revealNavigation(page: Page): Promise<void> {
  await waitForLayout(page);
  if (!isOneRegion(page)) return;
  const opener = navigationOpener(page);
  if ((await opener.getAttribute("aria-expanded")) === "false") {
    await opener.click();
  }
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
  name: "Terminal" | "Details" | "Settings",
): Promise<void> {
  await page
    .getByRole("tablist", { name: "Agent parts" })
    .getByRole("tab", { name })
    .click();
}

/** Picks "Files" in the agent region header: the workspace tab of the selected agent opens (0091/FR-001). */
export async function openFilesAction(page: Page): Promise<void> {
  await page
    .locator("[data-region='agent']")
    .getByRole("button", { name: "Files of this agent" })
    .click();
}
