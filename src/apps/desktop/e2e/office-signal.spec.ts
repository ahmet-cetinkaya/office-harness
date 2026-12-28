// SPDX-License-Identifier: AGPL-3.0-or-later

/*
 * The light signal between desks (0081): a pushed action record entry of one
 * agent toward another shows a line and a pulse between their desks in the
 * signal layer, within the limits of the spec. The page records the layer's
 * changes itself, so the timings do not depend on the test's polling. The
 * timed tests run on the page's paused clock and move it on themselves: the
 * signals then see the same times on a loaded runner as on a quiet one.
 */

import { expect, test, type Locator, type Page } from "@playwright/test";
import { expectNoSeriousViolations } from "./support/board-page";
import {
  agentId,
  agentName,
  company,
  deskOf,
  openUnavailableWindow,
} from "./support/building-fixtures";
import {
  holdSceneCheck,
  pauseClock,
  preparingText,
  recordLiveTexts,
  sceneError,
  setPageHidden,
} from "./support/isometric-fixtures";
import { storedOfficeView, type OfficeSeed } from "./support/mock-core";
import { agentHeading, openWindow } from "./support/window-fixtures";

const SECOND_MS = 1_000;
const MIN_DURATION_MS = 800;
const MAX_DURATION_MS = 2_400;
const MAX_RUNNING = 6;
const MAX_STARTS_PER_SECOND = 3;
const MAX_WAIT_MS = 1_000;
/** One drawing of the layer and the observer's turn after it. */
const FRAME_SLACK_MS = 80;
const EARLY_END_MS = 200;
const MAX_FRAMES_PER_SECOND = 30;
const PAIR_COUNT = 20;
const BURST_EVENTS = 40;
const BURST_SPAN_MS = 5_000;
const QUIET_MS = 3_000;
const PREPARING_HOLD_MS = 3_000;
/** A few frames of the paused clock: enough for a pushed signal to show. */
const FRAMES_MS = 100;
const NOT_CHECKED = storedOfficeView(null);

/** A CEO, three teams of three, and two agents without a role: 12 agents. */
const twelveAgents = () => company({ teamSizes: [3, 3, 3], looseAgents: 2 });

const signalLayer = (page: Page): Locator =>
  page.locator("[data-signal-layer]");
const signals = (page: Page): Locator =>
  signalLayer(page).locator("[data-signal]");

interface SignalRecord {
  sender: string;
  receiver: string;
  startMs: number;
  endMs: number | null;
}

interface SignalLog {
  signals: SignalRecord[];
  /** The times of the layer's changes: one per drawing. */
  frames: number[];
  /** The time of each pushed entry, by its pair. */
  events: { pair: string; atMs: number }[];
  motionChanges: number[];
}

declare global {
  interface Window {
    signalLog: SignalLog;
  }
}

/** Waits until the scene shows, so a signal can show. */
async function expectLayerReady(page: Page): Promise<void> {
  await expect(signalLayer(page)).toHaveAttribute("data-ready", "true", {
    timeout: 30_000,
  });
}

/** Opens the Office view with the scene and waits until a signal can show. */
async function openScene(page: Page): Promise<void> {
  await openWindow(page, twelveAgents());
  await expectLayerReady(page);
  await recordSignals(page);
}

/**
 * Opens the scene on the page's fake clock and stops it: from then on time
 * moves only by `passTime`, so frames, waits, and fades never run late.
 */
async function openSceneOnPausedClock(
  page: Page,
  office: OfficeSeed = twelveAgents(),
): Promise<void> {
  await page.clock.install();
  await openWindow(page, office);
  await expectLayerReady(page);
  await pauseClock(page);
  await recordSignals(page);
}

/** Moves the paused clock on; the page draws each frame on the way. */
const passTime = (page: Page, ms: number): Promise<void> =>
  page.clock.runFor(ms);

/** Records each signal's start and end, and each change of the layer. */
async function recordSignals(page: Page): Promise<void> {
  await page.evaluate(() => {
    const log: SignalLog = {
      signals: [],
      frames: [],
      events: [],
      motionChanges: [],
    };
    window.signalLog = log;
    const layer = document.querySelector("[data-signal-layer]");
    if (layer === null) return;
    const open = new Map<Element, SignalRecord>();
    new MutationObserver((records) => {
      const now = performance.now();
      log.frames.push(now);
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (!(node instanceof Element) || !node.hasAttribute("data-signal"))
            continue;
          const signal: SignalRecord = {
            sender: node.getAttribute("data-sender") ?? "",
            receiver: node.getAttribute("data-receiver") ?? "",
            startMs: now,
            endMs: null,
          };
          open.set(node, signal);
          log.signals.push(signal);
        }
        for (const node of record.removedNodes) {
          const signal = open.get(node as Element);
          if (signal !== undefined) signal.endMs = now;
        }
      }
    }).observe(layer, { childList: true, subtree: true, attributes: true });
    matchMedia("(prefers-reduced-motion: reduce)").addEventListener(
      "change",
      () => log.motionChanges.push(performance.now()),
    );
  });
}

const readLog = (page: Page): Promise<SignalLog> =>
  page.evaluate(() => window.signalLog);

interface Entry {
  actor: string;
  target: string | null;
  action?: string;
  result?: string;
}

/** The id of the next pushed entry; on a paused clock the time cannot tell them apart. */
let nextEntryId = 10_000;

/** Pushes action record entries, as the server sends them, and notes their time. */
async function pushEntries(page: Page, entries: Entry[]): Promise<void> {
  const firstId = nextEntryId;
  nextEntryId += entries.length;
  await page.evaluate(
    ({ list, firstId }) => {
      for (const [index, entry] of list.entries()) {
        window.signalLog?.events.push({
          pair: `${entry.actor.replace("agent:", "")}>${entry.target}`,
          atMs: performance.now(),
        });
        window.__mockCore.pushEvent({
          type: "action.recorded",
          entry: {
            id: firstId + index,
            actor: entry.actor,
            agent_id: entry.target,
            action: entry.action ?? "directive",
            result: entry.result ?? "ok",
            at: Date.now(),
            detail: null,
          },
        });
      }
    },
    { list: entries, firstId },
  );
}

const fromAgent = (sender: string, receiver: string, action = "directive") => ({
  actor: `agent:${sender}`,
  target: receiver,
  action,
});

/** Agents whose desks lie wholly in the window, so their lines show. */
async function desksInView(page: Page): Promise<string[]> {
  const viewport = page.viewportSize() ?? { width: 0, height: 0 };
  const shown: string[] = [];
  for (let index = 0; index < 12; index += 1) {
    const box = await deskOf(page, agentId(index)).boundingBox();
    if (box === null) continue;
    if (box.y >= 0 && box.y + box.height <= viewport.height) {
      shown.push(agentId(index));
    }
  }
  return shown;
}

/** The number that `agentId` made this id from. */
const indexOfAgent = (id: string): number => Number(id.replace("agent-", ""));

async function waitUntilQuiet(page: Page): Promise<void> {
  await expect(signals(page)).toHaveCount(0, { timeout: 2 * MAX_DURATION_MS });
}

/**
 * Runs the paused clock past the longest wait and signal, so every pushed
 * event has started its signal or been dropped, and every signal has ended.
 */
async function passUntilQuiet(page: Page): Promise<void> {
  await passTime(page, MAX_WAIT_MS + MAX_DURATION_MS + FRAME_SLACK_MS);
  await expect(signals(page)).toHaveCount(0);
}

/** Moves the paused clock on a few frames, so a pushed signal shows. */
const passFrames = (page: Page): Promise<void> => passTime(page, FRAMES_MS);

test("SC-001, SC-002: 20 signal events give 20 signals from sender to receiver, each 0.8 to 2.4 s", async ({
  page,
}) => {
  test.setTimeout(90_000);
  await openSceneOnPausedClock(page);
  const shown = await desksInView(page);
  expect(shown.length).toBeGreaterThanOrEqual(6);
  const pairs = Array.from({ length: PAIR_COUNT }, (_, index) => {
    const sender = shown[index % shown.length];
    const step = 1 + Math.floor(index / shown.length);
    return [sender, shown[(index + step) % shown.length]] as const;
  });
  const kinds = ["directive", "report", "create", "start", "stop", "new_task"];

  for (const [index, [sender, receiver]] of pairs.entries()) {
    await pushEntries(page, [
      fromAgent(sender, receiver, kinds[index % kinds.length]),
    ]);
    await passTime(page, SECOND_MS);
  }
  await passUntilQuiet(page);

  const log = await readLog(page);
  expect(log.signals.map(({ sender, receiver }) => [sender, receiver])).toEqual(
    pairs.map((pair) => [...pair]),
  );
  for (const signal of log.signals) {
    const duration = (signal.endMs ?? 0) - signal.startMs;
    expect(duration).toBeGreaterThanOrEqual(MIN_DURATION_MS - FRAME_SLACK_MS);
    expect(duration).toBeLessThanOrEqual(MAX_DURATION_MS + FRAME_SLACK_MS);
  }
});

test("SC-001: refusals, and actions of the person, a schedule, or the office give no signal", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first, second] = await desksInView(page);
  const refused = Array.from({ length: 10 }, () => ({
    ...fromAgent(first, second),
    result: "refused: the agent is not running",
  }));
  const refusalKind = Array.from({ length: 5 }, () =>
    fromAgent(first, second, "refused"),
  );
  const others = ["user", "office", "schedule:daily"].flatMap((actor) =>
    Array.from({ length: 4 }, () => ({ actor, target: second })),
  );
  const selfAndNone = [
    fromAgent(first, first),
    { actor: `agent:${first}`, target: null },
  ];

  await pushEntries(page, [
    ...refused,
    ...refusalKind,
    ...others,
    ...selfAndNone,
  ]);
  await passTime(page, QUIET_MS);

  expect((await readLog(page)).signals).toHaveLength(0);
});

test("SC-002: the longer line runs longer", async ({ page }) => {
  await openSceneOnPausedClock(page);
  const shown = await desksInView(page);
  const points = await Promise.all(
    shown.map(async (id) => ({
      id,
      box: await deskOf(page, id).boundingBox(),
    })),
  );
  const distance = (a: string, b: string) => {
    const first = points.find(({ id }) => id === a)?.box;
    const second = points.find(({ id }) => id === b)?.box;
    if (!first || !second) return 0;
    return Math.hypot(first.x - second.x, first.y - second.y);
  };
  const pairs = shown.flatMap((a) =>
    shown.filter((b) => b !== a).map((b) => [a, b] as const),
  );
  pairs.sort((x, y) => distance(...x) - distance(...y));
  const shortest = pairs[0];
  const longest = pairs[pairs.length - 1];

  await pushEntries(page, [fromAgent(...shortest)]);
  await passTime(page, SECOND_MS);
  await pushEntries(page, [fromAgent(...longest)]);
  await passUntilQuiet(page);

  const [short, long] = (await readLog(page)).signals;
  expect((long.endMs ?? 0) - long.startMs).toBeGreaterThan(
    (short.endMs ?? 0) - short.startMs,
  );
});

test("SC-003: a burst of 40 events keeps to 6 at once, 3 starts a second, and 1 s of waiting", async ({
  page,
}) => {
  test.setTimeout(60_000);
  await openSceneOnPausedClock(
    page,
    company({ teamSizes: [BURST_EVENTS + 1], looseAgents: 0 }),
  );
  for (let index = 0; index < BURST_EVENTS; index += 1) {
    await pushEntries(page, [fromAgent("agent-0", `agent-${index + 1}`)]);
    await passTime(page, BURST_SPAN_MS / BURST_EVENTS);
  }
  await passUntilQuiet(page);

  const log = await readLog(page);
  expect(log.signals.length).toBeGreaterThan(0);
  for (const signal of log.signals) {
    const runningAtStart = log.signals.filter(
      ({ startMs, endMs }) =>
        startMs <= signal.startMs && signal.startMs < (endMs ?? Infinity),
    );
    expect(runningAtStart.length).toBeLessThanOrEqual(MAX_RUNNING);
    const event = log.events.find(
      ({ pair }) => pair === `${signal.sender}>${signal.receiver}`,
    );
    expect(signal.startMs - (event?.atMs ?? 0)).toBeLessThanOrEqual(
      MAX_WAIT_MS + FRAME_SLACK_MS,
    );
    const inSecond = log.signals.filter(
      ({ startMs }) =>
        startMs >= signal.startMs && startMs < signal.startMs + SECOND_MS,
    );
    expect(inSecond.length).toBeLessThanOrEqual(MAX_STARTS_PER_SECOND);
  }
});

test("SC-003: 5 events of one pair within 2 s give one signal", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first, second] = await desksInView(page);
  for (let index = 0; index < 5; index += 1) {
    await pushEntries(page, [fromAgent(first, second)]);
    await passTime(page, 350);
  }
  await passUntilQuiet(page);
  expect((await readLog(page)).signals).toHaveLength(1);
});

test("SC-003: a pair at 0, 1.5, and 3 s gives 2 signals, and B to A gives its own", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first, second] = await desksInView(page);
  await pushEntries(page, [fromAgent(first, second)]);
  await passTime(page, 400);
  await pushEntries(page, [fromAgent(second, first)]);
  await passTime(page, 1_100);
  await pushEntries(page, [fromAgent(first, second)]);
  await passTime(page, 1_500);
  await pushEntries(page, [fromAgent(first, second)]);
  await passUntilQuiet(page);

  const pairs = (await readLog(page)).signals.map(
    ({ sender, receiver }) => `${sender}>${receiver}`,
  );
  expect(pairs).toEqual([
    `${first}>${second}`,
    `${second}>${first}`,
    `${first}>${second}`,
  ]);
});

test("SC-005: reduce motion shows no signal, ends a running one at once, and the next shows after it turns off", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first, second, third] = await desksInView(page);

  await page.emulateMedia({ reducedMotion: "reduce" });
  for (let index = 0; index < PAIR_COUNT; index += 1) {
    await pushEntries(page, [fromAgent(first, `agent-${index % 12}`)]);
  }
  await passTime(page, QUIET_MS);
  let log = await readLog(page);
  expect(log.signals).toHaveLength(0);
  expect(log.frames).toHaveLength(0);

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await pushEntries(page, [fromAgent(second, third)]);
  await passFrames(page);
  await expect(signals(page)).toHaveCount(1);
  await page.emulateMedia({ reducedMotion: "reduce" });
  // The fade counts from the change event, so the clock waits for it.
  await expect
    .poll(async () => (await readLog(page)).motionChanges.length)
    .toBe(3);
  await passTime(page, EARLY_END_MS);
  await expect(signals(page)).toHaveCount(0);
  log = await readLog(page);
  const turnedOn = log.motionChanges[log.motionChanges.length - 1];
  expect((log.signals[0].endMs ?? 0) - turnedOn).toBeLessThanOrEqual(
    EARLY_END_MS,
  );

  await page.emulateMedia({ reducedMotion: "no-preference" });
  await pushEntries(page, [fromAgent(third, first)]);
  await passFrames(page);
  await expect(signals(page)).toHaveCount(1);
});

test("SC-006: a hidden window draws nothing for signals and shows none when it shows again", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first, second] = await desksInView(page);
  await setPageHidden(page, true);
  for (let index = 0; index < PAIR_COUNT; index += 1) {
    await pushEntries(page, [fromAgent(first, `agent-${index % 12}`)]);
  }
  await passTime(page, QUIET_MS);
  await setPageHidden(page, false);
  await passTime(page, SECOND_MS);
  const log = await readLog(page);
  expect(log.signals).toHaveLength(0);
  expect(log.frames).toHaveLength(0);

  await pushEntries(page, [fromAgent(second, first)]);
  await passFrames(page);
  await expect(signals(page)).toHaveCount(1);
  await setPageHidden(page, true);
  await expect(signals(page)).toHaveCount(0);
});

test("SC-006: an agent with no desk on show gets no signal", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const [first] = await desksInView(page);
  await pushEntries(page, [
    fromAgent(first, "agent-archived"),
    fromAgent("agent-deleted", first),
  ]);
  await page.getByLabel("Search agents").fill(agentName(1));
  await expect(deskOf(page, agentId(2))).toHaveCount(0);
  await pushEntries(page, [fromAgent(agentId(1), agentId(2))]);
  await passTime(page, QUIET_MS);
  expect((await readLog(page)).signals).toHaveLength(0);
});

test("SC-006: a receiver hidden by the search while its signal runs fades within 200 ms", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  // The first desk in view is that of the CEO, whose floor always shows.
  const [, sender, receiver] = await desksInView(page);
  await pushEntries(page, [fromAgent(sender, receiver, "start")]);
  await passFrames(page);
  await expect(signals(page)).toHaveCount(1);
  // The 200 ms count from the moment the receiver's desk stops showing.
  await page.evaluate((id) => {
    const desk = `button[data-agent-id="${id}"]`;
    new MutationObserver((_, observer) => {
      if (document.querySelector(desk) !== null) return;
      window.deskGoneAt = performance.now();
      observer.disconnect();
    }).observe(document.body, { childList: true, subtree: true });
  }, receiver);
  await page.getByLabel("Search agents").fill(agentName(indexOfAgent(sender)));
  await expect(deskOf(page, receiver)).toHaveCount(0);
  await passTime(page, EARLY_END_MS);
  await expect(signals(page)).toHaveCount(0);
  const hiddenAt = await page.evaluate(() => window.deskGoneAt);
  const [signal] = (await readLog(page)).signals;
  expect((signal.endMs ?? 0) - hiddenAt).toBeLessThanOrEqual(EARLY_END_MS);
});

test("SC-006: the Unavailable error has no signal layer", async ({ page }) => {
  await openUnavailableWindow(page, twelveAgents());
  await expect(sceneError(page)).toBeVisible();
  await page.evaluate(() =>
    window.__mockCore.pushEvent({
      type: "action.recorded",
      entry: {
        id: 1,
        actor: "agent:agent-0",
        agent_id: "agent-1",
        action: "directive",
        result: "ok",
        at: Date.now(),
        detail: null,
      },
    }),
  );
  await page.waitForTimeout(SECOND_MS);
  await expect(signalLayer(page)).toHaveCount(0);
});

test("SC-006: the Preparing text has no signal layer", async ({ page }) => {
  await page.clock.install();
  await holdSceneCheck(page, PREPARING_HOLD_MS, "check-passed");
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await expect(signalLayer(page)).toHaveCount(0);
});

test("SC-007: the layer changes nothing while idle and draws at most 30 times a second", async ({
  page,
}) => {
  await openSceneOnPausedClock(page);
  const shown = await desksInView(page);
  await passTime(page, 2 * SECOND_MS);
  expect((await readLog(page)).frames).toHaveLength(0);

  const entries = shown
    .slice(0, MAX_RUNNING)
    .map((sender, index) =>
      fromAgent(sender, shown[(index + 3) % shown.length]),
    );
  for (const entry of entries) {
    await pushEntries(page, [entry]);
    await passTime(page, 360);
  }
  await passUntilQuiet(page);
  const { frames } = await readLog(page);
  for (const frame of frames) {
    const inSecond = frames.filter(
      (other) => other >= frame && other < frame + SECOND_MS,
    );
    expect(inSecond.length).toBeLessThanOrEqual(MAX_FRAMES_PER_SECOND + 1);
  }
});

test("SC-009: a running signal is not announced, not a tab stop, and lets a click reach the desk", async ({
  page,
}) => {
  await openScene(page);
  await recordLiveTexts(page);
  const [first, second] = await desksInView(page);
  const layer = signalLayer(page);
  await expect(layer).toHaveAttribute("aria-hidden", "true");
  await expect(layer).toHaveCSS("pointer-events", "none");

  await pushEntries(page, [fromAgent(first, second)]);
  await expect(signals(page)).toHaveCount(1);
  await expect(layer.locator("[tabindex], a, button")).toHaveCount(0);
  await expectNoSeriousViolations(page);
  await waitUntilQuiet(page);
  expect(await page.evaluate(() => window.said)).toEqual([]);

  // The reverse direction is its own pair, so the join window does not hold it.
  await pushEntries(page, [fromAgent(second, first, "start")]);
  await expect(signals(page)).toHaveCount(1);
  await deskOf(page, first).click();
  await expect(agentHeading(page)).toContainText(
    agentName(Number(first.split("-")[1])),
  );
});

test("SC-010: a reload after signals shows no stored signal", async ({
  page,
}) => {
  await openScene(page);
  const [first, second] = await desksInView(page);
  await pushEntries(page, [fromAgent(first, second)]);
  await expect(signals(page)).toHaveCount(1);
  await page.reload();
  await expectLayerReady(page);
  await page.waitForTimeout(SECOND_MS);
  await expect(signals(page)).toHaveCount(0);
});

declare global {
  interface Window {
    said: string[];
    deskGoneAt: number;
  }
}
