// SPDX-License-Identifier: AGPL-3.0-or-later

// What the Needs you view says about the system notifications (0111/FR-001,
// FR-004): that the desktop shows none, and that a clicked agent is gone.

import { expect, test, type Page } from "@playwright/test";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const REASON = "D-Bus handshake failed";
const GONE_TEXT = "The agent of the notification is gone or archived.";

const middle = (page: Page) => page.getByRole("main");
const notify = (page: Page) =>
  page.evaluate(() =>
    window.__mockCore.notify("Ada", "agent-ada", "waiting_for_input"),
  );

test.beforeEach(async ({ page }) => {
  await openWindow(
    page,
    { agents: [agent("agent-ada", "Ada")] },
    { osNotifications: true },
  );
});

test("Needs you says why the desktop shows no notification, until one shows again", async ({
  page,
}) => {
  await openView(page, /^Needs you/);
  await expect(middle(page)).not.toContainText("Your desktop does not show");

  await page.evaluate(
    (reason) => window.__mockCore.setNotificationFailure(reason),
    REASON,
  );
  await notify(page);
  await notify(page);
  await expect(
    middle(page).getByText(
      `Your desktop does not show the notifications of the office: ${REASON}`,
    ),
  ).toHaveCount(1);
  await expectNoViolations(page);

  await page.evaluate(() => window.__mockCore.setNotificationFailure(null));
  await notify(page);
  await expect(middle(page)).not.toContainText("Your desktop does not show");
});

test("a click on the notification of a deleted agent opens Needs you and says so there", async ({
  page,
}) => {
  await page.evaluate(() =>
    window.__mockCore.pushNotificationTap("agent-gone"),
  );

  await expect(
    middle(page).getByRole("heading", { name: "Needs you" }),
  ).toBeVisible();
  await expect(middle(page).getByText(GONE_TEXT)).toBeVisible();

  await openView(page, "Office");
  await openView(page, /^Needs you/);
  await expect(middle(page)).not.toContainText(GONE_TEXT);
});

test("a click that comes before the list of the agents opens the agent once it is there", async ({
  page,
}) => {
  await openWindow(
    page,
    { agents: [agent("agent-ada", "Ada")], agentListDelayMs: 2_000 },
    { osNotifications: true },
  );
  await page.waitForFunction(() => window.__mockCore !== undefined);
  await page.waitForTimeout(700);

  await page.evaluate(() => window.__mockCore.pushNotificationTap("agent-ada"));

  await expect(agentHeading(page)).toContainText("Ada");
  await expect(page.getByText(GONE_TEXT)).toHaveCount(0);
});
