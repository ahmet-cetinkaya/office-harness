// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openFilesAction, openView } from "./support/navigation";
import {
  agent,
  agentTreeRow,
  expectNoViolations,
  lastWrittenView,
  openWindow,
} from "./support/window-fixtures";

const OFFICE: OfficeSeed = { agents: [agent("agent-ada", "Ada")] };
const DESKTOP = { width: 1280, height: 720 };
// Longer than the hold of 300 ms, so the press becomes a drag.
const HOLD_WAIT_MS = 450;
const MOVE_STEPS = 6;
// A clock pauses only at a time that is still to come.
const CLOCK_LEAD_MS = 10_000;
const WRITE_BUDGET_MS = 3_000;
// Far enough below the strip that the pointer is outside it.
const OUTSIDE_STRIP_PX = 200;
const OPENED = ["Organization", "Tasks", "Settings"];
// More than the hold slop of 6 px.
const PAST_SLOP_PX = 10;
// A second pointer, as a pen or a second finger, beside the mouse.
const SECOND_POINTER_ID = 2;
// A narrow window where all views together overflow the strip.
const NARROW = { width: 900, height: 720 };
const ALL_VIEWS = [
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
// How much of the last tab the scrolled strip hides.
const HIDDEN_PART_PX = 20;
// Layout snaps boxes to 1/64 px; a rounded clientWidth would miss by more.
const LAYOUT_ROUNDING_PX = 0.1;

type Side = "before" | "after";

function strip(page: Page): Locator {
  return page.getByRole("list", { name: "Open views" });
}

function viewTab(page: Page, name: string): Locator {
  return strip(page).locator('li[data-tab-group="view"]', {
    has: page.getByRole("button", { name, exact: true }),
  });
}

function viewTabButton(page: Page, name: string): Locator {
  return viewTab(page, name).getByRole("button", { name, exact: true });
}

function draggedTabs(page: Page): Locator {
  return strip(page).locator('li[data-dragging="true"]');
}

function dropIndicator(page: Page): Locator {
  return page.locator("[data-drop-indicator]");
}

async function viewTabNames(page: Page): Promise<string[]> {
  const names = await strip(page)
    .locator('li[data-tab-group="view"] [data-view-tab]')
    .allInnerTexts();
  return names.map((name) => name.trim());
}

async function navigationNames(page: Page): Promise<string[]> {
  return page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .allInnerTexts();
}

async function centerOf(target: Locator): Promise<{ x: number; y: number }> {
  const box = await target.boundingBox();
  if (box === null) throw new Error("The target has no box.");
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

/** Presses a tab and holds it past the hold time, so its drag starts. */
async function holdTab(page: Page, tab: Locator): Promise<void> {
  const { x, y } = await centerOf(tab);
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.waitForTimeout(HOLD_WAIT_MS);
}

/** Moves the pointer over one side of a tab, during a drag. */
async function aimAt(page: Page, tab: Locator, side: Side): Promise<void> {
  const box = await tab.boundingBox();
  if (box === null) throw new Error("The tab has no box.");
  const share = side === "before" ? 0.25 : 0.75;
  await page.mouse.move(box.x + box.width * share, box.y + box.height / 2, {
    steps: MOVE_STEPS,
  });
}

/** Holds a tab, drags it to one side of another, and releases it. */
async function dragTab(
  page: Page,
  dragged: Locator,
  target: Locator,
  side: Side,
): Promise<void> {
  await holdTab(page, dragged);
  await aimAt(page, target, side);
  await expect(dropIndicator(page)).toHaveCount(1);
  await page.mouse.up();
  await expect(dropIndicator(page)).toHaveCount(0);
}

async function openViews(page: Page): Promise<void> {
  for (const name of OPENED) await openView(page, new RegExp(`^${name}`));
  await expect.poll(() => viewTabNames(page)).toEqual(["Office", ...OPENED]);
}

/** Records each text that a live region gets about a moved tab. */
async function recordMoveTexts(page: Page): Promise<void> {
  await page.evaluate(() => {
    const said: string[] = [];
    (window as unknown as { moveTexts: string[] }).moveTexts = said;
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          const text = node.textContent ?? "";
          const region = (node as Element).parentElement;
          if (
            region?.hasAttribute("aria-live") &&
            /moved to position/.test(text)
          ) {
            said.push(text);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

const moveTexts = (page: Page): Promise<string[]> =>
  page.evaluate(() => (window as unknown as { moveTexts: string[] }).moveTexts);

test.describe("view tab reorder (0082)", () => {
  test.beforeEach(async ({ page }) => {
    await page.setViewportSize(DESKTOP);
    await openWindow(page, OFFICE);
    await openViews(page);
  });

  test("SC-001: a held tab drags to the start, the end, and one slot each way", async ({
    page,
  }) => {
    const navigation = await navigationNames(page);
    const office = viewTab(page, "Office");
    const organization = viewTab(page, "Organization");
    const tasks = viewTab(page, "Tasks");
    const settings = viewTab(page, "Settings");

    await dragTab(page, settings, office, "before");
    expect(await viewTabNames(page)).toEqual([
      "Settings",
      "Office",
      "Organization",
      "Tasks",
    ]);
    await dragTab(page, settings, tasks, "after");
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
    await dragTab(page, tasks, organization, "before");
    expect(await viewTabNames(page)).toEqual([
      "Office",
      "Tasks",
      "Organization",
      "Settings",
    ]);
    await dragTab(page, tasks, organization, "after");
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);

    // FR-003: the shown tab stays; PB-4: the navigation keeps its order.
    await expect(viewTabButton(page, "Settings")).toHaveAttribute(
      "aria-current",
      "page",
    );
    expect(await navigationNames(page)).toEqual(navigation);
  });

  test("SC-002: the moved order comes back after a restart", async ({
    page,
    context,
  }) => {
    await dragTab(
      page,
      viewTab(page, "Settings"),
      viewTab(page, "Organization"),
      "before",
    );
    await expect
      .poll(async () => lastWrittenView(page), { timeout: WRITE_BUDGET_MS })
      .toContain('"tab_order":["office","settings","organization"');
    const stored = String(await lastWrittenView(page));
    await page.close();

    const reopened = await context.newPage();
    await reopened.setViewportSize(DESKTOP);
    await openWindow(reopened, { ...OFFICE, lastView: stored });
    // PB-3: a new start shows Office and the last browse view only.
    await expect
      .poll(() => viewTabNames(reopened))
      .toEqual(["Office", "Organization"]);
    for (const name of OPENED) {
      await openView(reopened, new RegExp(`^${name}`));
    }
    await expect
      .poll(() => viewTabNames(reopened))
      .toEqual(["Office", "Settings", "Organization", "Tasks"]);
  });

  test("SC-003: Escape and a release outside the strip cancel the drag", async ({
    page,
  }) => {
    const office = viewTab(page, "Office");
    await viewTabButton(page, "Tasks").focus();
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, office, "before");
    await expect(dropIndicator(page)).toHaveCount(1);
    await page.keyboard.press("Escape");
    await expect(dropIndicator(page)).toHaveCount(0);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
    await expect(viewTabButton(page, "Settings")).toHaveAttribute(
      "aria-current",
      "page",
    );
    await expect(viewTabButton(page, "Tasks")).toBeFocused();

    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, office, "before");
    const { x, y } = await centerOf(office);
    await page.mouse.move(x, y + OUTSIDE_STRIP_PX, { steps: MOVE_STEPS });
    await expect(dropIndicator(page)).toHaveCount(0);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
    await expect(viewTabButton(page, "Settings")).toHaveAttribute(
      "aria-current",
      "page",
    );
    await expect(viewTabButton(page, "Tasks")).not.toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  test("FR-004: a window that loses focus cancels the drag", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, viewTab(page, "Office"), "before");
    await expect(dropIndicator(page)).toHaveCount(1);
    await page.evaluate(() => window.dispatchEvent(new Event("blur")));
    await expect(dropIndicator(page)).toHaveCount(0);
    await expect(draggedTabs(page)).toHaveCount(0);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
    await expect(viewTabButton(page, "Settings")).toHaveAttribute(
      "aria-current",
      "page",
    );
  });

  test("FR-001: a press that moves past the slop starts no drag", async ({
    page,
  }) => {
    const { x, y } = await centerOf(viewTab(page, "Tasks"));
    // The time of the page stands still, so a slow machine does not hold the
    // press at its place for longer than the hold time.
    await page.clock.install();
    await page.clock.pauseAt(Date.now() + CLOCK_LEAD_MS);
    await page.mouse.move(x, y);
    await page.mouse.down();
    await page.mouse.move(x + PAST_SLOP_PX, y, { steps: MOVE_STEPS });
    await page.clock.runFor(HOLD_WAIT_MS);
    await page.clock.resume();
    await expect(draggedTabs(page)).toHaveCount(0);
    await aimAt(page, viewTab(page, "Office"), "before");
    await expect(dropIndicator(page)).toHaveCount(0);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
  });

  test("FR-001: a held close control starts no drag", async ({ page }) => {
    const close = viewTab(page, "Tasks").getByRole("button", {
      name: "Close Tasks",
    });
    await holdTab(page, close);
    await expect(draggedTabs(page)).toHaveCount(0);
    await aimAt(page, viewTab(page, "Office"), "before");
    await expect(dropIndicator(page)).toHaveCount(0);
    // A release away from the control is no click, so the tab stays open.
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
  });

  test("a middle press during a drag is ignored and closes no tab", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, viewTab(page, "Organization"), "before");
    await page.mouse.down({ button: "middle" });
    await page.mouse.up({ button: "middle" });
    await expect(dropIndicator(page)).toHaveCount(1);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual([
      "Office",
      "Tasks",
      "Organization",
      "Settings",
    ]);
  });

  test("a second pointer pressed during a drag starts no new drag", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, viewTab(page, "Office"), "before");
    const { x, y } = await centerOf(viewTab(page, "Organization"));
    await viewTabButton(page, "Organization").dispatchEvent("pointerdown", {
      button: 0,
      pointerId: SECOND_POINTER_ID,
      clientX: x,
      clientY: y,
    });
    await page.waitForTimeout(HOLD_WAIT_MS);
    await expect(draggedTabs(page)).toHaveCount(1);
    await expect(viewTab(page, "Tasks")).toHaveAttribute(
      "data-dragging",
      "true",
    );
    await expect(dropIndicator(page)).toHaveCount(1);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual([
      "Tasks",
      "Office",
      "Organization",
      "Settings",
    ]);
  });

  test("a tab that opens during a drag lets the drag go on", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, viewTab(page, "Office"), "after");
    await page
      .getByRole("navigation", { name: "Navigation" })
      .getByRole("link", { name: /^Templates/ })
      .dispatchEvent("click");
    await expect
      .poll(() => viewTabNames(page))
      .toEqual(["Office", "Organization", "Tasks", "Templates", "Settings"]);
    await expect(viewTab(page, "Tasks")).toHaveAttribute(
      "data-dragging",
      "true",
    );
    await aimAt(page, viewTab(page, "Office"), "before");
    await expect(dropIndicator(page)).toHaveCount(1);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual([
      "Tasks",
      "Office",
      "Organization",
      "Templates",
      "Settings",
    ]);
  });

  test("a dragged tab that closes ends the drag with no move", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Tasks"));
    await aimAt(page, viewTab(page, "Office"), "before");
    await viewTab(page, "Tasks")
      .getByRole("button", { name: "Close Tasks" })
      .dispatchEvent("click");
    await expect(dropIndicator(page)).toHaveCount(0);
    await expect(draggedTabs(page)).toHaveCount(0);
    await page.mouse.up();
    expect(await viewTabNames(page)).toEqual([
      "Office",
      "Organization",
      "Settings",
    ]);
  });

  test("SC-004: a click shows the tab and keeps the order", async ({
    page,
  }) => {
    for (const name of ["Office", "Organization", "Tasks"]) {
      await viewTabButton(page, name).click();
      await expect(viewTabButton(page, name)).toHaveAttribute(
        "aria-current",
        "page",
      );
      expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
    }
  });

  test("FR-005: a held tab released on its own place shows it", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Organization"));
    await expect(dropIndicator(page)).toHaveCount(0);
    await page.mouse.up();
    await expect(viewTabButton(page, "Organization")).toHaveAttribute(
      "aria-current",
      "page",
    );
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
  });

  test("SC-005: Ctrl+Shift with Left or Right moves the focused tab and says where", async ({
    page,
  }) => {
    await recordMoveTexts(page);
    const tasks = viewTabButton(page, "Tasks");
    await expect(tasks).toHaveAttribute(
      "aria-keyshortcuts",
      "Control+Shift+ArrowLeft Control+Shift+ArrowRight",
    );
    await tasks.focus();

    await page.keyboard.press("Control+Shift+ArrowRight");
    await expect
      .poll(() => viewTabNames(page))
      .toEqual(["Office", "Organization", "Settings", "Tasks"]);
    await expect(tasks).toBeFocused();
    await expect
      .poll(() => moveTexts(page))
      .toEqual(["Tasks moved to position 4 of 4"]);

    // At the end of the group nothing moves and nothing is said.
    await page.keyboard.press("Control+Shift+ArrowRight");
    expect(await viewTabNames(page)).toEqual([
      "Office",
      "Organization",
      "Settings",
      "Tasks",
    ]);
    expect(await moveTexts(page)).toHaveLength(1);

    await page.keyboard.press("Control+Shift+ArrowLeft");
    await expect.poll(() => viewTabNames(page)).toEqual(["Office", ...OPENED]);
    await expect(tasks).toBeFocused();
    await expect.poll(async () => (await moveTexts(page)).length).toBe(2);

    // PB-1: Left alone still moves focus and moves no tab.
    await page.keyboard.press("ArrowLeft");
    await expect(viewTabButton(page, "Organization")).toBeFocused();
    expect(await viewTabNames(page)).toEqual(["Office", ...OPENED]);
  });

  test("SC-007: the window has no serious violation during a drag", async ({
    page,
  }) => {
    await holdTab(page, viewTab(page, "Settings"));
    await aimAt(page, viewTab(page, "Office"), "before");
    await expect(dropIndicator(page)).toHaveCount(1);
    await expectNoViolations(page);
    await page.keyboard.press("Escape");
    await page.mouse.up();
  });
});

test("the drop indicator stays inside a scrolled strip (0082/FR-002)", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openWindow(page, OFFICE);
  for (const name of ALL_VIEWS) await openView(page, new RegExp(`^${name}`));
  await expect(
    page.getByRole("button", { name: "Scroll views left" }),
  ).toBeVisible();
  // The last tab sits partly past the strip's right edge.
  await strip(page).evaluate((list, hidden) => {
    list.scrollLeft = list.scrollWidth - list.clientWidth - hidden;
  }, HIDDEN_PART_PX);
  const box = await strip(page).boundingBox();
  if (box === null) throw new Error("The strip has no box.");
  const right = box.x + box.width;

  await holdTab(page, viewTab(page, "Settings"));
  await page.mouse.move(right - 1, box.y + box.height / 2, {
    steps: MOVE_STEPS,
  });
  await expect(dropIndicator(page)).toHaveCount(1);
  const indicator = await dropIndicator(page).boundingBox();
  if (indicator === null) throw new Error("The indicator has no box.");
  expect(indicator.x + indicator.width / 2).toBeLessThanOrEqual(
    right + LAYOUT_ROUNDING_PX,
  );
  await page.keyboard.press("Escape");
  await page.mouse.up();
});

test("SC-001: a file tab moves among the file tabs only (0082/FR-008)", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: OFFICE,
  });
  await page.setViewportSize(DESKTOP);
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openFilesAction(page);
  const files = page.getByRole("region", { name: "Files" });
  for (const path of ["big.log", "image.bin"]) {
    // A file tab takes the place of the workspace tab, so show it again.
    await page
      .getByRole("button", { name: "Ada files, no project", exact: true })
      .click();
    await files.locator(`[role="treeitem"][data-path="${path}"]`).focus();
    await page.keyboard.press("Enter");
  }
  const fileTabs = strip(page).locator('li[data-tab-group="file"]');
  // The workspace tab leads the group, before the two file tabs.
  await expect(fileTabs).toHaveCount(3);
  const fileNames = () => fileTabs.locator("[data-file-tab]").allInnerTexts();
  const viewNames = await viewTabNames(page);

  await dragTab(page, fileTabs.nth(2), fileTabs.nth(1), "before");
  expect(await fileNames()).toEqual(["Ada files", "image.bin", "big.log"]);

  // A file tab aimed at the view tabs lands at the start of its own group.
  await dragTab(page, fileTabs.nth(2), viewTab(page, "Office"), "before");
  expect(await fileNames()).toEqual(["big.log", "Ada files", "image.bin"]);
  expect(await viewTabNames(page)).toEqual(viewNames);
});

test("the shown tab is whole in a strip that overflows, with its close control", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openWindow(page, OFFICE);

  for (const name of ALL_VIEWS) {
    await openView(page, new RegExp(`^${name}`));
    await expect(viewTabButton(page, name)).toHaveAttribute(
      "aria-current",
      "page",
    );
    await expect(async () => {
      const shown = (await viewTab(page, name).boundingBox())!;
      const box = (await strip(page).boundingBox())!;
      expect(shown.x).toBeGreaterThanOrEqual(box.x);
      expect(shown.x + shown.width).toBeLessThanOrEqual(box.x + box.width);
    }).toPass({ timeout: 2_000 });
  }
});
