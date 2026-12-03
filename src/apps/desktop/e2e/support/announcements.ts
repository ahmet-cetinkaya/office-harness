// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Page } from "@playwright/test";

/** Records the text of each node that a polite live region gets. */
export async function recordAnnouncements(page: Page): Promise<void> {
  await page.evaluate(() => {
    const spoken: string[] = [];
    (window as unknown as { spoken: string[] }).spoken = spoken;
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          const text = node.textContent ?? "";
          const region = (node as Element).parentElement;
          if (
            region?.getAttribute("aria-live") === "polite" &&
            /^[\w ]+, /.test(text)
          ) {
            spoken.push(text);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

export const spokenTexts = (page: Page): Promise<string[]> =>
  page.evaluate(() => (window as unknown as { spoken: string[] }).spoken);
