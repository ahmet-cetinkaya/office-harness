// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import {
  agent,
  agentRegion,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  openWindow,
  terminalInput,
} from "./support/window-fixtures";

const DARK_GROUND = "rgb(20, 20, 20)";
const LIGHT_GROUND = "rgb(243, 243, 242)";
// The foreground that xterm.js draws its text with, from the terminal theme.
const DARK_TERMINAL_TEXT = "rgb(243, 244, 246)";
const LIGHT_TERMINAL_TEXT = "rgb(28, 28, 28)";

const AGENTS = [agent("agent-ada", "Ada")];

async function groundColour(page: Page): Promise<string> {
  return page.evaluate(() => getComputedStyle(document.body).backgroundColor);
}

async function terminalTextColour(page: Page): Promise<string> {
  return page
    .locator(".xterm-rows")
    .evaluate((element) => getComputedStyle(element).color);
}

async function showTerminal(page: Page): Promise<void> {
  await page.getByRole("button", { name: /^Ada,/ }).click();
  await expect(terminalInput(page, "Ada")).toBeAttached();
  await expect(agentRegion(page)).toBeVisible();
}

for (const [scheme, ground, terminal] of [
  ["dark", DARK_GROUND, DARK_TERMINAL_TEXT],
  ["light", LIGHT_GROUND, LIGHT_TERMINAL_TEXT],
] as const) {
  test(`the ${scheme} theme shows its window and terminal text colours and passes axe`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await openWindow(page, { agents: AGENTS });
    await showTerminal(page);
    expect(await groundColour(page)).toBe(ground);
    expect(await terminalTextColour(page)).toBe(terminal);
    await expectNoViolations(page);
  });
}

test("the window and the terminal follow a change of the system setting within 2 seconds", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openWindow(page, { agents: AGENTS });
  await showTerminal(page);

  for (const [scheme, ground, terminal] of [
    ["light", LIGHT_GROUND, LIGHT_TERMINAL_TEXT],
    ["dark", DARK_GROUND, DARK_TERMINAL_TEXT],
  ] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await expect
      .poll(() => groundColour(page), { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(ground);
    await expect
      .poll(() => terminalTextColour(page), { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(terminal);
  }
});

test("the window and the terminal follow the Tauri theme event while the media query stays silent", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openWindow(page, { agents: AGENTS });
  await showTerminal(page);

  for (const [theme, ground, terminal] of [
    ["light", LIGHT_GROUND, LIGHT_TERMINAL_TEXT],
    ["dark", DARK_GROUND, DARK_TERMINAL_TEXT],
  ] as const) {
    await page.evaluate(
      (next) => window.__mockCore.pushThemeChanged(next),
      theme,
    );
    await expect
      .poll(() => groundColour(page), { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(ground);
    await expect
      .poll(() => terminalTextColour(page), { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(terminal);
  }
});

for (const [windowTheme, ground] of [
  ["light", LIGHT_GROUND],
  ["dark", DARK_GROUND],
] as const) {
  test(`the window starts ${windowTheme} when the window reports it against the opposite media query`, async ({
    page,
  }) => {
    await page.emulateMedia({
      colorScheme: windowTheme === "light" ? "dark" : "light",
    });
    await openWindow(page, { agents: AGENTS }, { windowTheme });
    await expect
      .poll(() => groundColour(page), { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(ground);
  });
}
