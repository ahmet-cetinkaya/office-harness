// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import { installMockCore } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  detailOf,
  listItem,
  listItems,
  needsYouList,
} from "./support/needs-you";

const SERIOUS_IMPACTS = ["serious", "critical"];
const JUMP_KEY = "Control+Shift+J";
const SHORT_TEXT = "The migration is done and the tests pass.";
const LONG_TEXT = `${"The nightly run found a slow query in the report page. ".repeat(6)}End of report.`;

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

async function openPanel(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [agent(), agent({ id: "agent-bo", name: "Bo" })] },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await openView(page, /^Needs you/);
  await expect(needsYouList(page)).toBeVisible();
}

function sendReport(
  page: Page,
  agentId: string,
  kind: string,
  text: string,
): Promise<void> {
  return page.evaluate(
    ([id, reportKind, reportText]) =>
      window.__mockCore.report(id, reportKind, reportText),
    [agentId, kind, text],
  );
}

test.describe("a report in the Needs you view", () => {
  test("the detail shows the event and the whole report", async ({ page }) => {
    await openPanel(page);

    await sendReport(page, "agent-ada", "question", LONG_TEXT);

    await expect(listItem(page, "Ada")).toHaveAccessibleName(
      /^Ada, No project, Decisions, sent a report: question, waiting \d+ s$/,
    );
    const detail = detailOf(page, "Ada");
    await expect(detail).toContainText("sent a report: question");
    await expect(detail.getByText(LONG_TEXT)).toBeVisible();
  });

  test("the report text is shown as text, never as markup", async ({
    page,
  }) => {
    await openPanel(page);

    await sendReport(page, "agent-ada", "info", "<b>bold</b>");

    const detail = detailOf(page, "Ada");
    await expect(detail).toContainText("<b>bold</b>");
    await expect(detail.locator("b")).toHaveCount(0);
  });

  test("the jump shortcut opens the terminal of the report's agent and the row leaves", async ({
    page,
  }) => {
    await openPanel(page);
    await sendReport(page, "agent-ada", "done", SHORT_TEXT);
    await expect(listItems(page)).toHaveCount(1);

    await page.keyboard.press(JUMP_KEY);

    await expect(
      page.getByLabel("Terminal of Ada", { exact: true }),
    ).toBeFocused();
    await expect(listItems(page)).toHaveCount(0);
  });

  test("the jump shortcut opens the agent of a question and the row stays", async ({
    page,
  }) => {
    await openPanel(page);
    await sendReport(page, "agent-ada", "question", "Which branch?");

    await page.keyboard.press(JUMP_KEY);

    await expect(
      page.getByLabel("Terminal of Ada", { exact: true }),
    ).toBeFocused();
    await expect(needsYouSection(page).getByRole("group")).toHaveCount(1);
  });

  test("a report notification names the kind", async ({ page }) => {
    await openPanel(page);

    await sendReport(page, "agent-bo", "blocked", SHORT_TEXT);

    await expect(
      page.getByText("Bo sent a report: blocked").first(),
    ).toBeAttached();
  });

  test("the section has no serious accessibility violation with short and long reports", async ({
    page,
  }) => {
    await openPanel(page);
    await sendReport(page, "agent-ada", "done", SHORT_TEXT);
    await sendReport(page, "agent-bo", "question", LONG_TEXT);
    await expect(listItems(page)).toHaveCount(2);

    const report = await new AxeBuilder({ page }).analyze();

    expect(
      report.violations.filter((violation) =>
        SERIOUS_IMPACTS.includes(violation.impact ?? ""),
      ),
    ).toEqual([]);
  });
});
