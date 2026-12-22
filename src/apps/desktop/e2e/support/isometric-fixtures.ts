// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, type Locator, type Page } from "@playwright/test";
import { deskOf, openUnavailableWindow } from "./building-fixtures";
import type { MockCoreOptions, OfficeSeed } from "./mock-core";
import { openWindow } from "./window-fixtures";

/** How long a test waits for the scene to load and its check to end. */
const CHECK_WAIT_MS = 30_000;
/** Fake time per step while a test waits on the paused clock. */
const CLOCK_STEP_MS = 250;
/**
 * A pause starts a moment after the page's own time, which must not go back.
 * Under parallel workers the page's time can pass 100 ms before the pause call
 * reaches it; a check that already runs sees the jump as one long frame.
 */
const CLOCK_PAUSE_AHEAD_MS = 1_000;
/** A second announcement of a text would come within this time. */
const SECOND_ANNOUNCEMENT_MS = 1_000;
/** The size of a canvas that no drawing context has sized yet (HTML default). */
const UNSIZED_CANVAS = { width: 300, height: 150 };

export const sceneCanvas = (page: Page): Locator =>
  page.locator("[data-isometric-building] canvas");
export const sceneError = (page: Page): Locator =>
  page.locator("[data-scene-error]");
export const preparingText = (page: Page): Locator =>
  page.locator("[data-scene-preparing]");
export const sceneCheckCanvas = (page: Page): Locator =>
  page.locator("[data-scene-check]");
/** What the Office view shows once it is ready: the scene or the error (0051/FR-005). */
export type OfficeShown = "scene" | "error";

/** Opens the window with the Office view showing the scene or the error, with no check. */
export function openOfficeWindow(
  page: Page,
  shown: OfficeShown,
  office: OfficeSeed,
): Promise<void> {
  return shown === "error"
    ? openUnavailableWindow(page, office)
    : openWindow(page, office);
}

/** How a held check ends (0070/D6). */
export type HeldCheckReport =
  "check-passed" | "check-too-slow" | "start-failed";

/**
 * Makes every speed check of the page hold for `holdMs` and then end with
 * `report`, without the real scene (0070/D6). Call it before the page loads:
 * the check reads its window global once, when it starts.
 */
export async function holdSceneCheck(
  page: Page,
  holdMs: number,
  report: HeldCheckReport,
): Promise<void> {
  await page.addInitScript(
    (held) => {
      (
        window as Window & {
          __OFFICE_SCENE_CHECK__?: { holdMs: number; report: string };
        }
      ).__OFFICE_SCENE_CHECK__ = held;
    },
    { holdMs, report },
  );
}

/**
 * Opens the window with the Office in the Isometric style, drawn without room
 * props (0064/A14): the page reads its window global once, at start.
 */
export async function openWithoutProps(
  page: Page,
  office: OfficeSeed,
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await page.addInitScript(() => {
    (
      window as Window & { __OFFICE_SCENE_PROPS__?: boolean }
    ).__OFFICE_SCENE_PROPS__ = false;
  });
  await openWindow(page, office, options);
}

export const focusedDeskId = (page: Page): Promise<string | null> =>
  page.evaluate(
    () => document.activeElement?.getAttribute("data-agent-id") ?? null,
  );

/** The plate of the desk is inside the window and nothing covers its middle. */
export function isPlateShown(page: Page, id: string): Promise<boolean> {
  return deskOf(page, id).evaluate((desk) => {
    const plate = desk.querySelector("[data-plate-name]");
    if (plate === null) return false;
    const box = plate.getBoundingClientRect();
    const hit = document.elementFromPoint(
      box.left + box.width / 2,
      box.top + box.height / 2,
    );
    return hit !== null && desk.contains(hit);
  });
}

/**
 * Loses the drawing context of the scene, as a driver reset does. The canvas
 * shows before the scene loads, and a context asked for before the scene has
 * one would be the test's own; the scene sizes its canvas only once it holds
 * the context, so the test waits for that size first.
 */
export async function loseSceneContext(page: Page): Promise<void> {
  await expect
    .poll(() =>
      sceneCanvas(page).evaluate(
        (canvas: HTMLCanvasElement, unsized) =>
          canvas.width !== unsized.width || canvas.height !== unsized.height,
        UNSIZED_CANVAS,
      ),
    )
    .toBe(true);
  await sceneCanvas(page).evaluate((canvas: HTMLCanvasElement) => {
    canvas
      .getContext("webgl2")
      ?.getExtension("WEBGL_lose_context")
      ?.loseContext();
  });
}

/** Sets whether the page counts as hidden, as a minimized window does. */
export function setPageHidden(page: Page, isHidden: boolean): Promise<void> {
  return page.evaluate((hidden) => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      get: () => hidden,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  }, isHidden);
}

/**
 * Stops the page's clock, so the speed check counts fake frames of a fixed
 * length: the result then does not depend on how fast this computer draws in
 * software. Call after `page.clock.install()` and the first view.
 */
export async function pauseClock(page: Page): Promise<void> {
  const pageNow = await page.evaluate(() => Date.now());
  await page.clock.pauseAt(pageNow + CLOCK_PAUSE_AHEAD_MS);
}

/** Moves the paused clock on in steps until `isDone` holds. */
export async function runClockUntil(
  page: Page,
  isDone: () => Promise<boolean>,
): Promise<void> {
  await expect
    .poll(
      async () => {
        await page.clock.runFor(CLOCK_STEP_MS);
        return isDone();
      },
      { timeout: CHECK_WAIT_MS },
    )
    .toBe(true);
}

/** Records every text that a polite live region gets. */
export async function recordLiveTexts(page: Page): Promise<void> {
  await page.evaluate(() => {
    const said: string[] = [];
    (window as unknown as { said: string[] }).said = said;
    new MutationObserver((records) => {
      for (const record of records) {
        const region = record.target as Element;
        if (region.closest?.("[aria-live='polite']") === null) continue;
        for (const node of record.addedNodes) said.push(node.textContent ?? "");
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

/** How many times the live regions said `text` since `recordLiveTexts`. */
export async function timesSaid(page: Page, text: string): Promise<number> {
  const said = await page.evaluate(
    () => (window as unknown as { said: string[] }).said,
  );
  return said.filter((entry) => entry.includes(text)).length;
}

/** The live regions said `text` once, and no second time a moment later. */
export async function expectSaidOnce(page: Page, text: string): Promise<void> {
  await expect.poll(() => timesSaid(page, text)).toBe(1);
  await page.waitForTimeout(SECOND_ANNOUNCEMENT_MS);
  expect(await timesSaid(page, text)).toBe(1);
}

/** Counts the display frames in which the page drew with WebGL, with no hook in the app. */
export async function countDrawnFrames(page: Page): Promise<void> {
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

export const drawnFrameCount = (page: Page): Promise<number> =>
  page.evaluate(
    () => (window as unknown as { drawnFrames: Set<number> }).drawnFrames.size,
  );

/** The frames drawn in `windowMs` from now. */
export async function framesDrawnIn(
  page: Page,
  windowMs: number,
): Promise<number> {
  const before = await drawnFrameCount(page);
  await page.waitForTimeout(windowMs);
  return (await drawnFrameCount(page)) - before;
}

/** Keeps the drawing of each WebGL canvas, so a test can read it after the frame. */
export async function keepDrawings(page: Page): Promise<void> {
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
