// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import { installMockCore, type MockCoreOptions } from "./support/mock-core";
import { openView } from "./support/navigation";

async function openWith(page: Page, options: MockCoreOptions): Promise<void> {
  await installMockCore(page, options);
  await page.goto("/");
}

async function expectNoAccessibilityViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  expect(report.violations).toEqual([]);
}

test("the connecting state tells the user that the app is connecting", async ({
  page,
}) => {
  await openWith(page, { initialState: { status: "loading" } });

  await expect(page.getByRole("heading", { name: "Connecting" })).toBeVisible();
  await expect(page.getByRole("status")).toContainText(
    "Connecting to the office server",
  );
  await expectNoAccessibilityViolations(page);
});

test("a busy server is shown as busy and the app retries on its own", async ({
  page,
}) => {
  await openWith(page, { initialState: { status: "busy" } });

  await expect(
    page.getByRole("heading", { name: "The office server is busy" }),
  ).toBeVisible();
  await expect(page.getByRole("status")).toContainText(
    "tries again on its own",
  );
  await expectNoAccessibilityViolations(page);
});

test("the connected state shows the office shell", async ({ page }) => {
  await openWith(page, { initialState: { status: "connected" } });
  await openView(page, "Organization");

  await expect(
    page.getByRole("heading", { name: "Organization", level: 1 }),
  ).toBeVisible();
  await expectNoAccessibilityViolations(page);
});

test.describe("not reachable", () => {
  const notReachable = { status: "not_reachable" } as const;

  test("offers to start the server and reaches the office when it starts", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: notReachable,
      startServer: { outcome: "ok", stateAfterStart: { status: "connected" } },
    });
    await expect(
      page.getByRole("heading", { name: "The office server is not running" }),
    ).toBeVisible();
    await expectNoAccessibilityViolations(page);

    await page.getByRole("button", { name: "Start server" }).focus();
    await page.keyboard.press("Enter");
    await openView(page, "Organization");

    await expect(
      page.getByRole("heading", { name: "Organization", level: 1 }),
    ).toBeVisible();
  });

  test("says in text when the server did not start", async ({ page }) => {
    await openWith(page, {
      initialState: notReachable,
      startServer: {
        outcome: "fail",
        code: "start_failed",
        message: "the server program could not be started",
      },
    });

    await page.getByRole("button", { name: "Start server" }).click();

    const alert = page.getByRole("alert");
    await expect(alert).toContainText("The server did not start.");
    await expect(alert).toContainText("could not be started");
    await expect(
      page.getByRole("button", { name: "Start server" }),
    ).toBeEnabled();
    await expectNoAccessibilityViolations(page);
  });
});

test.describe("not authorized", () => {
  test("lists the steps to give the app a valid token", async ({ page }) => {
    await openWith(page, { initialState: { status: "not_authorized" } });

    await expect(
      page.getByRole("heading", { name: "The server did not accept this app" }),
    ).toBeVisible();
    await expect(page.getByRole("listitem")).toHaveCount(3);
    await expect(
      page.locator("code", { hasText: "office-harness/private/token" }),
    ).toBeVisible();
    await expectNoAccessibilityViolations(page);
  });

  test("checks again on request", async ({ page }) => {
    await openWith(page, { initialState: { status: "not_authorized" } });

    await page.getByRole("button", { name: "Check again" }).click();

    const calls = await page.evaluate(() => window.__mockCore.calls);
    expect(calls.map((call) => call.command)).toContain("retry_connection");
  });
});

/** What the core answers when the upgrade of an office was taken back. */
const officeNotUpgraded = {
  outcome: "fail",
  code: "start_failed",
  message:
    "The upgrade of your office failed. Nothing was changed. The version that you used before can still open your office.",
} as const;

async function expectOfficeNotUpgraded(page: Page): Promise<void> {
  const alert = page.getByRole("alert");
  await expect(alert).toContainText("The server did not start.");
  await expect(alert).toContainText(officeNotUpgraded.message);
  await expect(
    page.locator("code", { hasText: "office-harness/private/server.log" }),
  ).toBeVisible();
}

test.describe("version mismatch", () => {
  const mismatch = {
    status: "version_mismatch",
    server_version: "0.0.9",
    app_version: "0.1.0",
    can_restart: true,
  } as const;

  test("names both versions", async ({ page }) => {
    await openWith(page, { initialState: mismatch });

    await expect(
      page.getByRole("heading", { name: "The server has another version" }),
    ).toBeVisible();
    await expect(page.getByText("version 0.0.9")).toBeVisible();
    await expectNoAccessibilityViolations(page);
  });

  test("names another build of the same version", async ({ page }) => {
    await openWith(page, {
      initialState: { ...mismatch, server_version: "0.1.0" },
    });

    await expect(
      page.getByRole("heading", { name: "The server is another build" }),
    ).toBeVisible();
    await expect(
      page.getByText("are both version 0.1.0, but the server was built"),
    ).toBeVisible();
    await expect(
      page.getByRole("button", { name: "Restart server" }),
    ).toBeVisible();
    await expectNoAccessibilityViolations(page);
  });

  test("asks for confirmation, and Escape cancels it", async ({ page }) => {
    await openWith(page, { initialState: mismatch });

    await page.getByRole("button", { name: "Restart server" }).click();
    await expect(page.getByRole("button", { name: "Cancel" })).toBeFocused();
    await expectNoAccessibilityViolations(page);
    await page.keyboard.press("Escape");

    await expect(
      page.getByRole("button", { name: "Restart server" }),
    ).toBeVisible();
    const calls = await page.evaluate(() => window.__mockCore.calls);
    expect(calls.map((call) => call.command)).not.toContain("send_request");
  });

  test("restarts only after the user confirms", async ({ page }) => {
    await openWith(page, { initialState: mismatch });

    await page.getByRole("button", { name: "Restart server" }).click();
    await page.getByRole("button", { name: "Restart and stop agents" }).click();

    const calls = await page.evaluate(() => window.__mockCore.calls);
    expect(
      calls.find((call) => call.command === "send_request")?.args,
    ).toMatchObject({ kind: "server.restart" });
  });

  test("starts the server again once the old one has stopped", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: mismatch,
      startServer: {
        outcome: "ok",
        stateAfterStart: { status: "connected" },
      },
    });

    await page.getByRole("button", { name: "Restart server" }).click();
    await page.getByRole("button", { name: "Restart and stop agents" }).click();
    await expect(page.getByRole("status")).toContainText(
      "Restarting the server.",
    );
    const beforeStop = await page.evaluate(() => window.__mockCore.calls);
    expect(beforeStop.map((call) => call.command)).not.toContain(
      "start_server",
    );

    await page.evaluate(() =>
      window.__mockCore.push({ status: "not_reachable" }),
    );

    await expect
      .poll(async () =>
        (await page.evaluate(() => window.__mockCore.calls)).map(
          (call) => call.command,
        ),
      )
      .toContain("start_server");
  });

  test("0122/SC-002: a restart that could not upgrade the office says what the person can do", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: mismatch,
      startServer: officeNotUpgraded,
    });

    await page.getByRole("button", { name: "Restart server" }).click();
    await page.getByRole("button", { name: "Restart and stop agents" }).click();
    await page.evaluate(() =>
      window.__mockCore.push({ status: "not_reachable" }),
    );

    await expectOfficeNotUpgraded(page);
  });

  test("offers no restart for a protocol the app does not know", async ({
    page,
  }) => {
    await openWith(page, { initialState: { ...mismatch, can_restart: false } });

    await expect(
      page.getByRole("button", { name: "Restart server" }),
    ).toHaveCount(0);
    await expect(page.getByText("does not know")).toBeVisible();
    await expectNoAccessibilityViolations(page);
  });
});

test("a state change from the core replaces the view without a reload", async ({
  page,
}) => {
  await openWith(page, { initialState: { status: "loading" } });

  await page.evaluate(() =>
    window.__mockCore.push({ status: "not_authorized" }),
  );

  await expect(
    page.getByRole("heading", { name: "The server did not accept this app" }),
  ).toBeVisible();
});

test("a page without the desktop core says so", async ({ page }) => {
  await page.goto("/");

  await expect(page.getByRole("alert")).toContainText(
    "No connection to the desktop core.",
  );
  await expectNoAccessibilityViolations(page);
});

test.describe("0085 friendlier server screens", () => {
  // Long enough for the Start button to show as disabled while it starts.
  const START_DELAY_MS = 500;
  const SERVER_STATES = [
    { status: "loading" },
    { status: "busy" },
    { status: "not_reachable" },
    { status: "not_authorized" },
    {
      status: "version_mismatch",
      server_version: "0.0.9",
      app_version: "0.1.0",
      can_restart: true,
    },
  ] as const;

  for (const state of SERVER_STATES) {
    test(`0085/SC-001: the '${state.status}' card sits in the middle and fits a narrow window`, async ({
      page,
    }) => {
      await page.setViewportSize({ width: 1280, height: 800 });
      await openWith(page, { initialState: state });

      const card = page.locator("main section");
      await expect(card).toBeVisible();
      const box = await card.boundingBox();
      expect(box).not.toBeNull();
      expect(Math.abs(box!.x + box!.width / 2 - 640)).toBeLessThanOrEqual(2);
      expect(Math.abs(box!.y + box!.height / 2 - 400)).toBeLessThanOrEqual(2);

      await page.setViewportSize({ width: 320, height: 800 });
      const hasSidewaysScroll = await page.evaluate(
        () =>
          document.documentElement.scrollWidth >
          document.documentElement.clientWidth,
      );
      expect(hasSidewaysScroll).toBe(false);
    });
  }

  test("0085/SC-002: the main action of a screen has the focus", async ({
    page,
  }) => {
    await openWith(page, { initialState: { status: "not_reachable" } });
    await expect(
      page.getByRole("button", { name: "Start server" }),
    ).toBeFocused();

    await page.evaluate(() =>
      window.__mockCore.push({ status: "not_authorized" }),
    );
    await expect(
      page.getByRole("button", { name: "Check again" }),
    ).toBeFocused();
  });

  test("0085/SC-002: a failed start gives the focus back to the Start button", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: { status: "not_reachable" },
      startServer: {
        outcome: "fail",
        code: "start_failed",
        message: "the server program could not be started",
      },
      startDelayMs: START_DELAY_MS,
    });

    await page.getByRole("button", { name: "Start server" }).click();
    await expect(
      page.getByRole("button", { name: "Starting the server" }),
    ).toBeDisabled();

    await expect(page.getByText("The server did not start.")).toBeVisible();
    await expect(
      page.getByRole("button", { name: "Start server" }),
    ).toBeFocused();
  });

  test("0122/SC-002: a start that could not upgrade the office says what the person can do", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: { status: "not_reachable" },
      startServer: officeNotUpgraded,
    });

    await page.getByRole("button", { name: "Start server" }).click();

    await expectOfficeNotUpgraded(page);
    await expectNoAccessibilityViolations(page);
  });

  test("0085/SC-003: a failed start shows where the server log is, ready to copy", async ({
    page,
  }) => {
    await openWith(page, {
      initialState: { status: "not_reachable" },
      startServer: {
        outcome: "fail",
        code: "start_failed",
        message: "the server program could not be started",
      },
    });

    await page.getByRole("button", { name: "Start server" }).click();
    const place = page.locator("code", {
      hasText: "office-harness/private/server.log",
    });
    await expect(place).toBeVisible();
    await page.getByRole("button", { name: "Copy" }).click();

    await expect(page.getByText("Copied")).toBeVisible();
    expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
      await place.textContent(),
    );
    await expectNoAccessibilityViolations(page);
  });
});
