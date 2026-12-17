// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import { openView } from "./support/navigation";
import {
  expectSaidOnce,
  focusedDeskId,
  isPlateShown,
  openOfficeWindow,
  recordLiveTexts,
  sceneError,
  timesSaid,
  type OfficeShown,
} from "./support/isometric-fixtures";
import {
  agent,
  expectNoViolations,
  item,
  officeScene,
} from "./support/window-fixtures";

const SECOND_MS = 1_000;

/** A CEO, an older team of Backend with two members, a newer team of Web. */
const TREE: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-backend",
      name: "Backend",
      project_id: null,
      created_at: 1,
      lead: { id: "agent-bo", role: "lead" },
      members: [
        { id: "agent-cy", role: "member" },
        { id: "agent-dee", role: "member" },
        { id: "agent-eli", role: "member" },
        { id: "agent-fay", role: "member" },
        { id: "agent-gus", role: "member" },
      ],
    },
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 2,
      lead: { id: "agent-hal", role: "lead" },
      members: [],
    },
  ],
  unassigned: [],
};

const AGENTS = [
  agent("agent-ceo", "Ada"),
  agent("agent-bo", "Bo"),
  agent("agent-cy", "Cy"),
  agent("agent-dee", "Dee"),
  agent("agent-eli", "Eli"),
  agent("agent-fay", "Fay"),
  agent("agent-gus", "Gus"),
  agent("agent-hal", "Hal"),
];

const floorsList = (page: Page): Locator =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("region", { name: "Floors" });

const floorRow = (page: Page, name: RegExp): Locator =>
  floorsList(page).getByRole("button", { name });

function floor(page: Page, label: string): Locator {
  return officeScene(page).getByRole("group", { name: `Floor ${label}` });
}

/** The error of a scene stored as not able to start (0072, table "Error by reason"). */
const CANNOT_START_TEXT =
  "The 3D office cannot start on this computer. Select Try again to check again, or report the problem.";
/** The uses of a row while the error shows (0072/SC-008). */
const ROW_USES = 10;

async function openCompany(
  page: Page,
  shown: OfficeShown = "scene",
): Promise<void> {
  await openOfficeWindow(page, shown, {
    agents: AGENTS,
    projects: [],
    hierarchy: TREE,
    needsYou: [
      item("agent-cy", "waiting_for_input", 5 * SECOND_MS),
      item("agent-dee", "waiting_for_input", 6 * SECOND_MS),
      item("agent-hal", "waiting_for_input", 7 * SECOND_MS),
    ],
  });
}

test("the Floors list names each floor from the top with its Needs you count", async ({
  page,
}) => {
  await openCompany(page);

  const rows = floorsList(page).getByRole("listitem");
  await expect(rows).toHaveText([
    /^3 · CEO office\s*0/,
    /^2 · Web\s*1/,
    /^1 · Backend\s*2/,
  ]);
  await expect(floorRow(page, /^1 · Backend/)).toHaveAccessibleName(
    "1 · Backend 2 need you",
  );
  await expectNoViolations(page);
});

test("a row scrolls to its floor and focuses the first desk of the floor, with its plate shown", async ({
  page,
}) => {
  await openCompany(page);

  await floorRow(page, /^1 · Backend/).click();

  await expect(
    floor(page, "1 · Backend").getByRole("button", { name: /^Bo/ }),
  ).toBeFocused();
  await expect(floor(page, "1 · Backend")).toBeInViewport();
  await expect.poll(() => isPlateShown(page, "agent-bo")).toBe(true);
});

test("0072/SC-008: while the error shows, each row keeps focus and says the error once", async ({
  page,
}) => {
  await openCompany(page, "error");
  await expect(sceneError(page)).toContainText(CANNOT_START_TEXT);
  await recordLiveTexts(page);

  const row = floorRow(page, /^1 · Backend/);
  for (let use = 1; use <= ROW_USES; use += 1) {
    await row.click();
    await expect(row).toBeFocused();
    expect(await focusedDeskId(page)).toBeNull();
    await expect.poll(() => timesSaid(page, CANNOT_START_TEXT)).toBe(use);
  }
  await page.waitForTimeout(SECOND_MS);
  expect(await timesSaid(page, CANNOT_START_TEXT)).toBe(ROW_USES);
});

test("0072/SC-008: a row clicked in another view shows the error and says it once in all", async ({
  page,
}) => {
  await openCompany(page, "error");
  await openView(page, "Templates");
  await recordLiveTexts(page);

  await floorRow(page, /^2 · Web/).click();

  await expect(sceneError(page)).toContainText(CANNOT_START_TEXT);
  await expect(officeScene(page).locator("[data-floor]")).toHaveCount(0);
  await expectSaidOnce(page, CANNOT_START_TEXT);
});

test("a row shows the Office view when another view shows", async ({
  page,
}) => {
  await openCompany(page);
  await openView(page, "Templates");

  await floorRow(page, /^2 · Web/).click();

  await expect(officeScene(page)).toBeVisible();
  await expect(
    floor(page, "2 · Web").getByRole("button", { name: /^Hal/ }),
  ).toBeFocused();
});

test("a floor with no desk sends focus to the first desk below it", async ({
  page,
}) => {
  await openOfficeWindow(page, "scene", {
    agents: [agent("agent-dee", "Dee")],
    projects: [],
  });

  await floorRow(page, /^1 · CEO office/).click();

  await expect(
    officeScene(page).getByRole("button", { name: /^Dee/ }),
  ).toBeFocused();
});

test("a floor with no desk and none below leaves focus on the row", async ({
  page,
}) => {
  await openOfficeWindow(page, "scene", { agents: [], projects: [] });

  const row = floorRow(page, /^1 · CEO office/);
  await row.click();

  await expect(row).toBeFocused();
});

test("the lead office stands above the member rows at 360 px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await openCompany(page);

  const lead = await floor(page, "1 · Backend")
    .getByRole("button", { name: /^Bo/ })
    .boundingBox();
  const member = await floor(page, "1 · Backend")
    .getByRole("button", { name: /^Cy/ })
    .boundingBox();
  expect(lead!.y + lead!.height).toBeLessThanOrEqual(member!.y);
});

test("a focus card stays inside the Office view at the right edge", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 800 });
  await openCompany(page);

  await floor(page, "1 · Backend").getByRole("button", { name: /^Cy/ }).focus();

  const card = await officeScene(page)
    .locator("[data-focus-card]")
    .boundingBox();
  const view = await officeScene(page).boundingBox();
  expect(card!.x).toBeGreaterThanOrEqual(view!.x);
  expect(card!.x + card!.width).toBeLessThanOrEqual(view!.x + view!.width);
});
