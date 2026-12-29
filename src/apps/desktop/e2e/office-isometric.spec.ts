// SPDX-License-Identifier: AGPL-3.0-or-later

// 0051, 0070, and 0072: the Office view shows the Isometric scene, or an
// error with "Try again" and a Report button and no building. The scene is checked on the mock's app version
// unless a test stores its own last view (spec A12); the
// desks are HTML over the canvas, so most checks need no pixels. A test that
// runs the speed check pauses the page's clock, so the result does not depend
// on how fast this computer draws in software.

import { expect, test, type Page } from "@playwright/test";
import { recordAnnouncements, spokenTexts } from "./support/announcements";
import {
  agentId,
  agentName,
  allDesks,
  company,
  deskOf,
  pushStatus,
  STATUS_WORDS,
} from "./support/building-fixtures";
import { FIRST_FRAME_LIMIT_MS } from "../src/shell/building/isometric/first-frame-watch";
import {
  countDrawnFrames,
  drawnFrameCount,
  expectSaidOnce,
  focusedDeskId,
  framesDrawnIn,
  keepDrawings,
  holdSceneCheck,
  isPlateShown,
  loseSceneContext,
  pauseClock,
  preparingText,
  recordLiveTexts,
  runClockUntil,
  sceneCanvas,
  sceneCheckCanvas,
  sceneError,
  setPageHidden,
  timesSaid,
} from "./support/isometric-fixtures";
import { openView } from "./support/navigation";
import {
  checkedUnavailable,
  MOCK_APP_VERSION,
  storedOfficeView,
} from "./support/mock-core";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRowWithStatus,
  expectNoViolations,
  item,
  LAST_VIEW_WRITE_MS,
  lastWrittenView,
  officeScene,
  openWindow,
  projectSwitcher,
  searchField,
  terminalInput,
} from "./support/window-fixtures";

const TWELVE_AGENTS = { teamSizes: [4, 4, 3], looseAgents: 0 };
const THIRTY_AGENTS = { teamSizes: [8, 8, 8], looseAgents: 5 };
const SC001_LIMIT_MS = 10_000;
const ERROR_LIMIT_MS = 2_000;
const NOTICE_TRIES = 10;
const IDLE_WINDOW_MS = 10_000;
/** A held check that ends well inside the limit of the Preparing state. */
const PB2_HOLD_MS = 1_500;
const SETTLE_MS = 1_000;
const MOTION_WINDOW_MS = 5_000;
const FRAME_TEST_LIMIT_MS = 60_000;
const MAX_MOTION_FRAMES_PER_SECOND = 12;
const STATUS_CHANGES = 20;
const CHANGED_AGENTS = 4;
const PHONE = { width: 360, height: 800 };
/** From the top of the heading to the bottom of a control on the same row. */
const HEADER_ROW_MAX_HEIGHT_PX = 48;
/** Tab passes Next waiting, then reaches the desk. */
const TABS_FROM_SEARCH_TO_DESK = 2;
/** The least text height on a plate, in CSS px (0051/FR-002). */
const PLATE_TEXT_MIN_PX = 11;
/** The layer of the focused desk, over every row (isometric-building). */
const FOCUSED_LAYER = 1001;
/** The least width of the mark around a focused desk, in CSS px. */
const MIN_FOCUS_OUTLINE_PX = 2;
const OPAQUE = 255;
const RGBA_CHANNELS = 4;
const TOO_SLOW_TEXT = "draws the 3D office too slowly";
const LOST_TEXT = "The 3D office stopped drawing";
const CANNOT_START_TEXT = "The 3D office cannot start on this computer";
const AVAILABLE_WRITTEN = `"scene_check":{"result":"available","reason":null,"app_version":"${MOCK_APP_VERSION}"}`;

const UNAVAILABLE_TOO_SLOW = storedOfficeView(checkedUnavailable("too_slow"));
const NOT_CHECKED = storedOfficeView(null);
const TOO_SLOW_WRITTEN = `"scene_check":{"result":"unavailable","reason":"too_slow","app_version":"${MOCK_APP_VERSION}"}`;
const CANNOT_START_WRITTEN = `"scene_check":{"result":"unavailable","reason":"cannot_start","app_version":"${MOCK_APP_VERSION}"}`;

function twelveAgents() {
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  return { agents, projects: [], hierarchy };
}

function thirtyAgents() {
  const { agents, hierarchy } = company(THIRTY_AGENTS);
  return { agents, projects: [], hierarchy };
}

const hasWritten = async (page: Page, text: string): Promise<boolean> =>
  (await lastWrittenView(page))?.includes(text) ?? false;

const isSceneShown = async (page: Page): Promise<boolean> =>
  (await sceneCanvas(page).count()) > 0;

/** The page gets no display frame, as a web view that never draws the scene. */
async function stopDisplayFrames(page: Page): Promise<void> {
  await page.addInitScript(() => {
    window.requestAnimationFrame = () => 0;
  });
}

/**
 * The page gets display frames until the speed check has drawn `frameCount`
 * frames, then none: each check frame reads one pixel back (D8).
 */
async function stopDisplayFramesAfterCheckFrames(
  page: Page,
  frameCount: number,
): Promise<void> {
  await page.addInitScript((allowedFrames) => {
    let checkFrames = 0;
    const requestFrame = window.requestAnimationFrame.bind(window);
    window.requestAnimationFrame = (callback) =>
      checkFrames >= allowedFrames ? 0 : requestFrame(callback);
    const prototypes = [
      WebGLRenderingContext.prototype,
      WebGL2RenderingContext.prototype,
    ] as unknown as Record<string, (...args: unknown[]) => unknown>[];
    for (const prototype of prototypes) {
      const readPixels = prototype.readPixels;
      prototype.readPixels = function (this: unknown, ...args: unknown[]) {
        checkFrames += 1;
        return readPixels.apply(this, args);
      };
    }
  }, frameCount);
}

const MASCOT_COMMANDS = [
  "claude",
  "codex",
  "gemini",
  "opencode",
  "pi",
  "other-program",
];

/** The scene is opaque in the middle of the box, so something is drawn there. */
const isPixelDrawn = (
  page: Page,
  box: { x: number; y: number; width: number; height: number } | null,
): Promise<boolean> =>
  sceneCanvas(page).evaluate(
    (canvas: HTMLCanvasElement, { point, channels, opaque }) => {
      const context = canvas.getContext("webgl2");
      if (context === null || point === null) return false;
      const area = canvas.getBoundingClientRect();
      const ratio = context.drawingBufferWidth / area.width;
      const x = Math.floor((point.x + point.width / 2 - area.left) * ratio);
      const y = Math.floor((point.y + point.height / 2 - area.top) * ratio);
      const color = new Uint8Array(channels);
      context.readPixels(
        x,
        context.drawingBufferHeight - y - 1,
        1,
        1,
        context.RGBA,
        context.UNSIGNED_BYTE,
        color,
      );
      return color[channels - 1] === opaque;
    },
    { point: box, channels: RGBA_CHANNELS, opaque: OPAQUE },
  );

const officeHeading = (page: Page) =>
  officeScene(page).getByRole("heading", { name: "Office building" });

/** The text of each row of the Floors list, from the top. */
async function floorsListRows(page: Page): Promise<string[]> {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("region", { name: "Floors" })
    .getByRole("listitem")
    .allInnerTexts();
}

/** The name and the status word on the plate of each desk, in reading order. */
async function plateTexts(
  page: Page,
): Promise<{ name: string; status: string }[]> {
  return allDesks(page).evaluateAll((desks) =>
    desks.map((desk) => ({
      name: desk.querySelector("[data-plate-name]")?.textContent ?? "",
      status: desk.querySelector("[data-plate-status]")?.textContent ?? "",
    })),
  );
}

async function floorLabels(page: Page): Promise<string[]> {
  return page
    .locator("[data-building-view] [role='group'][aria-label^='Floor ']")
    .evaluateAll((floors) =>
      floors.map((floor) => floor.getAttribute("aria-label") ?? ""),
    );
}

test("SC-001: the Office shows the scene, and a named agent opens in under 10 seconds", async ({
  page,
}) => {
  const startedAt = Date.now();
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();

  await searchField(page).fill(agentName(7));
  await deskOf(page, agentId(7)).click();
  await expect(terminalInput(page, agentName(7))).toBeFocused();
  expect(Date.now() - startedAt).toBeLessThan(SC001_LIMIT_MS);
});

test("SC-002: the plate names and status words and the floor labels of 12 agents in the scene equal the Organization view and the Floors list, which keeps its rows while the error shows", async ({
  page,
}) => {
  const office = twelveAgents();
  const statuses = Object.keys(STATUS_WORDS);
  await openWindow(page, {
    ...office,
    agents: office.agents.map((entry, index) => ({
      ...entry,
      status: statuses[index % statuses.length],
    })),
  });
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(12);
  const plates = await plateTexts(page);
  expect(plates).toHaveLength(12);
  const sceneFloors = (await floorLabels(page)).map((label) =>
    label.replace(/^Floor /, ""),
  );
  const listRows = await floorsListRows(page);
  expect(listRows).toHaveLength(sceneFloors.length);
  sceneFloors.forEach((label, index) =>
    expect(listRows[index]).toContain(label),
  );

  await openView(page, "Organization");
  for (const { name, status } of plates) {
    await expect(agentTreeRowWithStatus(page, name, status)).toHaveCount(1);
  }
  await openView(page, "Office");
  await expect(sceneCanvas(page)).toBeVisible();

  await loseSceneContext(page);
  await expect(sceneError(page)).toBeVisible();
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect(allDesks(page)).toHaveCount(0);
  expect(await floorLabels(page)).toEqual([]);
  expect(await floorsListRows(page)).toEqual(listRows);
});

test("SC-003: a scene set Unavailable shows the error, Try again, and Report this problem within 2 seconds, with 0 desks, in 10 of 10 tries", async ({
  context,
}) => {
  const office = twelveAgents();
  for (let attempt = 0; attempt < NOTICE_TRIES; attempt += 1) {
    const tab = await context.newPage();
    await openWindow(tab, { ...office, lastView: UNAVAILABLE_TOO_SLOW });
    await expect(sceneError(tab)).toContainText(TOO_SLOW_TEXT, {
      timeout: ERROR_LIMIT_MS,
    });
    await expect(tab.getByRole("button", { name: "Try again" })).toBeVisible();
    await expect(
      tab.getByRole("button", { name: "Report this problem" }),
    ).toBeVisible();
    await expect(allDesks(tab)).toHaveCount(0);
    await expect(sceneCanvas(tab)).toHaveCount(0);
    await tab.close();
  }
});

test("SC-003: Try again checks the scene again and shows it once it draws", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: UNAVAILABLE_TOO_SLOW });
  await expect(sceneError(page)).toBeVisible();
  await pauseClock(page);
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(preparingText(page)).toBeVisible();
  await expect(officeHeading(page)).toBeFocused();
  await runClockUntil(page, () => isSceneShown(page));
  await expect(sceneError(page)).toHaveCount(0);
});

test("FR-006: with no stored result the Office shows only Preparing, then the scene, and the pass is stored", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toHaveText("Preparing the 3D office.");
  await expect(allDesks(page)).toHaveCount(0);
  await pauseClock(page);
  await runClockUntil(page, () => isSceneShown(page));
  await expect(preparingText(page)).toHaveCount(0);
  await runClockUntil(page, () => hasWritten(page, AVAILABLE_WRITTEN));
});

test("FR-006: a page hidden during the check checks again once shown, and passes", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(sceneCheckCanvas(page)).toHaveCount(1);
  await pauseClock(page);
  await setPageHidden(page, true);
  await expect(sceneCheckCanvas(page)).toHaveCount(0);
  await setPageHidden(page, false);
  await runClockUntil(page, () => isSceneShown(page));
  await expect(sceneError(page)).toHaveCount(0);
  await runClockUntil(page, () => hasWritten(page, AVAILABLE_WRITTEN));
});

test("FR-005: a lost drawing context shows the error within 2 seconds, said once, and stores nothing", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await recordLiveTexts(page);
  await loseSceneContext(page);
  await expect(sceneError(page)).toContainText(LOST_TEXT, {
    timeout: ERROR_LIMIT_MS,
  });
  await expect(allDesks(page)).toHaveCount(0);
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expectSaidOnce(page, LOST_TEXT);
  // A write of the loss would come within one interval of the writer.
  await page.waitForTimeout(LAST_VIEW_WRITE_MS);
  expect(await lastWrittenView(page)).not.toContain('"result":"unavailable"');
});

test("SC-007: a scene that draws no frame within 2 seconds shows the error, and stores that it cannot start", async ({
  page,
}) => {
  await stopDisplayFrames(page);
  await openWindow(page, twelveAgents());
  await expect(sceneError(page)).toContainText(CANNOT_START_TEXT, {
    timeout: FIRST_FRAME_LIMIT_MS + ERROR_LIMIT_MS,
  });
  await expect(allDesks(page)).toHaveCount(0);
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect.poll(() => hasWritten(page, CANNOT_START_WRITTEN)).toBe(true);
});

test("FR-006: a check whose display frames stop after 2 frames ends at 2 seconds with the error and stores too slow", async ({
  page,
}) => {
  // On the paused clock the load time of the scene never reaches the limit
  // of the Preparing state (0070/D5, review N1).
  await page.clock.install();
  await stopDisplayFramesAfterCheckFrames(page, 2);
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await pauseClock(page);
  await runClockUntil(page, async () => (await sceneError(page).count()) > 0);
  await expect(sceneError(page)).toContainText(TOO_SLOW_TEXT);
  await expect(preparingText(page)).toHaveCount(0);
  await expect(allDesks(page)).toHaveCount(0);
  await expect.poll(() => hasWritten(page, TOO_SLOW_WRITTEN)).toBe(true);
});

test("FR-005: a lost drawing holds across a switch to another view, until Try again", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await loseSceneContext(page);
  await expect(sceneError(page)).toBeVisible();
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("link", { name: /^Needs you/ }).click();
  await expect(sceneError(page)).toHaveCount(0);
  await navigation.getByRole("link", { name: /^Office/ }).click();
  await expect(sceneError(page)).toContainText(LOST_TEXT);
  await expect(sceneCanvas(page)).toHaveCount(0);

  await pauseClock(page);
  await page.getByRole("button", { name: "Try again" }).click();
  await runClockUntil(page, () => isSceneShown(page));
});

test("FR-005: a desk with focus gives it to Try again when the scene is lost, and only the error is said", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await deskOf(page, agentId(3)).focus();
  await recordLiveTexts(page);
  await loseSceneContext(page);
  await expect(sceneError(page)).toBeVisible();
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Try again" })).toBeFocused();
  await expectSaidOnce(page, LOST_TEXT);
  expect(await timesSaid(page, "is gone.")).toBe(0);
});

test("FR-005: a scene lost while a desk was left earlier does not take the focus", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await deskOf(page, agentId(3)).focus();
  await searchField(page).focus();
  await loseSceneContext(page);
  await expect(sceneError(page)).toBeVisible();
  await expect(searchField(page)).toBeFocused();
});

test("PB-2: while the Office prepares, the check canvas has the size of the visible view, unclipped and not hidden, and the area then returns to the building's height", async ({
  page,
}) => {
  await holdSceneCheck(page, PB2_HOLD_MS, "check-passed");
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(sceneCheckCanvas(page)).toHaveCount(1);
  const measures = await sceneCheckCanvas(page).evaluate((canvas) => {
    const clip = canvas.parentElement!;
    const container = clip.parentElement!;
    const area = canvas.closest("[data-scroll-area]")!;
    const header = canvas
      .closest("[data-building-view]")!
      .querySelector("h1")!.parentElement!;
    const own = canvas.getBoundingClientRect();
    const clipBox = clip.getBoundingClientRect();
    const style = getComputedStyle(canvas);
    return {
      own: { width: own.width, height: own.height },
      clip: { width: clipBox.width, height: clipBox.height },
      view: {
        width: container.clientWidth,
        height:
          Math.min(area.clientHeight, window.innerHeight) - header.offsetHeight,
      },
      opacity: style.opacity,
      display: style.display,
      visibility: style.visibility,
    };
  });
  expect(measures.own.width).toBe(measures.view.width);
  expect(measures.own.height).toBeCloseTo(measures.view.height, 0);
  expect(measures.clip.width).toBeGreaterThanOrEqual(measures.own.width);
  expect(measures.clip.height).toBeGreaterThanOrEqual(measures.own.height);
  expect(measures.opacity).toBe("0.01");
  expect(measures.display).not.toBe("none");
  expect(measures.visibility).toBe("visible");

  // Once the scene shows, the container holds the building at its own height.
  await expect(sceneCanvas(page)).toBeVisible({ timeout: PB2_HOLD_MS * 2 });
  await expect(sceneCheckCanvas(page)).toHaveCount(0);
  const container = await page
    .locator("[data-isometric-building]")
    .evaluate((building) => ({
      minHeight: building.parentElement!.style.minHeight,
      height: building.parentElement!.scrollHeight,
      building: (building as HTMLElement).offsetHeight,
    }));
  expect(container.minHeight).toBe("");
  expect(Math.abs(container.height - container.building)).toBeLessThanOrEqual(
    1,
  );
});

test("FR-002: the plate text is at least 11 CSS px tall in the Isometric style", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(12);
  const sizes = await allDesks(page).evaluateAll((desks) =>
    desks.flatMap((desk) =>
      ["[data-plate-name]", "[data-plate-status]"].map((selector) =>
        parseFloat(getComputedStyle(desk.querySelector(selector)!).fontSize),
      ),
    ),
  );
  expect(sizes).toHaveLength(24);
  expect(Math.min(...sizes)).toBeGreaterThanOrEqual(PLATE_TEXT_MIN_PX);
});

/** "waiting for input" in the bold DejaVu Sans, one of the widest fonts. */
const WIDEST_STATUS_PX = 113.5;
/** The outline of a desk that needs the person, with its offset. */
const RING_PX = 4;

/** The free width between each two plates that stand side by side. */
async function gapsBetweenNeighbours(page: Page): Promise<number[]> {
  return page.locator("[data-sign='ring']").evaluateAll((plates) => {
    const boxes = plates.map((plate) => plate.getBoundingClientRect());
    return boxes.flatMap((box) =>
      boxes
        .filter(
          (next) =>
            next.left > box.left && Math.abs(next.top - box.top) <= box.height,
        )
        .map((next) => next.left - box.right),
    );
  });
}

test("FR-002: the longest status is whole on the plate also in a wide system font, and no ring touches the next one", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 740 });
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  await openWindow(page, {
    agents: agents.map((one) => ({ ...one, status: "waiting_for_input" })),
    projects: [],
    hierarchy,
    needsYou: agents.map(({ id }) => item(id, "waiting_for_input", 5_000)),
  });
  await expect(allDesks(page)).toHaveCount(12);
  const status = deskOf(page, agentId(0)).locator("[data-plate-status]");
  const measure = () =>
    status.evaluate((text) => {
      const plate = text.closest("[data-sign='ring']")!;
      return {
        isCut: text.scrollWidth > text.clientWidth,
        pastPlate:
          text.getBoundingClientRect().right -
          plate.getBoundingClientRect().right,
      };
    });
  const usual = await measure();
  expect(usual.isCut).toBe(false);
  expect(usual.pastPlate).toBeLessThan(0);

  // The width of that font, on a machine with any fonts.
  const spacing = await status.evaluate((text, wanted) => {
    const range = document.createRange();
    range.selectNodeContents(text);
    const usualWidth = range.getBoundingClientRect().width;
    return (wanted - usualWidth) / text.textContent!.length;
  }, WIDEST_STATUS_PX);
  await page.addStyleTag({
    content: `[data-plate-status] { letter-spacing: ${spacing}px }`,
  });
  const wide = await measure();
  expect(wide.isCut).toBe(false);
  expect(wide.pastPlate).toBeLessThan(0);

  // At 360 px each row has one desk, so neighbours need a wide window.
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect
    .poll(async () => (await gapsBetweenNeighbours(page)).length)
    .toBeGreaterThan(0);
  expect(Math.min(...(await gapsBetweenNeighbours(page)))).toBeGreaterThan(
    2 * RING_PX,
  );
});

test("FR-002: the plate of the desk in front shows on top, and the focused desk over all", async ({
  page,
}) => {
  await openWindow(page, thirtyAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  const layers = async () =>
    allDesks(page).evaluateAll((desks) =>
      desks.map((desk) => ({
        top: desk.getBoundingClientRect().top + window.scrollY,
        layer: Number(
          getComputedStyle(desk.parentElement!.parentElement!).zIndex,
        ),
      })),
    );
  const byTop = [...(await layers())].sort((a, b) => a.top - b.top);
  const back = byTop[0];
  const front = byTop[byTop.length - 1];
  expect(front.top).toBeGreaterThan(back.top);
  expect(front.layer).toBeGreaterThan(back.layer);

  await allDesks(page).first().focus();
  const focused = await allDesks(page)
    .first()
    .evaluate((desk) =>
      Number(getComputedStyle(desk.parentElement!.parentElement!).zIndex),
    );
  expect(focused).toBe(FOCUSED_LAYER);
});

test("FR-001: with no agent the header shows no style control and no Next waiting", async ({
  page,
}) => {
  await openWindow(page, { agents: [], projects: [] });
  await expect(officeHeading(page)).toBeVisible();
  await expect(page.getByRole("radio")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Next waiting" })).toHaveCount(
    0,
  );
});

test("SC-004: the keys reach each of 30 desks with the plate shown, Enter opens, Space selects", async ({
  page,
}) => {
  const office = thirtyAgents();
  await openWindow(page, office);
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(30);

  await searchField(page).focus();
  for (let stop = 0; stop < TABS_FROM_SEARCH_TO_DESK; stop += 1) {
    await page.keyboard.press("Tab");
  }
  const outline = await deskOf(page, (await focusedDeskId(page))!).evaluate(
    (desk) => {
      const style = getComputedStyle(desk);
      return { style: style.outlineStyle, width: style.outlineWidth };
    },
  );
  expect(outline.style).not.toBe("none");
  expect(Number.parseFloat(outline.width)).toBeGreaterThanOrEqual(
    MIN_FOCUS_OUTLINE_PX,
  );
  const visited = new Set<string>();
  // Floor by floor: Home, then Right to the end of the floor, then Page Down.
  for (;;) {
    await page.keyboard.press("Home");
    let current = await focusedDeskId(page);
    for (;;) {
      expect(current).not.toBeNull();
      visited.add(current!);
      expect(await isPlateShown(page, current!)).toBe(true);
      await page.keyboard.press("ArrowRight");
      const next = await focusedDeskId(page);
      if (next === current) break;
      current = next;
    }
    await page.keyboard.press("Home");
    const first = await focusedDeskId(page);
    await page.keyboard.press("PageDown");
    if ((await focusedDeskId(page)) === first) break;
  }
  expect(visited).toEqual(new Set(office.agents.map((entry) => entry.id)));

  await deskOf(page, agentId(10)).focus();
  await page.keyboard.press("Space");
  await expect(agentHeading(page)).toHaveText(new RegExp(agentName(10)));
  await expect(deskOf(page, agentId(10))).toBeFocused();
  await page.keyboard.press("Tab");
  expect(await focusedDeskId(page)).toBeNull();
  await page.keyboard.press("Shift+Tab");
  await expect(deskOf(page, agentId(10))).toBeFocused();
  await deskOf(page, agentId(4)).focus();
  await page.keyboard.press("Enter");
  await expect(terminalInput(page, agentName(4))).toBeFocused();
});

test("SC-005: 20 status changes give exactly 20 announcements in the scene", async ({
  page,
}) => {
  const { agents } = company({ teamSizes: [], looseAgents: 3 });
  await openWindow(page, { agents, projects: [] });
  await expect(sceneCanvas(page)).toBeVisible();
  await recordAnnouncements(page);
  const statuses = Object.keys(STATUS_WORDS);
  const expected: string[] = [];
  for (let change = 0; change < STATUS_CHANGES; change += 1) {
    const index = change % CHANGED_AGENTS;
    const round = Math.floor(change / CHANGED_AGENTS);
    const status = statuses[(round + 1) % statuses.length];
    expected.push(`${agentName(index)}, ${STATUS_WORDS[status]}`);
    await pushStatus(page, agentId(index), status);
    await expect.poll(() => spokenTexts(page)).toHaveLength(change + 1);
  }
  expect(await spokenTexts(page)).toEqual(expected);
});

test("SC-009: the scene draws 0 frames in 10 seconds with reduce motion on, and with the page hidden", async ({
  page,
}) => {
  test.setTimeout(FRAME_TEST_LIMIT_MS);
  await countDrawnFrames(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openWindow(page, thirtyAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expect.poll(() => drawnFrameCount(page)).toBeGreaterThan(0);
  await page.waitForTimeout(SETTLE_MS);
  expect(await framesDrawnIn(page, IDLE_WINDOW_MS)).toBe(0);

  // With motion on the scene draws again, so the hidden page is what stops it.
  await page.emulateMedia({ reducedMotion: "no-preference" });
  expect(await framesDrawnIn(page, SETTLE_MS)).toBeGreaterThan(0);
  await setPageHidden(page, true);
  await page.waitForTimeout(SETTLE_MS);
  expect(await framesDrawnIn(page, IDLE_WINDOW_MS)).toBe(0);
});

test("SC-009: with motion on, the scene draws, at most 12 frames per second", async ({
  page,
}) => {
  await countDrawnFrames(page);
  await openWindow(page, thirtyAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  const perSecond =
    (await framesDrawnIn(page, MOTION_WINDOW_MS)) / (MOTION_WINDOW_MS / 1_000);
  expect(perSecond).toBeGreaterThan(0);
  expect(perSecond).toBeLessThanOrEqual(MAX_MOTION_FRAMES_PER_SECOND);
});

test("a scroll draws the floors once more at its end, and then no frame follows", async ({
  page,
}) => {
  await countDrawnFrames(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openWindow(page, thirtyAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expect.poll(() => drawnFrameCount(page)).toBeGreaterThan(0);
  await page.waitForTimeout(SETTLE_MS);

  const before = await drawnFrameCount(page);
  const scrolledPx = await page
    .locator("[data-scroll-area]")
    .filter({ has: sceneCanvas(page) })
    .evaluate((area) => {
      area.scrollTop += 200;
      return area.scrollTop;
    });
  expect(scrolledPx).toBeGreaterThan(0);
  await page.waitForTimeout(SETTLE_MS);
  expect((await drawnFrameCount(page)) - before).toBe(2);
  expect(await framesDrawnIn(page, MOTION_WINDOW_MS)).toBe(0);
});

test("0005/SC-007 in Isometric: with reduce motion on, status changes draw, then no frame follows", async ({
  page,
}) => {
  test.setTimeout(FRAME_TEST_LIMIT_MS);
  await countDrawnFrames(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  const before = await drawnFrameCount(page);
  const statuses = Object.keys(STATUS_WORDS);
  for (let change = 0; change < STATUS_CHANGES; change += 1) {
    const index = change % CHANGED_AGENTS;
    await pushStatus(page, agentId(index), statuses[change % statuses.length]);
  }
  await expect.poll(() => drawnFrameCount(page)).toBeGreaterThan(before);
  await page.waitForTimeout(SETTLE_MS);
  expect(await framesDrawnIn(page, MOTION_WINDOW_MS)).toBe(0);
});

test("the scene draws the rooms: a pixel under a desk is drawn", async ({
  page,
}) => {
  await keepDrawings(page);
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  const desk = await deskOf(page, agentId(0)).boundingBox();
  const pixel = await sceneCanvas(page).evaluate(
    (canvas: HTMLCanvasElement, { point, channels }) => {
      const context = canvas.getContext("webgl2");
      if (context === null || point === null) return null;
      const area = canvas.getBoundingClientRect();
      const ratio = context.drawingBufferWidth / area.width;
      const x = Math.floor((point.x + point.width / 2 - area.left) * ratio);
      const y = Math.floor((point.y + point.height / 2 - area.top) * ratio);
      const color = new Uint8Array(channels);
      context.readPixels(
        x,
        context.drawingBufferHeight - y - 1,
        1,
        1,
        context.RGBA,
        context.UNSIGNED_BYTE,
        color,
      );
      return [...color];
    },
    { point: desk, channels: RGBA_CHANNELS },
  );
  // The canvas is clear where nothing is drawn, so an opaque pixel was drawn.
  expect(pixel).not.toBeNull();
  expect(pixel![RGBA_CHANNELS - 1]).toBe(OPAQUE);
});

test("0053/SC-007: six commands draw six mascots, and the scene is not blank at any desk", async ({
  page,
}) => {
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(error.message));
  await keepDrawings(page);
  const agents = MASCOT_COMMANDS.map((command, index) =>
    agent(agentId(index), agentName(index), "working", { command }),
  );
  await openWindow(page, { agents, projects: [] });
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(MASCOT_COMMANDS.length);
  await page.waitForTimeout(SETTLE_MS);

  const painted: boolean[] = [];
  for (let index = 0; index < MASCOT_COMMANDS.length; index += 1) {
    const box = await deskOf(page, agentId(index)).boundingBox();
    painted.push(await isPixelDrawn(page, box));
  }
  expect(painted).toEqual(MASCOT_COMMANDS.map(() => true));
  expect(problems).toEqual([]);
});

test("axe finds no serious violation in the header, the overlay, or the error", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expectNoViolations(page);

  await loseSceneContext(page);
  await expect(sceneError(page)).toBeVisible();
  await expectNoViolations(page);
});

test("FR-001: at 1440 CSS px beside the agent region, the header holds every control in one row", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(agentRegion(page)).toBeVisible();
  const heading = await page
    .getByRole("heading", { name: "Office building" })
    .boundingBox();
  expect(heading).not.toBeNull();
  for (const control of [
    projectSwitcher(page),
    searchField(page),
    page.getByRole("button", { name: "Next waiting" }),
  ]) {
    const box = await control.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.y + box!.height - heading!.y).toBeLessThanOrEqual(
      HEADER_ROW_MAX_HEIGHT_PX,
    );
  }
});

test("a 360 CSS px wide window has no side scroll and no cut-off control", async ({
  page,
}) => {
  await page.setViewportSize(PHONE);
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  const sideScrolls = await page.evaluate(() =>
    [
      document.scrollingElement,
      document.querySelector("[data-scroll-area]"),
    ].map((scroller) =>
      scroller === null ? null : scroller.scrollWidth - scroller.clientWidth,
    ),
  );
  expect(sideScrolls).toEqual([0, 0]);
  for (const control of [
    searchField(page),
    page.getByRole("button", { name: "Next waiting" }),
  ]) {
    const box = await control.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.x).toBeGreaterThanOrEqual(0);
    expect(box!.x + box!.width).toBeLessThanOrEqual(PHONE.width);
  }
});
