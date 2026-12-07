// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { NeedsYouItem } from "../src/modules/needs-you/models/needs-you";
import { installMockCore, type OfficeSeed } from "./support/mock-core";

const SERIOUS_IMPACTS = ["serious", "critical"];
// Terminal frames carry the agent id as a UUID.
const FRAME_AGENT_ID = "11111111-2222-4333-8444-555555555555";
const CUT_SIGN = "…";
// Header, Needs you banner, and tab list together leave the terminal at least
// this share of the agent region's height at the 900 px test viewport.
const MIN_TERMINAL_SHARE = 0.7;

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

function waitingItem(agentId: string): NeedsYouItem {
  return {
    agent_id: agentId,
    kind: "failed",
    detail: "the command ended with exit code 2",
    first_event_at: Date.now() - 40_000,
    latest_at: Date.now() - 40_000,
    origin_notification_id: null,
    report: null,
  };
}

async function openOffice(page: Page, office: OfficeSeed): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office,
  });
  await page.goto("/");
}

const region = (page: Page) =>
  page.getByRole("complementary", { name: "Agent" });

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).analyze();
  expect(
    results.violations.filter((found) =>
      SERIOUS_IMPACTS.includes(found.impact ?? ""),
    ),
  ).toEqual([]);
}

test("with no agent selected the region asks for a selection", async ({
  page,
}) => {
  await openOffice(page, { agents: [agent()] });

  await expect(
    region(page).getByRole("heading", { name: "No agent selected" }),
  ).toBeVisible();
  await expect(
    region(page).getByRole("button", { name: "Next that needs you" }),
  ).toHaveCount(0);
  await expectNoSeriousViolations(page);
});

test("a selected agent shows its header, tabs, and terminal", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent()],
    projects: [{ id: "p1", name: "Site", folder: "/work/site" }],
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();

  await expect(
    region(page).getByRole("heading", { name: "Ada", level: 2 }),
  ).toBeVisible();
  await expect(
    region(page).getByRole("status").filter({ hasText: "working" }),
  ).toBeVisible();
  await expect(
    region(page).getByRole("button", { name: "Stop agent" }),
  ).toBeVisible();
  await expect(
    region(page).getByRole("button", { name: "Hold agent" }),
  ).toBeVisible();
  await expect(
    region(page).getByRole("list", { name: "Agent summary" }),
  ).toHaveCount(0);
  await expect(region(page).getByRole("tab")).toHaveText([
    "Terminal",
    "Details",
    "Settings",
    "Files",
  ]);
  await expect(
    region(page).getByRole("tab", { name: "Terminal" }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(
    region(page).getByRole("group", { name: "Live terminal of Ada" }),
  ).toBeVisible();
  await expectNoSeriousViolations(page);
});

test("the Details tab shows the agent summary line", async ({ page }) => {
  await openOffice(page, {
    agents: [agent()],
    projects: [{ id: "p1", name: "Site", folder: "/work/site" }],
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();
  await region(page).getByRole("tab", { name: "Details" }).click();

  const line = region(page).getByRole("list", { name: "Agent summary" });
  await expect(line).toContainText("Program claude");
  await expect(line).toContainText("Working folder /work/ada");
});

test("the header is one row and the terminal tab takes most of the region", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent()],
    needsYou: [waitingItem("agent-ada")],
    readAgentDelayMs: 4_000,
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();
  await expect(
    region(page).getByRole("region", { name: "Needs you" }),
  ).toBeVisible();

  const heading = await region(page)
    .getByRole("heading", { name: "Ada", level: 2 })
    .boundingBox();
  const hold = await region(page)
    .getByRole("button", { name: "Hold agent" })
    .boundingBox();
  const regionBox = await region(page).boundingBox();
  const panelBox = await region(page).getByRole("tabpanel").boundingBox();
  if (!heading || !hold || !regionBox || !panelBox) {
    throw new Error("The agent region did not lay out.");
  }
  const centre = (box: { y: number; height: number }) => box.y + box.height / 2;
  expect(Math.abs(centre(hold) - centre(heading))).toBeLessThan(heading.height);
  expect(panelBox.height / regionBox.height).toBeGreaterThan(
    MIN_TERMINAL_SHARE,
  );
});

test("the tab list moves with the arrow keys and shows each body", async ({
  page,
}) => {
  await openOffice(page, { agents: [agent()] });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();

  const terminalTab = region(page).getByRole("tab", { name: "Terminal" });
  await terminalTab.focus();
  await page.keyboard.press("ArrowRight");
  await expect(
    region(page).getByRole("tab", { name: "Details" }),
  ).toBeFocused();
  await expect(
    region(page).getByRole("heading", { name: "Details", level: 3 }),
  ).toBeVisible();
  await page.keyboard.press("ArrowRight");
  await expect(
    region(page).getByRole("heading", { name: "Office additions" }),
  ).toBeVisible();
  await page.keyboard.press("ArrowRight");
  await expect(region(page).getByRole("tree")).toBeVisible();
  await expectNoSeriousViolations(page);
});

test("a long working folder is cut with a sign and read in full", async ({
  page,
}) => {
  const folder = `/work/${"deep/".repeat(20)}ada`;
  await openOffice(page, { agents: [agent({ working_folder: folder })] });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();
  await region(page).getByRole("tab", { name: "Details" }).click();

  const line = region(page).getByRole("list", { name: "Agent summary" });
  await expect(line.getByText(CUT_SIGN)).toBeVisible();
  await expect(line).toContainText(folder);
});

test("an agent that needs the user shows the banner with Dismiss", async ({
  page,
}) => {
  // The server clears the item when the terminal opens; the delay keeps it
  // long enough to see the banner.
  await openOffice(page, {
    agents: [agent()],
    needsYou: [waitingItem("agent-ada")],
    readAgentDelayMs: 4_000,
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();

  const banner = region(page).getByRole("region", { name: "Needs you" });
  await expect(banner).toContainText("waiting");
  await expect(banner).toContainText("exit code 2");
  await banner.getByRole("button", { name: /^Dismiss/ }).click();
  await expect(banner).toHaveCount(0);
});

test("with items and no selection, Next that needs you opens the top agent", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent()],
    needsYou: [waitingItem("agent-ada")],
  });

  await region(page)
    .getByRole("button", { name: "Next that needs you" })
    .click();

  await expect(
    region(page).getByRole("heading", { name: "Ada", level: 2 }),
  ).toBeVisible();
});

test("a stopped agent shows its output with no typing and focus on the region heading", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent({ id: FRAME_AGENT_ID, status: "stopped" })],
    snapshots: { [FRAME_AGENT_ID]: "last output" },
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, stopped/ }).click();

  await expect(region(page).getByText("The agent is stopped.")).toBeVisible();
  await page.locator(".xterm").scrollIntoViewIfNeeded();
  await expect(page.locator(".xterm-rows")).toContainText("last output");
  await expect(
    region(page).getByRole("button", { name: "Stop agent" }),
  ).toHaveCount(0);
  await expect(page.locator("#agent-heading")).toBeFocused();
});

test("a deleted selected agent shows the text and moves focus to the view heading", async ({
  page,
}) => {
  await openOffice(page, {
    agents: [agent(), agent({ id: "agent-bo", name: "Bo" })],
  });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();
  await region(page).getByRole("tab", { name: "Details" }).click();

  await region(page).getByRole("button", { name: "Delete agent" }).click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Delete agent" })
    .click();

  await expect(region(page).getByText("Ada was deleted.")).toBeVisible();
  await expect(page.locator("#panel-agents-heading")).toBeFocused();
});

test("the Settings prompt keeps the agent, the tab, and the changes on Cancel", async ({
  page,
}) => {
  await openOffice(page, { agents: [agent()] });
  await page.getByRole("link", { name: "Agents" }).first().click();
  await page.getByRole("button", { name: /^Ada, working/ }).click();
  await region(page).getByRole("tab", { name: "Settings" }).click();
  await region(page).getByRole("heading", { name: "Office additions" }).click();
  await region(page).getByLabel("Flags").fill("--verbose");

  await region(page).getByRole("tab", { name: "Files" }).click();
  const dialog = page.getByRole("dialog", { name: "Discard changes?" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();

  await expect(
    region(page).getByRole("tab", { name: "Settings" }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(region(page).getByLabel("Flags")).toHaveValue("--verbose");
  await expect(
    region(page).getByRole("heading", { name: "Ada", level: 2 }),
  ).toBeVisible();

  await region(page).getByRole("tab", { name: "Files" }).click();
  await page
    .getByRole("dialog", { name: "Discard changes?" })
    .getByRole("button", { name: "Discard changes" })
    .click();
  await expect(
    region(page)
      .getByRole("tablist", { name: "Agent parts" })
      .getByRole("tab", { name: "Files" }),
  ).toHaveAttribute("aria-selected", "true");
});
