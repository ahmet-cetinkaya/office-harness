// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { expectCleanWindow } from "./support/layout-scan";
import { openWindow } from "./support/window-fixtures";

const STEPS = [
  { step: "welcome", title: "Welcome", action: "Start setup" },
  { step: "cli", title: "Command line", action: "Next" },
  { step: "ceo", title: "CEO", action: "Next" },
  { step: "project", title: "Project and team", action: "Next" },
  { step: "look", title: "Look", action: "Next" },
  { step: "done", title: "Done", action: "Open the Office view" },
];

const SIZES = [
  { label: "360 px wide", width: 360, height: 800 },
  // 1440 by 900 at 200% zoom
  { label: "200 percent zoom", width: 720, height: 450 },
];

// 0078/SC-010, the part that a machine can check (0033/FR-005, 0033/FR-008).
for (const { label, width, height } of SIZES) {
  for (const { step, title, action } of STEPS) {
    test(`${label}: ${title} has no clipped text, and its actions stay in view`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height });
      await openWindow(
        page,
        {},
        { setupState: JSON.stringify({ state: "in_progress", step }) },
      );
      const wizard = page.getByRole("dialog", { name: title });
      const heading = wizard.getByRole("heading", { name: title, level: 2 });
      await expect(heading).toBeFocused();
      await expect(heading).not.toHaveCSS("outline-style", "none");
      await expectCleanWindow(page);
      const isWiderThanItself = await wizard.evaluate((dialog) =>
        [dialog, ...dialog.querySelectorAll("[data-dialog-body]")].some(
          (box) => box.scrollWidth > box.clientWidth,
        ),
      );
      expect(isWiderThanItself).toBe(false);
      for (const name of [action, "Skip setup"]) {
        await expect(
          wizard.getByRole("button", { name, exact: true }),
        ).toBeInViewport({ ratio: 1 });
      }
    });
  }
}
