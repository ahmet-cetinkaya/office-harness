// SPDX-License-Identifier: AGPL-3.0-or-later

// 0051 SC-006: Next waiting moves keyboard focus to the desks of the agents
// that need the user, in the order of Needs you, in the scene and in the
// Flat fallback.

import { expect, test, type Page } from "@playwright/test";
import type { OfficeSeed } from "./support/mock-core";
import {
  agentId,
  agentName,
  company,
  deskOf,
} from "./support/building-fixtures";
import {
  expectSaidOnce,
  focusedDeskId,
  isPlateShown,
  openOfficeWindow,
  recordLiveTexts,
} from "./support/isometric-fixtures";
import {
  agentHeading,
  item,
  searchField,
  statusBar,
} from "./support/window-fixtures";

/** Three team floors tall enough that the last one starts below the window. */
const TALL_OFFICE = { teamSizes: [12, 12, 12], looseAgents: 0 };
/** Desks on 3 floors, in the order of Needs you: the longest wait first. */
const WAITING_AGENTS = [2, 14, 30, 5, 33];
const WAIT_STEP_MS = 60_000;
const MIN_OUT_OF_VIEW = 2;
const SCROLLED_TOP = 200;
/** The first uses go through the button, the rest through the key N on a desk. */
const BUTTON_USES = 3;
const NOBODY_TEXT = "No agent needs you.";
const HIDDEN_TEXT =
  "No agent in the current project choice or search needs you.";

const nextWaitingButton = (page: Page) =>
  page.getByRole("button", { name: "Next waiting" });
const noWaitingText = (page: Page) => page.locator("[data-no-waiting]");

function waitingOffice(): OfficeSeed {
  const { agents, hierarchy } = company(TALL_OFFICE);
  const longest = WAITING_AGENTS.length * WAIT_STEP_MS;
  return {
    agents,
    projects: [],
    hierarchy,
    needsYou: WAITING_AGENTS.map((index, order) =>
      item(agentId(index), "waiting_for_input", longest - order * WAIT_STEP_MS),
    ),
  };
}

async function countOutOfView(page: Page): Promise<number> {
  const viewport = page.viewportSize();
  let outOfView = 0;
  for (const index of WAITING_AGENTS) {
    const box = await deskOf(page, agentId(index)).boundingBox();
    if (box === null || viewport === null || box.y > viewport.height) {
      outOfView += 1;
    }
  }
  return outOfView;
}

for (const shown of ["scene", "fallback"] as const) {
  test(`SC-006 (${shown}): 5 uses reach the 5 desks in the order of Needs you, and the 6th wraps, with 0 opens`, async ({
    page,
  }) => {
    await openOfficeWindow(page, shown, waitingOffice());
    await expect(deskOf(page, agentId(WAITING_AGENTS[0]))).toBeVisible();
    await expect(statusBar(page)).toContainText("Needs you: 5");
    const shownAtStart = await agentHeading(page).textContent();
    expect(await countOutOfView(page)).toBeGreaterThanOrEqual(MIN_OUT_OF_VIEW);

    const expectedOrder = [...WAITING_AGENTS, WAITING_AGENTS[0]];
    for (const [use, index] of expectedOrder.entries()) {
      if (use < BUTTON_USES) await nextWaitingButton(page).click();
      else await page.keyboard.press("n");
      await expect(deskOf(page, agentId(index))).toBeFocused();
      await expect.poll(() => isPlateShown(page, agentId(index))).toBe(true);
      await expect(page.locator("[data-focus-card]")).toContainText(
        agentName(index),
      );
    }

    expect(await agentHeading(page).textContent()).toBe(shownAtStart);
    await expect(statusBar(page)).toContainText("Needs you: 5");
  });

  test(`SC-006 (${shown}): with no item, Next waiting keeps the view and focus and says so once`, async ({
    page,
  }) => {
    const { agents, hierarchy } = company(TALL_OFFICE);
    await openOfficeWindow(page, shown, { agents, projects: [], hierarchy });
    await expect(deskOf(page, agentId(1))).toBeVisible();
    const area = page.locator("[data-scroll-area]");
    await area.evaluate(
      (element, top) => element.scrollTo(0, top),
      SCROLLED_TOP,
    );
    const topBefore = (await deskOf(page, agentId(1)).boundingBox())!.y;
    await recordLiveTexts(page);
    // A click would scroll the button into view, which the check must not count.
    await nextWaitingButton(page).focus();
    await page.keyboard.press("Enter");
    await expect(noWaitingText(page)).toHaveText(NOBODY_TEXT);
    await expect(nextWaitingButton(page)).toBeFocused();
    expect(await focusedDeskId(page)).toBeNull();
    // The message may grow the header, and the page then keeps the desks where they were.
    expect((await deskOf(page, agentId(1)).boundingBox())!.y).toBe(topBefore);
    await expectSaidOnce(page, NOBODY_TEXT);
  });

  test(`SC-006 (${shown}): items that the search hides give the hidden text once`, async ({
    page,
  }) => {
    await openOfficeWindow(page, shown, waitingOffice());
    await expect(deskOf(page, agentId(WAITING_AGENTS[0]))).toBeVisible();
    await searchField(page).fill(agentName(1));
    await expect(deskOf(page, agentId(1))).toBeVisible();
    await recordLiveTexts(page);
    await nextWaitingButton(page).click();
    await expect(noWaitingText(page)).toHaveText(HIDDEN_TEXT);
    await expectSaidOnce(page, HIDDEN_TEXT);
  });
}
