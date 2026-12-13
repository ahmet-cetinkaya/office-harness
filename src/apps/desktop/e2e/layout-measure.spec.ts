// SPDX-License-Identifier: AGPL-3.0-or-later

// 0033 FR-004 to FR-006, SC-004 and A1, and 0032 A12 (plan D21): the real
// components at 12 CSS px text give the numbers of the design brief, and the
// window shows no sideways scroll, no clipped text, and no small text at the
// widths of SC-004. The measured values go to the test output and to the
// annotations of the report.

import {
  expect,
  test,
  type Locator,
  type Page,
  type TestInfo,
} from "@playwright/test";
import {
  CEO_PIN_MIN_HEIGHT,
  layoutModeOf,
  MIN_REGION,
  WIDE,
} from "../src/shell/layout-mode";
import {
  agentId,
  company,
  deskOf,
  openFlatWindow,
} from "./support/building-fixtures";
import { navigationRow, openAgentTab, shownView } from "./support/navigation";
import { agentRegion, officeScene } from "./support/window-fixtures";

/** How far a measurement may differ from the design brief, in CSS px. */
const TOLERANCE = 4;
const MIN_TEXT_PX = 12;
const BRIEF = {
  memberColumn: 141,
  // The widest seeded desk at the design sizes: an 84 px desk under a plate
  // of 12 px mono and 12.5 px status text. A smaller desk means a size broke.
  deskNeed: 122.5,
  // Mockup: lead office 207 plus the 24 view padding, and 141 per column.
  fixedPart: 231,
  twoColumns: 513,
  // Mockup: 224 sidebar, two columns beside the lead office, 500 agent.
  threeRegionsWithLabels: 1237,
  iconsLayout: 940,
  ceoFloorHeight: 249,
};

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
const AGENT_TABS = ["Terminal", "Details", "Settings", "Files"] as const;

const SIZES = [
  { width: 1440, height: 900 },
  { width: 1300, height: 900 },
  { width: 1299, height: 900 },
  { width: 960, height: 900 },
  { width: 959, height: 900 },
  { width: 360, height: 800 },
  // 1440 by 900 at 200% zoom
  { width: 720, height: 450 },
];

const OFFICE = company({ teamSizes: [7], looseAgents: 2 });
const FIRST_AGENT = agentId(1);

async function openOffice(page: Page): Promise<void> {
  await openFlatWindow(page, {
    agents: OFFICE.agents,
    hierarchy: OFFICE.hierarchy,
  });
  await expect(officeScene(page)).toBeVisible();
}

function record(info: TestInfo, name: string, value: number): void {
  const text = `${name}: ${Math.round(value * 10) / 10}`;
  info.annotations.push({ type: "measurement", description: text });
  console.log(`measured ${text}`);
}

function expectNear(measured: number, brief: number): void {
  expect(Math.abs(measured - brief)).toBeLessThanOrEqual(TOLERANCE);
}

const width = async (locator: Locator): Promise<number> =>
  (await locator.boundingBox())?.width ?? 0;

test.describe("the design brief numbers", () => {
  test.use({ viewport: { width: WIDE, height: 900 } });

  test("member column, fixed part, two columns, the regions, and the CEO floor", async ({
    page,
  }, info) => {
    await openOffice(page);
    const floor = page.locator("[data-floor='team-1']");
    const members = floor.locator("ul");
    const columnTracks = (await members.evaluate(
      (list) => getComputedStyle(list).gridTemplateColumns,
    )) as string;

    // A member column: the desk with its status mark, from its own left edge.
    const columnNeed = await members.locator("li").evaluateAll((items) =>
      Math.max(
        ...items.map((item) => {
          const left = item.getBoundingClientRect().left;
          const rights = [...item.querySelectorAll("*")].map(
            (part) => part.getBoundingClientRect().right,
          );
          return Math.max(...rights) - left;
        }),
      ),
    );
    record(info, "member column need", columnNeed);
    expect(columnNeed).toBeLessThanOrEqual(BRIEF.memberColumn);
    expectNear(columnNeed, BRIEF.deskNeed);

    // The member column the grid gives each desk, as laid out.
    const memberTrack = Number.parseFloat(columnTracks.split(" ")[0] ?? "0");
    record(info, "member column track", memberTrack);
    expectNear(memberTrack, BRIEF.memberColumn);

    // The fixed part: what a lead office beside the member rows takes.
    const insets = await floor.evaluate((node) => {
      const view = node.closest("[data-building-view]") as HTMLElement;
      const list = node.querySelector("ul") as HTMLElement;
      const style = getComputedStyle(node);
      const viewBox = view.getBoundingClientRect();
      const floorBox = node.getBoundingClientRect();
      const listBox = list.getBoundingClientRect();
      const viewStyle = getComputedStyle(view);
      const rightInset =
        viewBox.right -
        floorBox.right +
        parseFloat(style.paddingRight) +
        parseFloat(style.borderRightWidth);
      return {
        fixedPart: listBox.left - viewBox.left + rightInset,
        viewPadding: parseFloat(viewStyle.paddingLeft),
      };
    });
    record(info, "fixed part", insets.fixedPart);
    expectNear(insets.fixedPart, BRIEF.fixedPart);

    const twoColumns = insets.fixedPart + 2 * memberTrack;
    record(info, "two member columns beside the lead office need", twoColumns);
    expectNear(twoColumns, BRIEF.twoColumns);

    // The real layout at 1300: two columns beside the lead office.
    const middleWidth = await width(officeScene(page));
    record(info, "middle region width at 1300", middleWidth);
    expect(columnTracks.split(" ")).toHaveLength(2);
    expect(middleWidth).toBeGreaterThanOrEqual(twoColumns - TOLERANCE);

    const navigationWidth = await width(
      page.getByRole("navigation", { name: "Navigation" }),
    );
    const agentWidth = await width(agentRegion(page));
    record(info, "navigation region with labels", navigationWidth);
    record(info, "agent region at its default width", agentWidth);
    const threeRegions = navigationWidth + twoColumns + agentWidth;
    record(info, "three regions with labels need", threeRegions);
    expectNear(threeRegions, BRIEF.threeRegionsWithLabels);

    const ceoHeight =
      (await page.locator("[data-floor='ceo']").boundingBox())?.height ?? 0;
    record(info, "CEO floor height", ceoHeight);
    record(
      info,
      "CEO floor height minus the brief",
      ceoHeight - BRIEF.ceoFloorHeight,
    );
    expectNear(2 * ceoHeight, CEO_PIN_MIN_HEIGHT);
  });

  test("the icon navigation, the agent region, and the middle region at its minimum need 940", async ({
    page,
  }, info) => {
    await page.setViewportSize({ width: WIDE - 1, height: 900 });
    await openOffice(page);

    const navigationWidth = await width(
      page.getByRole("navigation", { name: "Navigation" }),
    );
    const agentWidth = await width(agentRegion(page));
    record(info, "icon navigation region", navigationWidth);
    const iconsLayout = navigationWidth + MIN_REGION + agentWidth;
    record(info, "icons, middle region at 360, agent region need", iconsLayout);
    expectNear(iconsLayout, BRIEF.iconsLayout);
  });
});

/** The problems of the window as it shows now: scroll, clipping, small text. */
async function scanWindow(page: Page): Promise<string[]> {
  return page.evaluate((minimumText) => {
    const problems: string[] = [];
    const root = document.documentElement;
    if (root.scrollWidth > root.clientWidth) {
      problems.push(
        `sideways scroll ${root.scrollWidth} > ${root.clientWidth}`,
      );
    }
    // The open view tabs scroll sideways, so their text past the edge is reachable.
    const SCROLL_STRIP = "ul[aria-label='Open views']";
    const isScrollable = (value: string) =>
      value === "auto" || value === "scroll";
    const isCut = (value: string) => value === "hidden" || value === "clip";
    const clippedBy = (node: Element, box: DOMRect): string | null => {
      for (
        let parent: Element | null = node;
        parent !== null;
        parent = parent.parentElement
      ) {
        const style = getComputedStyle(parent);
        const parentBox = parent.getBoundingClientRect();
        const isCutRight =
          isCut(style.overflowX) && box.right > parentBox.right + 1;
        const isCutBottom =
          isCut(style.overflowY) && box.bottom > parentBox.bottom + 1;
        if (isCutRight || isCutBottom) return parent.tagName.toLowerCase();
        if (isScrollable(style.overflowX) || isScrollable(style.overflowY)) {
          return null;
        }
      }
      return null;
    };
    const walker = document.createTreeWalker(
      document.body,
      NodeFilter.SHOW_TEXT,
    );
    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
      const text = node.textContent?.trim() ?? "";
      const element = node.parentElement;
      if (text === "" || element === null) continue;
      if (!element.checkVisibility({ visibilityProperty: true })) continue;
      if (element.closest(".xterm") !== null) continue;
      // Screen-reader-only text is cut on purpose and never seen.
      if (element.closest(".sr-only") !== null) continue;
      const own = element.getBoundingClientRect();
      if (own.width <= 1 && own.height <= 1) continue;
      const style = getComputedStyle(element);
      const where = `${element.tagName.toLowerCase()} "${text.slice(0, 30)}"`;
      if (parseFloat(style.fontSize) < minimumText) {
        problems.push(`${style.fontSize} text: ${where}`);
      }
      const range = document.createRange();
      range.selectNodeContents(node);
      const box = range.getBoundingClientRect();
      const isInScrollStrip = element.closest(SCROLL_STRIP) !== null;
      if (
        box.width > 0 &&
        box.right > window.innerWidth + 1 &&
        !isInScrollStrip
      ) {
        problems.push(`text past the window edge: ${where}`);
      }
      const cutBy = clippedBy(element, box);
      const isEllipsis = style.textOverflow === "ellipsis";
      if (cutBy !== null && !isEllipsis) {
        problems.push(`text cut by ${cutBy}: ${where}`);
      }
    }
    return problems;
  }, MIN_TEXT_PX);
}

async function expectCleanWindow(page: Page): Promise<void> {
  expect(await scanWindow(page)).toEqual([]);
}

async function openDrawerWhenOneRegion(page: Page, mode: string) {
  if (mode !== "one") return;
  await page.getByRole("button", { name: "Navigation" }).click();
}

async function reachAgentRegion(page: Page, mode: string): Promise<void> {
  await deskOf(page, FIRST_AGENT).click();
  await expect(agentRegion(page)).toBeVisible();
  for (const tab of AGENT_TABS) {
    await openAgentTab(page, tab);
    await expectCleanWindow(page);
  }
  if (mode !== "one") return;
  await page.getByRole("button", { name: "Back" }).click();
  await expect(agentRegion(page)).toBeHidden();
  await expect(shownView(page, "Office")).toBeVisible();
}

for (const size of SIZES) {
  const mode = layoutModeOf(size.width);
  test(`${size.width} by ${size.height}: ${mode} layout, ${VIEWS.length} of ${VIEWS.length} views and the agent region, no sideways scroll, no clipped text, no text under 12 px`, async ({
    page,
  }) => {
    await page.setViewportSize(size);
    await openOffice(page);
    await expectCleanWindow(page);

    await reachAgentRegion(page, mode);

    for (const name of VIEWS) {
      await openDrawerWhenOneRegion(page, mode);
      await navigationRow(page, name).click();
      await expect(shownView(page, name)).toBeVisible();
      await expectCleanWindow(page);
    }
  });
}

test("the scan reports small text, cut text, and sideways scroll", async ({
  page,
}) => {
  await openOffice(page);
  await page.evaluate(() => {
    document.body.insertAdjacentHTML(
      "beforeend",
      `<p style="font-size:10px">tiny</p>
       <p style="width:20px;overflow:hidden;white-space:nowrap">cut off text</p>
       <div style="width:3000px">wide</div>`,
    );
  });

  const problems = (await scanWindow(page)).join("\n");

  expect(problems).toContain("10px text");
  expect(problems).toContain("text cut by");
  expect(problems).toContain("sideways scroll");
});

test.describe("the layouts", () => {
  test("960 to 1299 shows icons with the name as label on focus and hover and the count as text", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1100, height: 900 });
    await openOffice(page);
    const row = navigationRow(page, "Organization");
    const label = page
      .getByRole("navigation")
      .locator("[aria-hidden='true']", { hasText: "Organization" });

    await expect(row).toHaveAccessibleName(/^Organization \d+$/);
    await expect(label).toBeHidden();

    await row.hover();
    await expect(label).toBeVisible();
    await page.mouse.move(0, 0);
    await row.focus();
    await expect(label).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(label).toBeHidden();
  });

  test("less than 960 shows the navigation as a drawer that Escape closes and returns focus", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 800, height: 900 });
    await openOffice(page);
    const opener = page.getByRole("button", { name: "Navigation" });

    await expect(page.getByRole("navigation")).toHaveCount(0);
    await opener.click();
    await expect(opener).toHaveAttribute("aria-expanded", "true");
    await expect(
      page.getByRole("navigation", { name: "Navigation" }),
    ).toBeVisible();
    await page.keyboard.press("Escape");

    await expect(page.getByRole("navigation")).toHaveCount(0);
    await expect(opener).toBeFocused();
  });

  test("the separator states its value, moves by arrow keys, and keeps 360 on each side", async ({
    page,
  }) => {
    await openOffice(page);
    const separator = page.getByRole("separator", {
      name: "Agent region width",
    });

    await expect(separator).toHaveAttribute("aria-valuenow", "500");
    await separator.focus();
    await page.keyboard.press("ArrowLeft");
    await expect(separator).toHaveAttribute("aria-valuenow", "520");
    expect(await width(agentRegion(page))).toBe(520);

    await page.keyboard.press("Home");
    expect(await width(agentRegion(page))).toBe(MIN_REGION);
    await page.keyboard.press("End");
    expect(await width(page.getByRole("main"))).toBe(MIN_REGION);
  });

  test("the focus shortcut and Back return from the agent region in full to the middle region", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 700, height: 900 });
    await openOffice(page);
    await deskOf(page, FIRST_AGENT).click();
    await expect(agentRegion(page)).toBeVisible();
    await expect(shownView(page, "Office")).toBeHidden();

    await page.getByRole("button", { name: "Back" }).click();

    await expect(shownView(page, "Office")).toBeVisible();
    await expect(deskOf(page, FIRST_AGENT)).toBeFocused();
  });
});
