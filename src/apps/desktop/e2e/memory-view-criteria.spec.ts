// SPDX-License-Identifier: AGPL-3.0-or-later

// The Memory view with the keyboard alone, and at every width (0119/SC-007,
// SC-011).

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockMemory,
  type MemoryItemSeed,
  type MemoryMockOptions,
} from "./support/mock-memory";
import { openView } from "./support/navigation";
import { expectNoViolations, openWindow } from "./support/window-fixtures";

const SHOP = { id: "shop", name: "Shop", folder: "/work/shop" };
const SCOPE = { kind: "project", id: SHOP.id } as const;
const FOLDER = "/home/person/notes/shop";
const HEIGHT = 900;
const MOST_TABS = 120;
const ITEMS: MemoryItemSeed[] = [
  {
    item_id: "port",
    title: "Port of the test server",
    text: "The test server listens on 4100. See [[Build command]].",
  },
  {
    item_id: "build",
    title: "Build command",
    text: "Run make all.",
    kind: "how-to",
  },
  {
    item_id: "friday",
    title: "Deploy on Friday",
    kind: "decision",
    item_kind: "proposed_entry",
    state: "proposed",
    marks: ["waiting"],
  },
];

async function openMemory(
  page: Page,
  options: Partial<MemoryMockOptions> = {},
): Promise<void> {
  await installMockMemory(page, {
    memories: [{ scope: SCOPE, items: ITEMS }],
    ...options,
  });
  await openWindow(
    page,
    {
      projects: [SHOP],
      hierarchy: { ceo: null, teams: [], unassigned: [] },
    },
    { memoryExport: { folder: FOLDER, file_count: 3 } },
  );
  await openView(page, "Memory");
}

const view = (page: Page): Locator =>
  page.getByRole("region", { name: "Memory", exact: true });
const side = (page: Page): Locator =>
  page.locator("[data-region='agent'][aria-label='Memory detail']");
const button = (within: Locator, name: string): Locator =>
  within.getByRole("button", { name, exact: true });
const heading = (page: Page, name: string): Locator =>
  side(page).getByRole("heading", { name, exact: true });
const stateOf = (page: Page, itemId: string) =>
  page.evaluate(
    ({ scope, id }) =>
      window.__mockMemory!.items(scope).find((item) => item.item_id === id)
        ?.state,
    { scope: SCOPE, id: itemId },
  );

const hasFocus = (target: Locator) =>
  target.evaluate((element) => element === document.activeElement);

/** Goes to a control with the Tab key alone, as a person without a pointer. */
async function tabTo(target: Locator): Promise<void> {
  await target.waitFor();
  for (let count = 0; count < MOST_TABS; count += 1) {
    if (await hasFocus(target)) return;
    await target.page().keyboard.press("Tab");
  }
  throw new Error(`${MOST_TABS} times Tab did not come to ${target}`);
}

async function pressOn(target: Locator): Promise<void> {
  await tabTo(target);
  await target.page().keyboard.press("Enter");
}

async function typeInto(target: Locator, text: string): Promise<void> {
  await tabTo(target);
  await target.page().keyboard.press("Control+A");
  await target.page().keyboard.type(text);
}

/** Opens a list or a menu and goes to one of its rows with the arrow key. */
async function pickWithKeys(opener: Locator, row: Locator): Promise<void> {
  const { keyboard } = opener.page();
  await pressOn(opener);
  await row.waitFor();
  for (let count = 0; count < MOST_TABS; count += 1) {
    const isOnRow = await row.evaluate(
      (element) =>
        element === document.activeElement ||
        element.hasAttribute("data-highlighted") ||
        element.id ===
          document.activeElement?.getAttribute("aria-activedescendant"),
    );
    if (isOnRow) return keyboard.press("Enter");
    await keyboard.press("ArrowDown");
  }
  throw new Error(`The arrow key did not come to ${row}`);
}

test("the keyboard alone does all 15 actions without the graph (0119/SC-007)", async ({
  page,
}) => {
  test.slow();
  await page.addInitScript(() => {
    HTMLCanvasElement.prototype.getContext = () => null;
  });
  await openMemory(page, {
    reviewAgents: [{ agent_id: "agent-bo", name: "Bo", status: "running" }],
    undo: {
      writers: [{ agent_id: "agent-bo", name: "Bo", kind: "agent" }],
      plan_id: "plan-1",
      archived: [{ entry_id: "build", title: "Build command" }],
      reverted: [],
      rejected: [],
      kept: [],
    },
  });
  const rows = view(page).locator("[data-graph-entry]");
  const row = (id: string) => view(page).locator(`[data-graph-entry="${id}"]`);
  await expect(rows).toHaveCount(3);

  await test.step("search", async () => {
    const search = view(page).getByRole("searchbox", { name: "Search memory" });
    await typeInto(search, "listens");
    await expect(rows).toHaveCount(1);
    await pressOn(button(view(page), "Clear"));
    await expect(rows).toHaveCount(3);
  });
  await test.step("filter", async () => {
    await pressOn(view(page).getByRole("button", { name: /^how-to/ }));
    await expect(rows).toHaveCount(1);
    await page.keyboard.press("Enter");
    await expect(rows).toHaveCount(3);
  });
  await test.step("open", async () => {
    await pressOn(row("port"));
    await expect(heading(page, "Port of the test server")).toBeFocused();
  });
  await test.step("follow a link", async () => {
    await pressOn(button(side(page), "Build command"));
    await expect(heading(page, "Build command")).toBeFocused();
  });
  await test.step("go back along Linked from", async () => {
    await pressOn(
      side(page).getByRole("button", { name: "Port of the test server Shop" }),
    );
    await expect(heading(page, "Port of the test server")).toBeFocused();
  });
  await test.step("edit", async () => {
    await pressOn(button(side(page), "Edit"));
    await typeInto(side(page).getByLabel("Title"), "Port of the server");
    await pressOn(button(side(page), "Save"));
    await expect(heading(page, "Port of the server")).toBeFocused();
  });
  await test.step("pin", async () => {
    await pressOn(button(side(page), "Pin"));
    await expect(button(side(page), "Unpin")).toBeVisible();
  });
  await test.step("confirm", async () => {
    await pressOn(button(side(page), "Confirm"));
    await expect(
      side(page).getByText("The entry is confirmed as still right.").first(),
    ).toBeVisible();
  });
  await test.step("archive", async () => {
    await pressOn(button(side(page), "Archive"));
    await expect(button(side(page), "Restore")).toBeVisible();
    expect(await stateOf(page, "port")).toBe("archived");
  });
  await test.step("restore", async () => {
    await pressOn(button(side(page), "Restore"));
    await expect(button(side(page), "Archive")).toBeVisible();
    expect(await stateOf(page, "port")).toBe("active");
  });
  await test.step("approve", async () => {
    await pressOn(row("friday"));
    await pressOn(button(side(page), "Approve"));
    await expect(button(side(page), "Archive")).toBeVisible();
    expect(await stateOf(page, "friday")).toBe("active");
  });
  await test.step("add", async () => {
    await pressOn(button(view(page), "Add entry"));
    await typeInto(side(page).getByLabel("Title"), "Test phones");
    await typeInto(
      side(page).getByLabel("Text", { exact: true }),
      "In the box.",
    );
    await pressOn(button(side(page), "Add entry"));
    await expect(rows).toHaveCount(4);
  });

  await pickWithKeys(
    view(page)
      .getByLabel("Memory", { exact: true })
      .and(page.locator("button")),
    page.getByRole("option", { name: "Shop", exact: true }),
  );
  const more = button(view(page), "More");
  await test.step("export", async () => {
    await pickWithKeys(
      more,
      page.getByRole("menuitem", { name: "Export to a folder" }),
    );
    await expect(
      view(page).getByText(`written to ${FOLDER}`).first(),
    ).toBeVisible();
  });
  await test.step("undo an agent", async () => {
    await pickWithKeys(
      more,
      page.getByRole("menuitem", { name: "Undo an agent" }),
    );
    const dialog = page.getByRole("dialog", { name: "Undo an agent" });
    await pickWithKeys(
      dialog.getByLabel("Agent"),
      page.getByRole("option", { name: "Bo (agent)" }),
    );
    await pressOn(dialog.getByRole("button", { name: /^Undo/ }));
    await expect(dialog).toHaveCount(0);
    expect(await stateOf(page, "build")).toBe("archived");
  });
  await test.step("start a review", async () => {
    await pressOn(button(view(page), "Review with an agent"));
    const dialog = page.getByRole("dialog", { name: "Review with an agent" });
    await pickWithKeys(
      dialog.getByLabel("Agent"),
      page.getByRole("option", { name: "Bo (running)" }),
    );
    await pressOn(button(dialog, "Start"));
    await expect(
      view(page).getByText("Bo reviews this memory since"),
    ).toBeVisible();
  });
});

const sidewaysScroll = (page: Page) =>
  page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);

/** The texts of the view that their own box cuts off without an ellipsis. */
const clippedTexts = (page: Page) =>
  page.evaluate(() =>
    [
      ...document.querySelectorAll<HTMLElement>(
        "[aria-labelledby='memory-heading'] *, [aria-label='Memory detail'] *",
      ),
    ]
      .filter((element) => {
        const { overflowX, textOverflow, position } = getComputedStyle(element);
        const isForReaders =
          position === "absolute" && element.offsetWidth <= 1;
        return (
          overflowX === "hidden" &&
          textOverflow !== "ellipsis" &&
          !isForReaders &&
          element.scrollWidth > element.clientWidth + 1
        );
      })
      .map((element) => element.textContent!.trim().slice(0, 60)),
  );

async function expectFits(page: Page): Promise<void> {
  await expectNoViolations(page);
  expect(await sidewaysScroll(page)).toBeLessThanOrEqual(0);
  expect(await clippedTexts(page)).toEqual([]);
}

/** 720 is a window of 1440 at 200% zoom. */
for (const width of [1440, 1300, 960, 720, 360])
  for (const colorScheme of ["light", "dark"] as const)
    test(`the view fits ${width} px, ${colorScheme} (0119/SC-011)`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: HEIGHT });
      await page.emulateMedia({ colorScheme, reducedMotion: "reduce" });
      await openMemory(page);
      await expectFits(page);
      await page.locator('[data-graph-entry="port"]').first().click();
      await expect(
        page.getByRole("heading", { name: "Links to" }),
      ).toBeVisible();
      await expectFits(page);

      await openMemory(page, { memories: [{ scope: SCOPE, items: [] }] });
      await expect(
        view(page).getByText("The memory keeps what the agents learn."),
      ).toBeVisible();
      await expectFits(page);
    });
