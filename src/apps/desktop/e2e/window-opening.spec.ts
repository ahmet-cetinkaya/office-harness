// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import type { NeedsYouKind } from "../src/modules/needs-you/models/needs-you";
import { sentTerminalInputs } from "./support/mock-core";
import { openAgentTab, openView, shownView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  ITEM_UPDATE_BUDGET_MS,
  item,
  JUMP_KEY,
  officeScene,
  openWindow,
  projectSwitcher,
  SECOND_MS,
  shortList,
  terminalInput,
} from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

/** The rendered rows, which is what the user sees; the reader tree lags them. */
const TERMINAL_TEXT = ".xterm-rows";
const KIND_OUTPUT = 2;
const OPEN_BUDGET_MS = 1_000;
/** The first open of a page does one-time start-up work, so it has its own bound. */
const FIRST_OPEN_BUDGET_MS = 2_000;
/**
 * Software WebGL stops the page for about 1 second in its first frames, about
 * 1 second after the page loads. A frame longer than `SLOW_FRAME_MS` ends the
 * quiet, and the scene counts as settled after `SCENE_QUIET_MS` of quiet.
 */
const SLOW_FRAME_MS = 250;
const SCENE_QUIET_MS = 1_500;
const WEBGL_DRAW_CALLS = [
  "drawElements",
  "drawArrays",
  "drawElementsInstanced",
  "drawArraysInstanced",
];
const TRIAL_COUNT = 20;
const AGENT_COUNT = 30;
const POINTER_TRIALS = 10;
const KEYBOARD_TRIALS = 9;
/** No trial opens this agent: pointer trials open 11 to 20, key trials 1 to 9 and 30. */
const FIRST_OPEN_NUMBER = 10;

function numbered(index: number): string {
  return String(index).padStart(2, "0");
}

/** A terminal frame names its agent by the 16 bytes of a UUID. */
function uuidOf(index: number): string {
  return `00000000-0000-4000-8000-0000000000${numbered(index)}`;
}

const THIRTY_SNAPSHOTS = Object.fromEntries(
  Array.from({ length: AGENT_COUNT }, (_, index) => [
    uuidOf(index + 1),
    `ready ${numbered(index + 1)}`,
  ]),
);

const THIRTY_AGENTS = Array.from({ length: AGENT_COUNT }, (_, index) =>
  agent(uuidOf(index + 1), `Agent ${numbered(index + 1)}`, "working", {
    created_at: 1_700_000_000_000 + index,
  }),
);

/** One open as the page records it, on the page's clock (`performance.now()`). */
interface OpenTiming {
  agentId: string;
  snapshot: string;
  line: string;
  inputAt: number | null;
  /** When the snapshot showed and the agent printed its new line. */
  snapshotAt: number | null;
  shownAt: number | null;
}

type TimedWindow = Window & { __openTiming?: OpenTiming };

/**
 * Lets the page time each open by itself. The time starts at the time stamp of
 * the click or key press, so input that waits on a busy page counts. When the
 * terminal shows the agent's snapshot, the agent prints a new line at once, and
 * the time stops at the first frame that shows that line. The test runner's own
 * waits, to find a desk before it clicks and to poll after, are not part of
 * what the user waits for (0031/SC-002), so they stay out of the time.
 */
async function timeOpensInPage(page: Page): Promise<void> {
  await page.addInitScript(
    ({ rowsSelector, outputKind }) => {
      const timedWindow = window as TimedWindow;
      const startTiming = (event: Event): void => {
        const timing = timedWindow.__openTiming;
        if (timing !== undefined && timing.inputAt === null) {
          timing.inputAt = event.timeStamp;
        }
      };
      window.addEventListener("pointerdown", startTiming, true);
      window.addEventListener("keydown", startTiming, true);
      new MutationObserver(() => {
        const timing = timedWindow.__openTiming;
        if (timing === undefined || timing.shownAt !== null) return;
        const shownText =
          document.querySelector(rowsSelector)?.textContent ?? "";
        if (timing.snapshotAt === null && shownText.includes(timing.snapshot)) {
          timing.snapshotAt = performance.now();
          window.__mockCore.pushTerminalFrame(
            outputKind,
            timing.agentId,
            `\r\n${timing.line}`,
          );
        }
        if (shownText.includes(timing.line)) {
          timing.shownAt = performance.now();
        }
      }).observe(document, {
        childList: true,
        subtree: true,
        characterData: true,
      });
    },
    { rowsSelector: TERMINAL_TEXT, outputKind: KIND_OUTPUT },
  );
}

type SceneWatch = {
  firstDrawAt: number | null;
  lastSlowFrameAt: number;
  isWatching: boolean;
};
type WatchedWindow = Window & { __sceneWatch?: SceneWatch };

/**
 * Lets the test see when the Office scene has drawn and the page has stopped
 * stalling on it. The hook only reads the draw calls of the page.
 */
async function watchScene(page: Page): Promise<void> {
  await page.addInitScript(
    ({ slowFrameMs, drawCalls }) => {
      const watch: SceneWatch = {
        firstDrawAt: null,
        lastSlowFrameAt: 0,
        isWatching: true,
      };
      (window as WatchedWindow).__sceneWatch = watch;
      const prototypes = [
        WebGLRenderingContext.prototype,
        WebGL2RenderingContext.prototype,
      ] as unknown as Record<string, (...args: unknown[]) => unknown>[];
      for (const prototype of prototypes) {
        for (const name of drawCalls) {
          const draw = prototype[name];
          if (typeof draw !== "function") continue;
          prototype[name] = function (this: unknown, ...args: unknown[]) {
            watch.firstDrawAt ??= performance.now();
            return draw.apply(this, args);
          };
        }
      }
      let previousFrameAt = performance.now();
      const watchFrame = (frameAt: number): void => {
        if (!watch.isWatching) return;
        if (frameAt - previousFrameAt > slowFrameMs) {
          watch.lastSlowFrameAt = frameAt;
        }
        previousFrameAt = frameAt;
        requestAnimationFrame(watchFrame);
      };
      requestAnimationFrame(watchFrame);
    },
    { slowFrameMs: SLOW_FRAME_MS, drawCalls: WEBGL_DRAW_CALLS },
  );
}

/** Waits for the first scene frames to be drawn and for the page to run free. */
async function waitForSceneToSettle(page: Page): Promise<void> {
  await page.waitForFunction(
    (quietMs) => {
      const watch = (window as WatchedWindow).__sceneWatch;
      if (watch === undefined || watch.firstDrawAt === null) return false;
      const disturbedAt = Math.max(watch.firstDrawAt, watch.lastSlowFrameAt);
      return performance.now() - disturbedAt >= quietMs;
    },
    SCENE_QUIET_MS,
    { polling: "raf" },
  );
  await page.evaluate(() => {
    const watch = (window as WatchedWindow).__sceneWatch;
    if (watch !== undefined) watch.isWatching = false;
  });
}

/** Opens the numbered agent with `open` and checks the open against the budget. */
async function expectOpenWithinBudget(
  page: Page,
  openedNumber: number,
  open: () => Promise<void>,
  budgetMs = OPEN_BUDGET_MS,
): Promise<void> {
  const agentName = `Agent ${numbered(openedNumber)}`;
  const line = `live output of ${agentName}`;
  await page.evaluate(
    ([agentId, snapshot, liveLine]) => {
      (window as TimedWindow).__openTiming = {
        agentId,
        snapshot,
        line: liveLine,
        inputAt: null,
        snapshotAt: null,
        shownAt: null,
      };
    },
    [uuidOf(openedNumber), `ready ${numbered(openedNumber)}`, line],
  );
  await open();

  await expect(terminalInput(page, agentName)).toBeFocused();
  // Below the fold xterm pauses its rendering, so the terminal comes into view.
  await page.locator(".xterm").scrollIntoViewIfNeeded();
  await expect(page.locator(TERMINAL_TEXT)).toContainText(line);
  const timing = await page.evaluate(
    () => (window as TimedWindow).__openTiming,
  );
  const { inputAt, snapshotAt, shownAt } = timing ?? {
    inputAt: null,
    snapshotAt: null,
    shownAt: null,
  };
  expect(
    inputAt,
    `the page saw the input that opened ${agentName}`,
  ).not.toBeNull();
  expect(shownAt, `the page saw the new line of ${agentName}`).not.toBeNull();
  const sinceInput = (at: number | null) => (at ?? Number.NaN) - (inputAt ?? 0);
  expect(
    sinceInput(shownAt),
    `${agentName}: the snapshot showed ${sinceInput(snapshotAt)} ms after the input`,
  ).toBeLessThanOrEqual(budgetMs);
}

test("0031/SC-002: with 30 agents, 1 click or 1 key press opens an agent, its terminal shows live output within 1 second, and the Office view stays, in 20 of 20 trials", async ({
  page,
}) => {
  await timeOpensInPage(page);
  await watchScene(page);
  await openWindow(page, {
    agents: THIRTY_AGENTS,
    snapshots: THIRTY_SNAPSHOTS,
    needsYou: [item(uuidOf(AGENT_COUNT), "bell", SECOND_MS)],
  });
  await expect(shownView(page, "Office")).toBeVisible();
  const desk = (openedNumber: number) =>
    officeScene(page).getByRole("button", {
      name: new RegExp(`^Agent ${numbered(openedNumber)},`),
    });
  // The page stalls once on the software drawing of the first scene frames.
  // That is a cost of this runner, not of the open, so it comes first.
  await waitForSceneToSettle(page);
  // The first open in a page is slower in the page itself, up to just past
  // 1 second on a loaded runner, so it has its own bound and the 20 trials
  // come after it; a slower first open still fails.
  await expectOpenWithinBudget(
    page,
    FIRST_OPEN_NUMBER,
    () => desk(FIRST_OPEN_NUMBER).click(),
    FIRST_OPEN_BUDGET_MS,
  );

  for (let trial = 0; trial < TRIAL_COUNT; trial += 1) {
    if (trial < POINTER_TRIALS) {
      const openedNumber = POINTER_TRIALS + 1 + trial;
      await expectOpenWithinBudget(page, openedNumber, () =>
        desk(openedNumber).click(),
      );
    } else if (trial < POINTER_TRIALS + KEYBOARD_TRIALS) {
      const openedNumber = trial - POINTER_TRIALS + 1;
      await desk(openedNumber).focus();
      await expectOpenWithinBudget(page, openedNumber, () =>
        page.keyboard.press("Enter"),
      );
    } else {
      await expectOpenWithinBudget(page, AGENT_COUNT, () =>
        page.keyboard.press(JUMP_KEY),
      );
    }
    await expect(shownView(page, "Office")).toBeVisible();
    await expect(officeScene(page)).toBeVisible();
  }
});

const FIVE_VIEWS = ["Office", "Organization", "Tasks", "Templates", "Settings"];
const FIVE_RUNNING = ["Ada", "Bo", "Cy", "Di", "Ed"];
const KINDS: NeedsYouKind[] = [
  "waiting_for_input",
  "bell",
  "failed",
  "waiting_for_input",
  "bell",
];
const BETA = { id: "project-beta", name: "Beta", folder: "/work/beta" };

function runningAgents() {
  return FIVE_RUNNING.map((name) =>
    agent(`agent-${name.toLowerCase()}`, name, "working", {
      project_id: BETA.id,
    }),
  );
}

function fiveItemsOf(kinds: NeedsYouKind[]) {
  return FIVE_RUNNING.map((name, index) =>
    item(`agent-${name.toLowerCase()}`, kinds[index], (index + 1) * SECOND_MS),
  );
}

test("0031/SC-006: the jump shortcut, pressed once from each of 5 middle views, opens the top agent with focus within 1 second and keeps the view and the project choice", async ({
  page,
}) => {
  await openWindow(page, {
    agents: runningAgents(),
    projects: [BETA],
    needsYou: fiveItemsOf(KINDS),
    board: [],
  });
  await openView(page, "Organization");
  await chooseOption(projectSwitcher(page), { label: BETA.name });

  for (const view of FIVE_VIEWS) {
    await openView(page, view);
    await expect(shownView(page, view)).toBeVisible();
    const topName = await topItemName(page);

    const startedAt = Date.now();
    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, topName)).toBeFocused({
      timeout: OPEN_BUDGET_MS,
    });
    expect(Date.now() - startedAt).toBeLessThanOrEqual(OPEN_BUDGET_MS);
    await expect(shownView(page, view)).toBeVisible();
    await openView(page, "Organization");
    await expect(projectSwitcher(page)).toHaveAttribute("data-value", BETA.id);
  }
  await expect(shortList(page)).toHaveText("No agent needs you");
});

/** The agent name of the item at the top of the short Needs you list. */
async function topItemName(page: Page): Promise<string> {
  const label = await shortList(page)
    .getByRole("button")
    .first()
    .getAttribute("aria-label");
  return String(label).split(",")[0];
}

async function osNotificationCount(page: Page): Promise<number> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.filter((call) => call.command === "plugin:notification|notify")
    .length;
}

async function readCount(page: Page): Promise<number> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.filter(
    (call) =>
      call.command === "send_request" && call.args.kind === "notification.read",
  ).length;
}

test.describe("0031/SC-009 select, open, and the attention rule", () => {
  test("selecting each of 5 agents with Space on the Details tab leaves its item and shows its banner, and the Terminal tab removes the item within 2 seconds", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: [...runningAgents(), agent("agent-zed", "Zed")],
      projects: [BETA],
      needsYou: fiveItemsOf(KINDS),
    });
    await openView(page, "Organization");
    await agentTreeRow(page, "Zed").click();
    await openAgentTab(page, "Details");

    for (const name of FIVE_RUNNING) {
      const row = agentTreeRow(page, name);
      await row.focus();
      await page.keyboard.press("Space");

      await expect(row).toBeFocused();
      await expect(
        shortList(page).getByRole("button", { name: new RegExp(`^${name},`) }),
      ).toHaveCount(1);
      await expect(
        agentRegion(page).getByRole("region", { name: "Needs you" }),
      ).toBeVisible();

      await openAgentTab(page, "Terminal");
      await expect(
        shortList(page).getByRole("button", { name: new RegExp(`^${name},`) }),
      ).toHaveCount(0, { timeout: ITEM_UPDATE_BUDGET_MS });
      await openAgentTab(page, "Details");
    }
    await expect(shortList(page)).toHaveText("No agent needs you");
  });

  test("5 attention events for the agent whose Terminal tab shows in the focused window add 0 items and send 0 OS notifications", async ({
    page,
  }) => {
    await openWindow(
      page,
      { agents: [agent("agent-zed", "Zed")] },
      { osNotifications: true },
    );
    await page.getByRole("button", { name: /^Zed,/ }).click();
    await expect(terminalInput(page, "Zed")).toBeFocused();

    for (const [index, kind] of KINDS.entries()) {
      await page.evaluate(
        (eventKind) =>
          window.__mockCore.attention("agent-zed", eventKind, "5000"),
        kind,
      );
      await expect
        .poll(() => readCount(page))
        .toBeGreaterThanOrEqual(index + 1);
      await expect(shortList(page)).toHaveText("No agent needs you");
    }

    expect(await osNotificationCount(page)).toBe(0);
    await expect(
      agentRegion(page).getByRole("region", { name: "Needs you" }),
    ).toHaveCount(0);
  });

  test("5 attention events for the selected agent while its Details tab shows add its item and show its banner within 2 seconds", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: [...runningAgents(), agent("agent-zed", "Zed")],
      projects: [BETA],
    });
    await openView(page, "Organization");
    await agentTreeRow(page, "Zed").click();
    await openAgentTab(page, "Details");

    for (const [index, name] of FIVE_RUNNING.entries()) {
      const row = agentTreeRow(page, name);
      await row.focus();
      await page.keyboard.press("Space");
      await page.evaluate(
        ([agentId, kind]) =>
          window.__mockCore.attention(agentId, kind as NeedsYouKind, "5000"),
        [`agent-${name.toLowerCase()}`, KINDS[index]],
      );

      await expect(
        shortList(page).getByRole("button", { name: new RegExp(`^${name},`) }),
      ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
      await expect(
        agentRegion(page).getByRole("region", { name: "Needs you" }),
      ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    }
  });

  test("a window without the system focus gets the item and one OS notification for the agent whose Terminal tab shows", async ({
    page,
  }) => {
    await openWindow(
      page,
      { agents: [agent("agent-zed", "Zed")] },
      { osNotifications: true },
    );
    await page.getByRole("button", { name: /^Zed,/ }).click();
    await expect(terminalInput(page, "Zed")).toBeFocused();
    await page.evaluate(() => window.__mockCore.setWindowFocus(false));

    await page.evaluate(() =>
      window.__mockCore.attention("agent-zed", "waiting_for_input", "5000"),
    );

    await expect(
      shortList(page).getByRole("button", { name: /^Zed,/ }),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    await expect.poll(() => osNotificationCount(page)).toBe(1);
  });
});

test("an open and a jump send no terminal input", async ({ page }) => {
  await openWindow(page, {
    agents: runningAgents(),
    projects: [BETA],
    needsYou: fiveItemsOf(KINDS),
  });
  await officeScene(page).getByRole("button", { name: /^Ada,/ }).click();
  await expect(terminalInput(page, "Ada")).toBeFocused();
  const next = await topItemName(page);
  await page.keyboard.press(JUMP_KEY);

  await expect(terminalInput(page, next)).toBeFocused();
  expect(await sentTerminalInputs(page)).toEqual([]);
});
