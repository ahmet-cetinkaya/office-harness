// SPDX-License-Identifier: AGPL-3.0-or-later

// Keyboard focus and speech around Needs you: focus never falls to the page
// when the control that holds it goes away.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type {
  NeedsYouItem,
  NeedsYouKind,
} from "../src/modules/needs-you/models/needs-you";
import {
  installMockCore,
  type ConfirmationSeed,
  type OfficeSeed,
} from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  SECOND_MS,
} from "./support/window-fixtures";

const ADA_ID = "agent-ada";
const BO_ID = "agent-bo";
const ITEM_ID = "confirmation-own-change";

function item(agentId: string, kind: NeedsYouKind): NeedsYouItem {
  const firstEventAt = Date.now() - SECOND_MS;
  return {
    agent_id: agentId,
    kind,
    detail: null,
    first_event_at: firstEventAt,
    latest_at: firstEventAt,
    origin_notification_id: null,
    report: null,
  };
}

/** Ada asks for a new command of her own, which waits until she stops. */
function ownChange(): ConfirmationSeed {
  return {
    kind: "confirmation",
    item_id: ITEM_ID,
    asker_id: ADA_ID,
    asker_name: "Ada",
    action: "own_change",
    state: "open",
    created_at: Date.now() - SECOND_MS,
    target_kind: "agent",
    target_id: ADA_ID,
    target_name: "Ada",
    new_command: "claude --fast",
  };
}

async function openWindow(page: Page, office: OfficeSeed): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [agent(ADA_ID, "Ada"), agent(BO_ID, "Bo")], ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
}

async function openNeedsYou(page: Page, office: OfficeSeed): Promise<void> {
  await openWindow(page, office);
  await openView(page, /^Needs you/);
}

function section(page: Page): Locator {
  return page
    .getByRole("region", { name: /^Needs you/ })
    .filter({ has: page.getByRole("heading", { level: 1 }) });
}

function heading(page: Page): Locator {
  return section(page).getByRole("heading", { name: /^Needs you/ });
}

function button(page: Page, name: string): Locator {
  return section(page).getByRole("button", { name });
}

test("focus moves to the heading when the item that holds it goes by itself", async ({
  page,
}) => {
  await openNeedsYou(page, {
    needsYou: [item(ADA_ID, "waiting_for_input"), item(BO_ID, "bell")],
  });
  await button(page, "Dismiss Ada").focus();

  await page.evaluate((id) => window.__mockCore.answers.submit(id), ADA_ID);

  await expect(button(page, "Dismiss Ada")).toHaveCount(0);
  await expect(heading(page)).toBeFocused();
});

test("focus moves to the heading when a request that holds it goes by itself", async ({
  page,
}) => {
  await openNeedsYou(page, { confirmations: [ownChange()] });
  await button(page, "Accept the request of Ada").focus();

  await page.evaluate(
    (id) => window.__mockCore.confirmations.remove(id),
    ITEM_ID,
  );

  await expect(button(page, "Accept the request of Ada")).toHaveCount(0);
  await expect(heading(page)).toBeFocused();
});

test("focus stays when another item goes", async ({ page }) => {
  await openNeedsYou(page, {
    needsYou: [item(ADA_ID, "waiting_for_input"), item(BO_ID, "bell")],
  });
  await button(page, "Dismiss Bo").focus();

  await page.evaluate((id) => window.__mockCore.answers.submit(id), ADA_ID);

  await expect(button(page, "Dismiss Ada")).toHaveCount(0);
  await expect(button(page, "Dismiss Bo")).toBeFocused();
});

test("focus moves to the heading when the event changes and the answer field goes", async ({
  page,
}) => {
  await openNeedsYou(page, { needsYou: [item(ADA_ID, "waiting_for_input")] });
  await button(page, "Answer Ada").click();
  await expect(section(page).getByRole("textbox")).toBeFocused();

  await page.evaluate(
    (id) => window.__mockCore.attention(id, "failed", "exit"),
    ADA_ID,
  );

  await expect(section(page).getByRole("textbox")).toHaveCount(0);
  await expect(heading(page)).toBeFocused();
});

test("Escape in the answer field puts focus back on Answer", async ({
  page,
}) => {
  await openNeedsYou(page, { needsYou: [item(ADA_ID, "waiting_for_input")] });
  await button(page, "Answer Ada").click();
  await expect(section(page).getByRole("textbox")).toBeFocused();

  await page.keyboard.press("Escape");

  await expect(button(page, "Answer Ada")).toBeFocused();
});

test("a refused Send with the button keeps focus on it", async ({ page }) => {
  await openNeedsYou(page, { needsYou: [item(ADA_ID, "waiting_for_input")] });
  await button(page, "Answer Ada").click();
  await section(page).getByRole("textbox").fill("   ");
  await button(page, "Send").focus();

  await page.keyboard.press("Enter");

  await expect(section(page).getByRole("alert")).toBeVisible();
  await expect(button(page, "Send")).toBeFocused();
});

test("Dismiss in the agent region moves focus to its heading", async ({
  page,
}) => {
  await openWindow(page, {});
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  await page.evaluate(
    (id) => window.__mockCore.attention(id, "failed", "exit"),
    ADA_ID,
  );
  const dismiss = agentRegion(page).getByRole("button", {
    name: "Dismiss the item of Ada",
  });
  await dismiss.focus();

  await page.keyboard.press("Enter");

  await expect(dismiss).toHaveCount(0);
  await expect(page.locator("#agent-heading")).toBeFocused();
});

test("an accepted own change shows in the open Settings tab", async ({
  page,
}) => {
  await openWindow(page, { confirmations: [ownChange()] });
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  await openView(page, /^Needs you/);

  await button(page, "Accept the request of Ada").click();

  await expect(
    agentRegion(page).getByRole("region", { name: "Pending change" }),
  ).toContainText("Pending change of command: claude --fast.");
});

test("Cancel change puts focus on a control that stays", async ({ page }) => {
  await openWindow(page, {
    pendingChanges: {
      [ADA_ID]: { pending_command: "claude --fast", pending_folder: null },
    },
  });
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  await agentRegion(page)
    .getByRole("button", { name: "Cancel change" })
    .focus();

  await page.keyboard.press("Enter");

  await expect(
    agentRegion(page).getByRole("button", { name: "Cancel change" }),
  ).toHaveCount(0);
  await expect(page.locator("#definition-heading")).toBeFocused();
});

test("the count that is spoken holds the requests of agents too", async ({
  page,
}) => {
  await openWindow(page, { needsYou: [item(BO_ID, "bell")] });

  await page.evaluate(
    (entry) => window.__mockCore.confirmations.add(entry),
    ownChange(),
  );

  await expect(
    page.locator("p.sr-only[aria-live='polite']:not([role='status'])"),
  ).toHaveText("Needs you: 2 agents");
});

test("the jump does not say that nothing waits while a request waits", async ({
  page,
}) => {
  await openWindow(page, { confirmations: [ownChange()] });

  await page.keyboard.press("Control+Shift+J");

  const live = page.locator(
    "p.sr-only[aria-live='polite']:not([role='status'])",
  );
  await expect(live).not.toBeEmpty();
  await expect(live).not.toHaveText("No agent needs you");
});
