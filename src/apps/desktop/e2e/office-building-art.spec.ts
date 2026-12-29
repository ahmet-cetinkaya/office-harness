// SPDX-License-Identifier: AGPL-3.0-or-later

// The building in the scene (0005/FR-003, 0005/FR-007) and the one-row header
// of the Office view: the CEO floor stays in view, and an empty office adds
// its first agent through the menu of the CEO floor.

import { expect, test } from "@playwright/test";
import { company, deskOf } from "./support/building-fixtures";
import { openFilesAction, openView } from "./support/navigation";
import {
  agent,
  expectNoViolations,
  officeScene,
  openWindow,
} from "./support/window-fixtures";

const HEADER_ROW_MAX_HEIGHT = 48;
const SCROLL_DISTANCE = 300;
const PIN_TOLERANCE = 1;
const OFFICE = company({ teamSizes: [4, 4], looseAgents: 1 });

test("the header is one row with the project choice and the search, both still named", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openWindow(page, OFFICE);
  const heading = page.getByRole("heading", { name: "Office building" });
  const project = page.getByLabel("Project", { exact: true });
  const search = page.getByLabel("Search agents");

  await expect(heading).toBeVisible();
  await expect(project).toBeVisible();
  await expect(search).toBeVisible();
  const top = (await heading.boundingBox())?.y ?? 0;
  const searchBox = await search.boundingBox();
  const bottom = (searchBox?.y ?? 0) + (searchBox?.height ?? 0);
  expect(bottom - top).toBeLessThanOrEqual(HEADER_ROW_MAX_HEIGHT);
});

test("the CEO floor stays at the top of the scroll area while the other floors scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openWindow(page, OFFICE);
  const area = page.locator("[data-scroll-area]");
  const ceoFloor = page.locator("[data-floor='ceo']");

  await area.evaluate(
    (node, distance) => node.scrollTo(0, distance),
    SCROLL_DISTANCE,
  );

  // The CEO floor pins under the sticky card header (mockup).
  const header = page.locator("[data-building-view] h1").locator("..");
  const headerBox = await header.boundingBox();
  const areaTop = (headerBox?.y ?? 0) + (headerBox?.height ?? 0);
  const ceoTop = (await ceoFloor.boundingBox())?.y ?? Number.NaN;
  expect(Math.abs(ceoTop - areaTop)).toBeLessThanOrEqual(PIN_TOLERANCE);
});

test("an empty office adds its first agent through the floor menu, and its CEO office is not a button", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  const scene = officeScene(page);

  await expect(scene.getByText("The office has no agents yet.")).toBeVisible();
  await expect(scene.getByRole("button", { name: "CEO office" })).toHaveCount(
    0,
  );
  await expect(scene.getByRole("button", { name: "New agent" })).toHaveCount(0);
  await scene.getByRole("group", { name: /^Floor/ }).click({ button: "right" });
  await page.getByRole("menuitem", { name: "New agent", exact: true }).click();
  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
});

test("the scene meets the contrast and name rules in both themes", async ({
  page,
}) => {
  await openWindow(page, { agents: [agent("agent-1", "Ada")] });
  for (const colorScheme of ["dark", "light"] as const) {
    await page.emulateMedia({ colorScheme });
    await expect(deskOf(page, "agent-1")).toBeVisible();
    await expectNoViolations(page);
  }
});

test("a view opens at its top, wherever the view before it was scrolled", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 500 });
  await openWindow(page, OFFICE);
  const area = page.locator("[data-scroll-area]");
  const scrollTop = () => area.evaluate((node) => node.scrollTop);
  const scrollToEnd = () =>
    area.evaluate((node) => {
      node.scrollTop = node.scrollHeight;
      return node.scrollTop;
    });
  await expect(page.locator("[data-floor='ceo']")).toBeVisible();

  await openView(page, "Settings");
  await expect(page.getByRole("heading", { name: "Settings" })).toBeVisible();
  expect(await scrollToEnd()).toBeGreaterThan(0);
  await openView(page, "Office");
  await expect(page.locator("[data-floor='ceo']")).toBeVisible();
  expect(await scrollTop()).toBe(0);

  expect(await scrollToEnd()).toBeGreaterThan(0);
  await openView(page, "Settings");
  await expect(page.getByRole("heading", { name: "Settings" })).toBeVisible();
  expect(await scrollTop()).toBe(0);
});

test("the files of an agent that shows alone open at their top", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 300 });
  await openWindow(page, OFFICE);
  const area = page.locator("[data-scroll-area]");
  await openView(page, "Organization");
  await expect(page.getByRole("treeitem").first()).toBeVisible();
  const scrolled = await area.evaluate((node) => {
    node.scrollTop = node.scrollHeight;
    return node.scrollTop;
  });
  expect(scrolled).toBeGreaterThan(0);
  await page
    .getByRole("treeitem", { name: /^[^,]+, / })
    .last()
    .click();
  await expect(area).toBeHidden();

  await openFilesAction(page);
  await expect(page.getByRole("region", { name: "Files" })).toBeVisible();

  const { place, room } = await area.evaluate((node) => ({
    place: node.scrollTop,
    room: node.scrollHeight - node.clientHeight,
  }));
  expect(room).toBeGreaterThan(0);
  expect(place).toBe(0);
});
