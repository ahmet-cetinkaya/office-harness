// SPDX-License-Identifier: AGPL-3.0-or-later

// The Memory view: the memory of the whole office as a graph and as a list
// (0119 part B, FR-006 to FR-014).

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockMemory,
  type MemoryItemSeed,
  type MemorySeed,
} from "./support/mock-memory";
import { chooseOption } from "./support/choice-field";
import { openView } from "./support/navigation";
import { expectNoViolations, openWindow } from "./support/window-fixtures";

const SHOP = { id: "shop", name: "Shop", folder: "/work/shop" };
const WEB = {
  id: "web",
  name: "Web",
  project_id: SHOP.id,
  created_at: 1,
  lead: null,
  members: [],
};
const SHOP_SCOPE = { kind: "project", id: SHOP.id } as const;
const WEB_SCOPE = { kind: "team", id: WEB.id } as const;
const WIDE = { width: 1440, height: 900 };
const NARROW = { width: 360, height: 800 };
/** The graph has 5 seconds to rest (0119/SC-009). */
const REST_BUDGET_MS = 5_000;
const REST_WATCH_MS = 1_000;
/** The notice of a new entry shows for 7 seconds. */
const NEWS_BUDGET_MS = 8_000;

const PORT: MemoryItemSeed = {
  item_id: "port",
  title: "Port of the test server",
  text: "The test server listens on 4100. See [[Build command]] and [[Old rule]].",
  marks: ["pinned"],
};
const BUILD: MemoryItemSeed = {
  item_id: "build",
  title: "Build command",
  text: "Run make all.",
  kind: "how-to",
  marks: ["new"],
};
const FRIDAY: MemoryItemSeed = {
  item_id: "friday",
  title: "Deploy on Friday",
  kind: "decision",
  item_kind: "proposed_entry",
  state: "proposed",
  marks: ["waiting"],
};
const MEMORIES: MemorySeed[] = [
  { scope: SHOP_SCOPE, items: [PORT, FRIDAY] },
  { scope: WEB_SCOPE, items: [BUILD] },
];

async function openMemory(
  page: Page,
  memories: MemorySeed[] = MEMORIES,
): Promise<void> {
  await installMockMemory(page, { memories });
  await openWindow(page, {
    projects: [SHOP],
    hierarchy: { ceo: null, teams: [WEB], unassigned: [] },
  });
  await openView(page, "Memory");
}

const view = (page: Page): Locator =>
  page.getByRole("region", { name: "Memory", exact: true });
const side = (page: Page): Locator =>
  page.locator("[data-region='agent'][aria-label='Memory detail']");
const graph = (page: Page): Locator =>
  page.getByRole("img", { name: "Graph of the memory" });
const button = (within: Locator, name: string): Locator =>
  within.getByRole("button", { name, exact: true });
/** The choice of a memory, which is a field with a list. */
const memoryField = (within: Locator): Locator =>
  within.getByLabel("Memory", { exact: true }).and(within.locator("button"));
const rowOf = (within: Locator, entryId: string): Locator =>
  within.locator(`[data-graph-entry="${entryId}"]`);
const marksOfBuild = (page: Page) =>
  page.evaluate(
    (scope) =>
      window
        .__mockMemory!.items(scope)
        .find((item) => item.item_id === "build")!.marks,
    WEB_SCOPE,
  );
const addAsAgent = (page: Page, itemId: string, title: string) =>
  page.evaluate(
    ([scope, item_id, title]) =>
      window.__mockMemory!.addAsAgent(scope, { item_id, title }),
    [WEB_SCOPE, itemId, title] as const,
  );
const navigationRow = (page: Page): Locator =>
  page.getByRole("navigation").getByRole("link", { name: /^Memory/ });

interface CountedPictures {
  pictureCount?: number;
  lastPictureAt?: number;
}

/** Counts the pictures that the graph draws, from now on. */
const countPictures = (page: Page) =>
  page.evaluate(() => {
    const counted = window as CountedPictures;
    if (counted.pictureCount === undefined) {
      const pen = CanvasRenderingContext2D.prototype;
      const { clearRect } = pen;
      pen.clearRect = function (...area) {
        counted.pictureCount! += 1;
        counted.lastPictureAt = performance.now();
        return clearRect.apply(this, area);
      };
    }
    counted.pictureCount = 0;
    counted.lastPictureAt = performance.now();
  });
const pictureCount = (page: Page) =>
  page.evaluate(() => (window as CountedPictures).pictureCount ?? 0);

/** Waits until the graph draws no more, and checks when it drew last. */
async function expectRest(page: Page): Promise<void> {
  await countPictures(page);
  const start = await page.evaluate(() => performance.now());
  await page.waitForFunction(
    (watch) =>
      performance.now() - (window as CountedPictures).lastPictureAt! > watch,
    REST_WATCH_MS,
    { polling: 100 },
  );
  const last = await page.evaluate(
    () => (window as CountedPictures).lastPictureAt!,
  );
  expect(last - start).toBeLessThan(REST_BUDGET_MS);
}

test.describe("with room beside the graph", () => {
  test.use({ viewport: WIDE });

  test("the row says how many proposals wait, and the view shows the whole office (0119/FR-006, FR-007)", async ({
    page,
  }) => {
    await openMemory(page);

    await expect(navigationRow(page)).toHaveText(/Memory\s*1/);
    await expect(graph(page)).toBeVisible();
    await expect(graph(page)).toHaveAccessibleDescription(
      "3 entries in 2 memories, 1 link. The list holds the same entries.",
    );
    await expect(
      side(page).getByRole("heading", { name: "Waiting for you 1" }),
    ).toBeVisible();
    await expect(rowOf(side(page), "friday")).toHaveCount(1);
    await expect(rowOf(side(page), "port")).toHaveText(
      /Port of the test server\s*pinned\s*fact, Bo \(agent\), Shop/,
    );
  });

  test("the list holds the same entries, the newest change first (0119/FR-007)", async ({
    page,
  }) => {
    await openMemory(page);
    await button(view(page), "List").click();

    await expect(view(page).locator("[data-graph-entry]")).toHaveText([
      /Build command\s*new\s*how-to, Bo \(agent\), Web, Shop/,
      /Deploy on Friday\s*waiting\s*decision, Bo \(agent\), Shop/,
      /Port of the test server\s*pinned\s*fact, Bo \(agent\), Shop/,
    ]);
    await expect(graph(page)).toHaveCount(0);
  });

  test("an entry leads to the entries that it links to, and back (0119/FR-010)", async ({
    page,
  }) => {
    await openMemory(page);
    await rowOf(side(page), "port").click();

    const heading = (name: string) =>
      side(page).getByRole("heading", { name, exact: true });
    await expect(heading("Port of the test server")).toBeFocused();
    await expect(side(page).getByText("Old rule")).toHaveAttribute(
      "title",
      "No entry with this title",
    );
    await button(side(page), "Build command").click();
    await expect(heading("Build command")).toBeFocused();
    await expect(heading("Linked from")).toBeVisible();
    await side(page)
      .getByRole("button", { name: "Port of the test server Shop" })
      .click();
    await expect(heading("Port of the test server")).toBeFocused();
    await button(side(page), "Close").click();
    await expect(
      side(page).getByRole("heading", { name: "Latest" }),
    ).toBeVisible();
  });

  test("the search and the filters hold together, and one action clears them (0119/FR-009)", async ({
    page,
  }) => {
    await openMemory(page);
    const search = view(page).getByRole("searchbox", { name: "Search memory" });
    await search.fill("server listens");
    await expect(view(page).getByText("1 of 3 entries found")).toBeVisible();
    await expect(side(page).locator("[data-graph-entry]")).toHaveCount(1);

    await view(page)
      .getByRole("button", { name: /^how-to/ })
      .click();
    await expect(view(page).getByText("No entry matches")).toBeVisible();
    await button(view(page), "Clear search and filters").click();
    await expect(search).toHaveValue("");
    await expect(
      view(page).getByText("3 entries in 2 memories, 1 link", { exact: true }),
    ).toBeVisible();
  });

  test("only the list of a chosen memory marks it as seen (0119/FR-007)", async ({
    page,
  }) => {
    await openMemory(page);
    await rowOf(side(page), "build").click();
    await button(side(page), "Close").click();
    await chooseOption(memoryField(view(page)), { label: "Web, Shop" });
    await expect(view(page).getByText("1 of 3 entries found")).toBeVisible();
    expect(await marksOfBuild(page)).toEqual(["new"]);

    await button(side(page), "Show its list, checks, and actions").click();
    await expect(view(page).locator("[data-memory-item]")).toHaveCount(1);
    await expect(button(view(page), "More")).toBeVisible();
    await expect.poll(() => marksOfBuild(page)).toEqual([]);
  });

  test("the person decides on a waiting entry and adds one (0119/FR-007)", async ({
    page,
  }) => {
    await openMemory(page);
    await rowOf(side(page), "friday").click();
    await button(side(page), "Approve").click();
    await expect(
      side(page).getByText("The entry was approved.").first(),
    ).toBeVisible();
    await expect(navigationRow(page)).toHaveText(/Memory\s*$/);

    await button(view(page), "Add entry").click();
    await chooseOption(memoryField(side(page)), { label: "Web, Shop" });
    await side(page).getByLabel("Title").fill("Test phones");
    await side(page).getByLabel("Text", { exact: true }).fill("In the box.");
    await button(side(page), "Add entry").click();
    await expect(rowOf(side(page), "entry-of-person-1")).toBeVisible();
  });

  test("a new entry of an agent shows by itself, and then the graph rests (0119/FR-012)", async ({
    page,
  }) => {
    await openMemory(page);
    await expectRest(page);
    await addAsAgent(page, "phones", "Test phones are in the box");

    await expect(
      view(page).getByText(
        "Bo wrote “Test phones are in the box” in Web, Shop",
      ),
    ).toBeVisible();
    await expect(graph(page)).toHaveAccessibleDescription(/^4 entries/);
    await expectRest(page);
  });

  test("the notice of a new entry goes by itself, also when the office changes again (0119)", async ({
    page,
  }) => {
    await openMemory(page);
    await addAsAgent(page, "phones", "Test phones are in the box");
    const notice = view(page).getByText("Bo wrote “Test phones");
    await expect(notice).toBeVisible();
    await page.evaluate(
      (scope) =>
        window.__mockMemory!.changeAsAgent(scope, "build", "Run make."),
      WEB_SCOPE,
    );
    await expect(notice).toHaveCount(0, { timeout: NEWS_BUDGET_MS });
  });

  test("the graph rests also when a new entry goes again at once (0119/FR-012)", async ({
    page,
  }) => {
    await openMemory(page);
    await addAsAgent(page, "phones", "Test phones are in the box");
    await expect(graph(page)).toHaveAccessibleDescription(/^4 entries/);
    await page.evaluate(
      (scope) => window.__mockMemory!.deleteElsewhere(scope, "phones"),
      WEB_SCOPE,
    );
    await expect(graph(page)).toHaveAccessibleDescription(/^3 entries/);
    await expectRest(page);
  });

  test("the choice goes back to all memories when its memory is gone (0119)", async ({
    page,
  }) => {
    await openMemory(page);
    await chooseOption(memoryField(view(page)), { label: "Web, Shop" });
    await expect(memoryField(view(page))).toHaveText(/Web, Shop/);
    await page.evaluate(() => {
      window.__mockCore.setHierarchy({ ceo: null, teams: [], unassigned: [] });
      window.__mockCore.pushEvent({ type: "hierarchy.changed" });
    });
    await expect(memoryField(view(page))).toHaveText(/All memories/);
  });

  test("a press on the open entry asks nothing and keeps the text (0119)", async ({
    page,
  }) => {
    await openMemory(page);
    await button(view(page), "List").click();
    await rowOf(view(page), "build").click();
    await button(side(page), "Edit").click();
    await side(page).getByLabel("Title").fill("Build with make");
    await rowOf(view(page), "build").click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(side(page).getByLabel("Title")).toHaveValue("Build with make");
  });

  test("the Memory tab of a team opens the view with the team chosen (0101/FR-001)", async ({
    page,
  }) => {
    await openMemory(page);
    await openView(page, "Organization");
    await page.getByRole("treeitem", { name: /^Team Web,/ }).click();
    const region = page.locator("[data-region='agent']");
    await region.getByRole("tab", { name: "Memory", exact: true }).click();
    await button(region, "Show in the Memory view").click();
    await expect(memoryField(view(page))).toHaveText(/Web, Shop/);
    await expect(
      view(page).getByRole("heading", { name: "Memory", exact: true }),
    ).toBeFocused();
  });

  test("more than 60 entries beside the graph say how many are left (0119/FR-007)", async ({
    page,
  }) => {
    const proposals = Array.from({ length: 63 }, (_, index) => ({
      ...FRIDAY,
      item_id: `proposal-${index}`,
      title: `Proposal ${index}`,
    }));
    await openMemory(page, [{ scope: SHOP_SCOPE, items: proposals }]);
    const rows = side(page)
      .getByRole("listitem")
      .filter({ hasText: "Proposal" });
    const more = side(page).getByText("and 3 more in the list", {
      exact: true,
    });
    await expect(
      side(page).getByRole("heading", { name: "Waiting for you 63" }),
    ).toBeVisible();
    await expect(rows).toHaveCount(60);
    await expect(more).toBeVisible();

    await view(page)
      .getByRole("searchbox", { name: "Search memory" })
      .fill("Proposal");
    await expect(
      side(page).getByRole("heading", { name: "Found 63" }),
    ).toBeVisible();
    await expect(rows).toHaveCount(60);
    await expect(more).toBeVisible();
  });

  test("a drag moves the graph, opens nothing, and ends in rest (0119/FR-012)", async ({
    page,
  }) => {
    await openMemory(page);
    await expectRest(page);
    const box = (await graph(page).boundingBox())!;
    const isOnPoint = () =>
      graph(page).evaluate((canvas) => canvas.style.cursor === "pointer");
    const middle = { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    let spot = middle;
    for (let turn = 0; turn < 400 && !(await isOnPoint()); turn += 1) {
      const way = 4 * Math.sqrt(turn) * 2;
      spot = {
        x: middle.x + way * Math.cos(turn * 2.4),
        y: middle.y + way * Math.sin(turn * 2.4),
      };
      await page.mouse.move(spot.x, spot.y);
    }
    expect(await isOnPoint()).toBe(true);
    await countPictures(page);
    await page.mouse.down();
    await page.mouse.move(spot.x + 90, spot.y + 60, { steps: 8 });
    await page.mouse.up();
    expect(await pictureCount(page)).toBeGreaterThan(0);
    await expect(
      side(page).getByRole("heading", { name: "Latest" }),
    ).toBeVisible();
    await page.mouse.move(box.x + 5, box.y + box.height - 5);
    await expectRest(page);
  });

  test("the window keeps push, pull, and distance over a restart (0119/FR-014)", async ({
    page,
  }) => {
    await openMemory(page);
    const slider = (name: string) => page.getByRole("slider", { name });
    const openSettings = () => button(view(page), "Graph settings").click();
    await openSettings();
    await slider("Push").fill("2.5");
    await slider("Pull").press("ArrowRight");
    await slider("Distance").press("End");

    await page.reload();
    await openView(page, "Memory");
    await openSettings();
    await expect(slider("Push")).toHaveAttribute("aria-valuetext", "2.5");
    await expect(slider("Pull")).toHaveAttribute("aria-valuetext", "1.1");
    await expect(slider("Distance")).toHaveAttribute("aria-valuetext", "1.8");

    await button(page.locator("body"), "Reset").click();
    await page.reload();
    await openView(page, "Memory");
    await openSettings();
    for (const name of ["Push", "Pull", "Distance"])
      await expect(slider(name)).toHaveAttribute("aria-valuetext", "1.0");
  });

  test("with reduced motion the graph rests at once (0119/SC-010)", async ({
    page,
  }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openMemory(page);
    await expect(graph(page)).toBeVisible();
    await page.waitForTimeout(REST_WATCH_MS);
    await countPictures(page);
    await page.waitForTimeout(REST_WATCH_MS);
    expect(await pictureCount(page)).toBe(0);
  });

  test("the choices stay while another view shows (0119/FR-012)", async ({
    page,
  }) => {
    await openMemory(page);
    await view(page).getByRole("button", { name: /^fact/ }).click();
    await rowOf(side(page), "port").click();
    await openView(page, "Tasks");
    await expect(side(page)).toHaveCount(0);
    await openView(page, "Memory");
    await expect(
      view(page).getByRole("button", { name: /^fact/ }),
    ).toHaveAttribute("aria-pressed", "true");
    await expect(
      side(page).getByRole("heading", { name: "Port of the test server" }),
    ).toBeVisible();
  });

  test("typed text goes only after a yes, and stays while another view shows (0119)", async ({
    page,
  }) => {
    await openMemory(page);
    const title = side(page).getByLabel("Title");
    const question = page.getByRole("dialog", { name: "Discard changes?" });
    const rowInView = (entryId: string) => rowOf(view(page), entryId);
    await button(view(page), "List").click();
    await rowInView("port").click();
    await button(side(page), "Edit").click();
    await rowInView("build").click();
    await expect(
      side(page).getByRole("heading", { name: "Build command" }),
    ).toBeVisible();

    await button(side(page), "Edit").click();
    await title.fill("Build with make");
    const leaves = [
      () => rowInView("port").click(),
      () => button(side(page), "Close").click(),
      () => button(view(page), "Add entry").click(),
      () => chooseOption(memoryField(view(page)), { label: "Shop" }),
    ];
    for (const leave of leaves) {
      await leave();
      await expect(question).toContainText(
        "The entry “Build command” has changes that are not saved.",
      );
      await button(question, "Cancel").click();
      await expect(title).toHaveValue("Build with make");
      await expect(memoryField(view(page))).toHaveText(/All memories/);
    }

    await openView(page, "Tasks");
    await openView(page, "Memory");
    await expect(title).toHaveValue("Build with make");
    await chooseOption(memoryField(view(page)), { label: "Shop" });
    await button(question, "Discard changes").click();
    await expect(memoryField(view(page))).toHaveText(/Shop/);
    await expect(title).toHaveCount(0);
    await rowOf(side(page), "port").click();
    await button(side(page), "Edit").click();
    await expect(title).toHaveValue("Port of the test server");
  });

  test("the text of a new entry goes only after a yes (0119)", async ({
    page,
  }) => {
    await openMemory(page);
    const title = side(page).getByLabel("Title");
    const question = page.getByRole("dialog", { name: "Discard changes?" });
    await button(view(page), "List").click();
    await button(view(page), "Add entry").click();
    await chooseOption(memoryField(side(page)), { label: "Web, Shop" });
    await title.fill("Test phones");
    await rowOf(view(page), "port").click();
    await expect(question).toContainText("The new entry is not saved.");
    await button(question, "Cancel").click();
    await openView(page, "Tasks");
    await openView(page, "Memory");
    await expect(title).toHaveValue("Test phones");
    await expect(memoryField(side(page))).toHaveText(/Web, Shop/);
    await rowOf(view(page), "port").click();
    await button(question, "Discard changes").click();
    await expect(title).toHaveCount(0);
  });

  for (const colorScheme of ["light", "dark"] as const)
    test(`the view and an open entry have no serious violation, ${colorScheme} (0119/SC-011)`, async ({
      page,
    }) => {
      await page.emulateMedia({ colorScheme });
      await openMemory(page);
      await expectNoViolations(page);
      await rowOf(side(page), "port").click();
      await expect(
        side(page).getByRole("heading", { name: "Links to" }),
      ).toBeVisible();
      await expectNoViolations(page);
    });
});

test("an empty office says what the memory is (0119/US1)", async ({ page }) => {
  await openMemory(page, []);
  await expect(
    view(page).getByText("The memory keeps what the agents learn."),
  ).toBeVisible();
  await expect(button(view(page), "Add entry")).toBeEnabled();
});

test("a narrow window shows the list first, and an entry in its place (0119/FR-013)", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openMemory(page);
  await expect(view(page).locator("[data-graph-entry]")).toHaveCount(3);
  await rowOf(view(page), "port").click();
  await expect(
    view(page).getByRole("heading", { name: "Port of the test server" }),
  ).toBeFocused();
  await expectNoViolations(page);
  await button(view(page), "Back").click();
  await expect(rowOf(view(page), "port")).toBeFocused();
  await button(view(page), "Graph").click();
  await expect(graph(page)).toBeVisible();
  const sideways = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(sideways).toBeLessThanOrEqual(0);
});

test("a list behind an open entry does not count as seen (0119/FR-007)", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openMemory(page);
  await rowOf(view(page), "build").click();
  await expect(
    view(page).getByRole("heading", { name: "Build command" }),
  ).toBeVisible();
  await openView(page, "Tasks");
  await openView(page, "Memory");
  await button(view(page), "Back").click();
  await chooseOption(memoryField(view(page)), { label: "Web, Shop" });
  await expect.poll(() => marksOfBuild(page)).toEqual([]);

  const row = view(page).locator('[data-memory-item="build"]');
  await row.click();
  await openView(page, "Tasks");
  await addAsAgent(page, "phones", "Test phones are in the box");
  await openView(page, "Memory");
  await expect(
    view(page).getByRole("heading", { name: "Build command" }),
  ).toBeVisible();
  const marksOfPhones = () =>
    page.evaluate(
      (scope) => window.__mockMemory!.items(scope).at(-1)!.marks,
      WEB_SCOPE,
    );
  // The hidden list has loaded by then.
  await expect(row).toHaveCount(1);
  await page.waitForTimeout(300);
  expect(await marksOfPhones()).toEqual(["new"]);
  await button(view(page), "Back").click();
  await expect.poll(marksOfPhones).toEqual([]);
});

test("Graph and List leave the entry that stands in their place (0119/FR-013)", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openMemory(page);
  await rowOf(view(page), "port").click();
  await button(view(page), "Graph").click();
  await expect(graph(page)).toBeVisible();
  await expect(button(view(page), "Back")).toHaveCount(0);
});

test("without a canvas the list shows alone and says so (0119/FR-013)", async ({
  page,
}) => {
  await page.setViewportSize(WIDE);
  await page.addInitScript(() => {
    HTMLCanvasElement.prototype.getContext = () => null;
  });
  await openMemory(page);
  await expect(
    view(page).getByText("This computer cannot show the graph."),
  ).toBeVisible();
  await expect(view(page).locator("[data-graph-entry]")).toHaveCount(3);
});
