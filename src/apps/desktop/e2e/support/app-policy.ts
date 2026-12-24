// SPDX-License-Identifier: AGPL-3.0-or-later

import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";

/** The content policy of the packaged app, which its webview applies to every page. */
const APP_POLICY = (
  JSON.parse(readFileSync("src-tauri/tauri.conf.json", "utf8")) as {
    app: { security: { csp: string } };
  }
).app.security.csp;

/** Serves the app with the policy of the packaged app, as its webview does. */
export async function applyAppPolicy(page: Page): Promise<void> {
  await page.route(
    (url) => url.pathname === "/" || url.pathname === "/index.html",
    async (route) => {
      const response = await route.fetch();
      await route.fulfill({
        response,
        headers: {
          ...response.headers(),
          "content-security-policy": APP_POLICY,
        },
      });
    },
  );
}
