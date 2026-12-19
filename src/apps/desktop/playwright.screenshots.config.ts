// SPDX-License-Identifier: AGPL-3.0-or-later

// The README screenshots (scripts/readme-screenshots.sh). A port of its own,
// and never a running server, so the pictures always come from this tree.

import { defineConfig, devices } from "@playwright/test";

const PORT = 4391;
const previewUrl = `http://localhost:${PORT}`;
const WINDOW_SIZE = { width: 1440, height: 900 };
// The isometric office draws with WebGL, in software only with these flags.
const SOFTWARE_WEBGL_ARGS = [
  "--use-angle=swiftshader",
  "--enable-unsafe-swiftshader",
];

export default defineConfig({
  testDir: "screenshots",
  workers: 1,
  webServer: {
    command: `bun run build && bunx vite preview --port ${PORT} --strictPort`,
    url: previewUrl,
    reuseExistingServer: false,
  },
  use: {
    baseURL: previewUrl,
    locale: "en-US",
    timezoneId: "UTC",
  },
  projects: [
    {
      name: "chromium",
      use: {
        ...devices["Desktop Chrome"],
        viewport: WINDOW_SIZE,
        deviceScaleFactor: 1,
        launchOptions: { args: SOFTWARE_WEBGL_ARGS },
      },
    },
  ],
});
