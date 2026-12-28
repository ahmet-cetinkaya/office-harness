// SPDX-License-Identifier: AGPL-3.0-or-later

// 0114: the ground under the floors of a project, and the board on the wall of
// a team floor with the names of its team and project. The board is a part of
// the drawing, so the tests read what the page writes into its picture.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import { pushStatus } from "./support/building-fixtures";
import { openOfficeWindow, sceneCanvas } from "./support/isometric-fixtures";
import { agent, officeScene } from "./support/window-fixtures";

const GARDEN = { id: "p-garden", name: "Garden", folder: "/work/garden" };
const TIDES = { id: "p-tides", name: "潮汐表", folder: "/work/tides" };
const PROJECTS = [GARDEN, TIDES];
const TEAMS = [
  { id: "t-tools", name: "Tooling", projectId: null },
  { id: "t-pay", name: "فريق الدفع", projectId: TIDES.id },
  { id: "t-web", name: "Ödeme ve Şifre", projectId: GARDEN.id },
];
const NAMES_FROM_THE_TOP = [
  { text: "Ödeme ve Şifre", direction: "ltr" },
  { text: "Garden", direction: "ltr" },
  { text: "فريق الدفع", direction: "rtl" },
  { text: "潮汐表", direction: "ltr" },
  { text: "Tooling", direction: "ltr" },
];
/** With the agent region open, the back wall has one window beside the lead room. */
const USUAL_WINDOW = { width: 1440, height: 900 };
/** Two widths of one window layout: only the first has room for the boards. */
const BOARDED_WINDOW = { width: 1200, height: 900 };
const UNBOARDED_WINDOW = { width: 1040, height: 900 };
/** The page scrolls by whole pixels, so a part of a pixel may stay outside. */
const WHOLE_DESK_RATIO = 0.99;
const NARROW_WINDOW = { width: 400, height: 900 };
const LONG_NAME = "Mobile and Offline Reading Team for Garden and Harbor Users";
/** Longer than any frame that a change could still ask for. */
const SETTLE_MS = 700;

interface WrittenName {
  text: string;
  direction: string;
}

const leadIdOf = (teamId: string): string => `lead-${teamId}`;

function treeOf(teams: typeof TEAMS): HierarchyTree {
  return {
    ceo: { id: "ceo", role: "ceo" },
    teams: teams.map(({ id, name, projectId }, index) => ({
      id,
      name,
      project_id: projectId,
      created_at: index + 1,
      lead: { id: leadIdOf(id), role: "lead" },
      members: [],
    })),
    unassigned: [],
  };
}

/** Records each text that the page writes with a 2D canvas. */
async function recordWrittenNames(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const recorder = window as unknown as { writtenNames: unknown[] };
    recorder.writtenNames = [];
    const original = CanvasRenderingContext2D.prototype.fillText;
    CanvasRenderingContext2D.prototype.fillText = function (text, x, y) {
      recorder.writtenNames.push({ text, direction: this.direction });
      original.call(this, text, x, y);
    };
  });
}

const writtenNames = (page: Page): Promise<WrittenName[]> =>
  page.evaluate(
    () => (window as unknown as { writtenNames: WrittenName[] }).writtenNames,
  );

const floorsWithBoard = (page: Page): Locator =>
  officeScene(page).locator("[data-floor][data-furniture*='wall-board']");

async function openTeams(page: Page, teams = TEAMS): Promise<void> {
  await recordWrittenNames(page);
  await openOfficeWindow(page, "scene", {
    agents: [
      agent("ceo", "Ada"),
      ...teams.map(({ id }) => agent(leadIdOf(id), `Lead ${id}`)),
    ],
    projects: PROJECTS,
    hierarchy: treeOf(teams),
  });
  await expect(sceneCanvas(page)).toBeVisible();
}

test("FR-005: at the usual window size each team floor has its names on a board, each in its direction of reading", async ({
  page,
}) => {
  await page.setViewportSize(USUAL_WINDOW);
  await openTeams(page);

  await expect.poll(() => writtenNames(page)).toEqual(NAMES_FROM_THE_TOP);
  await expect(floorsWithBoard(page)).toHaveCount(TEAMS.length);
});

test("FR-005: a name that is too long ends in an ellipsis", async ({
  page,
}) => {
  await page.setViewportSize(USUAL_WINDOW);
  await openTeams(page, [{ ...TEAMS[2], name: LONG_NAME }]);

  await expect
    .poll(async () => (await writtenNames(page))[0]?.text)
    .toMatch(/^Mobile.*…$/);
});

test("a narrow window has no board", async ({ page }) => {
  await page.setViewportSize(NARROW_WINDOW);
  await openTeams(page);

  await expect(officeScene(page).locator("[data-floor='t-web']")).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  await expect(floorsWithBoard(page)).toHaveCount(0);
  expect(await writtenNames(page)).toEqual([]);
});

const TALL_BUILDING = Array.from({ length: 10 }, (_, index) => ({
  id: `t-${index}`,
  name: `Team ${index}`,
  projectId: GARDEN.id,
}));

// Each case puts the desk at the edge of the view that the change moves it over.
for (const { change, from, to, edge } of [
  { change: "get", from: UNBOARDED_WINDOW, to: BOARDED_WINDOW, edge: "end" },
  { change: "lose", from: BOARDED_WINDOW, to: UNBOARDED_WINDOW, edge: "start" },
] as const) {
  test(`a focused desk stays in view at the width where the floors ${change} their boards`, async ({
    page,
  }) => {
    const boardsAt = (window: typeof from) =>
      window === BOARDED_WINDOW ? TALL_BUILDING.length : 0;
    await page.setViewportSize(from);
    await openTeams(page, TALL_BUILDING);
    await expect(floorsWithBoard(page)).toHaveCount(boardsAt(from));
    const desk = officeScene(page).getByRole("button", { name: /^Lead t-3/ });
    await desk.focus();
    await desk.evaluate(
      (element, block) => element.scrollIntoView({ block }),
      edge,
    );
    await expect(desk).toBeInViewport();

    await page.setViewportSize(to);

    await expect(floorsWithBoard(page)).toHaveCount(boardsAt(to));
    await expect(desk).toBeFocused();
    await expect(desk).toBeInViewport({ ratio: WHOLE_DESK_RATIO });
  });
}

test("SC-005: a scroll and a status write no name again, and a rename writes the new one", async ({
  page,
}) => {
  await page.setViewportSize(USUAL_WINDOW);
  await openTeams(page);
  await expect.poll(() => writtenNames(page)).toEqual(NAMES_FROM_THE_TOP);

  await officeScene(page)
    .locator("[data-floor='t-tools']")
    .scrollIntoViewIfNeeded();
  await pushStatus(page, leadIdOf("t-web"), "asleep");
  await expect(
    officeScene(page).getByRole("button", { name: /^Lead t-web.*asleep/ }),
  ).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  expect(await writtenNames(page)).toEqual(NAMES_FROM_THE_TOP);

  await page.evaluate(
    (tree) => {
      window.__mockCore.setHierarchy(tree);
      window.__mockCore.pushEvent({
        type: "hierarchy.changed",
        cause: "team.moved",
      });
    },
    treeOf([{ ...TEAMS[0], name: "Workshop" }, TEAMS[1], TEAMS[2]]),
  );
  await expect
    .poll(async () => (await writtenNames(page)).map(({ text }) => text))
    .toContain("Workshop");
});

test("FR-001, FR-002: a ground with a header holds the floors of each project, takes no press, and is hidden from assistive technology", async ({
  page,
}) => {
  await page.setViewportSize(USUAL_WINDOW);
  await openTeams(page);

  const frames = officeScene(page).locator("[data-project-frame]");
  const headers = officeScene(page).locator("[data-project-header]");
  await expect(headers).toHaveText([GARDEN.name, TIDES.name]);
  await expect(headers.first()).toHaveAttribute("aria-hidden", "true");
  for (const [frame, teamId] of [
    [frames.nth(0), "t-web"],
    [frames.nth(1), "t-pay"],
  ] as const) {
    await expect(frame).toHaveAttribute("aria-hidden", "true");
    await expect(frame).toHaveCSS("pointer-events", "none");
    const outer = (await frame.boundingBox())!;
    const floor = (await officeScene(page)
      .locator(`[data-floor='${teamId}']`)
      .boundingBox())!;
    expect(outer.y).toBeLessThan(floor.y);
    expect(outer.y + outer.height).toBeGreaterThan(floor.y + floor.height);
  }
});

test("FR-001: a project has a tint without a line, and a border in place of the tint with forced colors", async ({
  page,
}) => {
  await page.setViewportSize(USUAL_WINDOW);
  await openTeams(page);
  const frame = officeScene(page).locator("[data-project-frame]").first();

  await expect(frame).toHaveCSS("border-top-width", "0px");
  await expect(frame).not.toHaveCSS("background-color", "rgba(0, 0, 0, 0)");

  await page.emulateMedia({ forcedColors: "active" });
  await expect(frame).toHaveCSS("border-top-width", "1px");
  await expect(frame).toHaveCSS("border-top-style", "solid");
});
