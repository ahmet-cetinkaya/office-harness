// SPDX-License-Identifier: AGPL-3.0-or-later

// The task page as a panel at the right of the board (0104).

import { expect, test } from "@playwright/test";
import { cardPage, openBoard, titleButton } from "./support/board-page";
import { openView } from "./support/navigation";

const CARD = { title: "Fix it", status: "todo" as const };
const HEIGHT = 800;
const PANEL_WIDTHS = [
  [900, 440],
  [959, 441],
  [960, 442],
  [1299, 598],
  [1300, 598],
  [1920, 620],
];
const FULL_PAGE_WIDTHS = [899, 760, 360];

const widthOf = async (box: Promise<{ width: number } | null>) =>
  Math.round((await box)?.width ?? 0);

for (const [windowWidth, panelWidth] of PANEL_WIDTHS) {
  test(`at ${windowWidth} px the page is a ${panelWidth} px panel beside the board (SC-001)`, async ({
    page,
  }) => {
    await openBoard(page, [CARD], {}, { width: windowWidth, height: HEIGHT });
    await titleButton(page, CARD.title).click();

    await expect(cardPage(page, CARD.title)).toBeVisible();
    const panel = await widthOf(
      page.locator("[data-region='card']").boundingBox(),
    );
    expect(Math.abs(panel - panelWidth)).toBeLessThanOrEqual(1);
    const board = await widthOf(
      page.locator("[data-region='middle']").boundingBox(),
    );
    expect(board).toBeGreaterThanOrEqual(359);
    await expect(page.locator("[data-region='agent']")).toBeHidden();
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
    ).toBe(true);
  });
}

for (const windowWidth of FULL_PAGE_WIDTHS) {
  test(`at ${windowWidth} px the page fills the window (SC-001)`, async ({
    page,
  }) => {
    await openBoard(page, [CARD], {}, { width: windowWidth, height: HEIGHT });
    await titleButton(page, CARD.title).click();

    await expect(cardPage(page, CARD.title)).toBeVisible();
    await expect(page.locator("[data-region='middle']")).toBeHidden();
    const panel = await widthOf(
      page.locator("[data-region='card']").boundingBox(),
    );
    expect(panel).toBe(windowWidth);
  });
}

test("closing the panel brings the agent region back (FR-001)", async ({
  page,
}) => {
  await openBoard(page, [CARD], {}, { width: 1440, height: HEIGHT });
  const agentRegion = page.locator("[data-region='agent']");
  const before = await widthOf(agentRegion.boundingBox());
  await titleButton(page, CARD.title).click();
  await expect(agentRegion).toBeHidden();

  await page.keyboard.press("Escape");

  await expect(cardPage(page)).toBeHidden();
  await expect(agentRegion).toBeVisible();
  expect(await widthOf(agentRegion.boundingBox())).toBe(before);
});

test("10 rounds of open and close keep the agent, its tab, and a typed setting (SC-002)", async ({
  page,
}) => {
  await openBoard(page, [CARD], {}, { width: 1440, height: HEIGHT });
  await openView(page, "Organization");
  await page.getByRole("treeitem", { name: /^Ada/ }).click();
  const agentRegion = page.locator("[data-region='agent']");
  await agentRegion.getByRole("tab", { name: "Settings" }).click();
  await agentRegion.getByText("Edit additions").click();
  await agentRegion.getByLabel("Flags").fill("--verbose");
  await openView(page, "Tasks");
  const before = await widthOf(agentRegion.boundingBox());

  for (let round = 0; round < 10; round += 1) {
    await titleButton(page, CARD.title).click();
    await expect(cardPage(page, CARD.title)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(cardPage(page)).toBeHidden();
  }

  await expect(
    agentRegion.getByRole("tab", { name: "Settings" }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(agentRegion.getByLabel("Flags")).toHaveValue("--verbose");
  expect(await widthOf(agentRegion.boundingBox())).toBe(before);
});
