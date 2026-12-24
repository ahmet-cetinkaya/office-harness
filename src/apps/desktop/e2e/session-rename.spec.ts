// SPDX-License-Identifier: AGPL-3.0-or-later

// 0102 the person renames the current session in the session list: by
// keyboard alone, with the rule of a refused name under the field, at the
// normal width and at 360 px.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent, Session } from "../src/modules/agent/models/agent";
import { installMockCore } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const STARTED_AT = 1_700_000_000_000;
const HOUR_MS = 3_600_000;
const NARROW_VIEWPORT = { width: 360, height: 740 };

const ADA: Agent = {
  id: "agent-ada",
  name: "Ada",
  command: "claude",
  working_folder: "/work/ada",
  project_id: null,
  machine_id: "machine",
  status: "stopped",
  created_at: STARTED_AT,
  last_line: null,
  task: null,
};

function plainSession(id: string, startedAt: number): Session {
  return {
    id,
    agent_id: ADA.id,
    cli_session_id: `cli-${id}`,
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: startedAt,
    ended_at: startedAt + HOUR_MS / 2,
    exit_result: "0",
    can_continue: true,
  };
}

async function openSessions(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [ADA],
      sessions: {
        [ADA.id]: [
          plainSession("new", STARTED_AT + HOUR_MS),
          plainSession("old", STARTED_AT),
        ],
      },
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").focus();
  await page.keyboard.press("Enter");
  await openAgentTab(page, "Details");
}

function lines(page: Page): Locator {
  return page.getByRole("region", { name: "Sessions" }).getByRole("listitem");
}

function renameButton(page: Page): Locator {
  return page.getByRole("button", { name: "Rename session" });
}

function nameField(page: Page): Locator {
  return page.getByRole("textbox", { name: "Session name" });
}

async function saveName(page: Page, name: string): Promise<void> {
  await renameButton(page).focus();
  await page.keyboard.press("Enter");
  await expect(nameField(page)).toBeFocused();
  // The old name is selected, so typing replaces it.
  if (name === "") await page.keyboard.press("Delete");
  else await page.keyboard.type(name);
  await page.keyboard.press("Enter");
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).analyze();
  const serious = results.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

test("the person names, renames, and clears the current session by keyboard", async ({
  page,
}) => {
  await openSessions(page);
  await expect(renameButton(page)).toHaveCount(1);
  await expect(lines(page).first()).toContainText("Rename");

  await saveName(page, "Fix login");
  await expect(lines(page).first()).toContainText("Fix login");
  await expect(lines(page).first()).toContainText("name not in the CLI");
  await expect(lines(page).nth(1)).not.toContainText("Fix login");
  await expect(renameButton(page)).toBeFocused();

  await saveName(page, "Add search");
  await expect(lines(page).first()).toContainText("Add search");
  await expect(lines(page).first()).not.toContainText("Fix login");

  await saveName(page, "");
  await expect(lines(page).first()).not.toContainText("Add search");
  await expect(lines(page).first()).not.toContainText("name not in the CLI");
  await expect(renameButton(page)).toBeFocused();
});

test("Escape keeps the old name and gives the focus back", async ({ page }) => {
  await openSessions(page);
  await saveName(page, "Fix login");

  await renameButton(page).press("Enter");
  await page.keyboard.type("Something else");
  await page.keyboard.press("Escape");

  await expect(nameField(page)).toHaveCount(0);
  await expect(renameButton(page)).toBeFocused();
  await expect(lines(page).first()).toContainText("Fix login");
});

test("a refused name keeps the typed text and says the rule under the field", async ({
  page,
}) => {
  await openSessions(page);

  await saveName(page, " Fix login");

  await expect(page.getByRole("alert")).toContainText("space");
  await expect(nameField(page)).toHaveValue(" Fix login");
  await expect(nameField(page)).toHaveAccessibleDescription(/space/);
  await expect(lines(page).first()).not.toContainText("name not in the CLI");
  await expectNoSeriousViolations(page);
});

test("the field takes a line of its own at 360 px and nothing scrolls sideways", async ({
  page,
}) => {
  await page.setViewportSize(NARROW_VIEWPORT);
  await openSessions(page);
  await renameButton(page).press("Enter");
  await expect(nameField(page)).toBeFocused();
  await expect(
    page.getByText("Leave it empty to let agents name the session."),
  ).toBeVisible();

  const field = await nameField(page).boundingBox();
  expect(field).not.toBeNull();
  expect(field!.x).toBeGreaterThanOrEqual(0);
  expect(field!.x + field!.width).toBeLessThanOrEqual(NARROW_VIEWPORT.width);
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
  await expectNoSeriousViolations(page);
});
