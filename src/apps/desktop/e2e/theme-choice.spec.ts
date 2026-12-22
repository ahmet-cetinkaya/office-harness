// SPDX-License-Identifier: AGPL-3.0-or-later

// The theme choice and the bare navigation icon of 0083.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { navigationRow } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

const STORAGE_KEY = "office-harness.theme";
const THEME_UPDATE_BUDGET_MS = 1000;
const NAVIGATION_ICON_SIZE = 36;
// Below the width of the three regions, the navigation shows icons only.
const COMPACT_VIEWPORT = { width: 1100, height: 900 };
const SAVE_FAILED_TEXT =
  "Could not save the theme. It applies until you close the app.";

test.use({ colorScheme: "dark" });

const centerOf = (box: { x: number; width: number } | null): number =>
  (box?.x ?? 0) + (box?.width ?? 0) / 2;
const themeOf = (page: Page): Promise<string | undefined> =>
  page.evaluate(() => document.documentElement.dataset.theme);

async function openThemeCard(page: Page): Promise<Locator> {
  await openWindow(page);
  await navigationRow(page, "Settings").click();
  const card = page.getByRole("region", { name: "Theme" });
  await expect(card).toBeVisible();
  return card;
}

test("US2/S1: the Theme card comes first in Appearance with Match system selected", async ({
  page,
}) => {
  const card = await openThemeCard(page);
  const group = card.getByRole("radiogroup", { name: "Theme" });
  await expect(group.getByRole("radio")).toHaveCount(3);
  await expect(
    group.getByRole("radio", { name: "Match system" }),
  ).toBeChecked();
  const appearance = page.getByRole("region", {
    name: "Appearance",
    exact: true,
  });
  await expect(appearance.getByRole("heading", { level: 3 })).toHaveText([
    "Theme",
    "Office light",
    "App icon color",
  ]);
});

test("SC-003: a pick shows at once, stays after a reload and a system change, and Match system follows again", async ({
  page,
}) => {
  const card = await openThemeCard(page);
  expect(await themeOf(page)).toBe("dark");

  await card.getByRole("radio", { name: "Light" }).check();
  await expect
    .poll(() => themeOf(page), { timeout: THEME_UPDATE_BUDGET_MS })
    .toBe("light");
  expect(
    await page.evaluate((key) => window.localStorage.getItem(key), STORAGE_KEY),
  ).toBe('{"theme":"light"}');

  await page.reload();
  expect(await themeOf(page)).toBe("light");
  await page.emulateMedia({ colorScheme: "dark" });
  expect(await themeOf(page)).toBe("light");

  await navigationRow(page, "Settings").click();
  const reloadedCard = page.getByRole("region", { name: "Theme" });
  await expect(
    reloadedCard.getByRole("radio", { name: "Light" }),
  ).toBeChecked();
  await reloadedCard.getByRole("radio", { name: "Match system" }).check();
  await expect.poll(() => themeOf(page)).toBe("dark");
  await page.emulateMedia({ colorScheme: "light" });
  await expect.poll(() => themeOf(page)).toBe("light");
});

test("US2/S2: Dark stays dark on a light system, and the arrow keys move the choice", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "light" });
  const card = await openThemeCard(page);
  expect(await themeOf(page)).toBe("light");
  const system = card.getByRole("radio", { name: "Match system" });
  await system.focus();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(card.getByRole("radio", { name: "Dark" })).toBeChecked();
  await expect.poll(() => themeOf(page)).toBe("dark");
});

test("FR-006: a bad saved value gives Match system with no error", async ({
  page,
}) => {
  await page.addInitScript(
    (key) => window.localStorage.setItem(key, "{not json"),
    STORAGE_KEY,
  );
  await page.emulateMedia({ colorScheme: "light" });
  const card = await openThemeCard(page);
  await expect(card.getByRole("radio", { name: "Match system" })).toBeChecked();
  expect(await themeOf(page)).toBe("light");
  await expect(card.getByText(SAVE_FAILED_TEXT)).toHaveCount(0);
});

test("FR-006: a failed save keeps the pick for the session and says so", async ({
  page,
}) => {
  await page.addInitScript(() => {
    Storage.prototype.setItem = () => {
      throw new DOMException("blocked", "SecurityError");
    };
  });
  const card = await openThemeCard(page);
  await card.getByRole("radio", { name: "Light" }).check();
  await expect.poll(() => themeOf(page)).toBe("light");
  await expect(card.getByText(SAVE_FAILED_TEXT)).toBeVisible();
});

test("SC-005: the navigation header shows the app icon on its tile at 36 px, centered when compact", async ({
  page,
}) => {
  await openWindow(page);
  const icon = page.locator("nav svg").first();
  await expect(icon).toHaveAttribute("aria-hidden", "true");
  await expect(icon.locator("rect")).toHaveCount(1);
  const box = await icon.boundingBox();
  expect(box?.width).toBe(NAVIGATION_ICON_SIZE);
  expect(box?.height).toBe(NAVIGATION_ICON_SIZE);

  await page.setViewportSize(COMPACT_VIEWPORT);
  const viewIcon = navigationRow(page, "Office").locator("svg");
  await expect(viewIcon).toHaveCSS("width", "24px");
  const compactBox = await icon.boundingBox();
  const viewIconBox = await viewIcon.boundingBox();
  expect(centerOf(compactBox)).toBeCloseTo(centerOf(viewIconBox), 0);
});
