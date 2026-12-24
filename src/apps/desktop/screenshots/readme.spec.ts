// SPDX-License-Identifier: AGPL-3.0-or-later

// Takes the README screenshots of the demo office, in the dark and the light
// theme. Run it through scripts/readme-screenshots.sh from the repository
// root, which gives it a scratch home folder.

import { expect, test, type Page } from "@playwright/test";
import { cardOf } from "../e2e/support/board-page";
import { deskOf } from "../e2e/support/building-fixtures";
import { installMockCore } from "../e2e/support/mock-core";
import { openAgentTab, openView, shownView } from "../e2e/support/navigation";
import {
  agentHeading,
  agentTreeRow,
  officeScene,
} from "../e2e/support/window-fixtures";
import {
  DEMO_NOW,
  DEMO_OFFICE,
  DETAILS_AGENT,
  OPEN_CARD_TITLE,
  TERMINAL_AGENT,
} from "./demo-office";

const OUTPUT_FOLDER = "../../../docs/images";
const THEMES = ["dark", "light"] as const;
/** The accessible copy of the terminal rows, which holds the drawn text. */
const TERMINAL_SCREEN = ".xterm-accessibility-tree";
/** Lets a WebGL frame and the web fonts settle before the capture. */
const SETTLE_MS = 1_500;

type Theme = (typeof THEMES)[number];

async function openDemoOffice(page: Page, theme: Theme): Promise<void> {
  await page.emulateMedia({ colorScheme: theme, reducedMotion: "reduce" });
  await page.clock.setFixedTime(DEMO_NOW);
  await installMockCore(page, {
    initialState: { status: "connected" },
    windowTheme: theme,
    machineName: "demo-machine",
    loginStart: { registered: true },
    office: DEMO_OFFICE,
  });
  await page.goto("/");
}

async function capture(page: Page, name: string, theme: Theme): Promise<void> {
  // Off every control, so no hover card covers the view.
  await page.mouse.move(0, 0);
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(SETTLE_MS);
  await page.screenshot({
    path: `${OUTPUT_FOLDER}/${name}-${theme}.png`,
    animations: "disabled",
    caret: "hide",
  });
}

for (const theme of THEMES) {
  test.describe(`${theme} theme`, () => {
    test("office with a terminal", async ({ page }) => {
      await openDemoOffice(page, theme);
      await expect(officeScene(page)).toBeVisible();
      await deskOf(page, TERMINAL_AGENT.id).click();
      await expect(page.locator(TERMINAL_SCREEN)).toContainText("3 passed");
      await capture(page, "office", theme);
    });

    test("organization with agent details", async ({ page }) => {
      await openDemoOffice(page, theme);
      await openView(page, "Organization");
      await agentTreeRow(page, DETAILS_AGENT).click();
      await openAgentTab(page, "Details");
      await expect(agentHeading(page)).toHaveText(DETAILS_AGENT);
      await capture(page, "organization", theme);
    });

    test("needs you", async ({ page }) => {
      await openDemoOffice(page, theme);
      await openView(page, /^Needs you/);
      await expect(shownView(page, "Needs you")).toBeVisible();
      await capture(page, "needs-you", theme);
    });

    test("tasks board with an open card", async ({ page }) => {
      await openDemoOffice(page, theme);
      await openView(page, "Tasks");
      await expect(
        page.getByRole("heading", { name: "Tasks", level: 1 }),
      ).toBeVisible();
      await cardOf(page, OPEN_CARD_TITLE).click();
      await expect(
        page
          .locator("[data-region='card']")
          .getByRole("button", { name: "checkout-steps.md" }),
      ).toBeVisible();
      await capture(page, "tasks", theme);
    });
  });
}
