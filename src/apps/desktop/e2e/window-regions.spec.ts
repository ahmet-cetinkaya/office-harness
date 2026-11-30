// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { installMockCore } from "./support/mock-core";

const SERIOUS_IMPACTS = ["serious", "critical"];

test.beforeEach(async ({ page }) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [], projects: [] },
  });
  await page.goto("/");
});

test("the window has the navigation, main, agent, and status landmarks", async ({
  page,
}) => {
  await expect(
    page.getByRole("navigation", { name: "Navigation" }),
  ).toBeVisible();
  await expect(page.getByRole("main")).toHaveCount(1);
  await expect(
    page.getByRole("complementary", { name: "Agent" }),
  ).toBeVisible();
  await expect(page.getByRole("contentinfo")).toBeVisible();
});

test("a navigation row shows its view and adds its tab, and a tab closes", async ({
  page,
}) => {
  const tabs = page.getByRole("list", { name: "Open views" });
  await expect(tabs.getByRole("listitem")).toHaveText([/^Office/, /^Agents/]);

  await page
    .getByRole("navigation")
    .getByRole("link", { name: "Templates" })
    .click();
  await expect(tabs.getByRole("listitem")).toHaveText([
    /^Office/,
    /^Agents/,
    /^Templates/,
  ]);
  await expect(
    tabs.getByRole("button", { name: "Templates", exact: true }),
  ).toHaveAttribute("aria-current", "page");

  await page.getByRole("button", { name: "Close Templates" }).click();
  await expect(
    tabs.getByRole("button", { name: "Office", exact: true }),
  ).toHaveAttribute("aria-current", "page");
  await expect(page.getByRole("button", { name: /^Close Office/ })).toHaveCount(
    0,
  );
});

test("the navigation counts and the status bar show as text", async ({
  page,
}) => {
  const navigation = page.getByRole("navigation", { name: "Navigation" });
  await expect(
    navigation.getByRole("link", { name: "Agents 0" }),
  ).toBeVisible();
  const status = page.getByRole("contentinfo");
  await expect(status).toContainText("0 agents");
  await expect(status).toContainText("Needs you: 0");
  await expect(status).toContainText("Office hold: off");
});

test("the window is axe clean", async ({ page }) => {
  const results = await new AxeBuilder({ page }).analyze();
  expect(
    results.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
});
