// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, type Locator, type Page } from "@playwright/test";

interface PointerTally {
  count: number;
}
declare global {
  interface Window {
    __pointerTally?: PointerTally;
  }
}

/** Counts every pointer press in the page, so a keyboard run can show 0. */
export async function countPointerActions(page: Page): Promise<void> {
  await page.evaluate(() => {
    const tally: PointerTally = { count: 0 };
    window.__pointerTally = tally;
    const count = () => (tally.count += 1);
    window.addEventListener("pointerdown", count, true);
    window.addEventListener("mousedown", count, true);
    // A pointer click has a click count; a key press that activates a button has none.
    window.addEventListener(
      "click",
      (event) => {
        if (event.detail > 0) count();
      },
      true,
    );
  });
}

export const pointerActionCount = (page: Page): Promise<number> =>
  page.evaluate(() => window.__pointerTally?.count ?? -1);

/** Opens the row action menu of a row with the keys, then picks one action with the arrow keys and Enter. */
export async function runMenuAction(
  page: Page,
  row: Locator,
  menuName: string,
  label: string,
  openKey = "Shift+F10",
): Promise<void> {
  await row.focus();
  await page.keyboard.press(openKey);
  const menu = page.getByRole("menu", { name: menuName });
  await expect(menu).toBeVisible();
  const labels = await menu.getByRole("menuitem").allInnerTexts();
  const index = labels.map((text) => text.trim()).indexOf(label);
  expect(index, `${menuName} offers ${label}`).toBeGreaterThanOrEqual(0);
  for (let step = 0; step < index; step += 1) {
    await page.keyboard.press("ArrowDown");
  }
  await expect(
    menu.getByRole("menuitem", { name: label, exact: true }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
}
