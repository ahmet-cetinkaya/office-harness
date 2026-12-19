// SPDX-License-Identifier: AGPL-3.0-or-later

// The app icon color of 0071: the Settings card, the accent, the running
// icons through the core, and the saved choice.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import { installMockCore, type MockCoreOptions } from "./support/mock-core";
import { navigationRow, openView } from "./support/navigation";
import {
  agent,
  officeScene,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const STORAGE_KEY = "office-harness.icon-color";
const SERIOUS_IMPACTS = ["serious", "critical"];
const RESET_TEXT = "App icon color reset to Teal and navy.";
const SAVE_FAILED_TEXT =
  "Could not save the icon color. It applies until you close the app.";
const INSTALLED_ICON_TEXT =
  "The installed app keeps the teal icon in your launcher, file manager, pinned shortcuts, and installer.";
const ICON_UPDATE_BUDGET_MS = 1000;
const LAUNCH_ICON_BUDGET_MS = 2000;
// A point inside the front wall and one inside the tile, in the 512 px icon.
const FRONT_WALL_POINT = { x: 160, y: 343 };
const TILE_POINT = { x: 20, y: 256 };

const PALETTE_NAMES = [
  "Teal and navy (default)",
  "Amber and indigo",
  "Mint and charcoal",
  "Electric blue",
  "Grey",
  "Gold and black",
  "Catppuccin Mocha",
  "Dracula",
  "Dark (GitHub style)",
  "Monokai",
  "Nord",
  "One Dark",
  "Solarized Dark",
  "Tokyo Night",
];

// Nord, Tokyo Night, and Dracula show their published theme colors, so the
// contrast fit moves their accent a little from the 0071 value (0083/FR-004).
const ACCENTS = {
  "teal-navy": { dark: "#22aaa3", light: "#156a66" },
  nord: { dark: "#8fc4d3", light: "#2e6574" },
  "electric-blue": { dark: "#4f8ff7", light: "#0a58d7" },
  "tokyo-night": { dark: "#7aa2f7", light: "#0e52e3" },
  "gold-black": { dark: "#f2b705", light: "#765902" },
  dracula: { dark: "#caa8fa", light: "#7a25f3" },
} as const;

const NORD_TILE = "#2E3440";
// The bare navigation icon's front wall: Nord's own in the dark theme, and
// darker in the light theme to reach 3:1 on the sidebar (0083/FR-007).
const NORD_BARE_FRONT_WALL = {
  dark: "rgb(136, 192, 208)",
  light: "rgb(65, 143, 165)",
};
const LIVE_REGION = "p.sr-only[aria-live='polite']:not([role='status'])";

// The accents below are the dark theme's unless a test changes the scheme.
test.use({ colorScheme: "dark" });

type SavedValue = { text: string } | { throws: "read" | "write" } | null;

/** Seeds the webview storage before the app's own script runs. */
async function seedStorage(page: Page, saved: SavedValue): Promise<void> {
  await page.addInitScript(
    ({ key, value }) => {
      if (value === null) return;
      if ("text" in value) {
        window.localStorage.setItem(key, value.text);
        return;
      }
      const method = value.throws === "read" ? "getItem" : "setItem";
      Storage.prototype[method] = () => {
        throw new DOMException("blocked", "SecurityError");
      };
    },
    { key: STORAGE_KEY, value: saved },
  );
}

async function openSettings(
  page: Page,
  saved: SavedValue = null,
  options: Partial<MockCoreOptions> = {},
): Promise<Locator> {
  await seedStorage(page, saved);
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {},
    ...options,
  });
  await page.goto("/");
  await navigationRow(page, "Settings").click();
  const card = page.getByRole("region", { name: "App icon color" });
  await expect(card).toBeVisible();
  return card;
}

const accentOf = (page: Page): Promise<string> =>
  page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue("--pri").trim(),
  );

const attentionOf = (page: Page): Promise<string> =>
  page.evaluate(() =>
    getComputedStyle(document.documentElement).getPropertyValue("--acc").trim(),
  );

const savedText = (page: Page): Promise<string | null> =>
  page.evaluate(
    (key) => Storage.prototype.getItem.call(window.localStorage, key),
    STORAGE_KEY,
  );

/**
 * Stamps, in the page, the time of each click and of each icon that reaches
 * the core, so a time budget leaves out the test runner's own waits.
 */
async function stampIconTimes(page: Page): Promise<void> {
  await page.evaluate(() => {
    const stamps = window as unknown as { clickAt: number; iconAt: number };
    const internals = (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (...args: unknown[]) => unknown };
      }
    ).__TAURI_INTERNALS__;
    const invoke = internals.invoke;
    internals.invoke = (...args: unknown[]) => {
      if (args[0] === "set_app_icon") stamps.iconAt = performance.now();
      return invoke(...args);
    };
    document.addEventListener(
      "click",
      () => (stamps.clickAt = performance.now()),
      { capture: true },
    );
  });
}

const clickToIconMs = (page: Page): Promise<number> =>
  page.evaluate(() => {
    const stamps = window as unknown as { clickAt: number; iconAt: number };
    return stamps.iconAt - stamps.clickAt;
  });

const iconCallCount = (page: Page): Promise<number> =>
  page.evaluate(
    () =>
      window.__mockCore.calls.filter((call) => call.command === "set_app_icon")
        .length,
  );

/** The colors at two points of the last icon that reached the core, as #rrggbb. */
async function lastIconColors(
  page: Page,
): Promise<{ frontWall: string; tile: string }> {
  return page.evaluate(
    async ({ front, tile }) => {
      const calls = window.__mockCore.calls.filter(
        (call) => call.command === "set_app_icon",
      );
      const png = calls[calls.length - 1]
        .args as unknown as Uint8Array<ArrayBuffer>;
      const bitmap = await createImageBitmap(new Blob([png]));
      const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
      const context = canvas.getContext("2d");
      if (context === null) throw new Error("no 2D context");
      context.drawImage(bitmap, 0, 0);
      const hex = ({ x, y }: { x: number; y: number }) =>
        "#" +
        [...context.getImageData(x, y, 1, 1).data.slice(0, 3)]
          .map((channel) => channel.toString(16).padStart(2, "0"))
          .join("");
      return { frontWall: hex(front), tile: hex(tile) };
    },
    { front: FRONT_WALL_POINT, tile: TILE_POINT },
  );
}

/** Records each text that the window's live region gets. */
async function recordLiveRegion(page: Page): Promise<() => Promise<string[]>> {
  await page
    .locator(LIVE_REGION)
    .first()
    .evaluate((region) => {
      const texts: string[] = [];
      (window as unknown as { liveTexts: string[] }).liveTexts = texts;
      new MutationObserver(() => {
        const text = region.textContent?.trim() ?? "";
        if (text !== "") texts.push(text);
      }).observe(region, {
        childList: true,
        characterData: true,
        subtree: true,
      });
    });
  return () =>
    page.evaluate(
      () => (window as unknown as { liveTexts: string[] }).liveTexts,
    );
}

const option = (card: Locator, name: string): Locator =>
  card.getByRole("radio", { name });

test.describe("App icon color card", () => {
  test("US1/S1: the Appearance group shows the 14 palettes in order with the current choice", async ({
    page,
  }) => {
    const card = await openSettings(page);
    const groups = page
      .getByRole("region", { name: "Settings" })
      .getByRole("heading", { level: 2 });
    await expect(groups).toHaveText([
      "Safety",
      "Agents",
      "Editor and terminal",
      "Appearance",
      "Security",
    ]);
    await expect(
      page.getByText(
        "Light or dark, and the colors of the app icon and the window.",
      ),
    ).toBeVisible();
    await expect(card.getByText(INSTALLED_ICON_TEXT)).toBeVisible();
    const group = card.getByRole("radiogroup", { name: "App icon color" });
    const radios = group.getByRole("radio");
    await expect(radios).toHaveText(PALETTE_NAMES);
    for (const [index] of PALETTE_NAMES.entries()) {
      await expect(radios.nth(index)).toHaveAttribute(
        "aria-posinset",
        String(index + 1),
      );
      await expect(radios.nth(index)).toHaveAttribute("aria-setsize", "14");
      const preview = radios.nth(index).locator("svg");
      await expect(preview).toHaveAttribute("aria-hidden", "true");
      expect((await preview.boundingBox())?.width).toBeGreaterThanOrEqual(24);
    }
    await expect(option(card, "Teal and navy (default)")).toBeChecked();
    await expect(group.locator("[tabindex='0']")).toHaveCount(1);
    await expect(
      card.getByRole("button", { name: "Reset to default" }),
    ).toBeVisible();
    await card.getByText("Read more").click();
    await expect(
      card.getByText(/Signs that something needs you keep their own color/),
    ).toBeVisible();
    const report = await new AxeBuilder({ page })
      .include("[aria-labelledby='icon-color-heading']")
      .analyze();
    expect(
      report.violations.filter((violation) =>
        SERIOUS_IMPACTS.includes(violation.impact ?? ""),
      ),
    ).toEqual([]);
  });

  test("US1/S2: a pick changes the accent and the running icon within 1 second and saves", async ({
    page,
  }) => {
    const card = await openSettings(page);
    await expect.poll(() => iconCallCount(page)).toBe(1);
    expect(await accentOf(page)).toBe(ACCENTS["teal-navy"].dark);

    await option(card, "Nord").click();
    await expect(option(card, "Nord")).toBeChecked();
    await expect
      .poll(() => accentOf(page), { timeout: ICON_UPDATE_BUDGET_MS })
      .toBe(ACCENTS.nord.dark);
    await expect.poll(() => iconCallCount(page)).toBe(2);
    expect(await lastIconColors(page)).toEqual({
      frontWall: "#88c0d0",
      tile: "#2e3440",
    });
    // The app draws each icon once; the time budget is for a drawn icon,
    // since a busy test machine can take a second to encode a PNG.
    await option(card, "Teal and navy (default)").click();
    await expect.poll(() => iconCallCount(page)).toBe(3);
    await stampIconTimes(page);
    await option(card, "Nord").click();
    await expect.poll(() => iconCallCount(page)).toBe(4);
    expect(await clickToIconMs(page)).toBeLessThan(ICON_UPDATE_BUDGET_MS);
    expect(await savedText(page)).toBe('{"palette":"nord"}');
  });

  test("US1/S4: the arrows move focus and the choice together in table order and wrap", async ({
    page,
  }) => {
    const card = await openSettings(page);
    await option(card, "Teal and navy (default)").focus();
    await page.keyboard.press("ArrowLeft");
    await expect(option(card, "Tokyo Night")).toBeFocused();
    await expect(option(card, "Tokyo Night")).toBeChecked();
    await page.keyboard.press("ArrowDown");
    await expect(option(card, "Teal and navy (default)")).toBeFocused();
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    await expect(option(card, "Mint and charcoal")).toBeFocused();
    await page.keyboard.press("ArrowUp");
    await expect(option(card, "Amber and indigo")).toBeChecked();
    await expect(card.getByRole("radio", { checked: true })).toHaveCount(1);
    // One Tab stop: Tab leaves the group for the reset button.
    await page.keyboard.press("Tab");
    await expect(
      card.getByRole("button", { name: "Reset to default" }),
    ).toBeFocused();
    expect(await savedText(page)).toBe('{"palette":"amber-indigo"}');
  });

  test("SC-005: the accessibility tree names the group and each option with its state", async ({
    page,
  }) => {
    const card = await openSettings(page, { text: '{"palette":"dracula"}' });
    await expect(card.getByRole("radiogroup")).toMatchAriaSnapshot(`
      - radiogroup "App icon color":
        - radio "Teal and navy (default)" [checked=false]
        - radio "Amber and indigo" [checked=false]
        - radio "Mint and charcoal" [checked=false]
        - radio "Electric blue" [checked=false]
        - radio "Grey" [checked=false]
        - radio "Gold and black" [checked=false]
        - radio "Catppuccin Mocha" [checked=false]
        - radio "Dracula" [checked]
        - radio "Dark (GitHub style)" [checked=false]
        - radio "Monokai" [checked=false]
        - radio "Nord" [checked=false]
        - radio "One Dark" [checked=false]
        - radio "Solarized Dark" [checked=false]
        - radio "Tokyo Night" [checked=false]
    `);
  });

  test("US1/S5: picking the current choice changes nothing and says nothing", async ({
    page,
  }) => {
    const card = await openSettings(page, { text: '{"palette":"dracula"}' });
    await expect.poll(() => iconCallCount(page)).toBe(1);
    const liveTexts = await recordLiveRegion(page);
    await option(card, "Dracula").click();
    await page.waitForTimeout(300);
    expect(await iconCallCount(page)).toBe(1);
    expect(await liveTexts()).toEqual([]);
    expect(await accentOf(page)).toBe(ACCENTS.dracula.dark);
  });

  test("US1/S3, SC-007: where the system keeps its icon, the pick still saves and changes the accent, with no error", async ({
    page,
  }) => {
    const card = await openSettings(page, null, { appIconRefused: true });
    await option(card, "Dracula").click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS.dracula.dark);
    expect(await savedText(page)).toBe('{"palette":"dracula"}');
    await expect(card.getByText(SAVE_FAILED_TEXT)).toHaveCount(0);
    await expect(page.getByRole("alert")).toHaveCount(0);
  });
});

test.describe("Saved icon color", () => {
  test("US2/S1, SC-003: with no saved choice the app starts in Teal and navy", async ({
    page,
  }) => {
    const card = await openSettings(page);
    await expect(option(card, "Teal and navy (default)")).toBeChecked();
    expect(await accentOf(page)).toBe(ACCENTS["teal-navy"].dark);
    await expect
      .poll(() => lastIconColors(page))
      .toEqual({
        frontWall: "#22aaa3",
        tile: "#0c1929",
      });
  });

  test("US2/S2, SC-002: a saved choice shows from the first frame and in the icon while the server is not reachable", async ({
    page,
  }) => {
    await seedStorage(page, { text: '{"palette":"tokyo-night"}' });
    // The accent at the moment the app first puts content into #app.
    await page.addInitScript(() => {
      new MutationObserver((_records, observer) => {
        if (document.getElementById("app")?.firstElementChild == null) return;
        (window as unknown as { firstAccent: string }).firstAccent =
          getComputedStyle(document.documentElement)
            .getPropertyValue("--pri")
            .trim();
        observer.disconnect();
      }).observe(document, { childList: true, subtree: true });
    });
    await installMockCore(page, { initialState: { status: "not_reachable" } });
    const started = Date.now();
    await page.goto("/");
    await expect
      .poll(() => iconCallCount(page), { timeout: LAUNCH_ICON_BUDGET_MS })
      .toBeGreaterThan(0);
    expect(Date.now() - started).toBeLessThan(LAUNCH_ICON_BUDGET_MS);
    expect(
      await page.evaluate(
        () => (window as unknown as { firstAccent: string }).firstAccent,
      ),
    ).toBe(ACCENTS["tokyo-night"].dark);
    expect((await lastIconColors(page)).frontWall).toBe("#7aa2f7");
    await expect(navigationRow(page, "Settings")).toHaveCount(0);
  });

  for (const [kind, saved] of [
    ["missing", null],
    ["empty", { text: "" }],
    ["unreadable", { throws: "read" }],
    ["of the wrong kind", { text: '{"palette":7}' }],
    ["an unknown id", { text: '{"palette":"light-tile"}' }],
  ] as const) {
    test(`US2/S3, SC-006: a saved value that is ${kind} gives Teal and navy with no error`, async ({
      page,
    }) => {
      const card = await openSettings(page, saved);
      await expect(option(card, "Teal and navy (default)")).toBeChecked();
      expect(await accentOf(page)).toBe(ACCENTS["teal-navy"].dark);
      await expect(card.getByText(SAVE_FAILED_TEXT)).toHaveCount(0);
    });
  }

  test("FR-005: a pick replaces a bad saved value", async ({ page }) => {
    const card = await openSettings(page, { text: "{nord" });
    await option(card, "Nord").click();
    expect(await savedText(page)).toBe('{"palette":"nord"}');
  });

  test("US2/S4: Reset to default returns to Teal and navy, says so, and keeps focus; again with Teal and navy", async ({
    page,
  }) => {
    const card = await openSettings(page, { text: '{"palette":"monokai"}' });
    const liveTexts = await recordLiveRegion(page);
    const reset = card.getByRole("button", { name: "Reset to default" });
    await reset.click();
    await expect(option(card, "Teal and navy (default)")).toBeChecked();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS["teal-navy"].dark);
    await expect(reset).toBeFocused();
    expect(await savedText(page)).toBe('{"palette":"teal-navy"}');
    await expect.poll(liveTexts).toEqual([RESET_TEXT]);

    // With the saved value gone, a second reset that saved would write it back.
    await page.evaluate(
      (key) => window.localStorage.removeItem(key),
      STORAGE_KEY,
    );
    await reset.click();
    await expect.poll(liveTexts).toEqual([RESET_TEXT, RESET_TEXT]);
    expect(await savedText(page)).toBeNull();
    await expect(reset).toBeFocused();
  });

  test("FR-006, FR-009: a reset whose save fails says the reset and the save error once", async ({
    page,
  }) => {
    await seedStorage(page, { text: '{"palette":"monokai"}' });
    const card = await openSettings(page, { throws: "write" });
    const liveTexts = await recordLiveRegion(page);
    const reset = card.getByRole("button", { name: "Reset to default" });
    await reset.click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS["teal-navy"].dark);
    await expect(card.getByText(SAVE_FAILED_TEXT)).toBeVisible();
    await expect.poll(liveTexts).toEqual([`${RESET_TEXT} ${SAVE_FAILED_TEXT}`]);
  });

  test("US2/S5: a failed save keeps the pick for the session, shows the text, and says it once", async ({
    page,
  }) => {
    const card = await openSettings(page, { throws: "write" });
    const liveTexts = await recordLiveRegion(page);
    await option(card, "Nord").click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS.nord.dark);
    await expect(card.getByText(SAVE_FAILED_TEXT)).toBeVisible();
    await option(card, "Dracula").click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS.dracula.dark);
    await expect(card.getByText(SAVE_FAILED_TEXT)).toBeVisible();
    await expect.poll(liveTexts).toEqual([SAVE_FAILED_TEXT]);
  });
});

test.describe("Accent", () => {
  test("US3/S1: the accent follows a theme change within 1 second", async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "dark" });
    const card = await openSettings(page);
    await option(card, "Electric blue").click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS["electric-blue"].dark);
    await page.emulateMedia({ colorScheme: "light" });
    await expect
      .poll(() => accentOf(page), { timeout: ICON_UPDATE_BUDGET_MS })
      .toBe(ACCENTS["electric-blue"].light);
  });

  test("US3/S3, FR-007: the attention amber stays with every palette in both themes", async ({
    page,
  }) => {
    await page.emulateMedia({ colorScheme: "dark" });
    const card = await openSettings(page);
    await option(card, "Gold and black").click();
    await expect.poll(() => accentOf(page)).toBe(ACCENTS["gold-black"].dark);
    expect(await attentionOf(page)).toBe("#f2b441");
    await page.emulateMedia({ colorScheme: "light" });
    await expect.poll(() => accentOf(page)).toBe(ACCENTS["gold-black"].light);
    expect(await attentionOf(page)).toBe("#8a5300");
  });

  test("the app icon in the navigation header and the About view shows the picked palette", async ({
    page,
  }) => {
    const card = await openSettings(page);
    await option(card, "Nord").click();
    // The navigation header shows the building alone (0083/FR-007).
    const navigationIcon = page.locator("nav svg").first();
    await expect(navigationIcon.locator("rect")).toHaveCount(0);
    const frontWall = navigationIcon.locator("path").first();
    await expect(frontWall).toHaveCSS("fill", NORD_BARE_FRONT_WALL.dark);
    await page.emulateMedia({ colorScheme: "light" });
    await expect(frontWall).toHaveCSS("fill", NORD_BARE_FRONT_WALL.light);
    await openView(page, "About");
    await expect(
      page
        .getByRole("heading", { name: "About" })
        .locator("..")
        .locator("svg rect")
        .first(),
    ).toHaveAttribute("fill", NORD_TILE);
  });

  test("FR-007: the selected desk, the selected organization row, and a pressed button show the accent", async ({
    page,
  }) => {
    await seedStorage(page, { text: '{"palette":"nord"}' });
    await openWindow(page, {
      agents: [agent("agent-ada", "Ada")],
      hierarchy: {
        ceo: { id: "agent-ada", role: "ceo" },
        teams: [],
        unassigned: [],
      },
    });
    const nordRgb = "rgb(143, 196, 211)";
    const desk = officeScene(page).locator("button[data-agent-id='agent-ada']");
    await desk.click();
    await expect(desk).toHaveAttribute("aria-current", "true");
    await expect
      .poll(() =>
        desk
          .locator("[data-plate-name]")
          .evaluate(
            (name) =>
              getComputedStyle(name.closest(".border") ?? name).backgroundColor,
          ),
      )
      .toBe(nordRgb);

    await openView(page, "Organization");
    const row = organizationTree(page).getByRole("treeitem", { name: /^Ada,/ });
    await expect(row).toHaveAttribute("aria-selected", "true");
    expect(
      await row.evaluate((element) => getComputedStyle(element).boxShadow),
    ).toContain(nordRgb);
    const pressed = page
      .getByRole("group", { name: "Status filter" })
      .getByRole("button", { pressed: true });
    expect(
      await pressed.evaluate((element) => getComputedStyle(element).boxShadow),
    ).toContain(nordRgb);
  });
});
