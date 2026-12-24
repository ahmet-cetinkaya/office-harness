// SPDX-License-Identifier: AGPL-3.0-or-later

// Every middle view has the same header: edge to edge at the top of its
// region, the same height, one line below, and the title at the same place.

import { expect, test, type Page } from "@playwright/test";
import { company } from "./support/building-fixtures";
import { openView, shownView } from "./support/navigation";
import { openWindow } from "./support/window-fixtures";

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
const WIDE = { width: 1280, height: 800 };
const NARROW = { width: 420, height: 800 };
// A scroll stops at a whole pixel and the layout does not, so with some fonts
// a control ends a part of a pixel above the end of the header.
const SCROLL_ROUNDING_PX = 1;
const OFFICE = company({ teamSizes: [3], looseAgents: 1 });

interface HeaderBox {
  left: number;
  right: number;
  top: number;
  height: number;
  titleLeft: number;
  line: string;
  background: string;
}

/** The header of the shown view, measured from the edges of its region. */
async function headerOf(page: Page, view: string): Promise<HeaderBox> {
  const header = shownView(page, view).locator("[data-view-header]");
  await expect(header).toHaveCount(1);
  await expect(header.getByRole("heading", { level: 1 })).toContainText(view);
  return header.evaluate((element) => {
    const region = element.closest("[data-scroll-area]") as HTMLElement;
    const regionBox = region.getBoundingClientRect();
    const box = element.getBoundingClientRect();
    const title = element.querySelector("h1") as HTMLElement;
    const style = getComputedStyle(element);
    const regionLeft = regionBox.left + region.clientLeft;
    return {
      left: box.left - regionLeft,
      right: regionLeft + region.clientWidth - box.right,
      top: box.top - regionBox.top - region.clientTop,
      height: box.height,
      titleLeft: title.getBoundingClientRect().left - regionLeft,
      line: `${style.borderBottomWidth} ${style.borderBottomStyle} ${style.borderBottomColor}`,
      background: style.backgroundColor,
    };
  });
}

async function openOffice(page: Page): Promise<void> {
  await openWindow(
    page,
    { agents: OFFICE.agents, hierarchy: OFFICE.hierarchy },
    // A server that starts at login shows no banner above the view.
    { loginStart: { registered: true } },
  );
}

test("the header of every view has the same place, height, and line", async ({
  page,
}) => {
  await page.setViewportSize(WIDE);
  await openOffice(page);
  await openView(page, /^Office/);
  const expected = await headerOf(page, "Office");
  expect(expected).toMatchObject({ left: 0, right: 0, top: 0, height: 40 });
  for (const view of VIEWS) {
    await openView(page, new RegExp(`^${view}`));
    expect.soft(await headerOf(page, view), view).toEqual(expected);
  }
});

test("in a narrow window only the height of a wrapped header differs", async ({
  page,
}) => {
  await page.setViewportSize(NARROW);
  await openOffice(page);
  const { height, ...expected } = await headerOf(page, "Office");
  expect(expected).toMatchObject({ left: 0, right: 0, top: 0 });
  expect(height).toBeGreaterThanOrEqual(40);
  for (const view of VIEWS) {
    await openView(page, new RegExp(`^${view}`));
    const { height: viewHeight, ...box } = await headerOf(page, view);
    expect.soft(box, view).toEqual(expected);
    expect.soft(viewHeight, view).toBeGreaterThanOrEqual(40);
  }
});

test("the header stays while the view scrolls and hides no focused control", async ({
  page,
}) => {
  await page.setViewportSize(WIDE);
  await openOffice(page);
  await openView(page, /^Settings/);
  const settings = shownView(page, "Settings");
  await settings.getByRole("heading", { name: "Security" }).waitFor();
  await page
    .locator("[data-scroll-area]")
    .evaluate((area) => area.scrollTo(0, area.scrollHeight));
  expect(await headerOf(page, "Settings")).toMatchObject({ top: 0 });

  const hiddenControls = await settings.evaluate((view, rounding) => {
    const header = view.querySelector("[data-view-header]") as HTMLElement;
    const controls = [
      ...view.querySelectorAll<HTMLElement>("button:enabled, select, textarea"),
    ].filter((control) => control.checkVisibility());
    return controls
      .reverse()
      .filter((control) => {
        control.focus();
        const headerEnd = header.getBoundingClientRect().bottom;
        return control.getBoundingClientRect().top <= headerEnd - rounding;
      })
      .map((control) => control.textContent?.trim());
  }, SCROLL_ROUNDING_PX);
  expect(hiddenControls).toEqual([]);
});
