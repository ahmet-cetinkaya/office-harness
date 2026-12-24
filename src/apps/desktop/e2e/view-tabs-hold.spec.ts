// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test } from "@playwright/test";
import { agent, openWindow } from "./support/window-fixtures";
import { navigationRow, openView } from "./support/navigation";

const HELD_OFFICE = {
  agents: [agent("agent-ada", "Ada")],
  holds: { office: { set_by: "user" as const, since: 1_700_000_000_000 } },
};
const SUBPIXEL_SLACK = 1;
const ALL_VIEWS = [
  "Organization",
  "Needs you",
  "Tasks",
  "Templates",
  "Temps",
  "Schedules",
  "Notifications",
  "Settings",
];

test("the Settings row, which holds Safety, reads On hold while the office is on hold (0049)", async ({
  page,
}) => {
  await openWindow(page, HELD_OFFICE);

  await expect(navigationRow(page, /^Settings/)).toContainText("On hold");
  await expect(navigationRow(page, /^Safety/)).toHaveCount(0);
});

test("the Settings row says nothing about a hold while the office is not on hold", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-ada", "Ada")] });

  await expect(navigationRow(page, /^Settings/)).toBeVisible();
  await expect(navigationRow(page, /^Settings/)).not.toContainText("On hold");
});

test("the Settings row icon has the grid and the stroke width of the other row icons (0049/SC-012)", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-ada", "Ada")] });

  const icons = page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .locator("svg");
  const drawings = await icons.evaluateAll((elements) =>
    elements.map((element) => ({
      grid: element.getAttribute("viewBox"),
      strokeWidth: getComputedStyle(element).strokeWidth,
    })),
  );
  const settingsIcon = await navigationRow(page, /^Settings/)
    .locator("svg")
    .evaluate((element) => ({
      grid: element.getAttribute("viewBox"),
      strokeWidth: getComputedStyle(element).strokeWidth,
    }));

  expect(drawings.length).toBeGreaterThan(1);
  expect(settingsIcon.grid).toBe("0 0 20 20");
  for (const drawing of drawings) expect(drawing).toEqual(settingsIcon);
});

test("with many views open the shown tab scrolls into view in the strip", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
  for (const name of ALL_VIEWS) await openView(page, new RegExp(`^${name}`));

  const strip = page.getByRole("list", { name: "Open views" });
  const isScrollable = await strip.evaluate(
    (element) => element.scrollWidth > element.clientWidth,
  );
  expect(isScrollable).toBe(true);
  const shownTab = strip.getByRole("button", { name: "Settings" }).first();
  await expect(shownTab).toHaveAttribute("aria-current", "page");
  const [stripBox, tabBox] = await Promise.all([
    strip.boundingBox(),
    shownTab.boundingBox(),
  ]);
  // Layout rounds to fractions of a pixel, so allow one pixel either side.
  expect(tabBox!.x).toBeGreaterThanOrEqual(stripBox!.x - SUBPIXEL_SLACK);
  expect(tabBox!.x + tabBox!.width).toBeLessThanOrEqual(
    stripBox!.x + stripBox!.width + SUBPIXEL_SLACK,
  );
});

// Chromium draws no overlay bar, so a click here passes with a bar as well.
test("with many views open the strip shows no scroll bar, which would take the presses", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
  for (const name of ALL_VIEWS) await openView(page, new RegExp(`^${name}`));

  const strip = page.getByRole("list", { name: "Open views" });
  await expect(
    page.getByRole("button", { name: "Scroll views left" }),
  ).toBeVisible();
  await expect(strip).toHaveCSS("scrollbar-width", "none");
  const olderWebKitBar = await strip.evaluate(
    (element) => getComputedStyle(element, "::-webkit-scrollbar").display,
  );
  expect(olderWebKitBar).toBe("none");
});

test("with many views open, scroll buttons bring the last tab fully into view", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1100, height: 900 });
  await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
  const strip = page.getByRole("list", { name: "Open views" });
  const scrollRight = page.getByRole("button", { name: "Scroll views right" });
  const scrollLeft = page.getByRole("button", { name: "Scroll views left" });
  await expect(scrollRight).toHaveCount(0);

  for (const name of ALL_VIEWS) await openView(page, new RegExp(`^${name}`));
  await strip.getByRole("button", { name: "Office" }).click();

  await expect(scrollRight).toBeVisible();
  await expect(scrollLeft).toHaveAttribute("aria-disabled", "true");
  await expect(scrollRight).toHaveAttribute("aria-disabled", "false");
  const lastTab = strip.getByRole("button", { name: "Settings" }).first();
  const isFullyInStrip = async () => {
    const [stripBox, tabBox] = await Promise.all([
      strip.boundingBox(),
      lastTab.boundingBox(),
    ]);
    return (
      tabBox!.x + tabBox!.width <=
      stripBox!.x + stripBox!.width + SUBPIXEL_SLACK
    );
  };
  expect(await isFullyInStrip()).toBe(false);

  for (let press = 0; press < ALL_VIEWS.length; press += 1) {
    if ((await scrollRight.getAttribute("aria-disabled")) === "true") break;
    await scrollRight.click();
  }

  await expect(scrollRight).toHaveAttribute("aria-disabled", "true");
  expect(await isFullyInStrip()).toBe(true);
  await expect(scrollLeft).toHaveAttribute("aria-disabled", "false");
});
