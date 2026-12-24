import { expect, type Locator, type Page } from "@playwright/test";

/** More than any form of the app has, so a field out of reach fails fast. */
const MOST_TAB_STOPS = 20;

/** Presses Tab until `target` has the focus, as a person at a keyboard does. */
export async function tabTo(page: Page, target: Locator): Promise<void> {
  for (let presses = 0; presses < MOST_TAB_STOPS; presses += 1) {
    await page.keyboard.press("Tab");
    if (await target.evaluate((element) => element === document.activeElement))
      return;
  }
  await expect(target).toBeFocused();
}
