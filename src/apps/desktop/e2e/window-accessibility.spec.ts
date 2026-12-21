// SPDX-License-Identifier: AGPL-3.0-or-later

// 0033 SC-001 to SC-008 (plan T21): the keyboard and layout contract of the
// window, run in the dark and in the light colour scheme. The contrast of
// every token pair is proven by the bun spec src/shell/theme/contrast.spec.ts;
// here axe checks the rendered text and the focus mark is measured on the
// controls. The widths of SC-004 are measured in layout-measure.spec.ts; the
// matrix below checks that every width shows no sideways scroll and reaches
// every view.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { navigationRow, openFilesAction, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  item,
  ITEM_UPDATE_BUDGET_MS,
  officeScene,
  openWindow,
  organizationTree,
  shortList,
  terminalInput,
} from "./support/window-fixtures";
import type { NeedsYouKind } from "../src/modules/needs-you/models/needs-you";

const FOCUS_SHORTCUT = "Alt+0";
const REGIONS_IN_ORDER = ["navigation", "middle", "agent", "status"];
const SCHEMES = ["dark", "light"] as const;
const DARK_GROUND = "rgb(20, 20, 20)";
const LIGHT_GROUND = "rgb(243, 243, 242)";
const MIN_REGION_PX = 360;
const MIN_FOCUS_MARK_PX = 2;
const POINTER_TRIES = 10;
const KEY_TRIES = 10;
const WIDE_VIEWPORT = { width: 1440, height: 900 };
const WIDTHS = [
  WIDE_VIEWPORT,
  { width: 1300, height: 900 },
  { width: 1299, height: 900 },
  { width: 960, height: 900 },
  { width: 959, height: 900 },
  { width: 360, height: 800 },
  // 1440 by 900 at 200% zoom
  { width: 720, height: 450 },
];
const VIEWS = [
  "Office",
  "Organization",
  "Needs you",
  "Tasks",
  "Templates",
  "Temps",
  "Schedules",
  "Notifications",
  "Settings",
  "About",
];
// What xterm writes for each of the 7 keys of SC-003.
const TERMINAL_KEYS: Record<string, string> = {
  F6: "\x1b[17~",
  "Shift+F6": "\x1b[17;2~",
  ArrowUp: "\x1b[A",
  ArrowDown: "\x1b[B",
  ArrowRight: "\x1b[C",
  ArrowLeft: "\x1b[D",
  Escape: "\x1b",
};

const AGENTS = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo"),
  agent("agent-cy", "Cy"),
  agent("agent-dee", "Dee"),
];
const NEEDS_YOU: [string, NeedsYouKind][] = [
  ["agent-ada", "bell"],
  ["agent-bo", "failed"],
  ["agent-cy", "bell"],
];

interface Trial {
  id: string;
  open: () => Promise<void>;
  origin: () => Locator;
}

const desk = (page: Page, id: string): Locator =>
  officeScene(page).locator(`button[data-agent-id="${id}"]`);
const row = (page: Page, id: string): Locator =>
  organizationTree(page).locator(`[data-agent-id="${id}"]`);
const separator = (page: Page): Locator =>
  page.getByRole("separator", { name: "Agent region width" });

async function openFresh(page: Page): Promise<void> {
  await openWindow(page, {
    agents: AGENTS,
    needsYou: NEEDS_YOU.map(([id, kind]) => item(id, kind, 5_000)),
  });
  await expect(officeScene(page)).toBeVisible();
}

/**
 * The tag of the first ancestor that cuts the focus mark of the focused
 * element (outline and its offset), or null when the whole mark shows.
 */
async function focusMarkClippedBy(page: Page): Promise<string | null> {
  return page.evaluate(() => {
    const element = document.activeElement as HTMLElement;
    const style = getComputedStyle(element);
    const reach =
      Number.parseFloat(style.outlineWidth) +
      Number.parseFloat(style.outlineOffset);
    const box = element.getBoundingClientRect();
    for (
      let parent = element.parentElement;
      parent !== null;
      parent = parent.parentElement
    ) {
      const parentStyle = getComputedStyle(parent);
      const edge = parent.getBoundingClientRect();
      const cutsSideways = parentStyle.overflowX !== "visible";
      const cutsVertically = parentStyle.overflowY !== "visible";
      const isCutSideways =
        cutsSideways &&
        (box.left - reach < edge.left + parent.clientLeft ||
          box.right + reach >
            edge.left + parent.clientLeft + parent.clientWidth);
      const isCutVertically =
        cutsVertically &&
        (box.top - reach < edge.top + parent.clientTop ||
          box.bottom + reach >
            edge.top + parent.clientTop + parent.clientHeight);
      if (isCutSideways || isCutVertically) return parent.tagName.toLowerCase();
    }
    return null;
  });
}

async function activeRegion(page: Page): Promise<string | null> {
  return page.evaluate(
    () =>
      document.activeElement
        ?.closest("[data-region]")
        ?.getAttribute("data-region") ?? null,
  );
}

async function sentInputs(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "terminal.input",
    )
    .map((call) =>
      Buffer.from(
        String((call.args.fields as { data: string }).data),
        "base64",
      ).toString(),
    );
}

async function widthOf(locator: Locator): Promise<number> {
  return (await locator.boundingBox())?.width ?? 0;
}

async function expectBothRegionsWideEnough(page: Page): Promise<void> {
  expect(await widthOf(agentRegion(page))).toBeGreaterThanOrEqual(
    MIN_REGION_PX,
  );
  expect(await widthOf(page.getByRole("main"))).toBeGreaterThanOrEqual(
    MIN_REGION_PX,
  );
}

for (const scheme of SCHEMES) {
  test.describe(`${scheme} colour scheme`, () => {
    test.beforeEach(async ({ page }) => {
      await page.emulateMedia({ colorScheme: scheme });
    });

    test("SC-001: F6 and Shift+F6 reach the 3 regions and the status bar, 0 pointer actions", async ({
      page,
    }) => {
      await openFresh(page);
      await expect(shortList(page)).toBeVisible();
      const forward: (string | null)[] = [];
      for (let press = 0; press < REGIONS_IN_ORDER.length; press += 1) {
        await page.keyboard.press("F6");
        forward.push(await activeRegion(page));
      }
      expect(forward).toEqual(REGIONS_IN_ORDER);

      const backward: (string | null)[] = [];
      for (let press = 0; press < REGIONS_IN_ORDER.length; press += 1) {
        await page.keyboard.press("Shift+F6");
        backward.push(await activeRegion(page));
      }
      expect(backward).toEqual(["agent", "middle", "navigation", "status"]);
    });

    test("SC-002: the focus shortcut returns to the origin in 10 of 10 trials", async ({
      page,
    }) => {
      await openFresh(page);
      const nameOf = (id: string) =>
        AGENTS.find((candidate) => candidate.id === id)?.name ?? "";
      const shortItem = (id: string) =>
        shortList(page).getByRole("button", {
          name: new RegExp(`^${nameOf(id)},`),
        });
      const trials: Trial[] = [
        ...AGENTS.map(({ id }) => ({
          id,
          open: () => desk(page, id).click(),
          origin: () => desk(page, id),
        })),
        ...NEEDS_YOU.map(([id]) => ({
          id,
          open: async () => {
            await openView(page, "Organization");
            await row(page, id).click();
          },
          origin: () => row(page, id),
        })),
        ...NEEDS_YOU.map(([id]) => ({
          id,
          open: () => shortItem(id).click(),
          // Opening an item reads it, so the item leaves the list and the
          // origin no longer shows: the agent's desk takes the focus.
          origin: () => desk(page, id),
        })),
      ];

      expect(trials).toHaveLength(10);
      for (const trial of trials) {
        await openFresh(page);
        await trial.open();
        const name = nameOf(trial.id);
        await expect(terminalInput(page, name)).toBeFocused();
        await page.keyboard.press(FOCUS_SHORTCUT);
        await expect(terminalInput(page, name)).not.toBeFocused();
        await expect(trial.origin()).toBeFocused();
      }
    });

    test("SC-002: without a shown origin, focus goes to the desk, the row, or the middle heading", async ({
      page,
    }) => {
      // The desk that opened the agent is gone from view: the row takes focus.
      await openFresh(page);
      await desk(page, "agent-ada").click();
      await openView(page, "Organization");
      await terminalInput(page, "Ada").focus();
      await page.keyboard.press(FOCUS_SHORTCUT);
      await expect(row(page, "agent-ada")).toBeFocused();

      // The Needs you item that opened the agent is gone: the desk takes focus.
      await openFresh(page);
      await shortList(page).getByRole("button", { name: /^Ada,/ }).click();
      await expect(terminalInput(page, "Ada")).toBeFocused();
      await page.keyboard.press(FOCUS_SHORTCUT);
      await expect(desk(page, "agent-ada")).toBeFocused();

      // The middle view has neither desk nor row: its heading takes focus.
      await openFresh(page);
      await desk(page, "agent-ada").click();
      await openView(page, "Templates");
      await terminalInput(page, "Ada").focus();
      await page.keyboard.press(FOCUS_SHORTCUT);
      await expect(
        page.getByRole("main", { name: "Templates" }).getByRole("heading", {
          level: 1,
        }),
      ).toBeFocused();
    });

    test("SC-003: in a focused terminal the 7 keys reach the CLI and the window does nothing", async ({
      page,
    }) => {
      await openFresh(page);
      await desk(page, "agent-ada").click();
      const input = terminalInput(page, "Ada");
      await expect(input).toBeFocused();

      const expected: string[] = [];
      for (const [key, sequence] of Object.entries(TERMINAL_KEYS)) {
        await page.keyboard.press(key);
        expected.push(sequence);
        await expect.poll(() => sentInputs(page)).toEqual(expected);
        await expect(input).toBeFocused();
      }
      await expect(page.getByRole("main", { name: "Office" })).toBeVisible();
    });

    test("SC-004: every width shows no sideways scroll and reaches 11 views and the agent region", async ({
      page,
    }) => {
      for (const size of WIDTHS) {
        await page.setViewportSize(size);
        await openFresh(page);
        for (const view of VIEWS) {
          await openView(page, view);
          await expect(
            page.getByRole("main", { name: view, exact: true }),
          ).toBeVisible();
        }
        await openView(page, "Office");
        const isSideways = await page.evaluate(
          () =>
            document.documentElement.scrollWidth >
            document.documentElement.clientWidth,
        );
        expect(isSideways, `${size.width} px`).toBe(false);
        await desk(page, "agent-ada").click();
        await expect(agentRegion(page)).toBeVisible();
        await page.keyboard.press(FOCUS_SHORTCUT);
        await expect(desk(page, "agent-ada")).toBeFocused();
      }
    });

    test("SC-005: axe finds no contrast violation in any view, and the focus mark is 2 px", async ({
      page,
    }) => {
      await openFresh(page);
      for (const view of VIEWS) {
        await openView(page, view);
        await expectNoViolations(page);
      }
      await openView(page, "Office");
      await desk(page, "agent-ada").click();
      await expect(terminalInput(page, "Ada")).toBeFocused();
      await expectNoViolations(page);

      // F6 is a key, so the focus mark shows as it does for a keyboard user.
      await page.keyboard.press("F6");
      const mark = await page.evaluate(() => {
        const style = getComputedStyle(document.activeElement as Element);
        return {
          width: Number.parseFloat(style.outlineWidth),
          style: style.outlineStyle,
        };
      });
      expect(mark.style).not.toBe("none");
      expect(mark.width).toBeGreaterThanOrEqual(MIN_FOCUS_MARK_PX);
    });

    test("SC-005: no container cuts the focus mark of a navigation row or a view tab", async ({
      page,
    }) => {
      await openFresh(page);
      await page.keyboard.press("F6");
      const controls = [
        navigationRow(page, /^Office/),
        navigationRow(page, /^Settings/),
        page
          .getByRole("list", { name: "Open views" })
          .getByRole("button", { name: "Office" }),
      ];
      for (const control of controls) {
        await control.focus();
        await expect(control).toBeFocused();
        expect(await focusMarkClippedBy(page)).toBeNull();
      }
    });

    test("SC-007: the agent region width changes in 10 of 10 pointer drags and 10 of 10 key presses", async ({
      page,
    }) => {
      await openFresh(page);
      const handle = separator(page);
      await expect(handle).toBeVisible();

      for (let attempt = 0; attempt < POINTER_TRIES; attempt += 1) {
        const before = await widthOf(agentRegion(page));
        const box = (await handle.boundingBox()) as {
          x: number;
          y: number;
          width: number;
          height: number;
        };
        const startX = box.x + box.width / 2;
        const y = box.y + box.height / 2;
        const shift = attempt % 2 === 0 ? -60 : 40;
        await page.mouse.move(startX, y);
        await page.mouse.down();
        await page.mouse.move(startX + shift, y, { steps: 4 });
        await page.mouse.up();
        expect(await widthOf(agentRegion(page))).not.toBe(before);
        await expectBothRegionsWideEnough(page);
      }

      await handle.focus();
      for (let attempt = 0; attempt < KEY_TRIES; attempt += 1) {
        const before = await widthOf(agentRegion(page));
        await page.keyboard.press(
          attempt % 2 === 0 ? "ArrowLeft" : "ArrowRight",
        );
        await expect.poll(() => widthOf(agentRegion(page))).not.toBe(before);
        await expectBothRegionsWideEnough(page);
      }
    });

    test("SC-008: the accessibility tree lists Navigation, the main region, and Agent", async ({
      page,
    }) => {
      await openFresh(page);
      const tree = await page.locator("body").ariaSnapshot();
      expect(tree).toContain('navigation "Navigation"');
      expect(tree).toMatch(/- main/);
      expect(tree).toContain('complementary "Agent"');
    });
  });
}

test("SC-006: the window follows the system setting from dark to light and back within 2 seconds", async ({
  page,
}) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openFresh(page);
  const ground = () =>
    page.evaluate(() => getComputedStyle(document.body).backgroundColor);

  for (const [scheme, expected] of [
    ["light", LIGHT_GROUND],
    ["dark", DARK_GROUND],
  ] as const) {
    await page.emulateMedia({ colorScheme: scheme });
    await expect
      .poll(ground, { timeout: ITEM_UPDATE_BUDGET_MS })
      .toBe(expected);
  }
});

for (const scheme of SCHEMES) {
  test(`0091/SC-010: a workspace tab with a line selection and an open tray shows no serious violation in the ${scheme} colour scheme`, async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: scheme });
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    await openView(page, "Organization");
    await agentTreeRow(page, "Ada").click();
    await openFilesAction(page);
    await page
      .getByRole("tablist", { name: "File view parts" })
      .getByRole("tab", { name: "Changes", exact: true })
      .click();
    await page
      .getByRole("list", { name: "Changed files" })
      .getByRole("button", { name: /main\.txt/ })
      .click();
    const diff = page.getByRole("region", { name: "Diff" });
    await diff.locator("tr[data-row-index='2'] [data-number]").first().click();
    await diff
      .locator("tr[data-row-index='3'] [data-number]")
      .first()
      .click({ modifiers: ["Shift"] });
    await page.getByRole("button", { name: "Add reference" }).click();
    await diff.locator("tr[data-row-index='1'] [data-number]").first().click();
    await expect(
      page.getByRole("button", { name: "Add reference" }),
    ).toBeVisible();
    await agentRegion(page)
      .getByRole("button", { name: "Show", exact: true })
      .click();
    await expect(
      agentRegion(page).getByRole("list", { name: "References of Ada" }),
    ).toBeVisible();

    await expectNoViolations(page);
  });
}
