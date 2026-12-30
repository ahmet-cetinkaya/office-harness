// SPDX-License-Identifier: AGPL-3.0-or-later

// 0070 and 0072: the Isometric office is the only office view. When the scene
// cannot show, an error with "Try again" and a Report button shows in its
// place, with no floor and no desk; while the app
// reads what it needs and checks the scene, only "Preparing the 3D office."
// shows, for at most 10 seconds. Tests hold the check with a window global or
// store a result (0051/A12), so no result depends on the speed of this
// computer.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent, Project } from "../src/modules/agent/models/agent";
import {
  agentId,
  agentName,
  allDesks,
  company,
  deskOf,
} from "./support/building-fixtures";
import { chooseOption } from "./support/choice-field";
import {
  holdSceneCheck,
  loseSceneContext,
  pauseClock,
  preparingText,
  recordLiveTexts,
  sceneCanvas,
  sceneError,
  setPageHidden,
  type HeldCheckReport,
} from "./support/isometric-fixtures";
import {
  checkedAvailable,
  checkedUnavailable,
  MOCK_APP_VERSION,
  storedOfficeView,
  type StoredSceneCheck,
} from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agentHeading,
  lastWrittenView,
  officeScene,
  openWindow,
  projectSwitcher,
  searchField,
  terminalInput,
} from "./support/window-fixtures";

const PREPARING_TEXT = "Preparing the 3D office.";
const ERROR_TEXTS = {
  cannot_start: "The 3D office cannot start on this computer.",
  too_slow: "This computer draws the 3D office too slowly.",
  lost: "The 3D office stopped drawing.",
} as const;
type ErrorReason = keyof typeof ERROR_TEXTS;

const TWELVE_AGENTS = { teamSizes: [4, 4, 3], looseAgents: 0 };
const THIRTY_AGENTS = { teamSizes: [8, 8, 8], looseAgents: 5 };
const PROJECTS: Project[] = [
  { id: "p-alpha", name: "Alpha", folder: "/work/alpha" },
  { id: "p-beta", name: "Beta", folder: "/work/beta" },
];
/** The style values an earlier version could have stored, and none (SC-001). */
const LEGACY_STYLES: unknown[] = ["flat", "isometric", "lounge", 7, undefined];
const OPEN_LIMIT_MS = 10_000;
const ERROR_LIMIT_MS = 2_000;
const FIRST_FRAME_ERROR_LIMIT_MS = 2_500;
const PREPARING_LIMIT_MS = 10_000;
const BEFORE_LIMIT_MS = 9_900;
const AFTER_LIMIT_MS = 10_500;
const SHORT_HOLD_MS = 300;
const PREPARING_HOLD_MS = 3_000;
const LONG_HOLD_MS = 12_000;
const OFFICE_LOAD_DELAY_MS = 12_000;
/** A second announcement of a text would come within this time. */
const SETTLE_MS = 1_000;
const TRIES = 10;
const FEW_TRIES = 5;
const TRY_AGAIN_PASSES = 3;
const SCENE_ROUNDS = 20;
const NARROW = { width: 360, height: 800 };
/** A 1280 by 720 window at 200 percent zoom. */
const ZOOMED = { width: 640, height: 360 };

const NOT_CHECKED = storedOfficeView(null);
const CANNOT_START_WRITTEN = `"scene_check":{"result":"unavailable","reason":"cannot_start","app_version":"${MOCK_APP_VERSION}"}`;
const AVAILABLE_WRITTEN = `"scene_check":{"result":"available","reason":null,"app_version":"${MOCK_APP_VERSION}"}`;

function twelveAgents(projectId?: string) {
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  const placed: Agent[] =
    projectId === undefined
      ? agents
      : agents.map((entry) => ({ ...entry, project_id: projectId }));
  return { agents: placed, projects: PROJECTS, hierarchy };
}

function thirtyAgents() {
  const { agents, hierarchy } = company(THIRTY_AGENTS);
  return { agents, projects: [], hierarchy };
}

function storedWithReason(reason: "cannot_start" | "too_slow"): string {
  return storedOfficeView(checkedUnavailable(reason));
}

/** A stored last view with a project, an agent, and a tab, and an old style value. */
function storedRestore(
  legacyStyle: unknown,
  sceneCheck: StoredSceneCheck,
): string {
  return JSON.stringify({
    project: "p-alpha",
    agent: agentId(5),
    terminal_open: false,
    view: "office",
    agent_tab: "details",
    ...(legacyStyle === undefined ? {} : { office_style: legacyStyle }),
    scene_check: sceneCheck,
  });
}

const tryAgainButton = (page: Page) =>
  page.getByRole("button", { name: "Try again" });
const reportButton = (page: Page) =>
  page.getByRole("button", { name: "Report this problem" });

const officeHeading = (page: Page) =>
  officeScene(page).getByRole("heading", { name: "Office building" });

const hasWritten = async (page: Page, text: string): Promise<boolean> =>
  (await lastWrittenView(page))?.includes(text) ?? false;

/**
 * Records, from the first script of the page, every text the polite live
 * region gets, so an announcement at start is not missed.
 */
async function recordSaidFromStart(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const said: string[] = [];
    (window as unknown as { said: string[] }).said = said;
    new MutationObserver((records) => {
      for (const record of records) {
        const region = record.target as Element;
        if (region.closest?.("[aria-live='polite']") == null) continue;
        for (const node of record.addedNodes) said.push(node.textContent ?? "");
      }
    }).observe(document, { childList: true, subtree: true });
  });
}

async function timesSaid(page: Page, text: string): Promise<number> {
  const said = await page.evaluate(
    () => (window as unknown as { said: string[] }).said,
  );
  return said.filter((entry) => entry.includes(text)).length;
}

/** Waits until the text is said `count` times in all, then checks no more follow. */
async function expectSaidTimes(
  page: Page,
  text: string,
  count: number,
): Promise<void> {
  await expect.poll(() => timesSaid(page, text)).toBe(count);
  await page.waitForTimeout(SETTLE_MS);
  expect(await timesSaid(page, text)).toBe(count);
}

/**
 * Counts, from the first script of the page, every Flat floor that is put in
 * the page, so a brief Flat render is seen too (review N5). A floor of the
 * scene carries its props in `data-furniture`; a Flat floor does not.
 */
async function countFlatFloorsFromStart(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const counter = window as unknown as { flatFloors: number };
    counter.flatFloors = 0;
    const flatFloor = "[data-floor]:not([data-furniture])";
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (!(node instanceof Element)) continue;
          const own = node.matches(flatFloor) ? 1 : 0;
          counter.flatFloors += own + node.querySelectorAll(flatFloor).length;
        }
      }
    }).observe(document, { childList: true, subtree: true });
  });
}

const flatFloorsSeen = (page: Page): Promise<number> =>
  page.evaluate(() => (window as unknown as { flatFloors: number }).flatFloors);

/** Notes the page time at which the Preparing text was first put in the page. */
async function notePreparingStart(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const note = window as unknown as { preparingAt: number | null };
    note.preparingAt = null;
    new MutationObserver(() => {
      if (note.preparingAt !== null) return;
      if (document.querySelector("[data-scene-preparing]") !== null) {
        note.preparingAt = Date.now();
      }
    }).observe(document, { childList: true, subtree: true });
  });
}

/** Runs the paused clock to `msAfterStart` after the Preparing text appeared. */
async function runClockToPreparingTime(
  page: Page,
  msAfterStart: number,
): Promise<void> {
  const { preparingAt, now } = await page.evaluate(() => ({
    preparingAt: (window as unknown as { preparingAt: number | null })
      .preparingAt,
    now: Date.now(),
  }));
  if (preparingAt === null) throw new Error("The Preparing text never showed.");
  const remaining = preparingAt + msAfterStart - now;
  expect(remaining).toBeGreaterThan(0);
  await page.clock.runFor(remaining);
}

/** Counts the controls whose name or text speaks of a style of the office. */
function styleControlCount(page: Page): Promise<number> {
  return page.evaluate(() => {
    const stylePattern = /\b(isometric|flat|style)\b/i;
    const controls = document.querySelectorAll(
      "button, input, select, [role='radio'], [role='switch'], [role='menuitem'], [role='menuitemradio'], [role='option'], [role='tab'], [role='checkbox']",
    );
    return [...controls].filter((control) => {
      // The icon palette "Dark (GitHub style)" names an editor theme, not an
      // office style (0071).
      if (control.closest("[aria-labelledby='icon-color-heading']")) {
        return false;
      }
      const label =
        control.id === ""
          ? ""
          : (document.querySelector(`label[for="${CSS.escape(control.id)}"]`)
              ?.textContent ?? "");
      const names = [
        control.getAttribute("aria-label") ?? "",
        control.textContent ?? "",
        control.closest("label")?.textContent ?? "",
        label,
      ];
      return stylePattern.test(names.join(" "));
    }).length;
  });
}

/** Changes the report of every next held check of the page. */
async function setHeldReport(
  page: Page,
  report: HeldCheckReport,
): Promise<void> {
  await page.evaluate((next) => {
    const held = (
      window as unknown as {
        __OFFICE_SCENE_CHECK__: { holdMs: number; report: string };
      }
    ).__OFFICE_SCENE_CHECK__;
    held.report = next;
  }, report);
}

test("SC-001: for each of 5 stored style values the scene shows, no control names a style, and the view is restored", async ({
  context,
}) => {
  for (const legacyStyle of LEGACY_STYLES) {
    const page = await context.newPage();
    const startedAt = Date.now();
    await openWindow(page, {
      ...twelveAgents("p-alpha"),
      lastView: storedRestore(legacyStyle, checkedAvailable()),
    });
    await expect(sceneCanvas(page)).toBeVisible();
    await expect(sceneError(page)).toHaveCount(0);
    expect(await styleControlCount(page)).toBe(0);
    await expect(projectSwitcher(page)).toContainText("Alpha");
    await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
    await expect(
      page
        .getByRole("tablist", { name: "Agent parts" })
        .getByRole("tab", { name: "Details" }),
    ).toHaveAttribute("aria-selected", "true");

    // 0051/SC-001: a named agent's desk is found and its terminal opened.
    await searchField(page).fill(agentName(7));
    await deskOf(page, agentId(7)).click();
    await expect(terminalInput(page, agentName(7))).toBeFocused();
    expect(Date.now() - startedAt).toBeLessThan(OPEN_LIMIT_MS);

    await openView(page, "Settings");
    expect(await styleControlCount(page)).toBe(0);
    await page.close();
  }
});

test("SC-002: a stored Flat style value is gone from the next store, 5 of 5", async ({
  context,
}) => {
  for (let attempt = 0; attempt < FEW_TRIES; attempt += 1) {
    const page = await context.newPage();
    await openWindow(page, {
      ...twelveAgents(),
      lastView: storedOfficeView(checkedAvailable(), { legacyStyle: "flat" }),
    });
    await expect(sceneCanvas(page)).toBeVisible();
    await deskOf(page, agentId(2)).focus();
    await page.keyboard.press("Space");
    await expect
      .poll(async () => (await lastWrittenView(page)) ?? "")
      .toContain(agentId(2));
    expect(await lastWrittenView(page)).not.toContain("office_style");
    await page.close();
  }
});

test("SC-003: with the scene Available, 20 starts put 0 Flat floors in the page", async ({
  page,
}) => {
  // Slow on a loaded machine: 20 drawings of the scene.
  test.slow();
  await countFlatFloorsFromStart(page);
  await openWindow(page, twelveAgents());
  for (let start = 0; start < SCENE_ROUNDS; start += 1) {
    if (start > 0) await page.reload();
    await expect(sceneCanvas(page)).toBeVisible();
    await expect(allDesks(page)).toHaveCount(12);
  }
  expect(await flatFloorsSeen(page)).toBe(0);
});

test("SC-003: with the scene Available, 20 returns put 0 Flat floors in the page", async ({
  page,
}) => {
  await countFlatFloorsFromStart(page);
  await openWindow(page, twelveAgents());
  for (let round = 0; round < SCENE_ROUNDS; round += 1) {
    await openView(page, "Templates");
    await openView(page, "Office");
    await expect(sceneCanvas(page)).toBeVisible();
  }
  expect(await flatFloorsSeen(page)).toBe(0);
});

for (const versionCase of [
  { name: "the app version is read", tries: TRIES, appVersionFailure: false },
  {
    name: "the app version cannot be read",
    tries: FEW_TRIES,
    appVersionFailure: true,
  },
]) {
  test(`SC-003: with the check held 3 s, Preparing shows with 0 desks until the scene, said once (${versionCase.name})`, async ({
    context,
  }) => {
    // Slow on a loaded machine: up to 10 windows, each with a drawn scene.
    test.slow();
    for (let attempt = 0; attempt < versionCase.tries; attempt += 1) {
      const page = await context.newPage();
      await page.clock.install();
      await recordSaidFromStart(page);
      await countFlatFloorsFromStart(page);
      await holdSceneCheck(page, PREPARING_HOLD_MS, "check-passed");
      await openWindow(
        page,
        { ...twelveAgents(), lastView: NOT_CHECKED },
        { appVersionFailure: versionCase.appVersionFailure },
      );
      await expect(preparingText(page)).toHaveText(PREPARING_TEXT);
      await expect(allDesks(page)).toHaveCount(0);
      await page.clock.runFor(PREPARING_HOLD_MS);
      await expect(sceneCanvas(page)).toBeVisible();
      await expect(preparingText(page)).toHaveCount(0);
      expect(await flatFloorsSeen(page)).toBe(0);
      await expectSaidTimes(page, PREPARING_TEXT, 1);
      await page.close();
    }
  });
}

test("SC-003: a check held past 10 s ends as cannot start after 9.9 s and by 10.5 s, and is stored, 5 of 5", async ({
  context,
}) => {
  for (let attempt = 0; attempt < FEW_TRIES; attempt += 1) {
    const page = await context.newPage();
    await page.clock.install();
    await notePreparingStart(page);
    await holdSceneCheck(page, LONG_HOLD_MS, "check-passed");
    await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
    await expect(preparingText(page)).toBeVisible();
    await pauseClock(page);
    await runClockToPreparingTime(page, BEFORE_LIMIT_MS);
    await expect(sceneError(page)).toHaveCount(0);
    await expect(preparingText(page)).toBeVisible();
    await runClockToPreparingTime(page, AFTER_LIMIT_MS);
    await expect(sceneError(page)).toContainText(ERROR_TEXTS.cannot_start);
    await expect(allDesks(page)).toHaveCount(0);
    await expect.poll(() => hasWritten(page, CANNOT_START_WRITTEN)).toBe(true);
    await page.close();
  }
});

test("SC-003: a shown scene with no first frame gives the cannot start error within 2.5 s, 5 of 5 (FR-007)", async ({
  context,
}) => {
  // Slow on a loaded machine: 5 waits for a first frame that never comes.
  test.slow();
  for (let attempt = 0; attempt < FEW_TRIES; attempt += 1) {
    const page = await context.newPage();
    await page.addInitScript(() => {
      window.requestAnimationFrame = () => 0;
      const times = window as unknown as {
        sceneAt: number | null;
        errorAt: number | null;
      };
      times.sceneAt = null;
      times.errorAt = null;
      new MutationObserver(() => {
        const now = performance.now();
        if (
          times.sceneAt === null &&
          document.querySelector("[data-isometric-building]") !== null
        ) {
          times.sceneAt = now;
        }
        if (
          times.errorAt === null &&
          document.querySelector("[data-scene-error]") !== null
        ) {
          times.errorAt = now;
        }
      }).observe(document, { childList: true, subtree: true });
    });
    await openWindow(page, twelveAgents());
    await expect(sceneError(page)).toContainText(ERROR_TEXTS.cannot_start, {
      timeout: FIRST_FRAME_ERROR_LIMIT_MS + ERROR_LIMIT_MS,
    });
    const { sceneAt, errorAt } = await page.evaluate(() => {
      const kept = window as unknown as { sceneAt: number; errorAt: number };
      return { sceneAt: kept.sceneAt, errorAt: kept.errorAt };
    });
    expect(errorAt - sceneAt).toBeLessThanOrEqual(FIRST_FRAME_ERROR_LIMIT_MS);
    await expect.poll(() => hasWritten(page, CANNOT_START_WRITTEN)).toBe(true);
    await page.close();
  }
});

for (const reason of ["cannot_start", "too_slow", "lost"] as ErrorReason[]) {
  test(`0051/SC-003: the ${reason} reason shows its error, Try again, and Report this problem within 2 s, with 0 floors and 0 desks, 10 of 10`, async ({
    context,
  }) => {
    for (let attempt = 0; attempt < TRIES; attempt += 1) {
      const page = await context.newPage();
      if (reason === "lost") {
        await openWindow(page, twelveAgents());
        await expect(sceneCanvas(page)).toBeVisible();
        await loseSceneContext(page);
      } else {
        await openWindow(page, {
          ...twelveAgents(),
          lastView: storedWithReason(reason),
        });
      }
      await expect(sceneError(page)).toContainText(ERROR_TEXTS[reason], {
        timeout: ERROR_LIMIT_MS,
      });
      await expect(tryAgainButton(page)).toBeVisible();
      await expect(reportButton(page)).toBeVisible();
      await expect(allDesks(page)).toHaveCount(0);
      await expect(officeScene(page).locator("[data-floor]")).toHaveCount(0);
      await expect(sceneCanvas(page)).toHaveCount(0);
      await page.close();
    }
  });
}

test("0051/SC-003: Try again shows the scene when the check passes, 3 of 3", async ({
  page,
}) => {
  await holdSceneCheck(page, SHORT_HOLD_MS, "check-passed");
  await openWindow(page, {
    ...twelveAgents(),
    lastView: storedWithReason("too_slow"),
  });
  for (let pass = 0; pass < TRY_AGAIN_PASSES; pass += 1) {
    await expect(sceneError(page)).toBeVisible();
    await tryAgainButton(page).click();
    await expect(sceneCanvas(page)).toBeVisible();
    await expect(sceneError(page)).toHaveCount(0);
    await loseSceneContext(page);
  }
});

test("SC-004: each error is said once per show, 10 of 10, and other changes add none", async ({
  page,
  context,
}) => {
  // Slow on a loaded machine: 10 shown errors, each heard.
  test.slow();
  await recordSaidFromStart(page);
  await holdSceneCheck(page, SHORT_HOLD_MS, "check-too-slow");
  await openWindow(page, {
    ...twelveAgents("p-alpha"),
    lastView: storedWithReason("too_slow"),
  });
  // Show 1 at the start, and shows 2 to 4 after a failing Try again.
  await expect(sceneError(page)).toContainText(ERROR_TEXTS.too_slow);
  await expectSaidTimes(page, ERROR_TEXTS.too_slow, 1);
  for (let show = 2; show <= 4; show += 1) {
    await tryAgainButton(page).click();
    await expect(sceneError(page)).toContainText(ERROR_TEXTS.too_slow);
    await expectSaidTimes(page, ERROR_TEXTS.too_slow, show);
  }
  // Shows 5 to 7 after a loss of the scene.
  await setHeldReport(page, "check-passed");
  for (let loss = 1; loss <= 3; loss += 1) {
    await tryAgainButton(page).click();
    await expect(sceneCanvas(page)).toBeVisible();
    await loseSceneContext(page);
    await expect(sceneError(page)).toContainText(ERROR_TEXTS.lost);
    await expectSaidTimes(page, ERROR_TEXTS.lost, loss);
  }
  // A search, a project choice, focus, and the visibility say nothing more.
  await tryAgainButton(page).focus();
  await searchField(page).fill(agentName(1));
  await chooseOption(projectSwitcher(page), { label: "Beta" });
  await setPageHidden(page, true);
  await setPageHidden(page, false);
  await expectSaidTimes(page, ERROR_TEXTS.lost, 3);

  // Shows 8 to 10 when the window opens with the error.
  for (let show = 8; show <= 10; show += 1) {
    const opened = await context.newPage();
    await recordSaidFromStart(opened);
    await openWindow(opened, {
      ...twelveAgents(),
      lastView: storedWithReason("cannot_start"),
    });
    await expect(sceneError(opened)).toBeVisible();
    await expectSaidTimes(opened, ERROR_TEXTS.cannot_start, 1);
    await opened.close();
  }
});

/** Opens a new window on the stored view and returns it with the error text, or null. */
async function restartWith(
  page: Page,
  stored: string,
): Promise<{ restarted: Page; error: string | null }> {
  const restarted = await page.context().newPage();
  await openWindow(restarted, { ...twelveAgents(), lastView: stored });
  await expect(
    sceneCanvas(restarted).or(sceneError(restarted)).first(),
  ).toBeVisible();
  const error =
    (await sceneError(restarted).count()) === 0
      ? null
      : await sceneError(restarted).innerText();
  return { restarted, error };
}

test("SC-005: a stored reason shows at each restart with no control to hide it; a passing or failing Try again changes what restarts show", async ({
  page,
}) => {
  // Slow on a loaded machine: 17 windows.
  test.slow();
  for (let restart = 0; restart < FEW_TRIES; restart += 1) {
    const { restarted, error } = await restartWith(
      page,
      storedWithReason("too_slow"),
    );
    expect(error).toContain(ERROR_TEXTS.too_slow);
    await expect(sceneError(restarted).getByRole("button")).toHaveCount(2);
    await expect(tryAgainButton(restarted)).toBeVisible();
    await expect(reportButton(restarted)).toBeVisible();
    await restarted.close();
  }

  await holdSceneCheck(page, SHORT_HOLD_MS, "check-passed");
  await openWindow(page, {
    ...twelveAgents(),
    lastView: storedWithReason("too_slow"),
  });
  await tryAgainButton(page).click();
  await expect(sceneCanvas(page)).toBeVisible();
  await expect.poll(() => hasWritten(page, AVAILABLE_WRITTEN)).toBe(true);
  const passed = String(await lastWrittenView(page));
  for (let restart = 0; restart < FEW_TRIES; restart += 1) {
    const { restarted, error } = await restartWith(page, passed);
    expect(error).toBeNull();
    await expect(sceneCanvas(restarted)).toBeVisible();
    await restarted.close();
  }

  const failing = await page.context().newPage();
  await holdSceneCheck(failing, SHORT_HOLD_MS, "start-failed");
  await openWindow(failing, {
    ...twelveAgents(),
    lastView: storedWithReason("too_slow"),
  });
  await tryAgainButton(failing).click();
  await expect(sceneError(failing)).toContainText(ERROR_TEXTS.cannot_start);
  await expect.poll(() => hasWritten(failing, CANNOT_START_WRITTEN)).toBe(true);
  const failed = String(await lastWrittenView(failing));
  for (let restart = 0; restart < FEW_TRIES; restart += 1) {
    const { restarted, error } = await restartWith(page, failed);
    expect(error).toContain(ERROR_TEXTS.cannot_start);
    await restarted.close();
  }
});

test("SC-006: a loss puts focus on Try again, says only the error, and keeps the search and the agent, and a passing Try again keeps the search and the agent, 10 of 10", async ({
  page,
}) => {
  // Slow on a loaded machine: 11 drawings of the scene with 30 agents.
  test.slow();
  await holdSceneCheck(page, SHORT_HOLD_MS, "check-passed");
  await openWindow(page, thirtyAgents());
  await expect(sceneCanvas(page)).toBeVisible();
  await searchField(page).fill("Agent");
  await deskOf(page, agentId(5)).focus();
  await page.keyboard.press("Space");
  await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
  await recordLiveTexts(page);
  for (let round = 0; round < TRIES; round += 1) {
    await deskOf(page, agentId(3)).focus();
    await loseSceneContext(page);
    await expect(sceneError(page)).toBeVisible();
    await expect(tryAgainButton(page)).toBeFocused();
    await expectSaidTimes(page, ERROR_TEXTS.lost, round + 1);
    await expect(searchField(page)).toHaveValue("Agent");
    await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
    expect(await timesSaid(page, "is gone.")).toBe(0);

    await tryAgainButton(page).click();
    await expect(sceneCanvas(page)).toBeVisible();
    await expect(searchField(page)).toHaveValue("Agent");
    await expect(agentHeading(page)).toHaveText(new RegExp(agentName(5)));
  }
});

test("Office not loaded: a slow office list shows its loading state, no Preparing, no error, and stores nothing", async ({
  page,
}) => {
  await page.clock.install();
  await recordSaidFromStart(page);
  await holdSceneCheck(page, PREPARING_HOLD_MS, "check-passed");
  await openWindow(page, {
    ...twelveAgents(),
    lastView: NOT_CHECKED,
    agentListDelayMs: OFFICE_LOAD_DELAY_MS,
  });
  await expect(page.getByText("Loading the office.")).toBeVisible();
  await page.clock.runFor(OFFICE_LOAD_DELAY_MS - SETTLE_MS);
  await expect(page.getByText("Loading the office.")).toBeVisible();
  await expect(preparingText(page)).toHaveCount(0);
  await expect(sceneError(page)).toHaveCount(0);
  expect(await timesSaid(page, PREPARING_TEXT)).toBe(0);
  expect(await timesSaid(page, ERROR_TEXTS.cannot_start)).toBe(0);
  expect(await lastWrittenView(page)).toBeNull();

  await page.clock.runFor(SETTLE_MS * 2);
  await expect(preparingText(page)).toHaveText(PREPARING_TEXT);
  await page.clock.runFor(PREPARING_HOLD_MS);
  await expect(sceneCanvas(page)).toBeVisible();
});

test("Office not loaded: a failed office load left for 12 s shows its failure, no Preparing, no error, and stores nothing", async ({
  page,
}) => {
  await page.clock.install();
  await recordSaidFromStart(page);
  await openWindow(page, {
    ...twelveAgents(),
    lastView: NOT_CHECKED,
    agentListFailure: { code: "internal", message: "the list read broke" },
  });
  await expect(page.getByText("The office did not load.")).toBeVisible();
  await page.clock.runFor(LONG_HOLD_MS);
  await expect(page.getByText("The office did not load.")).toBeVisible();
  await expect(preparingText(page)).toHaveCount(0);
  await expect(sceneError(page)).toHaveCount(0);
  expect(await timesSaid(page, PREPARING_TEXT)).toBe(0);
  expect(await timesSaid(page, ERROR_TEXTS.cannot_start)).toBe(0);
  expect(await lastWrittenView(page)).toBeNull();
});

test("FR-005: Next waiting and a Floors list row during Preparing keep focus and say the Preparing text once each", async ({
  page,
}) => {
  await holdSceneCheck(page, LONG_HOLD_MS * 5, "check-passed");
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await recordLiveTexts(page);

  const nextWaiting = page.getByRole("button", { name: "Next waiting" });
  await nextWaiting.focus();
  await page.keyboard.press("Enter");
  await expectSaidTimes(page, PREPARING_TEXT, 1);
  await expect(nextWaiting).toBeFocused();

  const row = page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("region", { name: "Floors" })
    .getByRole("button")
    .first();
  await row.focus();
  await page.keyboard.press("Enter");
  await expectSaidTimes(page, PREPARING_TEXT, 2);
  await expect(row).toBeFocused();
});

test("FR-005: the empty office shows Preparing with New agent, then the error with New agent below it", async ({
  page,
}) => {
  await page.clock.install();
  await holdSceneCheck(page, PREPARING_HOLD_MS, "check-too-slow");
  await openWindow(page, { agents: [], projects: [], lastView: NOT_CHECKED });
  await expect(preparingText(page)).toContainText(PREPARING_TEXT);
  await expect(
    preparingText(page).getByRole("button", { name: "New agent" }),
  ).toBeVisible();
  await page.clock.runFor(PREPARING_HOLD_MS);
  await expect(sceneError(page)).toContainText(ERROR_TEXTS.too_slow);
  const errorBox = await sceneError(page).boundingBox();
  const newAgentBox = await page
    .getByRole("button", { name: "New agent" })
    .boundingBox();
  expect(errorBox).not.toBeNull();
  expect(newAgentBox).not.toBeNull();
  expect(errorBox!.y).toBeLessThan(newAgentBox!.y);
});

test("FR-005: No agent matches the search shows above the error", async ({
  page,
}) => {
  await openWindow(page, {
    ...twelveAgents(),
    lastView: storedWithReason("cannot_start"),
  });
  await expect(sceneError(page)).toBeVisible();
  await searchField(page).fill("nobody by this name");
  const noMatch = page.getByText("No agent matches the search.");
  await expect(noMatch).toBeVisible();
  const noMatchBox = await noMatch.boundingBox();
  const errorBox = await sceneError(page).boundingBox();
  expect(noMatchBox!.y).toBeLessThan(errorBox!.y);
});

for (const key of ["Enter", "Space"]) {
  test(`PB-5: Try again works with ${key}, shows a focus mark, and moves focus to the heading`, async ({
    page,
  }) => {
    await holdSceneCheck(page, SHORT_HOLD_MS * 10, "check-passed");
    await openWindow(page, {
      ...twelveAgents(),
      lastView: storedWithReason("too_slow"),
    });
    await tryAgainButton(page).focus();
    const outline = await tryAgainButton(page).evaluate(
      (button) => getComputedStyle(button).outlineStyle,
    );
    expect(outline).not.toBe("none");
    await page.keyboard.press(key);
    await expect(preparingText(page)).toBeVisible();
    await expect(officeHeading(page)).toBeFocused();
    await expect(sceneCanvas(page)).toBeVisible();
  });
}

for (const size of [
  { name: "a 360 CSS px window", viewport: NARROW },
  { name: "200 percent zoom", viewport: ZOOMED },
]) {
  test(`PB-5: the error and the Preparing text wrap at ${size.name}, with Try again in view and no side scroll`, async ({
    page,
  }) => {
    await page.setViewportSize(size.viewport);
    await page.clock.install();
    await holdSceneCheck(page, PREPARING_HOLD_MS, "check-too-slow");
    await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
    await expect(preparingText(page)).toBeVisible();
    await expectFitsWidth(page, preparingText(page), size.viewport.width);
    await page.clock.runFor(PREPARING_HOLD_MS);
    await expect(sceneError(page)).toBeVisible();
    await expectFitsWidth(page, sceneError(page), size.viewport.width);
    await tryAgainButton(page).scrollIntoViewIfNeeded();
    await expect(tryAgainButton(page)).toBeInViewport();
    await expectFitsWidth(page, tryAgainButton(page), size.viewport.width);
  });
}

async function expectFitsWidth(
  page: Page,
  element: Locator,
  width: number,
): Promise<void> {
  const box = await element.boundingBox();
  expect(box).not.toBeNull();
  expect(box!.x).toBeGreaterThanOrEqual(0);
  expect(box!.x + box!.width).toBeLessThanOrEqual(width);
  const sideScrolls = await page.evaluate(() =>
    [
      document.scrollingElement,
      document.querySelector("[data-scroll-area]"),
    ].map((scroller) =>
      scroller === null ? 0 : scroller.scrollWidth - scroller.clientWidth,
    ),
  );
  expect(sideScrolls).toEqual([0, 0]);
}

test("the limit counts only while the page is visible (0070/D5, OD-1)", async ({
  page,
}) => {
  await page.clock.install();
  await notePreparingStart(page);
  await holdSceneCheck(page, LONG_HOLD_MS * 5, "check-passed");
  await openWindow(page, { ...twelveAgents(), lastView: NOT_CHECKED });
  await expect(preparingText(page)).toBeVisible();
  await pauseClock(page);
  await setPageHidden(page, true);
  await page.clock.runFor(PREPARING_LIMIT_MS * 2);
  await setPageHidden(page, false);
  await expect(sceneError(page)).toHaveCount(0);
  await expect(preparingText(page)).toBeVisible();
  await page.clock.runFor(PREPARING_LIMIT_MS + SETTLE_MS);
  await expect(sceneError(page)).toContainText(ERROR_TEXTS.cannot_start);
});
