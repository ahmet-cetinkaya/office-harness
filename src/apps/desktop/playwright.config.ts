// SPDX-License-Identifier: AGPL-3.0-or-later

import { defineConfig, devices } from "@playwright/test";
import {
  OWN_PORT,
  PREVIEW_PORT,
  PREVIEW_URL,
} from "./e2e/support/preview-address";

// The window's three-region layout needs 1300 CSS px (0033/FR-004).
const WIDE_VIEWPORT = { width: 1440, height: 900 };
// The isometric office draws with WebGL, which a browser without a graphics
// chip draws in software only with these flags (0051/D12).
const SOFTWARE_WEBGL_ARGS = [
  "--use-angle=swiftshader",
  "--enable-unsafe-swiftshader",
];

export default defineConfig({
  testDir: "e2e",
  webServer: {
    command: `bun run build && bunx vite preview --port ${PREVIEW_PORT} --strictPort`,
    url: PREVIEW_URL,
    reuseExistingServer: !process.env.CI && OWN_PORT === undefined,
  },
  use: { baseURL: PREVIEW_URL },
  projects: [
    {
      name: "chromium",
      use: {
        ...devices["Desktop Chrome"],
        viewport: WIDE_VIEWPORT,
        launchOptions: { args: SOFTWARE_WEBGL_ARGS },
      },
    },
  ],
});
