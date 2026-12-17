// SPDX-License-Identifier: AGPL-3.0-or-later

// 0032 SC-003 and SC-008: what the building shows in the scene. The keyboard
// and the announcements are in
// office-building-use.spec.ts; the modified 0005 criteria are in
// office-building-timed.spec.ts.

import { expect, test, type Page } from "@playwright/test";
import { CEO_PIN_MIN_HEIGHT } from "../src/shell/layout-mode";
import type { NeedsYouKind } from "../src/modules/needs-you/models/needs-you";
import {
  agentId,
  allDesks,
  CEO_ID,
  company,
  deskOf,
  floorOf,
} from "./support/building-fixtures";
import {
  agent,
  item,
  officeScene,
  openWindow,
  SECOND_MS,
} from "./support/window-fixtures";

const SAMPLES = 10;
const NEEDS_YOU_SAMPLES = 20;
/** 20 reloads of the scene take longer than the default test time. */
const SAMPLES_TEST_TIMEOUT_MS = 120_000;
const DESKTOP = { width: 1280, height: 720 };

const TEMP_ID = "agent-temp";

/** Five agents with items on three floors: the CEO floor, and two team floors. */
const NEEDS_YOU_KINDS: Array<[string, NeedsYouKind]> = [
  [agentId(0), "waiting_for_input"],
  [agentId(1), "bell"],
  [agentId(2), "failed"],
  [agentId(4), "permission_asked"],
  [agentId(5), "exited"],
];

test("SC-003: 5 desks on 3 floors show the signs, the text, and the counts of the Floors list in 20 of 20 samples", async ({
  page,
}) => {
  test.setTimeout(SAMPLES_TEST_TIMEOUT_MS);
  const { agents, hierarchy } = company({ teamSizes: [3, 3], looseAgents: 0 });
  await openWindow(page, {
    agents,
    projects: [],
    hierarchy,
    needsYou: NEEDS_YOU_KINDS.map(([id, kind]) =>
      item(id, kind, 5 * SECOND_MS),
    ),
  });
  const needsYouIds = NEEDS_YOU_KINDS.map(([id]) => id);

  for (let sample = 0; sample < NEEDS_YOU_SAMPLES; sample += 1) {
    await page.reload();
    await expect(allDesks(page)).toHaveCount(agents.length);
    await expect(officeScene(page).locator("[data-sign='bell']")).toHaveCount(
      5,
    );
    await expect(officeScene(page).locator("[data-sign='ring']")).toHaveCount(
      5,
    );

    for (const id of needsYouIds) {
      const desk = deskOf(page, id);
      await expect(desk.locator("[data-sign='bell']")).toHaveCount(1);
      await expect(desk.locator("[data-sign='ring']")).toHaveCount(1);
      await expect(desk).toHaveAccessibleName(
        /needs you, .+, waiting \d+ (s|min)/,
      );
      await desk.focus();
      await expect(page.locator("[data-focus-card]")).toContainText(
        /needs you, .+, waiting \d+ (s|min)/,
      );
    }
    await expect(deskOf(page, agentId(3)).locator("[data-sign]")).toHaveCount(
      0,
    );

    const rows = page
      .getByRole("navigation", { name: "Navigation" })
      .getByRole("region", { name: "Floors" })
      .getByRole("button");
    await expect(rows).toHaveText([
      /^3 · CEO office\s*1/,
      /^2 · Team 2\s*2/,
      /^1 · Team 1\s*2/,
    ]);
  }
});

test.describe("SC-008: the CEO floor, the project choice, and the sizes", () => {
  const PROJECTS = [
    { id: "project-alpha", name: "Alpha", folder: "/work/alpha" },
    { id: "project-beta", name: "Beta", folder: "/work/beta" },
  ];

  /** A CEO floor with a temp does not pin, so the pin tests leave it out. */
  function crowdedOffice({ hasCeoTemp = true } = {}) {
    const office = company({ teamSizes: [8, 8, 8], looseAgents: 2 });
    const agents = office.agents.map((entry) =>
      entry.id === CEO_ID ? { ...entry, project_id: PROJECTS[0].id } : entry,
    );
    const temp = agent(TEMP_ID, "Tempo", "working", {
      temp: { objective: "Help the CEO", creator: CEO_ID },
      project_id: PROJECTS[0].id,
    });
    return {
      agents: hasCeoTemp ? [...agents, temp] : agents,
      hierarchy: office.hierarchy,
    };
  }

  async function ceoFloorOffset(page: Page): Promise<number> {
    return page.evaluate(() => {
      const area = document.querySelector("[data-scroll-area]")!;
      area.scrollTop = area.scrollHeight;
      const ceo = document.querySelector("[data-floor='ceo']")!;
      // The CEO floor pins under the sticky card header (mockup).
      const header = document.querySelector(
        "[data-building-view] h1",
      )!.parentElement!;
      return (
        ceo.getBoundingClientRect().top - header.getBoundingClientRect().bottom
      );
    });
  }

  test("the CEO floor stays in view at the pin height and scrolls with the floors 1 px under it", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice({ hasCeoTemp: false });
    await page.setViewportSize(DESKTOP);
    await openWindow(page, { agents, projects: PROJECTS, hierarchy });
    const chrome =
      DESKTOP.height -
      (await page
        .locator("[data-scroll-area]")
        .evaluate((area) => area.clientHeight));

    for (let sample = 0; sample < SAMPLES; sample += 1) {
      await page.setViewportSize({
        width: DESKTOP.width,
        height: CEO_PIN_MIN_HEIGHT + chrome,
      });
      await expect.poll(() => ceoFloorOffset(page)).toBeCloseTo(0, 0);

      await page.setViewportSize({
        width: DESKTOP.width,
        height: CEO_PIN_MIN_HEIGHT - 1 + chrome,
      });
      await expect.poll(() => ceoFloorOffset(page)).toBeLessThan(-1);
    }
  });

  test("a CEO floor with a temp scrolls with the floors at the pin height", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice();
    await page.setViewportSize(DESKTOP);
    await openWindow(page, { agents, projects: PROJECTS, hierarchy });
    const chrome =
      DESKTOP.height -
      (await page
        .locator("[data-scroll-area]")
        .evaluate((area) => area.clientHeight));

    await page.setViewportSize({
      width: DESKTOP.width,
      height: CEO_PIN_MIN_HEIGHT + chrome,
    });
    await expect(page.locator("[data-pinned-label]")).toHaveCount(0);
    await expect.poll(() => ceoFloorOffset(page)).toBeLessThan(-1);
  });
});

test("a team of its lead and a temp still says that it has no members", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [1], looseAgents: 0 });
  const temp = agent(TEMP_ID, "Tempo", "working", {
    temp: { objective: "Check the docs", creator: agentId(1) },
  });
  await openWindow(page, {
    agents: [...agents, temp],
    projects: [],
    hierarchy,
  });

  const teamFloor = floorOf(page, "1 · Team 1");
  await expect(teamFloor.locator(`[data-agent-id="${TEMP_ID}"]`)).toBeVisible();
  await expect(teamFloor).toContainText("This team has no members.");
});
