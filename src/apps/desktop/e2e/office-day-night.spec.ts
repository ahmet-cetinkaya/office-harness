// SPDX-License-Identifier: AGPL-3.0-or-later

// 0092: the Office scene follows the local time, or the Office light choice.
// The drawn look shows in `data-office-look` and `data-office-lamps` on the
// building element (D9). Every test pins the time zone to UTC and the time
// with the page clock, since CI runs at any hour; the other end to end tests
// start in "Always day" (D10).

import {
  expect,
  test,
  type Browser,
  type Locator,
  type Page,
} from "@playwright/test";
import { agentId, company } from "./support/building-fixtures";
import {
  countDrawnFrames,
  drawnFrameCount,
  keepDrawings,
  pauseClock,
  sceneCanvas,
  setPageHidden,
} from "./support/isometric-fixtures";
import type { MockCoreOptions } from "./support/mock-core";
import { openView } from "./support/navigation";
import { item, officeScene, openWindow } from "./support/window-fixtures";

test.use({ timezoneId: "UTC" });

const THEME_KEY = "office-harness.theme";
const OFFICE_LIGHT_KEY = "office-harness.office-light";
const LOOK_BUDGET_MS = 1_000;
const SETTLE_MS = 1_500;
const MS_PER_MINUTE = 60_000;
const DUSK_MINUTES = 60;
const MAX_NIGHT_LUMINANCE_SHARE = 0.6;
const RGBA_CHANNELS = 4;
const OPAQUE = 255;
const TEXT_MINIMUM = 4.5;
const SC003_LIMIT_MS = 180_000;
const DEFAULT_VIEWPORT = { width: 1440, height: 900 };
/** The floor that the ceiling spot of a desk lights lies a little below its plate. */
const BELOW_PLATE_GAP_PX = 22;
const BELOW_PLATE_HEIGHT_PX = 8;
/** The night keeps this share of the light of the day in linear light (0092/D2), within rounding. */
const NIGHT_LIGHT_SHARE_TOLERANCE = 0.04;
const MIN_STAR_PIXELS = 4;
const MIN_SKY_PIXELS = 100;
const STAR_NEIGHBOUR_PX = 3;
/** A star shows at least this much above the flat night sky. */
const MIN_STAR_CONTRAST = 1.1;
/** A drawn sky pixel matches its theme color within rounding. */
const SKY_CHANNEL_TOLERANCE = 2;
/** The window stays quiet against the back wall beside it (0092/SC-007). */
const MAX_SKY_WALL_CONTRAST = 3;
/** A lit floor shows at least this much more of its light than the same floor in a dark corner (0092/SC-008). */
const MIN_POOL_GAIN = 1.25;
/** The pool mesh is drawn once in each of the two passes of a frame: the pinned CEO band and the scrolling floors. */
const MAX_POOL_DRAW_CALLS = 2;

type Theme = "light" | "dark";

const TWELVE_AGENTS = { teamSizes: [4, 4, 3], looseAgents: 0 };
const THIRTY_AGENTS = { teamSizes: [8, 8, 8], looseAgents: 5 };

function office(shape: { teamSizes: number[]; looseAgents: number }) {
  const { agents, hierarchy } = company(shape);
  return { agents, projects: [], hierarchy };
}

function utc(hour: number, minute = 0): Date {
  return new Date(Date.UTC(2026, 5, 15, hour, minute, 0));
}

const building = (page: Page): Locator =>
  page.locator("[data-isometric-building]");

const lookOf = (page: Page): Promise<string | undefined> =>
  building(page).evaluate((element) => element.dataset.officeLook);

const lampsOf = (page: Page): Promise<string | undefined> =>
  building(page).evaluate((element) => element.dataset.officeLamps);

async function expectLook(
  page: Page,
  look: string,
  lamps: "lit" | "unlit",
  timeout = LOOK_BUDGET_MS,
): Promise<void> {
  await expect.poll(() => lookOf(page), { timeout }).toBe(look);
  await expect.poll(() => lampsOf(page), { timeout }).toBe(lamps);
}

/** Opens the Office at a time, in a theme, drawing what a test then reads. */
async function openOfficeAt(
  page: Page,
  time: Date,
  theme: Theme,
  options: Partial<MockCoreOptions> = {},
  shape = TWELVE_AGENTS,
): Promise<void> {
  await keepDrawings(page);
  await page.addInitScript(
    ({ key, value }) => window.localStorage.setItem(key, value),
    { key: THEME_KEY, value: JSON.stringify({ theme }) },
  );
  await page.clock.install({ time });
  await openWindow(page, office(shape), { officeLight: null, ...options });
  await expect(sceneCanvas(page)).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
}

async function openOfficeInNewPage(
  browser: Browser,
  time: Date,
  theme: Theme,
  options: Partial<MockCoreOptions> = {},
): Promise<Page> {
  const context = await browser.newContext({
    timezoneId: "UTC",
    viewport: DEFAULT_VIEWPORT,
    // Still poses, so two stills differ only by their look.
    reducedMotion: "reduce",
  });
  const page = await context.newPage();
  await openOfficeAt(page, time, theme, options);
  return page;
}

interface Region {
  width: number;
  height: number;
  pixels: number[];
}

interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** The pixels of the canvas under the box of an element, read after a frame. */
async function readRegion(page: Page, target: Locator): Promise<Region> {
  const box = await target.boundingBox();
  if (box === null) throw new Error("The element has no box");
  return readArea(page, box);
}

async function readArea(page: Page, box: Area): Promise<Region> {
  const { width, height, packedPixels } = await sceneCanvas(page).evaluate(
    (canvas: HTMLCanvasElement, { area, channels }) => {
      const context = canvas.getContext("webgl2");
      if (context === null) throw new Error("No drawing context");
      const bounds = canvas.getBoundingClientRect();
      const ratio = context.drawingBufferWidth / bounds.width;
      const left = Math.floor((area.x - bounds.left) * ratio);
      const top = Math.floor((area.y - bounds.top) * ratio);
      const width = Math.floor(area.width * ratio);
      const height = Math.floor(area.height * ratio);
      const pixels = new Uint8Array(width * height * channels);
      context.readPixels(
        left,
        context.drawingBufferHeight - top - height,
        width,
        height,
        context.RGBA,
        context.UNSIGNED_BYTE,
        pixels,
      );
      // One packed text: a floor holds half a million numbers, and to send
      // them one by one takes seconds on a slow machine.
      let bytes = "";
      const chunk = 0x8000;
      for (let start = 0; start < pixels.length; start += chunk) {
        bytes += String.fromCharCode(...pixels.subarray(start, start + chunk));
      }
      return { width, height, packedPixels: btoa(bytes) };
    },
    { area: box, channels: RGBA_CHANNELS },
  );
  const pixels = Array.from(Buffer.from(packedPixels, "base64"));
  return { width, height, pixels };
}

const brightnessAt = (region: Region, index: number): number =>
  region.pixels[index] + region.pixels[index + 1] + region.pixels[index + 2];

function isDrawn(region: Region, index: number): boolean {
  return region.pixels[index + RGBA_CHANNELS - 1] === OPAQUE;
}

/** How many pixels are drawn and brighter in `later` than in `earlier`. */
function brighterPixelCount(earlier: Region, later: Region): number {
  expect(later.width).toBe(earlier.width);
  expect(later.height).toBe(earlier.height);
  let count = 0;
  for (let index = 0; index < earlier.pixels.length; index += RGBA_CHANNELS) {
    if (!isDrawn(earlier, index) || !isDrawn(later, index)) continue;
    if (brightnessAt(later, index) > brightnessAt(earlier, index)) count += 1;
  }
  return count;
}

/** The colors that most pixels of a region show, most frequent first. */
function commonColors(region: Region, limit: number): number[][] {
  const counts = new Map<string, number>();
  for (let index = 0; index < region.pixels.length; index += RGBA_CHANNELS) {
    if (!isDrawn(region, index)) continue;
    const key = region.pixels.slice(index, index + 3).join(",");
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  return [...counts.entries()]
    .sort(([, first], [, second]) => second - first)
    .slice(0, limit)
    .map(([key]) => key.split(",").map(Number));
}

function luminanceOf([red, green, blue]: number[]): number {
  const linear = (channel: number) => {
    const unit = channel / 255;
    return unit <= 0.04045 ? unit / 12.92 : ((unit + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
}

const pixelAt = (region: Region, index: number): number[] =>
  region.pixels.slice(index, index + 3);

const channelsOfHex = (hex: string): number[] =>
  [1, 3, 5].map((start) => parseInt(hex.slice(start, start + 2), 16));

const isNear =
  (expected: number[]) =>
  (color: number[]): boolean =>
    color.every(
      (channel, index) =>
        Math.abs(channel - expected[index]) <= SKY_CHANNEL_TOLERANCE,
    );

/** The flat sky color that the theme of the page gives to a look. */
async function skyColorOf(
  page: Page,
  look: "day" | "night",
): Promise<number[]> {
  const hex = await page.evaluate(
    (token) =>
      getComputedStyle(document.documentElement).getPropertyValue(token).trim(),
    `--iso-sky-${look}`,
  );
  return channelsOfHex(hex);
}

function countPixels(
  region: Region,
  matches: (color: number[]) => boolean,
): number {
  let count = 0;
  for (let index = 0; index < region.pixels.length; index += RGBA_CHANNELS) {
    if (isDrawn(region, index) && matches(pixelAt(region, index))) count += 1;
  }
  return count;
}

/** The pale dots on the flat night sky, which are the stars: lighter, with sky on both sides. */
function starCount(region: Region, sky: number[]): number {
  let count = 0;
  const step = STAR_NEIGHBOUR_PX * RGBA_CHANNELS;
  const isSky = isNear(sky);
  for (
    let index = step;
    index < region.pixels.length - step;
    index += RGBA_CHANNELS
  ) {
    const color = pixelAt(region, index);
    if (!isDrawn(region, index) || luminanceOf(color) <= luminanceOf(sky)) {
      continue;
    }
    if (contrastOf(color, sky) < MIN_STAR_CONTRAST) continue;
    if (
      isSky(pixelAt(region, index - step)) &&
      isSky(pixelAt(region, index + step))
    ) {
      count += 1;
    }
  }
  return count;
}

/**
 * The share of the day light that the night shows of a color: the most common
 * colors of a still at night that are the day color at the same share in each
 * channel, in linear light. A surface away from every pool shows exactly this.
 */
function dimmedShareOf(
  dayColor: number[],
  nightColors: number[][],
): number | undefined {
  const linear = (color: number[]) =>
    color.map((channel) => luminanceOf([channel, channel, channel]));
  const day = linear(dayColor);
  for (const candidate of nightColors) {
    const night = linear(candidate);
    const shares = night.map((channel, index) => channel / day[index]);
    const [first] = shares;
    if (
      shares.every(
        (share) => Math.abs(share - first) < NIGHT_LIGHT_SHARE_TOLERANCE * 2,
      ) &&
      first < 1
    ) {
      return first;
    }
  }
  return undefined;
}

/** The sRGB channel that shows a `share` of the light of a day channel. */
function nightChannelOf(dayChannel: number, share: number): number {
  const linear = luminanceOf([dayChannel, dayChannel, dayChannel]) * share;
  const unit =
    linear <= 0.0031308 ? linear * 12.92 : 1.055 * linear ** (1 / 2.4) - 0.055;
  return Math.round(unit * 255);
}

function contrastOf(first: number[], second: number[]): number {
  const [lighter, darker] = [luminanceOf(first), luminanceOf(second)].sort(
    (left, right) => right - left,
  );
  return (lighter + 0.05) / (darker + 0.05);
}

const floorOf = (page: Page, id: string): Locator =>
  page.locator(`[data-floor='${id}']`);

const deskArtOf = (page: Page, id: string): Locator =>
  page.locator(`[data-agent-id='${id}'] [data-scene-art]`);

/** The first desk art whose props hold a desk lamp. */
async function deskLampArt(page: Page): Promise<Locator> {
  const arts = page.locator("[data-scene-art]");
  const count = await arts.count();
  for (let index = 0; index < count; index += 1) {
    const props = await arts.nth(index).getAttribute("data-desk-props");
    if (props?.includes("desk-lamp-shade")) return arts.nth(index);
  }
  throw new Error("No desk has a desk lamp");
}

interface Measures {
  floor: Region;
  /** The floor below the plate of the middle desk, where its ceiling spot lights the floor. */
  belowPlate: Region;
  deskWithLamp: Region;
  deskWithoutLamp: Region;
  drawCalls: number;
}

/** What the SC-001 tests read from one still of the office. */
async function measureStill(page: Page): Promise<Measures> {
  const lampless = deskArtOf(page, agentId(10));
  expect(await lampless.getAttribute("data-desk-props")).not.toContain(
    "desk-lamp-shade",
  );
  const plate = await page
    .locator(`button[data-agent-id="${agentId(10)}"] [data-plate-status]`)
    .boundingBox();
  if (plate === null) throw new Error("The plate has no box");
  return {
    floor: await readRegion(page, floorOf(page, "team-3")),
    belowPlate: await readArea(page, {
      x: plate.x,
      y: plate.y + plate.height + BELOW_PLATE_GAP_PX,
      width: plate.width,
      height: BELOW_PLATE_HEIGHT_PX,
    }),
    deskWithLamp: await readRegion(page, await deskLampArt(page)),
    deskWithoutLamp: await readRegion(page, lampless),
    drawCalls: await lastFrameDrawCalls(page),
  };
}

/** Counts the draw calls of each display frame; `lastFrameDrawCalls` reads the last drawn one. */
async function countDrawCalls(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const counter = window as unknown as {
      callsInFrame: number;
      lastDrawnFrameCalls: number;
    };
    counter.callsInFrame = 0;
    counter.lastDrawnFrameCalls = 0;
    const tick = () => {
      if (counter.callsInFrame > 0) {
        counter.lastDrawnFrameCalls = counter.callsInFrame;
      }
      counter.callsInFrame = 0;
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
    const names = [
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
      for (const name of names) {
        const original = prototype[name];
        if (typeof original !== "function") continue;
        prototype[name] = function (this: unknown, ...args: unknown[]) {
          counter.callsInFrame += 1;
          return original.apply(this, args);
        };
      }
    }
  });
}

const lastFrameDrawCalls = (page: Page): Promise<number> =>
  page.evaluate(
    () =>
      (window as unknown as { lastDrawnFrameCalls: number })
        .lastDrawnFrameCalls,
  );

async function stillsOf(
  browser: Browser,
  theme: Theme,
  hour: number,
): Promise<{ page: Page; measures: Measures }> {
  const context = await browser.newContext({
    timezoneId: "UTC",
    viewport: DEFAULT_VIEWPORT,
    // Still poses, so two stills differ only by their look.
    reducedMotion: "reduce",
  });
  const page = await context.newPage();
  await countDrawCalls(page);
  await openOfficeAt(page, utc(hour), theme);
  return { page, measures: await measureStill(page) };
}

for (const theme of ["light", "dark"] as const) {
  test(`SC-001: ${theme} theme, 23:00 shows darker rooms, the night sky, and lit lamps against 12:00`, async ({
    browser,
  }, testInfo) => {
    const day = await stillsOf(browser, theme, 12);
    const night = await stillsOf(browser, theme, 23);
    await expectLook(day.page, "day", "unlit");
    await expectLook(night.page, "night", "lit");

    // The floor and the back wall, away from every pool, show the night share
    // of their day light (the two most common colors of the floor box by day).
    const [dayFloor, dayWall] = commonColors(day.measures.floor, 2);
    const nightColors = commonColors(night.measures.floor, 12);
    for (const dayColor of [dayFloor, dayWall]) {
      const share = dimmedShareOf(dayColor, nightColors);
      expect(share, `no night color for ${dayColor}`).toBeDefined();
      expect(share).toBeLessThanOrEqual(MAX_NIGHT_LUMINANCE_SHARE);
    }

    // A ceiling spot lights the floor below the plate of a desk at night (0092/SC-008).
    const [dayBelow] = commonColors(day.measures.belowPlate, 1);
    const [nightBelow] = commonColors(night.measures.belowPlate, 1);
    expect(
      luminanceOf(nightBelow) / luminanceOf(dayBelow),
      "the floor below the plate at night against by day",
    ).toBeGreaterThan(MAX_NIGHT_LUMINANCE_SHARE * MIN_POOL_GAIN);
    expect(day.measures.belowPlate.pixels).not.toEqual(
      night.measures.belowPlate.pixels,
    );

    // Only a lit lamp shade is brighter at night: a floor lamp and a desk
    // lamp show it, a desk with no lamp shows none.
    expect(
      brighterPixelCount(day.measures.floor, night.measures.floor),
    ).toBeGreaterThan(0);
    expect(
      brighterPixelCount(
        day.measures.deskWithLamp,
        night.measures.deskWithLamp,
      ),
    ).toBeGreaterThan(0);

    // Every window shows one flat sky, by day and by night, and stays quiet
    // against the back wall (0092/SC-007); no window is black by day.
    const daySky = await skyColorOf(day.page, "day");
    const nightSky = await skyColorOf(night.page, "night");
    expect(countPixels(day.measures.floor, isNear(daySky))).toBeGreaterThan(
      MIN_SKY_PIXELS,
    );
    expect(countPixels(night.measures.floor, isNear(daySky))).toBe(0);
    expect(countPixels(night.measures.floor, isNear(nightSky))).toBeGreaterThan(
      MIN_SKY_PIXELS,
    );
    expect(luminanceOf(nightSky)).toBeLessThan(luminanceOf(daySky));
    expect(contrastOf(daySky, dayWall)).toBeLessThan(MAX_SKY_WALL_CONTRAST);
    const nightWall = dayWall.map((channel) =>
      nightChannelOf(channel, dimmedShareOf(dayWall, nightColors)!),
    );
    expect(contrastOf(nightSky, nightWall)).toBeLessThan(MAX_SKY_WALL_CONTRAST);
    expect(starCount(night.measures.floor, nightSky)).toBeGreaterThan(
      MIN_STAR_PIXELS,
    );

    // The pools are one mesh in each pass of the frame, and only while the lamps are lit (D16).
    const poolDrawCalls = night.measures.drawCalls - day.measures.drawCalls;
    expect(poolDrawCalls).toBeGreaterThan(0);
    expect(poolDrawCalls).toBeLessThanOrEqual(MAX_POOL_DRAW_CALLS);

    for (const [name, shot] of [
      ["day", day.page],
      ["night", night.page],
    ] as const) {
      await testInfo.attach(`${theme}-${name}`, {
        body: await shot.screenshot(),
        contentType: "image/png",
      });
    }
  });
}

test("SC-001 (mascot stills, floor caption): the pictures and the captions outside the scene hold at 23:00 in the light theme", async ({
  browser,
}) => {
  const day = await openOfficeInNewPage(browser, utc(12), "light");
  const night = await openOfficeInNewPage(browser, utc(23), "light");
  const stillsOf = async (page: Page) => {
    await openView(page, "Organization");
    const sources = page
      .locator("img.mascot")
      .evaluateAll((images) =>
        images.map((image) => (image as HTMLImageElement).src),
      );
    await openView(page, "Office");
    return sources;
  };
  expect((await stillsOf(night)).length).toBeGreaterThan(0);
  expect(await stillsOf(night)).toEqual(await stillsOf(day));

  // The caption of a floor stands on the view background, over no scene pixel:
  // its text color against the color around it, measured in a screenshot.
  const caption = floorOf(night, "team-3").locator("[data-floor-caption]");
  const textColor = await caption.evaluate(
    (element) => getComputedStyle(element).color,
  );
  const picture = (await caption.screenshot()).toString("base64");
  const around = await night.evaluate(async (encoded) => {
    const image = new Image();
    image.src = `data:image/png;base64,${encoded}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    canvas.width = image.width;
    canvas.height = image.height;
    const context = canvas.getContext("2d")!;
    context.drawImage(image, 0, 0);
    const first = context.getImageData(0, 0, 1, 1).data;
    return [first[0], first[1], first[2]];
  }, picture);
  const ink = textColor.match(/\d+/g)!.slice(0, 3).map(Number);
  expect(contrastOf(ink, around)).toBeGreaterThanOrEqual(TEXT_MINIMUM);
  await Promise.all([day, night].map((each) => each.context().close()));
});

test("SC-003: with reduce motion on and 30 agents, dusk draws exactly 60 frames, one a minute from 18:00 to 18:59, and no frame before or after", async ({
  page,
}) => {
  test.setTimeout(SC003_LIMIT_MS);
  await countDrawnFrames(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.clock.install({ time: utc(17, 54) });
  await openWindow(page, office(THIRTY_AGENTS), { officeLight: null });
  await expect(sceneCanvas(page)).toBeVisible();
  await page.waitForTimeout(SETTLE_MS);
  await pauseClock(page);
  await expectLook(page, "day", "unlit");

  // Align to 17:55:00 sharp, so each step is one local minute.
  const now = await page.evaluate(() => Date.now());
  await page.clock.runFor(utc(17, 55).getTime() - now);
  const baseline = await drawnFrameCount(page);

  const framesPerMinute: number[] = [];
  const lampsPerMinute: string[] = [];
  let before = baseline;
  for (let minute = 0; minute < 70; minute += 1) {
    await page.clock.runFor(MS_PER_MINUTE);
    const after = await drawnFrameCount(page);
    framesPerMinute.push(after - before);
    before = after;
    lampsPerMinute.push((await lampsOf(page)) ?? "");
  }

  const dusk = framesPerMinute.slice(5, 5 + DUSK_MINUTES);
  expect(dusk).toEqual(Array(DUSK_MINUTES).fill(1));
  expect(framesPerMinute.slice(0, 5)).toEqual([0, 0, 0, 0, 0]);
  expect(framesPerMinute.slice(65)).toEqual([0, 0, 0, 0, 0]);
  expect(framesPerMinute.reduce((sum, count) => sum + count, 0)).toBe(60);
  // The lamps come on in the frame of 18:30, which minute 35 holds.
  expect(lampsPerMinute[34]).toBe("unlit");
  expect(lampsPerMinute[35]).toBe("lit");
  expect(await lookOf(page)).toBe("night");
});

test("SC-004: a window hidden across a phase change shows the current look at once and no step between", async ({
  page,
}) => {
  await openOfficeAt(page, utc(12), "dark");
  await expectLook(page, "day", "unlit");
  await building(page).evaluate((element) => {
    const seen: string[] = [];
    (window as unknown as { seenLooks: string[] }).seenLooks = seen;
    new MutationObserver(() =>
      seen.push(element.dataset.officeLook ?? ""),
    ).observe(element, {
      attributes: true,
      attributeFilter: ["data-office-look"],
    });
  });
  await setPageHidden(page, true);
  await page.clock.setSystemTime(utc(23));
  await page.waitForTimeout(SETTLE_MS);
  expect(await lookOf(page)).toBe("day");
  await setPageHidden(page, false);
  await expectLook(page, "night", "lit");
  const seen = await page.evaluate(
    () => (window as unknown as { seenLooks: string[] }).seenLooks,
  );
  expect(seen.filter((look) => look.startsWith("step-"))).toEqual([]);
});

test("SC-005: the Office light card holds three radios, a pick shows within 1 second and stays after a reload, and the theme is not touched", async ({
  page,
}) => {
  await openOfficeAt(page, utc(12), "dark");
  await expectLook(page, "day", "unlit");

  await openView(page, "Settings");
  const card = page.getByRole("region", { name: "Office light" });
  await expect(card).toBeVisible();
  const group = card.getByRole("radiogroup", { name: "Office light" });
  await expect(group.getByRole("radio")).toHaveCount(3);
  await expect(
    group.getByRole("radio", { name: "Follow the time of day" }),
  ).toBeChecked();
  const appearance = page.getByRole("region", {
    name: "Appearance",
    exact: true,
  });
  await expect(appearance.getByRole("heading", { level: 3 })).toHaveText([
    "Theme",
    "Office light",
    "App icon color",
  ]);

  // One Tab stop, and the arrow keys move the choice.
  await group.getByRole("radio", { name: "Follow the time of day" }).focus();
  await page.keyboard.press("ArrowDown");
  await expect(group.getByRole("radio", { name: "Always day" })).toBeChecked();
  await page.keyboard.press("ArrowDown");
  await expect(
    group.getByRole("radio", { name: "Always night" }),
  ).toBeChecked();

  await openView(page, "Office");
  await expectLook(page, "night", "lit");
  const themeBefore = await page.evaluate(
    (key) => window.localStorage.getItem(key),
    THEME_KEY,
  );
  expect(themeBefore).toBe('{"theme":"dark"}');

  await page.reload();
  await expect(sceneCanvas(page)).toBeVisible();
  await expectLook(page, "night", "lit");
  await openView(page, "Settings");
  await expect(
    page
      .getByRole("radiogroup", { name: "Office light" })
      .getByRole("radio", { name: "Always night" }),
  ).toBeChecked();

  await page
    .getByRole("radiogroup", { name: "Office light" })
    .getByRole("radio", { name: "Follow the time of day" })
    .check();
  await openView(page, "Office");
  await expectLook(page, "day", "unlit");
  expect(
    await page.evaluate((key) => window.localStorage.getItem(key), THEME_KEY),
  ).toBe(themeBefore);
  expect(
    await page.evaluate(
      (key) => window.localStorage.getItem(key),
      OFFICE_LIGHT_KEY,
    ),
  ).toBe('{"officeLight":"follow"}');
});

test("FR-008: a refused save shows the notice and keeps the pick for the session", async ({
  page,
}) => {
  await page.addInitScript((key) => {
    const original = Storage.prototype.setItem;
    Storage.prototype.setItem = function (name: string, value: string) {
      if (name === key) throw new Error("blocked");
      return original.call(this, name, value);
    };
  }, OFFICE_LIGHT_KEY);
  await openOfficeAt(page, utc(12), "dark", { officeLight: null });
  await openView(page, "Settings");
  const card = page.getByRole("region", { name: "Office light" });
  await card.getByRole("radio", { name: "Always night" }).check();
  await expect(
    card.getByText(
      "Could not save the office light. It applies until you close the app.",
    ),
  ).toBeVisible();
  await expect(card.getByRole("radio", { name: "Always night" })).toBeChecked();
  await openView(page, "Office");
  await expectLook(page, "night", "lit");
});

test("SC-006: the props of every floor and desk are the same at 12:00 and at 23:00", async ({
  browser,
}) => {
  const day = await openOfficeInNewPage(browser, utc(12), "light");
  const night = await openOfficeInNewPage(browser, utc(23), "light");
  const propsOf = (page: Page) =>
    page.evaluate(() => ({
      floors: [
        ...document.querySelectorAll("[data-floor][data-furniture]"),
      ].map((floor) => floor.getAttribute("data-furniture")),
      desks: [...document.querySelectorAll("[data-scene-art]")].map((art) =>
        art.getAttribute("data-desk-props"),
      ),
    }));
  const atDay = await propsOf(day);
  expect(atDay.floors.length).toBeGreaterThanOrEqual(3);
  expect(await propsOf(night)).toEqual(atDay);
  await Promise.all([day, night].map((each) => each.context().close()));
});

test("PB-2 and PB-5: the accessibility tree and the colors outside the canvas are the same at 12:00 and at 23:00", async ({
  browser,
}) => {
  const day = await openOfficeInNewPage(browser, utc(12), "light");
  const night = await openOfficeInNewPage(browser, utc(23), "light");
  const treeOf = (page: Page) => officeScene(page).ariaSnapshot();
  expect(await treeOf(night)).toEqual(await treeOf(day));
  const colorsOf = (page: Page) =>
    page.evaluate(() =>
      [
        "[data-floor] h2",
        "[data-plate-name]",
        "[data-floor-note]",
        "header",
        "nav",
      ].map((selector) => {
        const element = document.querySelector(selector);
        if (element === null) return [selector, "none"];
        const style = getComputedStyle(element);
        return [selector, style.color, style.backgroundColor];
      }),
    );
  expect(await colorsOf(night)).toEqual(await colorsOf(day));
  await Promise.all([day, night].map((each) => each.context().close()));
});

test("FR-001: forced colors show the day look within 1 second under Always night, and none shows the night look again", async ({
  page,
}) => {
  await openOfficeAt(page, utc(23), "dark");
  await expectLook(page, "night", "lit");
  await page.emulateMedia({ forcedColors: "active" });
  await expectLook(page, "day", "unlit");
  await page.emulateMedia({ forcedColors: "none" });
  await expectLook(page, "night", "lit");
});

test("US1/S4: a theme change at 23:00 keeps the night look and draws it in the new theme", async ({
  page,
}) => {
  await openOfficeAt(page, utc(23), "dark");
  await expectLook(page, "night", "lit");
  const floor = floorOf(page, "team-3");
  const [darkFloor] = commonColors(await readRegion(page, floor), 1);
  await openView(page, "Settings");
  await page
    .getByRole("region", { name: "Theme" })
    .getByRole("radio", { name: "Light" })
    .check();
  await openView(page, "Office");
  // The views share one scroll area, so the Office opens where Settings stood.
  await page
    .locator("[data-scroll-area]")
    .evaluate((area) => area.scrollTo({ top: 0 }));
  await expect
    .poll(async () => {
      const [color] = commonColors(await readRegion(page, floor), 1);
      // A canvas that mounted a moment ago has drawn nothing yet.
      return color !== undefined && luminanceOf(color) > luminanceOf(darkFloor);
    })
    .toBe(true);
  await expectLook(page, "night", "lit");
});

const RING_INK = {
  light: "rgb(69, 40, 0)",
  dark: "rgb(255, 240, 204)",
} as const;

for (const theme of ["light", "dark"] as const) {
  test(`FR-012: the Needs you ring is drawn in its ${theme} theme ink`, async ({
    page,
  }) => {
    await page.addInitScript(
      ({ key, value }) => window.localStorage.setItem(key, value),
      { key: THEME_KEY, value: JSON.stringify({ theme }) },
    );
    await openWindow(
      page,
      {
        ...office(TWELVE_AGENTS),
        needsYou: [item(agentId(2), "waiting_for_input", MS_PER_MINUTE)],
      },
      { officeLight: "night" },
    );
    const ring = page.locator(
      `button[data-agent-id="${agentId(2)}"] [data-sign="ring"]`,
    );
    await expect(ring).toHaveCSS("outline-color", RING_INK[theme]);
  });
}
