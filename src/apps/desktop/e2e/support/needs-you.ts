// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";

/** A decision counts only after its detail was in view this long (0107). */
const ARRIVAL_WAIT_MS = 600;

/** The list of the Needs you view, in the middle region. */
export function needsYouList(page: Page): Locator {
  return page
    .getByRole("region", { name: /^Needs you/ })
    .filter({ has: page.getByRole("heading", { level: 1 }) });
}

/** The detail of the shown item, in the place of the agent region. */
export function needsYouDetail(page: Page): Locator {
  return page.locator('[data-region="agent"][aria-label="Item detail"]');
}

/** The detail while it shows the item of this agent. */
export function detailOf(page: Page, name: string): Locator {
  return needsYouDetail(page).filter({
    has: page
      .locator("[data-detail-heading] > span:first-child")
      .getByText(name, { exact: true }),
  });
}

export function listItems(page: Page): Locator {
  return needsYouList(page).locator("[data-needs-you-key]");
}

export function listItem(page: Page, name: string): Locator {
  return needsYouList(page).getByRole("button", {
    name: new RegExp(`^${name},`),
  });
}

/** Waits until the shown detail takes an Accept, a Decline, or a Dismiss. */
export const arrived = (page: Page): Promise<void> =>
  page.waitForTimeout(ARRIVAL_WAIT_MS);

export async function showItem(page: Page, name: string): Promise<Locator> {
  await listItem(page, name).click();
  return detailOf(page, name);
}
