// SPDX-License-Identifier: AGPL-3.0-or-later

import { defineConfig, devices } from "@playwright/test";

const previewUrl = "http://localhost:4173";
// The window's three-region layout needs 1300 CSS px (0033/FR-004).
const WIDE_VIEWPORT = { width: 1440, height: 900 };

export default defineConfig({
  testDir: "e2e",
  webServer: {
    command: "bun run build && bun run preview",
    url: previewUrl,
    reuseExistingServer: !process.env.CI,
  },
  use: { baseURL: previewUrl },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"], viewport: WIDE_VIEWPORT },
    },
  ],
});
