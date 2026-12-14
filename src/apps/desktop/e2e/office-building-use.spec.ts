// SPDX-License-Identifier: AGPL-3.0-or-later

// 0032 SC-004, SC-005, and SC-006: the keyboard, the announcements, and the
// motion scan.

import { expect, test, type Page } from "@playwright/test";
import { recordAnnouncements, spokenTexts } from "./support/announcements";
import {
  agentId,
  agentName,
  allDesks,
  company,
  deskOf,
  floorOf,
  pushStatus,
  STATUS_WORDS,
  openFlatWindow,
} from "./support/building-fixtures";
import { openView } from "./support/navigation";
import {
  agentHeading,
  searchField,
  terminalInput,
} from "./support/window-fixtures";

const THIRTY_AGENTS = { teamSizes: [8, 8, 8], looseAgents: 5 };
const MIN_FOCUS_OUTLINE_PX = 2;
/** Tab passes Next waiting and the Try again of the fallback notice, then reaches the first desk. */
const TABS_FROM_SEARCH_TO_DESK = 3;

const focusedDeskId = (page: Page): Promise<string | null> =>
  page.evaluate(
    () => document.activeElement?.getAttribute("data-agent-id") ?? null,
  );

async function press(page: Page, key: string): Promise<string | null> {
  await page.keyboard.press(key);
  return focusedDeskId(page);
}

/** Right moves on the floor until it stays on the last desk of the floor. */
async function walkFloor(page: Page, visited: Set<string>): Promise<void> {
  await page.keyboard.press("Home");
  let current = await focusedDeskId(page);
  for (;;) {
    visited.add(current!);
    const next = await press(page, "ArrowRight");
    if (next === current) return;
    current = next;
  }
}

test("SC-004: the keys reach each of 30 desks, Enter opens, Space selects, and no pointer is used", async ({
  page,
}) => {
  const { agents, hierarchy } = company(THIRTY_AGENTS);
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await expect(allDesks(page)).toHaveCount(30);

  // Next waiting follows the search in the header, and the notice of the Flat
  // fallback stands above the floors with its Try again (0070/FR-002).
  await expect(page.getByRole("button", { name: "Try again" })).toBeVisible();
  await searchField(page).focus();
  for (let stop = 0; stop < TABS_FROM_SEARCH_TO_DESK; stop += 1) {
    await page.keyboard.press("Tab");
  }
  expect(await focusedDeskId(page)).toBe(agentId(0));
  const outline = await deskOf(page, agentId(0)).evaluate((desk) => {
    const style = getComputedStyle(desk);
    return { style: style.outlineStyle, width: style.outlineWidth };
  });
  expect(outline.style).not.toBe("none");
  expect(Number.parseFloat(outline.width)).toBeGreaterThanOrEqual(
    MIN_FOCUS_OUTLINE_PX,
  );

  // Floor by floor: Home, then Right to the end, then Page Down.
  const visited = new Set<string>();
  for (;;) {
    const floorStart = await focusedDeskId(page);
    await walkFloor(page, visited);
    await page.keyboard.press("Home");
    const first = await focusedDeskId(page);
    const below = await press(page, "PageDown");
    if (below === first) break;
    expect(below).not.toBe(floorStart);
  }
  expect(visited.size).toBe(30);
  expect(visited).toEqual(new Set(agents.map((entry) => entry.id)));

  // The vertical keys and the page keys cross floors, up and down.
  await deskOf(page, agentId(1)).focus();
  expect(await press(page, "ArrowDown")).toBe(agentId(2));
  expect(await press(page, "ArrowUp")).toBe(agentId(1));
  await page.keyboard.press("ArrowUp");
  await expect(floorOf(page, "2 · Team 2").locator(":focus")).toHaveCount(1);
  expect(await press(page, "PageUp")).toBe(agentId(17));
  expect(await press(page, "PageUp")).toBe(agentId(0));
  expect(await press(page, "PageDown")).toBe(agentId(17));
  expect(await press(page, "End")).toBe(agentId(24));
  expect(await press(page, "Home")).toBe(agentId(17));

  // Space selects and keeps focus; one Tab leaves the building; Shift+Tab returns.
  await deskOf(page, agentId(10)).focus();
  await page.keyboard.press("Space");
  await expect(agentHeading(page)).toHaveText(new RegExp(agentName(10)));
  await expect(deskOf(page, agentId(10))).toBeFocused();
  await expect(deskOf(page, agentId(10))).toHaveAttribute(
    "aria-current",
    "true",
  );
  await page.keyboard.press("Tab");
  expect(await focusedDeskId(page)).toBeNull();
  await page.keyboard.press("Shift+Tab");
  await expect(deskOf(page, agentId(10))).toBeFocused();

  // Enter opens another agent in its terminal.
  await deskOf(page, agentId(4)).focus();
  await page.keyboard.press("Enter");
  await expect(terminalInput(page, agentName(4))).toBeFocused();
});

const ANNOUNCED_CHANGES = 20;
const ANNOUNCED_AGENTS = 4;
const STATUS_ORDER = Object.keys(STATUS_WORDS);

test("SC-005: 20 status changes give exactly 20 announcements with the Office and Agents tabs open", async ({
  page,
}) => {
  const { agents } = company({ teamSizes: [], looseAgents: 3 });
  await openFlatWindow(page, { agents, projects: [] });
  await openView(page, "Organization");
  await openView(page, "Office");
  await recordAnnouncements(page);

  const expected: string[] = [];
  for (let change = 0; change < ANNOUNCED_CHANGES; change += 1) {
    const index = change % ANNOUNCED_AGENTS;
    const round = Math.floor(change / ANNOUNCED_AGENTS);
    // Round 0 moves each agent from `working` to the next status in the list.
    const status = STATUS_ORDER[(round + 1) % STATUS_ORDER.length];
    expected.push(`${agentName(index)}, ${STATUS_WORDS[status]}`);
    await pushStatus(page, agentId(index), status);
    await expect.poll(() => spokenTexts(page)).toHaveLength(change + 1);
  }

  expect(await spokenTexts(page)).toEqual(expected);
  await page.waitForTimeout(500);
  expect(await spokenTexts(page)).toHaveLength(ANNOUNCED_CHANGES);
});

const SCAN_MS = 60_000;
const SAMPLE_MS = 50;
const SCAN_TEST_TIMEOUT_MS = 120_000;
const WINDOW_MS = 1_000;
const MAX_CHANGES_PER_WINDOW = 3;

interface ScanResult {
  animatedElements: number;
  changedProperties: string[];
  maxChangesInWindow: number;
  floorsWhereAllBlinkTogether: string[];
  blinkingFloors: number;
}

/** Samples every animated element of the building for `durationMs`. */
function scanMotion(page: Page, durationMs: number): Promise<ScanResult> {
  return page.evaluate(
    async ({ duration, interval, windowMs }) => {
      const KEYFRAME_FIELDS = [
        "offset",
        "easing",
        "composite",
        "computedOffset",
      ];
      const lastSeen = new Map<Element, string>();
      const changeTimes = new Map<Element, number[]>();
      const properties = new Set<string>();
      const togetherOn = new Set<string>();
      const blinkingFloors = new Set<string>();
      const blinkers = (floor: Element) => [
        ...floor.querySelectorAll(".blink"),
      ];
      const isClosed = (element: Element) =>
        new DOMMatrix(getComputedStyle(element).transform).d < 0.5;
      const started = performance.now();
      while (performance.now() - started < duration) {
        const now = performance.now();
        for (const animation of document.getAnimations()) {
          const target = (animation.effect as KeyframeEffect | null)?.target;
          if (!target) continue;
          for (const keyframe of (
            animation.effect as KeyframeEffect
          ).getKeyframes()) {
            for (const name of Object.keys(keyframe)) {
              if (!KEYFRAME_FIELDS.includes(name)) properties.add(name);
            }
          }
          const transform = getComputedStyle(target).transform;
          if (
            lastSeen.get(target) !== undefined &&
            lastSeen.get(target) !== transform
          ) {
            changeTimes.set(target, [...(changeTimes.get(target) ?? []), now]);
          }
          lastSeen.set(target, transform);
        }
        for (const floor of document.querySelectorAll("[data-floor]")) {
          const all = blinkers(floor);
          if (all.length < 2) continue;
          blinkingFloors.add(floor.getAttribute("data-floor") ?? "");
          if (all.every(isClosed))
            togetherOn.add(floor.getAttribute("data-floor") ?? "");
        }
        await new Promise((resolve) => setTimeout(resolve, interval));
      }
      let maxChanges = 0;
      for (const times of changeTimes.values()) {
        for (const [index, time] of times.entries()) {
          const inWindow = times.filter(
            (other, otherIndex) =>
              otherIndex >= index && other - time < windowMs,
          );
          maxChanges = Math.max(maxChanges, inWindow.length);
        }
      }
      return {
        animatedElements: lastSeen.size,
        changedProperties: [...properties],
        maxChangesInWindow: maxChanges,
        floorsWhereAllBlinkTogether: [...togetherOn],
        blinkingFloors: blinkingFloors.size,
      };
    },
    { duration: durationMs, interval: SAMPLE_MS, windowMs: WINDOW_MS },
  );
}

const runningAnimations = (page: Page): Promise<number> =>
  page.evaluate(
    () =>
      document
        .getAnimations()
        .filter((animation) => animation.playState === "running").length,
  );

async function setPageHidden(page: Page, isHidden: boolean): Promise<void> {
  await page.evaluate((hidden) => {
    Object.defineProperty(document, "hidden", {
      configurable: true,
      get: () => hidden,
    });
    document.dispatchEvent(new Event("visibilitychange"));
  }, isHidden);
}

test.describe("SC-006: the motion scan of 30 agents", () => {
  test.setTimeout(SCAN_TEST_TIMEOUT_MS);

  test("with reduce motion off, 60 s show no flash, at most 3 changes per second, and no floor that blinks together", async ({
    page,
  }) => {
    const { agents, hierarchy } = company(THIRTY_AGENTS);
    await openFlatWindow(page, { agents, projects: [], hierarchy });
    await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);

    const scan = await scanMotion(page, SCAN_MS);

    expect(scan.animatedElements).toBeGreaterThan(0);
    expect(scan.changedProperties).toEqual(["transform"]);
    expect(scan.maxChangesInWindow).toBeLessThanOrEqual(MAX_CHANGES_PER_WINDOW);
    expect(scan.blinkingFloors).toBeGreaterThan(0);
    expect(scan.floorsWhereAllBlinkTogether).toEqual([]);
  });

  test("with reduce motion on, a hidden page, or a floor out of view, no animation runs", async ({
    page,
  }) => {
    const { agents, hierarchy } = company(THIRTY_AGENTS);
    await page.setViewportSize({ width: 1280, height: 400 });
    await openFlatWindow(page, { agents, projects: [], hierarchy });
    await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);

    await page.emulateMedia({ reducedMotion: "reduce" });
    await expect.poll(() => runningAnimations(page)).toBe(0);
    expect((await scanMotion(page, 2_000)).animatedElements).toBe(0);
    await page.emulateMedia({ reducedMotion: "no-preference" });
    await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);

    await setPageHidden(page, true);
    await expect.poll(() => runningAnimations(page)).toBe(0);
    await setPageHidden(page, false);
    await expect.poll(() => runningAnimations(page)).toBeGreaterThan(0);

    // Under the pin height the CEO floor scrolls away with the others.
    const last = floorOf(page, "0 · No team");
    await last.evaluate((floor) => floor.scrollIntoView());
    const runningIn = (floor: string) =>
      page.evaluate(
        (id) =>
          document
            .querySelector(`[data-floor='${id}']`)!
            .getAnimations({ subtree: true })
            .filter((animation) => animation.playState === "running").length,
        floor,
      );
    await expect.poll(() => runningIn("ceo")).toBe(0);
    expect(await runningIn("no-team")).toBeGreaterThan(0);
  });
});

test("a deleted focused desk moves focus to the next desk and says so once", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3], looseAgents: 0 });
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(2)).focus();

  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    agentId(2),
  );

  await expect(deskOf(page, agentId(2))).toHaveCount(0);
  await expect(deskOf(page, agentId(3))).toBeFocused();
  const announcement = page.locator("[aria-live='polite']", {
    hasText: "is gone",
  });
  await expect(announcement).toHaveText(
    `${agentName(2)} is gone. Focus moved to ${agentName(3)}.`,
  );
  await expect(announcement.locator("span")).toHaveCount(1);
});

test("a deleted focused last desk moves focus to the desk before it", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3], looseAgents: 0 });
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(3)).focus();

  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    agentId(3),
  );

  await expect(deskOf(page, agentId(2))).toBeFocused();
});
