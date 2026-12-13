// SPDX-License-Identifier: AGPL-3.0-or-later

// 0051: the Office view in the Isometric style. The scene is checked on the
// mock's app version unless a test stores its own last view (spec A12); the
// desks are HTML over the canvas, so most checks need no pixels. A test that
// runs the speed check pauses the page's clock, so the result does not depend
// on how fast this computer draws in software.

import { expect, test, type Page } from "@playwright/test";
import type { Agent, Project } from "../src/modules/agent/models/agent";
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
import { CHECK_DURATION_MS } from "../src/shell/building/isometric/scene-check";
import { chooseOption } from "./support/choice-field";
import {
  expectSaidOnce,
  focusedDeskId,
  isPlateShown,
  loseSceneContext,
  pauseClock,
  preparingText,
  recordLiveTexts,
  runClockUntil,
  sceneCanvas,
  sceneCheckCanvas,
  sceneNotice,
  setPageHidden,
  styleChoice,
} from "./support/isometric-fixtures";
import { MOCK_APP_VERSION, storedOfficeView } from "./support/mock-core";
import {
  agentHeading,
  agentRegion,
  expectNoViolations,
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
const NOTICE_LIMIT_MS = 2_000;
const NOTICE_TRIES = 10;
const RESTARTS = 5;
const ROUND_TRIPS = 5;
const IDLE_WINDOW_MS = 10_000;
const SETTLE_MS = 1_000;
const MOTION_WINDOW_MS = 5_000;
const FRAME_TEST_LIMIT_MS = 60_000;
const MAX_MOTION_FRAMES_PER_SECOND = 12;
const STATUS_CHANGES = 20;
const CHANGED_AGENTS = 4;
const PHONE = { width: 360, height: 800 };
/** From the top of the heading to the bottom of a control on the same row. */
const HEADER_ROW_MAX_HEIGHT_PX = 48;
/** Tab passes the style control and Next waiting, then reaches the desk. */
const TABS_FROM_SEARCH_TO_DESK = 3;
const TABS_FROM_STYLE_TO_DESK = 2;
/** The least text height on a plate, in CSS px (0051/FR-002). */
const PLATE_TEXT_MIN_PX = 11;
/** The layer of the focused desk, over every row (isometric-building). */
const FOCUSED_LAYER = 1001;
const OPAQUE = 255;
const RGBA_CHANNELS = 4;
const TOO_SLOW_TEXT = "draws it too slowly";
const LOST_TEXT = "its drawing stopped";
const CANNOT_START_TEXT = "it cannot start on this computer";
const FLAT_WRITTEN = '"office_style":"flat"';
const AVAILABLE_WRITTEN = `"scene_check":{"result":"available","reason":null,"app_version":"${MOCK_APP_VERSION}"}`;

const UNAVAILABLE_TOO_SLOW = storedOfficeView("isometric", {
  result: "unavailable",
  reason: "too_slow",
  app_version: MOCK_APP_VERSION,
});
const NOT_CHECKED = storedOfficeView("isometric", null);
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

/** Counts the display frames in which the page drew with WebGL, with no hook in the app. */
async function countDrawnFrames(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const counter = window as unknown as {
      displayFrame: number;
      drawnFrames: Set<number>;
    };
    counter.displayFrame = 0;
    counter.drawnFrames = new Set();
    const tick = () => {
      counter.displayFrame += 1;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
    const drawCalls = [
      "drawElements",
      "drawArrays",
      "drawElementsInstanced",
      "drawArraysInstanced",
    ];
    const prototypes = [
      WebGLRenderingContext.prototype,
      WebGL2RenderingContext.prototype,
    ] as unknown as Record<string, (...args: unknown[]) => unknown>[];
    for (const prototype of prototypes) {
      for (const name of drawCalls) {
        const original = prototype[name];
        if (typeof original !== "function") continue;
        prototype[name] = function (this: unknown, ...args: unknown[]) {
          counter.drawnFrames.add(counter.displayFrame);
          return original.apply(this, args);
        };
      }
    }
  });
}

const drawnFrameCount = (page: Page): Promise<number> =>
  page.evaluate(
    () => (window as unknown as { drawnFrames: Set<number> }).drawnFrames.size,
  );

/** The frames drawn in `windowMs` from now. */
async function framesDrawnIn(page: Page, windowMs: number): Promise<number> {
  const before = await drawnFrameCount(page);
  await page.waitForTimeout(windowMs);
  return (await drawnFrameCount(page)) - before;
}

/** Keeps the drawing of each WebGL canvas, so a test can read it after the frame. */
async function keepDrawings(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const original = HTMLCanvasElement.prototype.getContext;
    HTMLCanvasElement.prototype.getContext = function (
      this: HTMLCanvasElement,
      type: string,
      attributes?: Record<string, unknown>,
    ) {
      const kept = type.startsWith("webgl")
        ? { ...attributes, preserveDrawingBuffer: true }
        : attributes;
      return original.call(this, type, kept);
    } as typeof HTMLCanvasElement.prototype.getContext;
  });
}

/** The plate texts in the order the desks show, as a reader meets them. */
async function plateTexts(page: Page): Promise<string[]> {
  return allDesks(page).evaluateAll((desks) =>
    desks.map(
      (desk) =>
        `${desk.querySelector("[data-plate-name]")?.textContent} ${desk.querySelector("[data-plate-status]")?.textContent}`,
    ),
  );
}

const officeHeading = (page: Page) =>
  officeScene(page).getByRole("heading", { name: "Office building" });

async function floorLabels(page: Page): Promise<string[]> {
  return page
    .locator("[data-building-view] [role='group'][aria-label^='Floor ']")
    .evaluateAll((floors) =>
      floors.map((floor) => floor.getAttribute("aria-label") ?? ""),
    );
}

/** Chooses Flat and returns the last view the app then stores. */
async function chooseFlatAndReadStored(page: Page): Promise<string> {
  await styleChoice(page, "Flat").check();
  await expect.poll(() => hasWritten(page, FLAT_WRITTEN)).toBe(true);
  return String(await lastWrittenView(page));
}

test("SC-001: with no stored style the Office shows Isometric, and a named agent opens in under 10 seconds", async ({
  page,
}) => {
  const startedAt = Date.now();
  await openWindow(page, {
    ...twelveAgents(),
    lastView: storedOfficeView(null),
  });
  await expect(styleChoice(page, "Isometric")).toBeChecked();
  await expect(sceneCanvas(page)).toBeVisible();

  await searchField(page).fill(agentName(7));
  await deskOf(page, agentId(7)).click();
  await expect(terminalInput(page, agentName(7))).toBeFocused();
  expect(Date.now() - startedAt).toBeLessThan(SC001_LIMIT_MS);
});

test("SC-002: the plates and floor labels of 12 agents are equal and in the same order in both styles", async ({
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
  const isometricPlates = await plateTexts(page);
  const isometricFloors = await floorLabels(page);

  await styleChoice(page, "Flat").check();
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect(allDesks(page)).toHaveCount(12);
  expect(await plateTexts(page)).toEqual(isometricPlates);
  expect(await floorLabels(page)).toEqual(isometricFloors);
});

test("SC-003: a scene set Unavailable shows Flat and the notice within 2 seconds in 10 of 10 tries", async ({
  context,
}) => {
  const office = twelveAgents();
  for (let attempt = 0; attempt < NOTICE_TRIES; attempt += 1) {
    const tab = await context.newPage();
    await openWindow(tab, { ...office, lastView: UNAVAILABLE_TOO_SLOW });
    await expect(sceneNotice(tab)).toContainText(TOO_SLOW_TEXT, {
      timeout: NOTICE_LIMIT_MS,
    });
    await expect(allDesks(tab)).toHaveCount(12);
    await expect(sceneCanvas(tab)).toHaveCount(0);
    await tab.close();
  }
});

test("SC-003: Try again checks the scene again and shows it once it draws", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: UNAVAILABLE_TOO_SLOW });
  await expect(sceneNotice(page)).toBeVisible();
  await pauseClock(page);
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(preparingText(page)).toBeVisible();
  await expect(officeHeading(page)).toBeFocused();
  await runClockUntil(page, () => isSceneShown(page));
  await expect(sceneNotice(page)).toHaveCount(0);
});

test("SC-003: after the user chooses Flat, the notice shows 0 times in 5 restarts", async ({
  page,
  context,
}) => {
  const office = twelveAgents();
  await openWindow(page, { ...office, lastView: UNAVAILABLE_TOO_SLOW });
  await expect(sceneNotice(page)).toBeVisible();
  const stored = await chooseFlatAndReadStored(page);
  await expect(sceneNotice(page)).toHaveCount(0);
  await page.close();

  for (let restart = 0; restart < RESTARTS; restart += 1) {
    const reopened = await context.newPage();
    await openWindow(reopened, { ...office, lastView: stored });
    await expect(styleChoice(reopened, "Flat")).toBeChecked();
    await expect(allDesks(reopened)).toHaveCount(12);
    await expect(sceneNotice(reopened)).toHaveCount(0);
    await reopened.close();
  }
});

test("FR-006: with no stored result the Flat building shows Preparing, then the scene, and the pass is stored", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toHaveText("Preparing the scene.");
  await expect(allDesks(page)).toHaveCount(12);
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
  await expect(sceneNotice(page)).toHaveCount(0);
  await runClockUntil(page, () => hasWritten(page, AVAILABLE_WRITTEN));
});

test("FR-005: a lost drawing context shows Flat and the notice within 2 seconds, said once, and stores nothing", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await recordLiveTexts(page);
  await loseSceneContext(page);
  await expect(sceneNotice(page)).toContainText(LOST_TEXT, {
    timeout: NOTICE_LIMIT_MS,
  });
  await expect(allDesks(page)).toHaveCount(12);
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expectSaidOnce(page, LOST_TEXT);
  // A write of the loss would come within one interval of the writer.
  await page.waitForTimeout(LAST_VIEW_WRITE_MS);
  expect(await lastWrittenView(page)).not.toContain('"result":"unavailable"');
});

test("SC-007: a scene that draws no frame within 2 seconds shows Flat and the notice, and stores that it cannot start", async ({
  page,
}) => {
  await stopDisplayFrames(page);
  await openWindow(page, twelveAgents());
  await expect(sceneNotice(page)).toContainText(CANNOT_START_TEXT, {
    timeout: FIRST_FRAME_LIMIT_MS + NOTICE_LIMIT_MS,
  });
  await expect(allDesks(page)).toHaveCount(12);
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect.poll(() => hasWritten(page, CANNOT_START_WRITTEN)).toBe(true);
});

test("FR-006: a check whose display frames stop after 2 frames ends at 2 seconds with Flat and stores too slow", async ({
  page,
}) => {
  await stopDisplayFramesAfterCheckFrames(page, 2);
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await expect(sceneNotice(page)).toContainText(TOO_SLOW_TEXT, {
    timeout: CHECK_DURATION_MS + NOTICE_LIMIT_MS,
  });
  await expect(preparingText(page)).toHaveCount(0);
  await expect(allDesks(page)).toHaveCount(12);
  await expect.poll(() => hasWritten(page, TOO_SLOW_WRITTEN)).toBe(true);
});

test("FR-005: a lost drawing holds across a switch to another view, until Try again", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await loseSceneContext(page);
  await expect(sceneNotice(page)).toBeVisible();
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await navigation.getByRole("link", { name: /^Needs you/ }).click();
  await expect(sceneNotice(page)).toHaveCount(0);
  await navigation.getByRole("link", { name: /^Office/ }).click();
  await expect(sceneNotice(page)).toContainText(LOST_TEXT);
  await expect(sceneCanvas(page)).toHaveCount(0);

  await pauseClock(page);
  await page.getByRole("button", { name: "Try again" }).click();
  await runClockUntil(page, () => isSceneShown(page));
});

test("FR-005: a desk with focus keeps it when the scene is lost and Flat shows", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await deskOf(page, agentId(3)).focus();
  await loseSceneContext(page);
  await expect(sceneNotice(page)).toBeVisible();
  await expect(sceneCanvas(page)).toHaveCount(0);
  await expect(deskOf(page, agentId(3))).toBeFocused();
});

test("FR-006: a desk with focus keeps it when the check passes and the scene shows", async ({
  page,
}) => {
  await page.clock.install();
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await deskOf(page, agentId(3)).focus();
  await pauseClock(page);
  await runClockUntil(page, () => isSceneShown(page));
  await expect(deskOf(page, agentId(3))).toBeFocused();
});

test("FR-006: the check canvas adds nothing to the height of the scroll area", async ({
  page,
}) => {
  await page.clock.install();
  const { agents } = company({ teamSizes: [], looseAgents: 2 });
  await openWindow(page, { agents, projects: [], lastView: NOT_CHECKED });
  await expect(sceneCheckCanvas(page)).toHaveCount(1);
  await pauseClock(page);
  // The clip is what keeps a canvas taller than the Flat floors from growing the area.
  await expect(sceneCheckCanvas(page).locator("..")).toHaveCSS(
    "overflow",
    "clip",
  );
  const area = page.locator("[data-scroll-area]");
  const heightWithCheck = await area.evaluate(
    (element) => element.scrollHeight,
  );
  // A hidden page stops the check and removes its canvas, and the rest stays.
  await setPageHidden(page, true);
  await expect(sceneCheckCanvas(page)).toHaveCount(0);
  await expect(preparingText(page)).toBeVisible();
  const heightWithout = await area.evaluate((element) => element.scrollHeight);
  expect(heightWithCheck).toBe(heightWithout);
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
  await expect(styleChoice(page, "Isometric")).toHaveCount(0);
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
  await deskOf(page, agentId(4)).focus();
  await page.keyboard.press("Enter");
  await expect(terminalInput(page, agentName(4))).toBeFocused();
});

test("SC-005: 20 status changes give exactly 20 announcements in the Isometric style", async ({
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

test("SC-011: a round trip of the style keeps the project, the search, the agent, and the focused desk, 5 of 5", async ({
  page,
}) => {
  const projects: Project[] = [
    { id: "p-alpha", name: "Alpha", folder: "/work/alpha" },
    { id: "p-beta", name: "Beta", folder: "/work/beta" },
  ];
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  const inBeta: Agent[] = agents.map((entry) => ({
    ...entry,
    project_id: "p-beta",
  }));
  await openWindow(page, { agents: inBeta, projects, hierarchy });
  await expect(sceneCanvas(page)).toBeVisible();
  await chooseOption(projectSwitcher(page), { label: "Beta" });
  await searchField(page).fill("Agent");
  await deskOf(page, agentId(5)).focus();
  await page.keyboard.press("Space");
  await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
  await deskOf(page, agentId(3)).focus();

  for (let trip = 0; trip < ROUND_TRIPS; trip += 1) {
    await styleChoice(page, "Flat").check();
    await expect(sceneCanvas(page)).toHaveCount(0);
    await styleChoice(page, "Isometric").check();
    await expect(sceneCanvas(page)).toBeVisible();
    await expect(projectSwitcher(page)).toContainText("Beta");
    await expect(searchField(page)).toHaveValue("Agent");
    await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
    for (let stop = 0; stop < TABS_FROM_STYLE_TO_DESK; stop += 1) {
      await page.keyboard.press("Tab");
    }
    expect(await focusedDeskId(page)).toBe(agentId(3));
  }
});

test("SC-011: after the user chooses Flat and restarts, the Office shows Flat", async ({
  page,
  context,
}) => {
  const office = twelveAgents();
  await openWindow(page, office);
  await expect(sceneCanvas(page)).toBeVisible();
  const stored = await chooseFlatAndReadStored(page);
  await page.close();

  const reopened = await context.newPage();
  await openWindow(reopened, { ...office, lastView: stored });
  await expect(styleChoice(reopened, "Flat")).toBeChecked();
  await expect(sceneCanvas(reopened)).toHaveCount(0);
  await expect(allDesks(reopened)).toHaveCount(12);
});

test("axe finds no serious violation in the header, the overlay, or the notice", async ({
  page,
}) => {
  await openWindow(page, twelveAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await expectNoViolations(page);

  await loseSceneContext(page);
  await expect(sceneNotice(page)).toBeVisible();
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
    styleChoice(page, "Isometric"),
    styleChoice(page, "Flat"),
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
    styleChoice(page, "Isometric"),
    styleChoice(page, "Flat"),
    page.getByRole("button", { name: "Next waiting" }),
  ]) {
    const box = await control.boundingBox();
    expect(box).not.toBeNull();
    expect(box!.x).toBeGreaterThanOrEqual(0);
    expect(box!.x + box!.width).toBeLessThanOrEqual(PHONE.width);
  }
});
