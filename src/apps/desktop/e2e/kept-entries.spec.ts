// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Page } from "@playwright/test";
import {
  installMockCore,
  type OfficeSeed,
  type WaitingReason,
} from "./support/mock-core";
import { openAgentTab, openView, shownView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  terminalInput,
} from "./support/window-fixtures";

// The texts of contracts section 6, spelled out on purpose: a test that reads
// the words from the code under test cannot catch a wrong word.
const LOST_TITLE = "Waiting entries lost at the start";
const LOST_DETAIL =
  "2 waiting entries could not be read at the server start. Lost schedule runs: nightly.";
const KEPT_LABEL = "Kept across restart";
const LOST_LABEL = "Lost at start";
const INTERRUPTED_HEAD = "the agent does not run: interrupted";
const BUDGET_MS = 2_000;
const NOTIFY_COMMAND = "plugin:notification|notify";

const MEMBER = agent("agent-member", "Member");

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [MEMBER], ...office },
    osNotifications: true,
  });
  await page.goto("/");
}

test("the lost notification shows its title and detail and opens no terminal", async ({
  page,
}) => {
  await openOffice(page);
  await page.evaluate((detail) => {
    window.__mockCore.pushEvent({
      type: "notification.created",
      notification: {
        id: "n-lost",
        agent_id: null,
        agent_name: "",
        event: "waiting_entries_lost",
        detail,
        created_at: Date.now(),
        read_at: null,
      },
    });
  }, LOST_DETAIL);

  await expect
    .poll(async () => {
      const calls = await page.evaluate(() => window.__mockCore.calls);
      return calls
        .filter((call) => call.command === NOTIFY_COMMAND)
        .map((call) => ({ title: call.args.title, body: call.args.body }));
    })
    .toEqual([{ title: LOST_TITLE, body: LOST_DETAIL }]);

  await openView(page, /^Notifications/);
  const item = shownView(page, "Notifications").getByRole("button", {
    name: `${LOST_TITLE}, ${LOST_DETAIL}`,
  });
  await expect(item).toBeVisible();
  await item.click();

  await expect(shownView(page, "Notifications")).toBeVisible();
  await expect(terminalInput(page, "Member")).toHaveCount(0);
});

test("the action record shows the kept and lost entries as text", async ({
  page,
}) => {
  await openOffice(page, {
    actions: [
      {
        id: 1,
        actor: "office",
        agent_id: MEMBER.id,
        action: "entries_kept",
        result: "ok",
        at: Date.now(),
        detail: "3 waiting entries kept",
      },
      {
        id: 2,
        actor: "office",
        agent_id: MEMBER.id,
        action: "entries_lost",
        result: "ok",
        at: Date.now(),
        detail: "1 waiting entry lost",
      },
    ],
  });
  await openView(page, "Organization");
  await agentTreeRow(page, "Member").click();
  await openAgentTab(page, "Details");

  const record = agentRegion(page).getByRole("region", {
    name: "Action record",
  });
  await expect(record).toContainText(KEPT_LABEL);
  await expect(record).toContainText(LOST_LABEL);
});

test("the waiting list of an interrupted target shows why its head waits", async ({
  page,
}) => {
  await openOffice(page);
  await page.evaluate((id) => {
    for (const text of ["one", "two"]) {
      window.__mockCore.waiting.add(id, {
        text,
        sender: { kind: "office", id: "office", name: "office" },
      });
    }
  }, MEMBER.id);
  const reason: WaitingReason = { code: "not_running", status: "interrupted" };
  await page.evaluate(
    ([id, next]) =>
      window.__mockCore.waiting.setHeadReason(
        id as string,
        next as WaitingReason,
      ),
    [MEMBER.id, reason],
  );
  await openView(page, "Organization");
  await agentTreeRow(page, "Member").click();
  await openAgentTab(page, "Details");

  const list = agentRegion(page).getByRole("region", {
    name: "Waiting entries",
    exact: true,
  });
  await expect(list.getByRole("group", { name: /^Place 1,/ })).toContainText(
    INTERRUPTED_HEAD,
    { timeout: BUDGET_MS },
  );
  await expect(list.getByRole("group", { name: /^Place 2,/ })).toContainText(
    "waits behind 1 entry",
  );
});
