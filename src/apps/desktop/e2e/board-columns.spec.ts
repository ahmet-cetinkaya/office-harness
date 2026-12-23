// SPDX-License-Identifier: AGPL-3.0-or-later

// The columns of the board keep a readable width, and the board scrolls
// sideways inside its own area (0027/FR-004).

import { expect, test, type Page } from "@playwright/test";
import { installMockCore } from "./support/mock-core";
import { openView } from "./support/navigation";

/** 17.5rem, the lowest width of a column. */
const COLUMN_MIN_PX = 280;
const NARROW = { width: 760, height: 700 };
const PHONE = { width: 360, height: 800 };
const VERY_WIDE = { width: 2400, height: 900 };

async function openBoard(
  page: Page,
  viewport: { width: number; height: number },
  lastStatus: "blocked" | "done" = "done",
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      board: [
        { title: "First", status: "todo", note: "" },
        { title: "Last", status: lastStatus, note: "" },
      ],
    },
  });
  await page.setViewportSize(viewport);
  await page.goto("/");
  await openView(page, "Tasks");
  await expect(card(page, "First")).toBeVisible();
}

const card = (page: Page, title: string) =>
  page.getByRole("button", { name: title, exact: true });

const boardArea = (page: Page) => page.locator("[data-board-columns]");

const columnWidths = (page: Page) =>
  boardArea(page)
    .locator("section")
    .evaluateAll((columns) =>
      columns.map((column) => column.getBoundingClientRect().width),
    );

const pageOverflow = (page: Page) =>
  page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);

/** True when the whole width of the card lies inside the board area. */
const isInBoardView = (page: Page, title: string) =>
  card(page, title).evaluate((button) => {
    const item = button.closest("li")!.getBoundingClientRect();
    const area = button
      .closest("[data-board-columns]")!
      .getBoundingClientRect();
    return item.left >= area.left - 1 && item.right <= area.right + 1;
  });

for (const viewport of [NARROW, PHONE]) {
  test(`at ${viewport.width} px the columns keep their width and only the board scrolls sideways`, async ({
    page,
  }) => {
    await openBoard(page, viewport);

    for (const width of await columnWidths(page)) {
      expect(width).toBeGreaterThanOrEqual(COLUMN_MIN_PX - 1);
    }
    expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
    const area = page.getByRole("region", { name: "Board columns" });
    await expect(area).toHaveAttribute("tabindex", "0");
    expect(
      await area.evaluate((node) => node.scrollWidth - node.clientWidth),
    ).toBeGreaterThan(0);
  });
}

test("a card that takes keyboard focus scrolls into view", async ({ page }) => {
  await openBoard(page, NARROW);
  expect(await isInBoardView(page, "Last")).toBe(false);

  await card(page, "First").focus();
  // Right goes column by column to the next card.
  await page.keyboard.press("ArrowRight");

  await expect(card(page, "Last")).toBeFocused();
  expect(await isInBoardView(page, "Last")).toBe(true);
  expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
});

test("a card that is partly outside scrolls fully into view when it takes keyboard focus", async ({
  page,
}) => {
  await openBoard(page, NARROW, "blocked");
  const area = boardArea(page);
  // The third column starts inside the area and ends outside it.
  expect(await isInBoardView(page, "Last")).toBe(false);
  expect(await area.evaluate((node) => node.scrollLeft)).toBe(0);

  await card(page, "First").focus();
  await page.keyboard.press("ArrowRight");

  await expect(card(page, "Last")).toBeFocused();
  await expect.poll(() => isInBoardView(page, "Last")).toBe(true);
  expect(await pageOverflow(page)).toBeLessThanOrEqual(0);
});

test("a card dragged to the edge scrolls the board", async ({ page }) => {
  await openBoard(page, NARROW);
  const area = boardArea(page);
  const box = (await area.boundingBox())!;

  await card(page, "First").hover();
  await page.mouse.down();
  await expect
    .poll(async () => {
      // A drag scrolls while the pointer keeps moving at the edge.
      await page.mouse.move(box.x + box.width - 8, box.y + 100);
      await page.mouse.move(box.x + box.width - 10, box.y + 100);
      return area.evaluate((node) => node.scrollLeft);
    })
    .toBeGreaterThan(0);
  await page.mouse.up();
});

test("a wide window shares the free room between the columns", async ({
  page,
}) => {
  await openBoard(page, VERY_WIDE);

  const widths = await columnWidths(page);
  expect(Math.min(...widths)).toBeGreaterThan(COLUMN_MIN_PX);
  expect(Math.max(...widths) - Math.min(...widths)).toBeLessThanOrEqual(1);
  await expect(page.getByRole("region", { name: "Board columns" })).toHaveCount(
    0,
  );
  await expect(boardArea(page)).not.toHaveAttribute("tabindex", "0");
});
