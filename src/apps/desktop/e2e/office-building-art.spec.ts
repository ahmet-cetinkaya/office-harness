// SPDX-License-Identifier: AGPL-3.0-or-later

// The picture of the building (0032/FR-001, 0005/FR-003, 0005/FR-007) and the
// one-row header of the Office view: the art is drawn, the characters are big
// enough to read, the CEO floor stays in view, and an empty office offers the
// action that creates an agent.

import { expect, test } from "@playwright/test";
import {
  agentId,
  company,
  deskOf,
  openFlatWindow,
} from "./support/building-fixtures";
import {
  agent,
  expectNoViolations,
  officeScene,
} from "./support/window-fixtures";

const HEADER_ROW_MAX_HEIGHT = 48;
const MIN_CHARACTER_HEIGHT = 80;
const SCROLL_DISTANCE = 300;
const PIN_TOLERANCE = 1;
const OFFICE = company({ teamSizes: [4, 4], looseAgents: 1 });

test("the header is one row with the project choice and the search, both still named", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openFlatWindow(page, OFFICE);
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

test("each floor draws its wall with windows, and each desk its desk and a character at least 80 px tall", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openFlatWindow(page, OFFICE);
  const scene = officeScene(page);

  await expect(scene.locator("[data-wall]").first()).toBeVisible();
  await expect(scene.locator("[data-plant]").first()).toBeVisible();
  await expect(scene.locator("[data-desk-art]").first()).toBeVisible();
  const character = deskOf(page, agentId(0)).locator(".character");
  const height = (await character.boundingBox())?.height ?? 0;
  expect(height).toBeGreaterThanOrEqual(MIN_CHARACTER_HEIGHT);
});

test("the CEO floor stays at the top of the scroll area while the other floors scroll", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await openFlatWindow(page, OFFICE);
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

test("an empty office offers New agent, and its CEO office is not a button", async ({
  page,
}) => {
  await openFlatWindow(page, { agents: [] });
  const scene = officeScene(page);

  await expect(scene.getByText("The office has no agents yet.")).toBeVisible();
  await expect(scene.getByRole("button", { name: "CEO office" })).toHaveCount(
    0,
  );
  await scene.getByRole("button", { name: "New agent" }).click();
  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
});

test("the scene meets the contrast and name rules in both themes", async ({
  page,
}) => {
  await openFlatWindow(page, { agents: [agent("agent-1", "Ada")] });
  for (const colorScheme of ["dark", "light"] as const) {
    await page.emulateMedia({ colorScheme });
    await expect(deskOf(page, "agent-1")).toBeVisible();
    await expectNoViolations(page);
  }
});

test("with reduce motion on, the art holds no running animation", async ({
  page,
}) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openFlatWindow(page, OFFICE);
  await expect(page.locator("[data-wall]").first()).toBeVisible();

  const running = await page.evaluate(
    () =>
      document
        .getAnimations()
        .filter((animation) => animation.playState === "running").length,
  );
  expect(running).toBe(0);
});
