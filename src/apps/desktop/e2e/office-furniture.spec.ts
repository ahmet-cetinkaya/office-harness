// SPDX-License-Identifier: AGPL-3.0-or-later

// 0064/T8: the furnished rooms of the Isometric Office, read from the
// `data-furniture` text of each floor (0064/D7), not from pixels. Where a
// check compares with the scene drawn without props, the window global that
// hides them is set on a second page (0064/A14).

import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type {
  ReservedPlaceKind,
  ScreenBox,
} from "../src/shell/building/isometric/isometric-layout";
import {
  agentId,
  agentName,
  allDesks,
  CEO_ID,
  company,
  deskOf,
  type CompanyShape,
} from "./support/building-fixtures";
import { chooseOption } from "./support/choice-field";
import {
  focusedDeskId,
  openWithoutProps,
  sceneCanvas,
} from "./support/isometric-fixtures";
import type { OfficeSeed } from "./support/mock-core";
import {
  item,
  officeScene,
  openWindow,
  projectSwitcher,
  searchField,
} from "./support/window-fixtures";

const TEAM_SIZE = 8;
/** 3 teams, a CEO, and 8 agents without a role (0064/SC-003). */
const SC003_SHAPE: CompanyShape = {
  teamSizes: [TEAM_SIZE, TEAM_SIZE, TEAM_SIZE],
  looseAgents: 8,
};
/** One team floor of 8 beside the CEO floor and a No team floor of 8. */
const SC001_SHAPE: CompanyShape = { teamSizes: [TEAM_SIZE], looseAgents: 8 };
const THIRTY_AGENTS: CompanyShape = {
  teamSizes: [TEAM_SIZE, TEAM_SIZE, TEAM_SIZE],
  looseAgents: 5,
};
const THIRTY = 30;

/** The kinds that each floor type shows at the cap of the building (0064/SC-001). */
const TEAM_FLOOR_KINDS = 4;
const CEO_FLOOR_KINDS = 2;
const NO_TEAM_FLOOR_KINDS = 3;
const LEAD_SLOT_PREFIX = "lead:";
const WALL_BOARD_KIND = "wall-board";

/**
 * The window beside the middle region holds the left and right regions at
 * 1300 CSS px and wider, so a middle region of a given width needs this much
 * more window.
 */
const SIDE_REGIONS_PX = 744;
const WIDE_REGION_PX = 1200;
const WIDE_REGION_AFTER_RESIZE_PX = 1250;
const MIDDLE_REGION_PX = 700;
const MIDDLE_REGION_AFTER_RESIZE_PX = 750;
const NARROW_WINDOW_PX = 336;
const WINDOW_HEIGHT_PX = 1080;
/** Tall enough that the whole building shows and no scroll moves a floor. */
const TALL_WINDOW_HEIGHT_PX = 3000;
const ZOOMED_WINDOW = { width: 720, height: TALL_WINDOW_HEIGHT_PX };
/** The browser zoom of 200 percent shrinks the window to half its CSS width. */
const ZOOM_200_PIXEL_RATIO = 2;
const RELOADS = 10;
const POINTER_POINTS = 20;
const SETTLE_POLLS = 20;
const SETTLE_WAIT_MS = 150;
const LONG_TEST_MS = 120_000;
const QUIET_MS = 1_000;
const FLOOR_SIGN_SELECTOR = "[data-floor] > h2";
const PLATE_SELECTOR = "button[data-agent-id] > span:not([data-scene-art])";
const SCROLL_AREA_SELECTOR = "[data-scroll-area]";
const BUILDING_SELECTOR = "[data-isometric-building]";
const WAITING_AGENTS = [2, 14, 25, 5, 20];
const WAIT_STEP_MS = 60_000;
const BUTTON_USES = 3;
/** The words that name a room prop; the accessibility tree has none of them. */
const PROP_WORDS = /cabinet|seating|water point|lamp|wall board/i;
const SITE_PROJECT = { id: "project-site", name: "Site", folder: "/work/site" };

/** A rectangle in CSS px from the top left of the building. */
type Box = ScreenBox;
type FloorTexts = Record<string, string>;

interface ReadProp {
  kind: string;
  slot: string;
  /** `left-out` or `hidden`, or null for a prop that shows. */
  mark: string | null;
}

/** What the layout of the app says about one floor, made by the app's own code. */
interface LaidFloor {
  id: string;
  text: string;
  props: { kind: string; slot: string; isVisible: boolean; screen: Box }[];
  reservedPlaces: { kind: ReservedPlaceKind; box: Box }[];
}

/** Makes the layout with the app's own code; see the script for why. */
const PLACES_SCRIPT = join(
  dirname(fileURLToPath(import.meta.url)),
  "support/furniture-places.ts",
);

function seedOf(shape: CompanyShape): OfficeSeed {
  const { agents, hierarchy } = company(shape);
  return { agents, projects: [], hierarchy };
}

function propsOf(text: string): ReadProp[] {
  return text
    .split(" ")
    .filter((entry) => entry !== "")
    .map((entry) => {
      const [name, mark = null] = entry.split("=");
      const [kind, slot] = name.split("@");
      return { kind, slot, mark };
    });
}

function shownKindsOf(text: string): Set<string> {
  return new Set(
    propsOf(text)
      .filter(({ mark }) => mark === null)
      .map(({ kind }) => kind),
  );
}

/** The `kind@slot` of every prop of the arrangement, marks and wall board left out. */
function roomPropNamesOf(text: string): string[] {
  return propsOf(text)
    .filter(({ kind }) => kind !== WALL_BOARD_KIND)
    .map(({ kind, slot }) => `${kind}@${slot}`)
    .sort();
}

const namesByFloor = (texts: FloorTexts): Record<string, string[]> =>
  Object.fromEntries(
    Object.entries(texts).map(([id, text]) => [id, roomPropNamesOf(text)]),
  );

function readFloorTexts(page: Page): Promise<FloorTexts> {
  return page
    .locator("[data-floor][data-furniture]")
    .evaluateAll((floors) =>
      Object.fromEntries(
        floors.map((floor) => [
          floor.getAttribute("data-floor") ?? "",
          floor.getAttribute("data-furniture") ?? "",
        ]),
      ),
    );
}

/** The texts once two reads a moment apart agree: a layout may follow a resize by a frame. */
async function settledTexts(page: Page): Promise<FloorTexts> {
  let previous = await readFloorTexts(page);
  for (let poll = 0; poll < SETTLE_POLLS; poll += 1) {
    await page.waitForTimeout(SETTLE_WAIT_MS);
    const current = await readFloorTexts(page);
    if (JSON.stringify(current) === JSON.stringify(previous)) return current;
    previous = current;
  }
  throw new Error("the arrangement of the floors did not settle");
}

const regionWidthOf = (page: Page): Promise<number> =>
  page.locator(SCROLL_AREA_SELECTOR).evaluate((region) => region.clientWidth);

/** Sizes the window so that the middle region is `region` CSS px wide, and waits for it. */
async function setRegionWidth(page: Page, region: number): Promise<void> {
  await page.setViewportSize({
    width: region + SIDE_REGIONS_PX,
    height: WINDOW_HEIGHT_PX,
  });
  await expect.poll(() => regionWidthOf(page)).toBe(region);
}

async function openOffice(
  page: Page,
  office: OfficeSeed,
  region = WIDE_REGION_PX,
): Promise<FloorTexts> {
  await page.setViewportSize({
    width: region + SIDE_REGIONS_PX,
    height: WINDOW_HEIGHT_PX,
  });
  await openWindow(page, office);
  await expect(sceneCanvas(page)).toBeVisible();
  return settledTexts(page);
}

/** A second page of the same window size, which draws the scene without props. */
async function openHiddenTwin(page: Page, office: OfficeSeed): Promise<Page> {
  const twin = await page.context().newPage();
  const size = page.viewportSize();
  if (size !== null) await twin.setViewportSize(size);
  await openWithoutProps(twin, office);
  await expect(sceneCanvas(twin)).toBeVisible();
  return twin;
}

function layoutOfPage(office: OfficeSeed, width: number): LaidFloor[] {
  const output = execFileSync("bun", [PLACES_SCRIPT], {
    input: JSON.stringify({
      office: { agents: office.agents, hierarchy: office.hierarchy },
      width,
      search: "",
    }),
    encoding: "utf8",
  });
  return JSON.parse(output) as LaidFloor[];
}

const buildingWidthOf = (page: Page): Promise<number> =>
  page.locator(BUILDING_SELECTOR).evaluate((root) => root.clientWidth);

function overlaps(first: Box, second: Box): boolean {
  return (
    first.left < second.left + second.width &&
    second.left < first.left + first.width &&
    first.top < second.top + second.height &&
    second.top < first.top + first.height
  );
}

test.describe("the arrangement of a floor at a middle region of 1200 CSS px", () => {
  test("SC-001: a team floor of 8 agents shows at least 4 new kinds", async ({
    page,
  }) => {
    const texts = await openOffice(page, seedOf(SC001_SHAPE));
    expect(shownKindsOf(texts["team-1"]).size).toBeGreaterThanOrEqual(
      TEAM_FLOOR_KINDS,
    );
  });

  test("SC-001: the CEO floor shows at least 2 new kinds", async ({ page }) => {
    const texts = await openOffice(page, seedOf(SC001_SHAPE));
    expect(shownKindsOf(texts.ceo).size).toBeGreaterThanOrEqual(
      CEO_FLOOR_KINDS,
    );
  });

  test("SC-001: the No team floor of 8 agents shows at least 3 new kinds", async ({
    page,
  }) => {
    const texts = await openOffice(page, seedOf(SC001_SHAPE));
    expect(shownKindsOf(texts["no-team"]).size).toBeGreaterThanOrEqual(
      NO_TEAM_FLOOR_KINDS,
    );
  });

  test("FR-004: the lead room of a team floor shows at least 1 prop", async ({
    page,
  }) => {
    const texts = await openOffice(page, seedOf(SC001_SHAPE));
    const leadProps = propsOf(texts["team-1"]).filter(
      ({ slot, mark }) => slot.startsWith(LEAD_SLOT_PREFIX) && mark === null,
    );
    expect(leadProps.length).toBeGreaterThanOrEqual(1);
  });

  test("FR-007: a team floor of 8 holds the wall board, and at 336 CSS px it holds none", async ({
    page,
  }) => {
    const wide = await openOffice(page, seedOf(SC001_SHAPE));
    const board = propsOf(wide["team-1"]).find(
      ({ kind }) => kind === WALL_BOARD_KIND,
    );
    expect(board?.mark).toBeNull();

    await page.setViewportSize({
      width: NARROW_WINDOW_PX,
      height: WINDOW_HEIGHT_PX,
    });
    await expect.poll(() => regionWidthOf(page)).toBe(NARROW_WINDOW_PX);
    const narrow = await settledTexts(page);
    expect(narrow["team-1"]).not.toBe("");
    expect(propsOf(narrow["team-1"]).map(({ kind }) => kind)).not.toContain(
      WALL_BOARD_KIND,
    );
  });
});

test.describe("the arrangement stays equal across the events of SC-003", () => {
  test.setTimeout(LONG_TEST_MS);

  test("SC-003: 10 reloads keep the arrangement of every floor", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));
    expect(Object.keys(first)).toHaveLength(5);
    expect(Object.values(first).every((text) => text !== "")).toBe(true);

    for (let reload = 0; reload < RELOADS; reload += 1) {
      await page.reload();
      await expect(sceneCanvas(page)).toBeVisible();
      expect(await settledTexts(page)).toEqual(first);
    }
  });

  test("SC-003: two windows of the same width show the same arrangement", async ({
    page,
  }) => {
    const office = seedOf(SC003_SHAPE);
    const first = await openOffice(page, office);
    const second = await page.context().newPage();
    await second.setViewportSize(page.viewportSize()!);
    await openWindow(second, office);
    await expect(sceneCanvas(second)).toBeVisible();

    expect(await settledTexts(second)).toEqual(first);
    expect(Object.values(first).every((text) => text !== "")).toBe(true);
  });

  test("SC-003: the light and the dark theme keep the same props in the same places", async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "light" });
    const light = await openOffice(page, seedOf(SC003_SHAPE));
    const groundOf = () =>
      page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    const lightGround = await groundOf();

    await page.emulateMedia({ colorScheme: "dark" });
    await expect.poll(groundOf).not.toBe(lightGround);

    expect(await settledTexts(page)).toEqual(light);
  });

  test("SC-003: a resize of the middle region from 1200 to 1250 and back keeps each room prop", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));

    await setRegionWidth(page, WIDE_REGION_AFTER_RESIZE_PX);
    expect(namesByFloor(await settledTexts(page))).toEqual(namesByFloor(first));

    await setRegionWidth(page, WIDE_REGION_PX);
    expect(namesByFloor(await settledTexts(page))).toEqual(namesByFloor(first));
  });

  test("SC-003: a resize of the middle region from 700 to 750 and back keeps each room prop", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE), MIDDLE_REGION_PX);
    const widthBefore = await buildingWidthOf(page);

    await setRegionWidth(page, MIDDLE_REGION_AFTER_RESIZE_PX);
    await expect.poll(() => buildingWidthOf(page)).toBeGreaterThan(widthBefore);
    expect(namesByFloor(await settledTexts(page))).toEqual(namesByFloor(first));

    await setRegionWidth(page, MIDDLE_REGION_PX);
    expect(namesByFloor(await settledTexts(page))).toEqual(namesByFloor(first));
  });

  test("FR-002: a resize that changes the columns and returns brings back the first arrangement", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));

    await setRegionWidth(page, MIDDLE_REGION_PX);
    const narrower = await settledTexts(page);
    expect(namesByFloor(narrower)).not.toEqual(namesByFloor(first));

    await setRegionWidth(page, WIDE_REGION_PX);
    expect(await settledTexts(page)).toEqual(first);
  });

  test("SC-003: a team deleted below keeps the arrangement of the floors that take new numbers", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));
    const floorLabelOf = (teamId: string) =>
      page.locator(`[data-floor="${teamId}"]`).getAttribute("aria-label");
    expect(await floorLabelOf("team-2")).toMatch(/^Floor 2\b/);
    expect(await floorLabelOf("team-3")).toMatch(/^Floor 3\b/);

    await page.evaluate(() => window.__mockCore.deleteTeamElsewhere("team-1"));
    await expect(page.locator('[data-floor="team-1"]')).toHaveCount(0);
    await expect(page.locator('[data-floor="team-2"]')).toHaveAttribute(
      "aria-label",
      /^Floor 1\b/,
    );
    await expect(page.locator('[data-floor="team-3"]')).toHaveAttribute(
      "aria-label",
      /^Floor 2\b/,
    );

    const after = await settledTexts(page);
    expect(after["team-2"]).toBe(first["team-2"]);
    expect(after["team-3"]).toBe(first["team-3"]);
  });

  test("SC-003: a rename of a team keeps its arrangement", async ({ page }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));
    const renamed = "Renamed team";

    await page.evaluate(
      (name) => window.__mockCore.renameTeamElsewhere("team-2", name),
      renamed,
    );
    await expect(page.locator('[data-floor="team-2"]')).toHaveAttribute(
      "aria-label",
      new RegExp(renamed),
    );

    expect((await settledTexts(page))["team-2"]).toBe(first["team-2"]);
  });

  test("SC-003: a search that narrows the floor and is cleared brings back the earlier look", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(SC003_SHAPE));

    await searchField(page).fill(agentName(2));
    await expect(allDesks(page)).toHaveCount(1);

    await searchField(page).fill("");
    await expect(allDesks(page)).toHaveCount(
      company(SC003_SHAPE).agents.length,
    );
    expect(await settledTexts(page)).toEqual(first);
  });
});

test.describe("the CEO floor and the empty office", () => {
  test("FR-001: the CEO floor keeps its props when the CEO is outside the search", async ({
    page,
  }) => {
    const first = await openOffice(
      page,
      seedOf({ teamSizes: [3], looseAgents: 0 }),
    );
    expect(roomPropNamesOf(first.ceo).length).toBeGreaterThanOrEqual(
      CEO_FLOOR_KINDS,
    );

    await searchField(page).fill(agentName(2));
    await expect(deskOf(page, CEO_ID)).toHaveCount(0);
    await expect(page.locator('[data-floor="ceo"]')).toBeAttached();

    expect(roomPropNamesOf((await settledTexts(page)).ceo)).toEqual(
      roomPropNamesOf(first.ceo),
    );
  });

  test("FR-001: the CEO floor keeps its props when the CEO is outside the project choice", async ({
    page,
  }) => {
    const { agents, hierarchy } = company({ teamSizes: [3], looseAgents: 0 });
    const inProject = agents.map((entry) =>
      entry.id === CEO_ID ? entry : { ...entry, project_id: SITE_PROJECT.id },
    );
    const office = { agents: inProject, projects: [SITE_PROJECT], hierarchy };
    const first = await openOffice(page, office);

    await chooseOption(projectSwitcher(page), { label: SITE_PROJECT.name });
    await expect(deskOf(page, CEO_ID)).toHaveCount(0);

    expect(roomPropNamesOf((await settledTexts(page)).ceo)).toEqual(
      roomPropNamesOf(first.ceo),
    );
  });

  test("an office with no agent shows the same floors as with props hidden, with no error", async ({
    page,
  }) => {
    const errors: string[] = [];
    const collect = (watched: Page) => {
      watched.on("pageerror", (error) => errors.push(error.message));
      watched.on("console", (message) => {
        if (message.type() === "error") errors.push(message.text());
      });
    };
    collect(page);
    const empty: OfficeSeed = {
      agents: [],
      projects: [],
      hierarchy: { ceo: null, teams: [], unassigned: [] },
    };
    await openOffice(page, empty);
    const twin = await openHiddenTwin(page, empty);
    collect(twin);

    const floorsOf = (watched: Page) =>
      watched
        .locator("[data-floor]")
        .evaluateAll((floors) =>
          floors.map((floor) => (floor as HTMLElement).innerText),
        );
    const shown = await floorsOf(page);
    expect(shown.length).toBeGreaterThanOrEqual(1);
    expect(shown).toEqual(await floorsOf(twin));
    await expect(page.getByText("The office has no agents yet.")).toBeVisible();
    expect(errors).toEqual([]);
  });
});

test.describe("an agent that joins a floor", () => {
  test("FR-002: redraws the scene once", async ({ page }) => {
    const office = seedOf(SC003_SHAPE);
    await page.addInitScript(() => {
      const counter = window as unknown as {
        displayFrame: number;
        rebuiltFrames: Set<number>;
      };
      counter.displayFrame = 0;
      counter.rebuiltFrames = new Set();
      const tick = () => {
        counter.displayFrame += 1;
        requestAnimationFrame(tick);
      };
      requestAnimationFrame(tick);
      // Each rebuild of the scene's content makes new meshes, which take new buffers.
      const original = WebGL2RenderingContext.prototype.createBuffer;
      WebGL2RenderingContext.prototype.createBuffer = function (
        this: WebGL2RenderingContext,
      ) {
        counter.rebuiltFrames.add(counter.displayFrame);
        return original.call(this);
      };
    });
    await openOffice(page, office);
    const rebuiltFrames = () =>
      page.evaluate(
        () =>
          (window as unknown as { rebuiltFrames: Set<number> }).rebuiltFrames
            .size,
      );
    await page.waitForTimeout(QUIET_MS);
    const before = await rebuiltFrames();
    const desksBefore = await allDesks(page).count();

    // The first agent without a role joins the second team, so a desk is added there.
    const joining = agentId(1 + 3 * TEAM_SIZE);
    await page.evaluate(
      (id) => window.__mockCore.moveAgentElsewhere(id, "team-2"),
      joining,
    );
    await expect(
      page.locator(`[data-floor="team-2"] [data-agent-id="${joining}"]`),
    ).toHaveCount(1);
    await page.waitForTimeout(QUIET_MS);

    expect(await allDesks(page).count()).toBe(desksBefore);
    expect((await rebuiltFrames()) - before).toBe(1);
  });
});

/** What a person who uses keys finds on the desks of a window, in order. */
interface KeyboardTour {
  visits: string[];
  tabStops: number;
  tabbableCount: number;
  accessibleTree: string;
  waitingOrder: string[];
}

async function tourOf(page: Page): Promise<KeyboardTour> {
  const building = page.locator(BUILDING_SELECTOR);
  const tabStops = await building
    .locator('button[data-agent-id][tabindex="0"]')
    .count();
  // The New agent button of each floor is a tab stop of its own, not a desk.
  const newAgentButtons = await building
    .getByRole("button", { name: "New agent" })
    .count();
  const tabbableCount =
    (await building
      .locator(
        'button:not([tabindex="-1"]), [tabindex="0"], a[href], input, select, textarea',
      )
      .count()) - newAgentButtons;
  const accessibleTree = await officeScene(page).ariaSnapshot();

  // Next waiting goes on from the desk with focus, so it comes first.
  const waitingOrder: string[] = [];
  const uses = WAITING_AGENTS.length + 1;
  for (let use = 0; use < uses; use += 1) {
    const previous = await focusedDeskId(page);
    if (use < BUTTON_USES) {
      await page.getByRole("button", { name: "Next waiting" }).click();
    } else {
      await page.keyboard.press("n");
    }
    await expect.poll(() => focusedDeskId(page)).not.toBe(previous);
    waitingOrder.push((await focusedDeskId(page)) ?? "none");
  }

  // The keys then walk the floors down from the top one, where the CEO sits.
  await deskOf(page, CEO_ID).focus();
  const visits: string[] = [];
  // Floor by floor: Home, then Right to the end of the floor, then Page Down.
  for (;;) {
    await page.keyboard.press("Home");
    let current = await focusedDeskId(page);
    const floorStart = current;
    for (;;) {
      visits.push(current ?? "none");
      await page.keyboard.press("ArrowRight");
      const next = await focusedDeskId(page);
      if (next === current) break;
      current = next;
    }
    await page.keyboard.press("Home");
    await page.keyboard.press("PageDown");
    if ((await focusedDeskId(page)) === floorStart) break;
  }
  return { visits, tabStops, tabbableCount, accessibleTree, waitingOrder };
}

function waitingOffice(): OfficeSeed {
  const longest = WAITING_AGENTS.length * WAIT_STEP_MS;
  return {
    ...seedOf(THIRTY_AGENTS),
    needsYou: WAITING_AGENTS.map((index, order) =>
      item(agentId(index), "waiting_for_input", longest - order * WAIT_STEP_MS),
    ),
  };
}

test("FR-006: with 30 agents the tree holds 0 props, one tab stop, the keys, and Next waiting as with props hidden", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_MS);
  const office = waitingOffice();
  const texts = await openOffice(page, office);
  await expect(allDesks(page)).toHaveCount(THIRTY);
  expect(Object.values(texts).some((text) => text !== "")).toBe(true);
  const twin = await openHiddenTwin(page, office);
  await expect(allDesks(twin)).toHaveCount(THIRTY);
  expect(Object.values(await readFloorTexts(twin)).join("")).toBe("");

  const withProps = await tourOf(page);
  const withoutProps = await tourOf(twin);

  expect(withProps.accessibleTree).not.toMatch(PROP_WORDS);
  expect(withProps.tabStops).toBe(1);
  expect(withProps.tabbableCount).toBe(1);
  expect(new Set(withProps.visits)).toEqual(
    new Set(company(THIRTY_AGENTS).agents.map(({ id }) => id)),
  );
  expect(withProps.waitingOrder).toEqual(
    [...WAITING_AGENTS, WAITING_AGENTS[0]].map(agentId),
  );
  expect(withProps).toEqual(withoutProps);
});

interface PointerReading {
  hoveredDesk: string | null;
  cursor: string | null;
  clickedDesk: string | null;
}

/** Hovers and clicks each point and notes the desk and the pointer shape there. */
async function readPointer(
  page: Page,
  points: { x: number; y: number }[],
): Promise<PointerReading[]> {
  const origin = await page.locator(BUILDING_SELECTOR).evaluate((root) => {
    const { left, top } = root.getBoundingClientRect();
    return { left, top };
  });
  // A click on a desk would open its agent and change the window, so the
  // listener notes the target and stops the click there.
  await page.evaluate(() => {
    const clicks: (string | null)[] = [];
    (window as unknown as { clicks: (string | null)[] }).clicks = clicks;
    document.addEventListener(
      "click",
      (event) => {
        const target = event.target as Element;
        clicks.push(
          target.closest("[data-agent-id]")?.getAttribute("data-agent-id") ??
            null,
        );
        event.preventDefault();
        event.stopPropagation();
      },
      true,
    );
  });
  const readings: PointerReading[] = [];
  for (const point of points) {
    const x = origin.left + point.x;
    const y = origin.top + point.y;
    await page.mouse.move(x, y);
    const hover = await page.evaluate(
      ([pointX, pointY]) => {
        const hit = document.elementFromPoint(pointX, pointY);
        return {
          hoveredDesk:
            hit?.closest("[data-agent-id]")?.getAttribute("data-agent-id") ??
            null,
          cursor: hit === null ? null : getComputedStyle(hit).cursor,
        };
      },
      [x, y],
    );
    await page.mouse.click(x, y);
    const clickedDesk = await page.evaluate(
      () =>
        (window as unknown as { clicks: (string | null)[] }).clicks.at(-1) ??
        null,
    );
    readings.push({ ...hover, clickedDesk });
  }
  return readings;
}

/** Points over the shown props of the layout: the centre of each, then points beside it. */
function pointsOver(floors: LaidFloor[]): { x: number; y: number }[] {
  const FRACTIONS = [0.5, 0.25, 0.75];
  const points = floors.flatMap(({ props }) =>
    props
      .filter(({ isVisible }) => isVisible)
      .flatMap(({ screen }) =>
        FRACTIONS.map((fraction) => ({
          x: screen.left + screen.width * fraction,
          y: screen.top + screen.height * 0.5,
        })),
      ),
  );
  return points.slice(0, POINTER_POINTS);
}

test.describe("on a tall window that shows the whole building", () => {
  test.use({ viewport: { width: 1440, height: TALL_WINDOW_HEIGHT_PX } });

  test("FR-006: 20 pointer points over props give the same desk and pointer shape as with props hidden", async ({
    page,
  }) => {
    test.setTimeout(LONG_TEST_MS);
    const office = seedOf(THIRTY_AGENTS);
    await openWindow(page, office);
    await expect(sceneCanvas(page)).toBeVisible();
    await settledTexts(page);
    const twin = await openHiddenTwin(page, office);

    const floors = layoutOfPage(office, await buildingWidthOf(page));
    const points = pointsOver(floors);
    expect(points).toHaveLength(POINTER_POINTS);

    const withProps = await readPointer(page, points);
    const withoutProps = await readPointer(twin, points);
    expect(withProps).toEqual(withoutProps);

    // The harness does find a desk where one stands.
    const [desk] = await deskCentresOf(page, 1);
    const [onDesk] = await readPointer(page, [desk.point]);
    expect(onDesk.hoveredDesk).toBe(desk.id);
    expect(onDesk.clickedDesk).toBe(desk.id);
  });
});

async function deskCentresOf(
  page: Page,
  count: number,
): Promise<{ id: string; point: { x: number; y: number } }[]> {
  return page.locator(BUILDING_SELECTOR).evaluate((root, wanted) => {
    const origin = root.getBoundingClientRect();
    return [...root.querySelectorAll("button[data-agent-id]")]
      .slice(0, wanted)
      .map((desk) => {
        const art = desk
          .querySelector("[data-scene-art]")!
          .getBoundingClientRect();
        return {
          id: desk.getAttribute("data-agent-id") ?? "",
          point: {
            x: art.left - origin.left + art.width / 2,
            y: art.top - origin.top + art.height / 2,
          },
        };
      });
  }, count);
}

test("FR-006: an axe scan of the Office view with props finds no violation that the scan without props lacks", async ({
  page,
}) => {
  const office = seedOf(THIRTY_AGENTS);
  await openOffice(page, office);
  const twin = await openHiddenTwin(page, office);

  const violationsOf = async (scanned: Page) => {
    const { violations } = await new AxeBuilder({ page: scanned }).analyze();
    return violations.flatMap(({ id, nodes }) =>
      nodes.map(({ target }) => `${id} ${JSON.stringify(target)}`),
    );
  };
  const withProps = await violationsOf(page);
  const withoutProps = await violationsOf(twin);

  expect(withProps.filter((entry) => !withoutProps.includes(entry))).toEqual(
    [],
  );
});

test.describe("at 200 percent zoom", () => {
  test.use({
    viewport: ZOOMED_WINDOW,
    deviceScaleFactor: ZOOM_200_PIXEL_RATIO,
  });

  test("FR-005: the props stay clear of every reserved place, the focus marks excepted for room props and the board", async ({
    page,
  }) => {
    const office = seedOf(SC001_SHAPE);
    await openWindow(page, office);
    await expect(sceneCanvas(page)).toBeVisible();
    const texts = await settledTexts(page);
    expect(await page.evaluate(() => window.devicePixelRatio)).toBe(
      ZOOM_200_PIXEL_RATIO,
    );

    const floors = layoutOfPage(office, await buildingWidthOf(page));
    expect(
      Object.fromEntries(floors.map(({ id, text }) => [id, text])),
    ).toEqual(texts);
    const placed = floors.flatMap(({ id, props }) =>
      props.map((prop) => ({ floor: id, ...prop })),
    );
    expect(placed.length).toBeGreaterThan(0);

    const overlay = await page.locator(BUILDING_SELECTOR).evaluate(
      (root, selectors) => {
        const origin = root.getBoundingClientRect();
        return selectors.flatMap((selector) =>
          [...root.querySelectorAll(selector)].map((element) => {
            const rect = element.getBoundingClientRect();
            return {
              left: rect.left - origin.left,
              top: rect.top - origin.top,
              width: rect.width,
              height: rect.height,
            };
          }),
        );
      },
      [PLATE_SELECTOR, FLOOR_SIGN_SELECTOR],
    );
    expect(overlay.length).toBeGreaterThan(0);

    const problems = floors.flatMap(({ id, props, reservedPlaces }) => {
      const reserved = reservedPlaces
        .filter(({ kind }) => kind !== "focus-mark")
        .map(({ box }) => box);
      return props.flatMap(({ kind, slot, screen }) =>
        [...reserved, ...overlay].some((place) => overlaps(screen, place))
          ? [`${id} ${kind}@${slot} covers a reserved place`]
          : [],
      );
    });
    expect(problems).toEqual([]);
  });
});
