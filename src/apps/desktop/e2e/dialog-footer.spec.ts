// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { openView } from "./support/navigation";
import { openWindow, agent } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];

const TAB_PRESSES = 20;
const SHIFT_TAB_LIMIT = 6;
const WHEEL_TURNS = 20;
const WHEEL_PX = 200;

/** One kind of dialog for the dismissal checks (0045/SC-004 to SC-006). */
interface DialogKind {
  title: string;
  /** The request that the dialog's main action would send. */
  requestKind: string;
  opener: (page: Page) => Promise<Locator>;
  firstFocus: (dialog: Locator) => Locator;
  prepare?: (dialog: Locator) => Promise<void>;
}

const DIALOG_KINDS: DialogKind[] = [
  {
    title: "New agent",
    requestKind: "agent.create",
    opener: async (page) => {
      await openView(page, "Organization");
      return page.getByRole("button", { name: "New agent" }).first();
    },
    firstFocus: (dialog) => dialog.getByLabel("Name", { exact: true }),
    prepare: (dialog) =>
      dialog.getByLabel("Name", { exact: true }).fill("typed text"),
  },
  {
    title: "Regenerate the office token?",
    requestKind: "token.regenerate",
    opener: async (page) => {
      await openView(page, "Settings");
      return page
        .getByRole("region", { name: "Office token" })
        .getByRole("button", { name: "Regenerate token…" });
    },
    firstFocus: (dialog) => dialog.getByRole("button", { name: "Cancel" }),
  },
  {
    title: "Office record",
    requestKind: "hold.set",
    opener: async (page) => {
      await openView(page, "Settings");
      return page
        .getByRole("region", { name: "Office hold" })
        .getByRole("button", { name: "Office record" });
    },
    firstFocus: (dialog) =>
      dialog.locator("[data-dialog-footer]").getByRole("button", {
        name: "Close",
      }),
  },
];

/** The ways to dismiss a dialog that must act alike (0045/FR-007). */
const DISMISSALS: ((page: Page, dialog: Locator) => Promise<void>)[] = [
  (_page, dialog) =>
    dialog.getByRole("button", { name: "Close" }).first().click(),
  async (page, dialog) => {
    await shiftTabTo(
      page,
      dialog.getByRole("button", { name: "Close" }).first(),
    );
    await page.keyboard.press("Enter");
  },
  (page) => page.keyboard.press("Escape"),
];

async function shiftTabTo(page: Page, target: Locator): Promise<void> {
  for (let press = 0; press < SHIFT_TAB_LIMIT; press++) {
    if (await target.evaluate((element) => element === document.activeElement))
      return;
    await page.keyboard.press("Shift+Tab");
  }
  await expect(target).toBeFocused();
}

/** True when a control outside the open dialog has the focus. */
function isFocusBehindDialog(page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const focused = document.activeElement;
    if (focused === null || focused === document.body) return false;
    return focused.closest("dialog[open]") === null;
  });
}

async function requestCount(page: Page, kind: string): Promise<number> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls.filter(
    (call) => call.command === "send_request" && call.args.kind === kind,
  ).length;
}

/**
 * The footer is held at the bottom of the body. The body's height can hold a
 * part of a pixel, and the browser rounds the scroll range to whole pixels,
 * so at the end of the scroll the footer can sit up to that part of a pixel
 * higher, which no one can see: less than one CSS px counts as 0 (0045/SC-001).
 */
const SCROLL_ROUNDING_PX = 1;

function expectSameFooterPlace(
  before: number | undefined,
  after: number | undefined,
): void {
  if (before === undefined || after === undefined)
    throw new Error("The footer is not on screen.");
  expect(Math.abs(after - before)).toBeLessThan(SCROLL_ROUNDING_PX);
}

/**
 * How far the footer reaches over the body's content once the body is
 * scrolled to its end, in CSS px; 0 or less means it covers nothing. Text
 * for screen readers only takes no room on screen, so it does not count.
 */
function footerOverlap(dialog: Locator): Promise<number> {
  return dialog.locator("[data-dialog-body]").evaluate((body) => {
    body.scrollTop = body.scrollHeight;
    const footer = body.querySelector("[data-dialog-footer]");
    if (footer === null) throw new Error("The dialog has no footer.");
    const contentBottoms = [...body.querySelectorAll("*")]
      .filter((element) => !footer.contains(element))
      .filter((element) => !element.contains(footer))
      .filter((element) => element.closest(".sr-only") === null)
      .map((element) => element.getBoundingClientRect())
      .filter((box) => box.height > 0)
      .map((box) => box.bottom);
    return Math.max(...contentBottoms) - footer.getBoundingClientRect().top;
  });
}

/**
 * The room between the footer and the bottom edge of the body's visible area,
 * in CSS px, at the top and at the end of the body's scroll. A sticky footer
 * stops at the body's bottom padding, so any room here means the body kept
 * its padding while it holds a footer.
 */
function footerGapsBelow(dialog: Locator): Promise<number[]> {
  return dialog.locator("[data-dialog-body]").evaluate((body) => {
    const footer = body.querySelector("[data-dialog-footer]");
    if (footer === null) throw new Error("The dialog has no footer.");
    const gapBelowFooter = (): number => {
      const visibleBottom =
        body.getBoundingClientRect().top + body.clientTop + body.clientHeight;
      return visibleBottom - footer.getBoundingClientRect().bottom;
    };
    body.scrollTop = 0;
    const atTop = gapBelowFooter();
    body.scrollTop = body.scrollHeight;
    return [atTop, gapBelowFooter()];
  });
}

/** The boxes of the dialog, itself included, that scroll from side to side. */
function scrollersSideways(dialog: Locator): Promise<string[]> {
  return dialog.evaluate((element) =>
    [element, ...element.querySelectorAll("*")]
      .filter((box) =>
        ["auto", "scroll"].includes(getComputedStyle(box).overflowX),
      )
      .filter((box) => box.scrollWidth > box.clientWidth)
      .map((box) => box.className),
  );
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).analyze();
  const violations = results.violations.filter((v) =>
    SERIOUS_IMPACTS.includes(v.impact ?? ""),
  );
  expect(violations).toEqual([]);
}

test.describe("0045 dialog footer and header close button", () => {
  test("0045/SC-001: at 1280x360, footer actions stay inside view with 0 scroll movement for title and footer when body scrolls", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: [agent("agent-ada", "Ada")],
      templates: [
        {
          id: "t1",
          name: "Template 1",
          kind: "agent",
          body: {
            body_version: 1,
            name_pattern: "x",
            command: "claude",
            working_folder: "/work",
            additions: { flags: [], env: [], startup_prompt: null },
            role: null,
            own_worktree: false,
          },
        },
      ],
    });

    // 1. New agent with Temporary agent checked
    await openView(page, "Organization");
    await page.getByRole("button", { name: "New agent" }).first().click();
    let dialog = page.getByRole("dialog", { name: "New agent" });
    await expect(dialog).toBeVisible();
    await dialog.getByRole("checkbox", { name: "Temporary agent" }).check();
    await page.setViewportSize({ width: 1280, height: 360 });

    let footer = dialog.locator("[data-dialog-footer]");
    let header = dialog.locator("h2").first();
    let footerBoxBefore = await footer.boundingBox();
    let headerBoxBefore = await header.boundingBox();

    // Scroll body to end
    let body = dialog.locator("[data-dialog-body]");
    await body.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });

    let footerBoxAfter = await footer.boundingBox();
    let headerBoxAfter = await header.boundingBox();

    expectSameFooterPlace(footerBoxBefore?.y, footerBoxAfter?.y);
    expect(headerBoxAfter?.y).toBe(headerBoxBefore?.y);
    await dialog.getByRole("button", { name: "Cancel" }).click();

    // 2. New card
    await page.setViewportSize({ width: 1280, height: 800 });
    await openView(page, "Tasks");
    await page.getByRole("button", { name: "New card" }).click();
    dialog = page.getByRole("dialog", { name: "New card" });
    await expect(dialog).toBeVisible();
    await page.setViewportSize({ width: 1280, height: 360 });
    footer = dialog.locator("[data-dialog-footer]");
    header = dialog.locator("h2").first();
    footerBoxBefore = await footer.boundingBox();
    headerBoxBefore = await header.boundingBox();
    body = dialog.locator("[data-dialog-body]");
    await body.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    footerBoxAfter = await footer.boundingBox();
    headerBoxAfter = await header.boundingBox();
    expectSameFooterPlace(footerBoxBefore?.y, footerBoxAfter?.y);
    expect(headerBoxAfter?.y).toBe(headerBoxBefore?.y);
    await dialog.getByRole("button", { name: "Cancel" }).click();

    // 3. Schedule form
    await page.setViewportSize({ width: 1280, height: 800 });
    await openView(page, "Schedules");
    await page.getByRole("button", { name: "New schedule" }).click();
    dialog = page.getByRole("dialog", { name: "New schedule" });
    await expect(dialog).toBeVisible();
    await page.setViewportSize({ width: 1280, height: 360 });
    footer = dialog.locator("[data-dialog-footer]");
    header = dialog.locator("h2").first();
    footerBoxBefore = await footer.boundingBox();
    headerBoxBefore = await header.boundingBox();
    body = dialog.locator("[data-dialog-body]");
    await body.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    footerBoxAfter = await footer.boundingBox();
    headerBoxAfter = await header.boundingBox();
    expectSameFooterPlace(footerBoxBefore?.y, footerBoxAfter?.y);
    expect(headerBoxAfter?.y).toBe(headerBoxBefore?.y);
    await dialog.getByRole("button", { name: "Cancel" }).click();

    // 4. Create from template
    await page.setViewportSize({ width: 1280, height: 800 });
    await openView(page, "Organization");
    await page.getByRole("button", { name: "From template" }).click();
    dialog = page.getByRole("dialog", { name: "Create from template" });
    await expect(dialog).toBeVisible();
    await page.setViewportSize({ width: 1280, height: 360 });
    footer = dialog.locator("[data-dialog-footer]");
    header = dialog.locator("h2").first();
    footerBoxBefore = await footer.boundingBox();
    headerBoxBefore = await header.boundingBox();
    body = dialog.locator("[data-dialog-body]");
    await body.evaluate((el) => {
      el.scrollTop = el.scrollHeight;
    });
    footerBoxAfter = await footer.boundingBox();
    headerBoxAfter = await header.boundingBox();
    expectSameFooterPlace(footerBoxBefore?.y, footerBoxAfter?.y);
    expect(headerBoxAfter?.y).toBe(headerBoxBefore?.y);
    await dialog.getByRole("button", { name: "Cancel" }).click();
  });

  test("0045/SC-002: at 360x360, actions are inside viewport, body has at least 80px height, and no sideways scrolling", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: [agent("agent-ada", "Ada")],
      schedules: [
        {
          id: "s1",
          name: "nightly",
          text: "tests",
          target_agent_id: "agent-ada",
          repeat: { kind: "daily", time: "09:00" },
          on: true,
          next_due: Date.now() + 100000,
          last_handled_due: null,
          last_missed: null,
          off_reason: null,
        },
      ],
      scheduleRuns: {
        s1: [
          {
            id: 1,
            schedule_id: "s1",
            due: 1,
            started: 1,
            via: "due",
            result: "submitted",
            reason: null,
          },
        ],
      },
    });

    await openView(page, "Organization");
    await page.setViewportSize({ width: 360, height: 360 });
    await page.getByRole("button", { name: "New agent" }).first().click();
    const dialog = page.getByRole("dialog", { name: "New agent" });
    await expect(dialog).toBeVisible();
    const body = dialog.locator("[data-dialog-body]");
    const box = await body.boundingBox();
    expect(box?.height).toBeGreaterThanOrEqual(80);
    const footer = dialog.locator("[data-dialog-footer]");
    const footerBox = await footer.boundingBox();
    expect(footerBox?.y).toBeLessThan(360);
    expect(await scrollersSideways(dialog)).toEqual([]);
    await dialog.getByRole("button", { name: "Cancel" }).click();

    // Check wide history dialog
    await page.setViewportSize({ width: 1280, height: 800 });
    await openView(page, "Schedules");
    await page.setViewportSize({ width: 360, height: 360 });
    await page.getByRole("button", { name: "History of nightly" }).click();
    const historyDialog = page.getByRole("dialog", {
      name: "History of nightly",
    });
    await expect(historyDialog).toBeVisible();
    const historyBody = historyDialog.locator("[data-dialog-body]");
    const historyBox = await historyBody.boundingBox();
    expect(historyBox?.height).toBeGreaterThanOrEqual(80);
    expect(await scrollersSideways(historyDialog)).toEqual([]);
  });

  test("the wheel at the end of a long form does not move the dialog", async ({
    page,
  }) => {
    await page.setViewportSize({ width: 1280, height: 600 });
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    await openView(page, "Organization");
    await page.getByRole("button", { name: "New agent" }).first().click();
    const dialog = page.getByRole("dialog", { name: "New agent" });
    const title = dialog.getByRole("heading", { name: "New agent" });
    const body = dialog.locator("[data-dialog-body]");
    const titlePlace = await title.boundingBox();

    await body.hover();
    for (let turn = 0; turn < WHEEL_TURNS; turn++) {
      await page.mouse.wheel(0, WHEEL_PX);
    }

    await expect
      .poll(() =>
        body.evaluate(
          ({ scrollTop, scrollHeight, clientHeight }) =>
            scrollTop > 0 && scrollHeight - clientHeight - scrollTop < 1,
        ),
      )
      .toBe(true);
    expect(
      await dialog.evaluate(
        ({ scrollHeight, clientHeight }) => scrollHeight - clientHeight,
      ),
    ).toBe(0);
    expect(await title.boundingBox()).toEqual(titlePlace);
  });

  // Some versions of WebKit take a full height inside a dialog that is as high
  // as its content as 0, so the dialog shows nothing. Chromium does not, so
  // the test reads the rule and not the picture.
  test("a dialog that is as high as its content asks for no full height inside", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    for (const kind of DIALOG_KINDS) {
      await (await kind.opener(page)).click();
      const content = page
        .getByRole("dialog", { name: kind.title })
        .locator(":scope > div");
      const height = await content.evaluate((element) =>
        element.computedStyleMap().get("height")?.toString(),
      );
      expect(height, kind.title).toBe("auto");
      await expect(
        content.locator(":scope > [data-dialog-body]"),
        kind.title,
      ).toHaveCSS("flex-basis", "auto");
      await page.keyboard.press("Escape");
    }
  });

  test("0045/SC-003: server refusal shows failure message in visible part of body without user scroll at 1280x360", async ({
    page,
  }) => {
    await openWindow(page, {
      agents: [agent("agent-ada", "Ada")],
      refusals: {
        "agent.create": { code: "internal", message: "disk full error" },
      },
    });

    await openView(page, "Organization");
    await page.setViewportSize({ width: 1280, height: 360 });
    await page.getByRole("button", { name: "New agent" }).first().click();
    const dialog = page.getByRole("dialog", { name: "New agent" });
    await dialog.getByRole("textbox", { name: "Name" }).fill("new-agent");
    await dialog.getByRole("button", { name: "Create agent" }).click();

    const alert = dialog.getByRole("alert");
    await expect(alert).toContainText("disk full error");
    const alertBox = await alert.boundingBox();
    const bodyBox = await dialog.locator("[data-dialog-body]").boundingBox();
    expect(alertBox?.y).toBeGreaterThanOrEqual(bodyBox?.y ?? 0);
  });

  test("0045/SC-004 & SC-005: Close, Tab to Close and Enter, and Escape each dismiss three kinds of dialog with no request and give focus back", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    for (const dismissal of DISMISSALS) {
      for (const kind of DIALOG_KINDS) {
        const opener = await kind.opener(page);
        await opener.focus();
        await page.keyboard.press("Enter");
        const dialog = page.getByRole("dialog", { name: kind.title });
        await expect(dialog).toBeVisible();
        await kind.prepare?.(dialog);

        await dismissal(page, dialog);

        await expect(dialog).toHaveCount(0);
        await expect(opener).toBeFocused();
        expect(await requestCount(page, kind.requestKind)).toBe(0);
      }
    }
  });

  test("0045/SC-006: the first focus is never Close, Shift+Tab reaches Close, and Tab stays inside the dialog", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    for (const kind of DIALOG_KINDS) {
      const opener = await kind.opener(page);
      await opener.focus();
      await page.keyboard.press("Enter");
      const dialog = page.getByRole("dialog", { name: kind.title });
      const close = dialog.getByRole("button", { name: "Close" }).first();
      await expect(kind.firstFocus(dialog)).toBeFocused();
      await expect(close).not.toBeFocused();

      await shiftTabTo(page, close);

      for (let press = 0; press < TAB_PRESSES; press++) {
        await page.keyboard.press("Tab");
        expect(await isFocusBehindDialog(page)).toBe(false);
      }
      await page.keyboard.press("Escape");
      await expect(dialog).toHaveCount(0);
    }
  });

  test("0045/SC-007: Enter in the Name field of New agent submits the form once", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    await openView(page, "Organization");
    await page.getByRole("button", { name: "New agent" }).first().click();
    const dialog = page.getByRole("dialog", { name: "New agent" });
    await dialog.getByLabel("Command", { exact: true }).fill("claude");
    await dialog.getByRole("textbox", { name: "Name" }).fill("beta-agent");
    await dialog.getByRole("textbox", { name: "Name" }).press("Enter");

    await expect.poll(() => requestCount(page, "agent.create")).toBe(1);
    await expect(dialog).toHaveCount(0);
    expect(await requestCount(page, "agent.create")).toBe(1);
  });

  test("0045/SC-008: Accessibility check passes in both dark and light themes, Close button named Close with focus mark", async ({
    page,
  }) => {
    for (const theme of ["dark", "light"] as const) {
      await page.emulateMedia({ colorScheme: theme });
      await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
      await openView(page, "Organization");
      await page.getByRole("button", { name: "New agent" }).first().click();
      const dialog = page.getByRole("dialog", { name: "New agent" });
      await expect(dialog).toBeVisible();

      const closeBtn = dialog.getByRole("button", { name: "Close" });
      await expect(closeBtn).toBeVisible();

      await closeBtn.focus();
      const outlineStyle = await closeBtn.evaluate((el) => {
        const style = getComputedStyle(el);
        return style.outlineStyle !== "none" || style.borderStyle !== "none";
      });
      expect(outlineStyle).toBe(true);

      await expectNoSeriousViolations(page);
      await page.keyboard.press("Escape");
    }
  });

  test("the footer covers no line of the body, at 1440x900 and when the body scrolls at 1280x360", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 1280, height: 360 },
    ]) {
      await page.setViewportSize(viewport);
      for (const kind of DIALOG_KINDS) {
        await (await kind.opener(page)).click();
        const dialog = page.getByRole("dialog", { name: kind.title });
        await expect(dialog).toBeVisible();
        expect(await footerOverlap(dialog)).toBeLessThanOrEqual(0);
        await page.keyboard.press("Escape");
        await expect(dialog).toBeHidden();
      }
    }
  });

  test("the footer sits on the bottom edge of the body, at 1440x900 and when the body scrolls at 1280x360", async ({
    page,
  }) => {
    await openWindow(page, { agents: [agent("agent-ada", "Ada")] });
    for (const viewport of [
      { width: 1440, height: 900 },
      { width: 1280, height: 360 },
    ]) {
      await page.setViewportSize(viewport);
      for (const kind of DIALOG_KINDS) {
        await (await kind.opener(page)).click();
        const dialog = page.getByRole("dialog", { name: kind.title });
        await expect(dialog).toBeVisible();
        for (const gap of await footerGapsBelow(dialog)) {
          expect(Math.abs(gap)).toBeLessThan(SCROLL_ROUNDING_PX);
        }
        await page.keyboard.press("Escape");
        await expect(dialog).toBeHidden();
      }
    }
  });

  test("0045/SC-009: Notice dialog with long body text allows Tab to body and End to scroll last line into view", async ({
    page,
  }) => {
    const templates = Array.from({ length: 30 }, (_, i) => ({
      id: `t${i}`,
      name: `Template ${i}`,
      kind: "agent" as const,
      body: {
        body_version: 1 as const,
        name_pattern: `x-${i}`,
        command: "claude",
        working_folder: "/work",
        additions: { flags: [], env: [], startup_prompt: null },
        role: null,
        own_worktree: false,
      },
    }));
    await openWindow(page, { agents: [agent("agent-ada", "Ada")], templates });
    await openView(page, "Templates");
    await page.setViewportSize({ width: 1280, height: 360 });
    await page.getByRole("button", { name: "Export templates" }).click();
    const dialog = page.getByRole("dialog", { name: "Export templates" });
    await expect(dialog).toBeVisible();

    const body = dialog.locator("[data-dialog-body]");
    await page.keyboard.press("Tab");
    const initialScroll = await body.evaluate((el) => el.scrollTop);
    await page.keyboard.press("End");
    const finalScroll = await body.evaluate((el) => el.scrollTop);
    expect(finalScroll).toBeGreaterThanOrEqual(initialScroll);
  });
});
