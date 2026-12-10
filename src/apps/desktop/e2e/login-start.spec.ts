// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { installMockCore, type MockCoreOptions } from "./support/mock-core";

async function openConnected(
  page: Page,
  loginStart?: MockCoreOptions["loginStart"],
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    loginStart,
  });
  await page.goto("/");
}

async function expectNoAccessibilityViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  expect(report.violations).toEqual([]);
}

test("says that the server does not start at login yet, and registers it", async ({
  page,
}) => {
  await openConnected(page);

  await expect(
    page.getByRole("heading", { name: "Server at login" }),
  ).toBeVisible();
  await expect(page.getByText("does not start when you log in")).toBeVisible();
  await expectNoAccessibilityViolations(page);

  await page.getByRole("button", { name: "Start the server at login" }).click();

  await expect(
    page.getByText("The server starts when you log in."),
  ).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Start the server at login" }),
  ).toHaveCount(0);
  const calls = await page.evaluate(() => window.__mockCore.calls);
  expect(calls.map((call) => call.command)).toContain("register_login_start");
  await expectNoAccessibilityViolations(page);

  await page.getByRole("button", { name: "Close" }).click();
  await expect(
    page.getByRole("heading", { name: "Server at login" }),
  ).toHaveCount(0);
});

test("shows no banner for a server that is already registered", async ({
  page,
}) => {
  await openConnected(page, { registered: true });

  await expect
    .poll(async () =>
      (await page.evaluate(() => window.__mockCore.calls)).map(
        (call) => call.command,
      ),
    )
    .toContain("login_start_status");
  await expect(
    page.getByRole("heading", { name: "Server at login" }),
  ).toHaveCount(0);
});

test("says in text when the registration failed", async ({ page }) => {
  await openConnected(page, {
    failure: {
      code: "login_start_failed",
      message: "login item: refused",
    },
  });

  await page.getByRole("button", { name: "Start the server at login" }).focus();
  await page.keyboard.press("Enter");

  const alert = page.getByRole("alert");
  await expect(alert).toContainText("The server was not registered.");
  await expect(alert).toContainText("login item: refused");
  await expect(page.getByText("does not start when you log in")).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Start the server at login" }),
  ).toBeEnabled();
  await expectNoAccessibilityViolations(page);
});

test("says in text when the status could not be read", async ({ page }) => {
  await openConnected(page, {
    statusFailure: {
      code: "login_start_failed",
      message: "login item: no answer",
    },
  });

  const alert = page.getByRole("alert");
  await expect(alert).toContainText(
    "The login start status could not be read.",
  );
  await expect(alert).toContainText("login item: no answer");
  await expect(alert).not.toContainText("The server was not registered.");
  await expect(
    page.getByText("It is not known whether the server starts at login."),
  ).toBeVisible();
  await expectNoAccessibilityViolations(page);
});
