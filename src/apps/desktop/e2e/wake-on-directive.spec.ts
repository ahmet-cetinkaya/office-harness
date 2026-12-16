// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  agentTreeRowWithStatus,
  expectNoViolations,
} from "./support/window-fixtures";

// The texts of contracts section 7 and the spec's "User experience" table,
// spelled out on purpose: a test that reads the words from the code under
// test cannot catch a wrong word.
const WAITING_HEADING = "Waiting entries";
const BEING_WOKEN_WAKING = "the agent is being woken: waking";
const BEING_WOKEN_CHECKING = "the agent is being woken: checking";
const NOT_CONTINUED_REASON = "no entry waits for the wake";
const NOT_CONTINUED_TEXT = `Not continued: ${NOT_CONTINUED_REASON}`;
const NO_LONGER_ASLEEP_TEXT = "This agent is no longer asleep";
const ASLEEP_TEXT = "Asleep. Press Enter or Wake to continue the last session.";
const JOINED_RECORD = "joined the wake of a directive";
const DIRECTIVE_TEXT = "Review the plan.";
const RESULT_KIND_CONTINUED = "continued";
const RESULT_KIND_NOT_CONTINUED = "not_continued";
const RESULT_KIND_NO_LONGER_ASLEEP = "no_longer_asleep";

const LEAD = agent("agent-lead", "Lead");
const MEMBER = agent("agent-member", "Member", "asleep");
const FROM_LEAD = { kind: "agent", id: LEAD.id, name: "Lead" };

async function openMemberDetails(
  page: Page,
  office: OfficeSeed = {},
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [LEAD, MEMBER], ...office },
  });
  await page.goto("/");
  await page.evaluate(
    ([id, text, sender]) =>
      window.__mockCore.waiting.add(id as string, {
        text: text as string,
        sender: sender as typeof FROM_LEAD,
      }),
    [MEMBER.id, DIRECTIVE_TEXT, FROM_LEAD] as const,
  );
  await openView(page, "Organization");
  await agentTreeRow(page, MEMBER.name).click();
  await openAgentTab(page, "Details");
}

function wakeResult(page: Page): Locator {
  return agentRegion(page).getByRole("status", { name: "Wake result" });
}

function headEntry(page: Page): Locator {
  return agentRegion(page)
    .getByRole("region", { name: WAITING_HEADING, exact: true })
    .getByRole("group", { name: /^Place 1,/ });
}

function beginWake(page: Page, isAnnounced = true): Promise<void> {
  return page.evaluate(
    ([id, announced]) =>
      window.__mockCore.directiveWake.begin(id as string, announced as boolean),
    [MEMBER.id, isAnnounced] as const,
  );
}

function checkWake(page: Page): Promise<void> {
  return page.evaluate(
    (id) => window.__mockCore.directiveWake.check(id),
    MEMBER.id,
  );
}

function endWake(page: Page, result: string, reason?: string): Promise<void> {
  return page.evaluate(
    ([id, kind, why]) =>
      window.__mockCore.directiveWake.end(
        id as string,
        kind as string,
        why as string | undefined,
      ),
    [MEMBER.id, result, reason] as const,
  );
}

function wakeRequests(page: Page): Promise<unknown[]> {
  return page.evaluate(
    (id) =>
      window.__mockCore.calls
        .filter(
          (call) =>
            call.command === "send_request" &&
            call.args.kind === "wake.start" &&
            (call.args.fields as { agent_id: string }).agent_id === id,
        )
        .map((call) => call.args.fields),
    MEMBER.id,
  );
}

test.describe("a wake on directive in the details", () => {
  test("shows waking, checking, and continued as text, and the waiting list head says why it waits", async ({
    page,
  }) => {
    await openMemberDetails(page);
    await expect(wakeResult(page)).toHaveText("");

    await beginWake(page);
    await expect(wakeResult(page)).toHaveText("Waking");
    await expect(headEntry(page)).toHaveAccessibleName(
      new RegExp(`, ${BEING_WOKEN_WAKING}$`),
    );
    await expect(headEntry(page)).toContainText(BEING_WOKEN_WAKING);
    await expectNoViolations(page);

    await checkWake(page);
    await expect(wakeResult(page)).toHaveText("Checking");
    await expect(headEntry(page)).toHaveAccessibleName(
      new RegExp(`, ${BEING_WOKEN_CHECKING}$`),
    );
    await expect(headEntry(page)).toContainText(BEING_WOKEN_CHECKING);
    await expect(
      agentTreeRowWithStatus(page, "Member", "working"),
    ).toBeVisible();

    await endWake(page, RESULT_KIND_CONTINUED);
    await expect(wakeResult(page)).toHaveText("Continued");
    await expectNoViolations(page);
  });

  test("a wake cancelled before the start shows not continued with the reason, and the agent stays asleep", async ({
    page,
  }) => {
    await openMemberDetails(page);
    await beginWake(page);

    await endWake(page, RESULT_KIND_NOT_CONTINUED, NOT_CONTINUED_REASON);

    await expect(wakeResult(page)).toHaveText(NOT_CONTINUED_TEXT);
    await expect(
      agentTreeRowWithStatus(page, "Member", "asleep"),
    ).toBeVisible();
    expect(await wakeRequests(page)).toEqual([]);
    await expectNoViolations(page);
  });

  test("a wake that finds the agent no longer asleep says so", async ({
    page,
  }) => {
    await openMemberDetails(page);
    await beginWake(page);

    await endWake(page, RESULT_KIND_NO_LONGER_ASLEEP);

    await expect(wakeResult(page)).toHaveText(NO_LONGER_ASLEEP_TEXT);
  });
});

test.describe("a wake on directive in the terminal view", () => {
  test("shows waking, checking, and continued as text", async ({ page }) => {
    await openMemberDetails(page);
    await openAgentTab(page, "Terminal");

    await beginWake(page);
    await expect(wakeResult(page)).toHaveText("Waking");
    await checkWake(page);
    await expect(wakeResult(page)).toHaveText("Checking");
    await endWake(page, RESULT_KIND_CONTINUED);
    await expect(wakeResult(page)).toHaveText("Continued");
  });

  test("a wake cancelled before the start shows not continued, and Wake stays available", async ({
    page,
  }) => {
    await openMemberDetails(page);
    await openAgentTab(page, "Terminal");
    const terminal = agentRegion(page).getByRole("region", {
      name: "Terminal",
    });
    await beginWake(page);

    await endWake(page, RESULT_KIND_NOT_CONTINUED, NOT_CONTINUED_REASON);

    await expect(wakeResult(page)).toHaveText(NOT_CONTINUED_TEXT);
    await expect(terminal.getByText(ASLEEP_TEXT)).toBeVisible();
    await expect(terminal.getByRole("button", { name: "Wake" })).toBeEnabled();
    await expectNoViolations(page);
  });
});

test.describe("the person's Wake during a wake on directive", () => {
  test("joins that wake, shows its result, and starts nothing new", async ({
    page,
  }) => {
    await openMemberDetails(page);
    await openAgentTab(page, "Terminal");
    await beginWake(page);
    await expect(wakeResult(page)).toHaveText("Waking");
    const wake = agentRegion(page).getByRole("button", { name: "Wake" });
    await expect(wake).toBeEnabled();

    await wake.click();

    await expect(wakeResult(page)).toHaveText("Waking");
    await expect(wake).toBeDisabled();
    expect(await wakeRequests(page)).toEqual([{ agent_id: MEMBER.id }]);
    await expect(
      agentTreeRowWithStatus(page, "Member", "asleep"),
    ).toBeVisible();
    await openAgentTab(page, "Details");
    await expect(
      agentRegion(page).getByRole("region", { name: "Action record" }),
    ).toContainText(JOINED_RECORD);

    await checkWake(page);
    await expect(wakeResult(page)).toHaveText("Checking");
    await endWake(page, RESULT_KIND_CONTINUED);
    await expect(wakeResult(page)).toHaveText("Continued");
  });
});
