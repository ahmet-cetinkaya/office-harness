// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import { CEO_PIN_MIN_HEIGHT } from "../src/shell/layout-mode";
import { openView } from "./support/navigation";
import { isPlateShown, openStyledWindow } from "./support/isometric-fixtures";
import type { StoredOfficeStyle } from "./support/mock-core";
import {
  agent,
  expectNoViolations,
  item,
  officeScene,
} from "./support/window-fixtures";

const SECOND_MS = 1_000;
const MEMBER_COLUMN_WIDTH = 141;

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

/** The styles the Floors list works in (0051/FR-004). */
const STYLES: StoredOfficeStyle[] = ["isometric", "flat"];

async function openCompany(
  page: Page,
  style: StoredOfficeStyle = "flat",
): Promise<void> {
  await openStyledWindow(page, style, {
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

for (const style of STYLES) {
  test(`a row scrolls to its floor and focuses the first desk of the floor, with its plate shown (${style})`, async ({
    page,
  }) => {
    await openCompany(page, style);

    await floorRow(page, /^1 · Backend/).click();

    await expect(
      floor(page, "1 · Backend").getByRole("button", { name: /^Bo/ }),
    ).toBeFocused();
    await expect(floor(page, "1 · Backend")).toBeInViewport();
    await expect.poll(() => isPlateShown(page, "agent-bo")).toBe(true);
  });
}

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
  await openStyledWindow(page, "flat", {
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
  await openStyledWindow(page, "flat", { agents: [], projects: [] });

  const row = floorRow(page, /^1 · CEO office/);
  await row.click();

  await expect(row).toBeFocused();
});

test("the lead office stands beside the member rows when a member column fits", async ({
  page,
}) => {
  await page.setViewportSize({ width: 700, height: 800 });
  await openCompany(page);

  const office = floor(page, "1 · Backend").getByText("Lead office");
  const lead = floor(page, "1 · Backend").getByRole("button", { name: /^Bo/ });
  const member = floor(page, "1 · Backend").getByRole("button", {
    name: /^Cy/,
  });
  const leadBox = await lead.boundingBox();
  const memberBox = await member.boundingBox();
  await expect(office).toBeVisible();
  expect(leadBox!.x + leadBox!.width).toBeLessThanOrEqual(memberBox!.x);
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

test("the desks per row follow the width of the region", async ({ page }) => {
  await page.setViewportSize({ width: 700, height: 800 });
  await openCompany(page);

  const desks = floor(page, "1 · Backend").locator("ul button[data-agent-id]");
  const tops = await desks.evaluateAll((buttons) =>
    buttons.map((button) => Math.round(button.getBoundingClientRect().top)),
  );
  // 700 px leaves (700 - 266) / 141 = 3 member columns beside the lead office.
  const firstRow = tops.filter((top) => top === tops[0]);
  expect(firstRow).toHaveLength(Math.floor((700 - 266) / MEMBER_COLUMN_WIDTH));
  expect(tops).toHaveLength(5);
});

test("the CEO floor stays at the top of the scroll area at the pin height and scrolls away 1 px under it", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await openCompany(page);
  const area = page.locator("[data-scroll-area]");
  const chrome = 720 - (await area.evaluate((element) => element.clientHeight));

  await page.setViewportSize({
    width: 1280,
    height: CEO_PIN_MIN_HEIGHT + chrome,
  });
  const ceoFloor = officeScene(page).locator("[data-floor='ceo']");
  await expect(ceoFloor).toHaveCSS("position", "sticky");

  await page.setViewportSize({
    width: 1280,
    height: CEO_PIN_MIN_HEIGHT - 1 + chrome,
  });
  await expect(ceoFloor).not.toHaveCSS("position", "sticky");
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
