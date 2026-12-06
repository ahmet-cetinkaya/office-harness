// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import { expectNoSeriousViolations } from "./support/board-page";
import { openView } from "./support/navigation";
import { agent, openWindow, statusBar } from "./support/window-fixtures";

const SWITCHER_DIALOG = "Find an agent";

function shortcutsSection(page: Page): Locator {
  return page.getByRole("region", { name: "Shortcuts" });
}

function rowOf(page: Page, title: string): Locator {
  return shortcutsSection(page)
    .getByRole("row")
    .filter({ has: page.getByRole("rowheader", { name: title, exact: true }) });
}

async function openShortcuts(page: Page, appShortcuts?: string): Promise<void> {
  await openWindow(page, {
    agents: [agent("agent-ada", "Ada")],
    ...(appShortcuts === undefined ? {} : { appShortcuts }),
  });
  await openView(page, "Settings");
  await expect(shortcutsSection(page)).toBeVisible();
}

async function recordKeys(
  page: Page,
  title: string,
  keys: string,
): Promise<void> {
  await rowOf(page, title)
    .getByRole("button", { name: `Change ${title}` })
    .click();
  await expect(
    page.getByRole("button", { name: `Press the new keys for ${title}` }),
  ).toBeFocused();
  await page.keyboard.press(keys);
}

async function savedSettings(page: Page) {
  return page.evaluate(() =>
    window.__mockCore.settings.filter(
      (setting) => setting.key === "app_shortcuts",
    ),
  );
}

test("Settings lists every shortcut with its default keys", async ({
  page,
}) => {
  await openShortcuts(page);

  await expect(rowOf(page, "Leave the terminal")).toContainText("Alt+0");
  await expect(rowOf(page, "Next region")).toContainText("F6");
  await expect(rowOf(page, "Open agent 1")).toContainText("Alt+1");
  await expect(rowOf(page, "Open agent 9")).toContainText("Alt+9");
  await expect(rowOf(page, "Switch agent")).toContainText("Ctrl+Shift+K");
  await expect(rowOf(page, "Next that needs you")).toContainText(
    "Ctrl+Shift+J",
  );
  await expect(rowOf(page, "Hold the office")).toContainText("Ctrl+Shift+H");
  await expectNoSeriousViolations(page);
});

test("new keys are stored, shown, and work at once; the old keys stop", async ({
  page,
}) => {
  await openShortcuts(page);

  await recordKeys(page, "Switch agent", "Control+Shift+P");

  await expect(shortcutsSection(page).getByRole("status")).toHaveText(
    '"Switch agent" now uses Ctrl+Shift+P.',
  );
  expect(await savedSettings(page)).toEqual([
    { key: "app_shortcuts", value: '{"switcher":"Ctrl+Shift+P"}' },
  ]);
  await expect(statusBar(page)).toContainText("Ctrl+Shift+P");
  await expect(
    page.getByRole("button", { name: "Change Switch agent" }),
  ).toBeFocused();

  await page.keyboard.press("Control+Shift+K");
  await expect(page.getByRole("dialog", { name: SWITCHER_DIALOG })).toHaveCount(
    0,
  );
  await page.keyboard.press("Control+Shift+P");
  await expect(
    page.getByRole("dialog", { name: SWITCHER_DIALOG }),
  ).toBeVisible();
});

test("keys another shortcut has are refused and name it; nothing runs while recording", async ({
  page,
}) => {
  await openShortcuts(page);

  await recordKeys(page, "Switch agent", "Control+Shift+H");

  await expect(shortcutsSection(page)).toContainText(
    'Ctrl+Shift+H is already used by "Hold the office".',
  );
  await expect(page.getByText("Office on hold")).toHaveCount(0);
  expect(await savedSettings(page)).toEqual([]);
  await expect(rowOf(page, "Switch agent")).toContainText("Ctrl+Shift+K");
});

test("a key that a CLI reads is refused", async ({ page }) => {
  await openShortcuts(page);

  await recordKeys(page, "Next that needs you", "Control+r");

  await expect(shortcutsSection(page)).toContainText(
    "Ctrl+R is a terminal key that CLIs read.",
  );
  expect(await savedSettings(page)).toEqual([]);
});

test("Esc cancels a recording and keeps the keys", async ({ page }) => {
  await openShortcuts(page);

  await recordKeys(page, "Hold the office", "Escape");

  await expect(
    page.getByRole("button", { name: "Change Hold the office" }),
  ).toBeFocused();
  await expect(rowOf(page, "Hold the office")).toContainText("Ctrl+Shift+H");
  expect(await savedSettings(page)).toEqual([]);
});

test("stored changes load, and Reset and Turn off store the new set", async ({
  page,
}) => {
  await openShortcuts(
    page,
    '{"jump":"Ctrl+Shift+N","switcher":"Ctrl+Shift+P"}',
  );
  await expect(rowOf(page, "Next that needs you")).toContainText(
    "Ctrl+Shift+N",
  );

  await rowOf(page, "Next that needs you")
    .getByRole("button", { name: "Reset Next that needs you" })
    .click();
  await expect(rowOf(page, "Next that needs you")).toContainText(
    "Ctrl+Shift+J",
  );

  await rowOf(page, "Hold the office")
    .getByRole("button", { name: "Turn off Hold the office" })
    .click();
  await expect(rowOf(page, "Hold the office")).toContainText("None");
  await page.keyboard.press("Control+Shift+H");
  const holdRequests = await page.evaluate(() =>
    window.__mockCore.calls.filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "hold.set",
    ),
  );
  expect(holdRequests).toEqual([]);

  expect(await savedSettings(page)).toEqual([
    { key: "app_shortcuts", value: '{"switcher":"Ctrl+Shift+P"}' },
    {
      key: "app_shortcuts",
      value: '{"switcher":"Ctrl+Shift+P","office_hold":""}',
    },
  ]);
});
