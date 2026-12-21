// SPDX-License-Identifier: AGPL-3.0-or-later

// 0088: the keep-awake switch of a CEO and its state, as the person sees them.

import { expect, test, type Page } from "@playwright/test";
import type { KeepAwakeState } from "../src/modules/agent/models/agent";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentTreeRow,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
} from "./support/window-fixtures";

const CEO_ID = "agent-ada";
const MEMBER_ID = "agent-bo";
const SWITCH_NAME = "Keep this CEO awake";
const OFF_TEXT = "Off";
const AWAKE_STATE: KeepAwakeState = {
  state: "awake",
  short_runs: 0,
  next_start_at: null,
  hold_reason: null,
};

const OFFICE: OfficeSeed = {
  agents: [
    agent(CEO_ID, "Ada", "working", {
      keep_awake: true,
      keep_awake_state: AWAKE_STATE,
    }),
    agent("agent-lead", "Lee", "working"),
    agent(MEMBER_ID, "Bo", "working"),
  ],
  hierarchy: {
    ceo: { id: CEO_ID, role: "ceo" },
    teams: [
      {
        id: "team-core",
        name: "Core",
        project_id: null,
        created_at: 1_700_000_000_000,
        lead: { id: "agent-lead", role: "lead" },
        members: [{ id: MEMBER_ID, role: "member" }],
      },
    ],
    unassigned: [],
  },
};

/** Every non-off state with the text that the person reads (FR-005). */
const STATE_TEXTS: readonly [KeepAwakeState, string][] = [
  [{ ...AWAKE_STATE, state: "starting" }, "starting"],
  [
    { ...AWAKE_STATE, state: "retry_wait", short_runs: 1 },
    "starting again soon (short run 1 of 3)",
  ],
  [{ ...AWAKE_STATE, state: "stopped_by_person" }, "stopped by you"],
  [{ ...AWAKE_STATE, state: "held" }, "waiting: on hold"],
  [{ ...AWAKE_STATE, state: "office_held" }, "waiting: office on hold"],
  [
    { ...AWAKE_STATE, state: "gave_up", short_runs: 3 },
    "stopped trying after 3 short runs",
  ],
  [
    { ...AWAKE_STATE, state: "may_still_run" },
    "waiting for you: a process of the last session may still run",
  ],
];

async function openOrganization(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: OFFICE,
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(agentTreeRow(page, "Ada")).toBeVisible();
}

async function openSettingsOf(page: Page, name: string): Promise<void> {
  await agentTreeRow(page, name).click();
  await openAgentTab(page, "Settings");
}

async function keepAwakeRequests(page: Page) {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" &&
        call.args.kind === "agent.keep_awake.set",
    )
    .map((call) => call.args.fields);
}

test.describe("keep-awake switch", () => {
  test("the Settings tab of the CEO shows the switch on", async ({ page }) => {
    await openOrganization(page);
    await openSettingsOf(page, "Ada");

    await expect(page.getByRole("switch", { name: SWITCH_NAME })).toBeChecked();
    await expect(
      page
        .getByRole("tabpanel", { name: "Settings" })
        .getByText("awake", { exact: true }),
    ).toBeVisible();
  });

  test("turning it off sends the request and shows the off text", async ({
    page,
  }) => {
    await openOrganization(page);
    await openSettingsOf(page, "Ada");

    await page.getByRole("switch", { name: SWITCH_NAME }).click();

    await expect(
      page.getByRole("switch", { name: SWITCH_NAME }),
    ).not.toBeChecked();
    await expect(page.getByText(OFF_TEXT, { exact: true })).toBeVisible();
    expect(await keepAwakeRequests(page)).toEqual([
      { agent_id: CEO_ID, on: false },
    ]);
  });

  test("the Settings tab of a member has no switch", async ({ page }) => {
    await openOrganization(page);
    await openSettingsOf(page, "Bo");

    await expect(
      page.getByRole("tab", { name: "Settings", selected: true }),
    ).toBeVisible();
    await expect(page.getByRole("switch", { name: SWITCH_NAME })).toHaveCount(
      0,
    );
  });

  test("the keyboard alone toggles it", async ({ page }) => {
    await openOrganization(page);
    await openSettingsOf(page, "Ada");
    const keepAwake = page.getByRole("switch", { name: SWITCH_NAME });

    await keepAwake.focus();
    await page.keyboard.press("Space");
    await expect(keepAwake).not.toBeChecked();
    await page.keyboard.press("Space");
    await expect(keepAwake).toBeChecked();

    expect(await keepAwakeRequests(page)).toEqual([
      { agent_id: CEO_ID, on: false },
      { agent_id: CEO_ID, on: true },
    ]);
  });

  test("each of the 7 state texts shows in the Details tab and the row within 2 s of a pushed event (SC-011)", async ({
    page,
  }) => {
    await openOrganization(page);
    await agentTreeRow(page, "Ada").click();
    await openAgentTab(page, "Details");
    const details = page.getByRole("region", { name: "Details" });

    for (const [keepAwakeState, text] of STATE_TEXTS) {
      await page.evaluate(
        ([id, pushed]) => window.__mockCore.pushKeepAwakeState(id, pushed),
        [CEO_ID, keepAwakeState] as const,
      );

      await expect(details.getByText(text, { exact: true })).toBeVisible({
        timeout: ITEM_UPDATE_BUDGET_MS,
      });
      await expect(agentTreeRow(page, "Ada")).toContainText(text, {
        timeout: ITEM_UPDATE_BUDGET_MS,
      });
    }
  });

  test("the Settings tab and the Organization view have no serious violation", async ({
    page,
  }) => {
    await openOrganization(page);
    await expectNoViolations(page);

    await openSettingsOf(page, "Ada");
    await expect(page.getByRole("switch", { name: SWITCH_NAME })).toBeVisible();
    await expectNoViolations(page);
  });
});
