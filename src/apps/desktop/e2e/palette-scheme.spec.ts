// SPDX-License-Identifier: AGPL-3.0-or-later

// The whole window color scheme follows the icon color choice: ground,
// surfaces, text, and borders, in both themes, on a pick and at launch.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { installMockCore } from "./support/mock-core";
import { navigationRow } from "./support/navigation";

const STORAGE_KEY = "office-harness.icon-color";
const SCHEME_UPDATE_BUDGET_MS = 1000;
const SERIOUS_IMPACTS = ["serious", "critical"];

/** The window tokens of a palette that a test reads, per theme. */
const SCHEMES = {
  "teal-navy": {
    dark: { bg: "#141414", card: "#181818", fg: "#e6e6e6", line: "#6b6b6b" },
    light: { bg: "#f3f3f2", card: "#ffffff", fg: "#1c1c1c", line: "#7a7a7a" },
  },
  nord: {
    dark: { bg: "#0d1518", card: "#0f191c", fg: "#e2e7e8", line: "#44727e" },
    light: { bg: "#eff4f6", card: "#ffffff", fg: "#181c1e", line: "#4e8190" },
  },
  dracula: {
    dark: { bg: "#181120", card: "#1c1426", fg: "#e8e5eb", line: "#7b5da8" },
    light: { bg: "#f5f2f8", card: "#ffffff", fg: "#1d1b22", line: "#896db1" },
  },
} as const;

type SchemeToken = keyof (typeof SCHEMES)["nord"]["dark"];

test.use({ colorScheme: "dark" });

async function openSettings(page: Page, savedId?: string): Promise<void> {
  if (savedId !== undefined) {
    await page.addInitScript(
      ({ key, value }) => window.localStorage.setItem(key, value),
      { key: STORAGE_KEY, value: JSON.stringify({ palette: savedId }) },
    );
  }
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {},
  });
  await page.goto("/");
  await navigationRow(page, "Settings").click();
  await expect(
    page.getByRole("region", { name: "App icon color" }),
  ).toBeVisible();
}

const tokensOf = (page: Page): Promise<Record<SchemeToken, string>> =>
  page.evaluate(() => {
    const style = getComputedStyle(document.documentElement);
    const read = (token: string) => style.getPropertyValue(`--${token}`).trim();
    return {
      bg: read("bg"),
      card: read("card"),
      fg: read("fg"),
      line: read("line"),
    };
  });

/** The painted window ground, as #rrggbb. */
const groundOf = (page: Page): Promise<string> =>
  page.evaluate(() => {
    const probe = document.createElement("div");
    probe.style.backgroundColor = "var(--bg)";
    document.body.append(probe);
    const painted = getComputedStyle(probe).backgroundColor;
    probe.remove();
    const channels = painted.match(/\d+/g)?.slice(0, 3) ?? [];
    return (
      "#" +
      channels
        .map((channel) => Number(channel).toString(16).padStart(2, "0"))
        .join("")
    );
  });

test.describe("Palette color scheme", () => {
  test("with no choice the window keeps the neutral scheme of Teal and navy", async ({
    page,
  }) => {
    await openSettings(page);
    expect(await tokensOf(page)).toEqual(SCHEMES["teal-navy"].dark);
    await page.emulateMedia({ colorScheme: "light" });
    await expect.poll(() => tokensOf(page)).toEqual(SCHEMES["teal-navy"].light);
  });

  test("a pick changes the ground, surfaces, text, and borders at once, in both themes", async ({
    page,
  }) => {
    await openSettings(page);
    await page.getByRole("radio", { name: "Nord" }).click();
    await expect
      .poll(() => tokensOf(page), { timeout: SCHEME_UPDATE_BUDGET_MS })
      .toEqual(SCHEMES.nord.dark);
    expect(await groundOf(page)).toBe(SCHEMES.nord.dark.bg);
    await page.emulateMedia({ colorScheme: "light" });
    await expect
      .poll(() => tokensOf(page), { timeout: SCHEME_UPDATE_BUDGET_MS })
      .toEqual(SCHEMES.nord.light);
    await page.getByRole("button", { name: "Reset to default" }).click();
    await expect
      .poll(() => tokensOf(page), { timeout: SCHEME_UPDATE_BUDGET_MS })
      .toEqual(SCHEMES["teal-navy"].light);
  });

  test("a saved choice shows its scheme from the first frame after a restart", async ({
    page,
  }) => {
    await openSettings(page, "dracula");
    expect(await tokensOf(page)).toEqual(SCHEMES.dracula.dark);
    await page.reload();
    expect(await tokensOf(page)).toEqual(SCHEMES.dracula.dark);
  });

  for (const scheme of ["dark", "light"] as const) {
    test(`Settings in the Monokai ${scheme} scheme has no serious contrast issue`, async ({
      page,
    }) => {
      await page.emulateMedia({ colorScheme: scheme });
      await openSettings(page, "monokai");
      const report = await new AxeBuilder({ page })
        .withRules(["color-contrast"])
        .analyze();
      expect(
        report.violations.filter((violation) =>
          SERIOUS_IMPACTS.includes(violation.impact ?? ""),
        ),
      ).toEqual([]);
    });
  }
});
