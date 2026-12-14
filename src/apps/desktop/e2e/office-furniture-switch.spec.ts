// SPDX-License-Identifier: AGPL-3.0-or-later

// 0064/D7, A14: the floors carry a read-only `data-furniture` text of their
// room props, and a window global that tests set before the page loads shows
// the scene without props, with the text empty.

import { expect, test, type Page } from "@playwright/test";
import { company } from "./support/building-fixtures";
import { openWithoutProps, sceneCanvas } from "./support/isometric-fixtures";
import { openWindow } from "./support/window-fixtures";

const TEAM_SIZE = 8;
const PROP_PAIR = /^[a-z-]+@[a-z0-9:/-]+/;
const FLOOR_SELECTOR = "[data-floor][data-furniture]";
/** The wall board of 0064/D12 as it reads when it shows: no `=left-out` after it. */
const SHOWN_BOARD = /(^| )wall-board@back-wall:second-strip( |$)/;
const BOARD_VIEWPORT = { width: 1920, height: 1080 };

function officeSeed() {
  const { agents, hierarchy } = company({
    teamSizes: [TEAM_SIZE],
    looseAgents: 0,
  });
  return { agents, projects: [], hierarchy };
}

function furnitureTexts(page: Page): Promise<string[]> {
  return page
    .locator(FLOOR_SELECTOR)
    .evaluateAll((floors) =>
      floors.map((floor) => floor.getAttribute("data-furniture") ?? ""),
    );
}

test("a floor lists its room props as kind@slot pairs in data-furniture", async ({
  page,
}) => {
  await openWindow(page, officeSeed());
  await expect(sceneCanvas(page)).toBeVisible();

  const texts = await furnitureTexts(page);
  expect(texts.length).toBeGreaterThan(0);
  expect(texts.some((text) => PROP_PAIR.test(text))).toBe(true);
});

test.describe("on a window wide enough for 3 window strips on a team floor", () => {
  // The middle region reaches the cap of the building, 1128 px (0064/D12).
  test.use({ viewport: BOARD_VIEWPORT });

  test("a team floor of 8 lists the wall board that shows in place of its second window strip", async ({
    page,
  }) => {
    await openWindow(page, officeSeed());
    await expect(sceneCanvas(page)).toBeVisible();

    const texts = await furnitureTexts(page);
    expect(texts.some((text) => SHOWN_BOARD.test(text))).toBe(true);
  });
});

test("the window global that hides the props empties data-furniture on every floor", async ({
  page,
}) => {
  await openWithoutProps(page, officeSeed());
  await expect(sceneCanvas(page)).toBeVisible();

  const texts = await furnitureTexts(page);
  expect(texts.length).toBeGreaterThan(0);
  expect(texts.every((text) => text === "")).toBe(true);
});
