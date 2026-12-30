// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import { installMockCore } from "./support/mock-core";
import { openView, waitForLayout } from "./support/navigation";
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

/** The turn of an agent ends about 2 seconds after its report. */
function endTurn(page: Page, agentId: string): Promise<void> {
  return page.evaluate(
    (id) =>
      window.__mockCore.attention(id, "waiting_for_input", "turn_stopped"),
    agentId,
  );
}

const reportLineOf = (page: Page, agentName: string): Locator =>
  listItem(page, agentName).locator("[data-report-line]");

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
      /^Ada, No project, Decisions, sent a report: question, waiting \d+ s, question: The nightly run found .*…$/,
    );
    const detail = detailOf(page, "Ada");
    await expect(detail).toContainText("sent a report: question");
    await expect(detail.getByText(LONG_TEXT)).toBeVisible();
  });

  test("the row still shows the report after the end of the turn, and a row without one stays as it is", async ({
    page,
  }) => {
    await openPanel(page);
    await sendReport(page, "agent-ada", "done", SHORT_TEXT);

    await endTurn(page, "agent-ada");
    await endTurn(page, "agent-bo");

    await expect(listItem(page, "Ada")).toHaveAccessibleName(
      new RegExp(
        `^Ada, No project, Reports, finished its turn, waiting \\d+ s, done: ${SHORT_TEXT}$`,
      ),
    );
    await expect(reportLineOf(page, "Ada")).toHaveText(`done: ${SHORT_TEXT}`);
    await expect(listItem(page, "Bo")).toHaveAccessibleName(
      /^Bo, No project, Reports, finished its turn, waiting \d+ s$/,
    );
    await expect(reportLineOf(page, "Bo")).toHaveCount(0);
  });

  for (const { kind, text } of [
    { kind: "question", text: "Which plan do you want" },
    { kind: "blocked", text: "The test server does not answer" },
  ]) {
    test(`a report of the kind "${kind}" still shows among the decisions after the end of the turn`, async ({
      page,
    }) => {
      await openPanel(page);
      await sendReport(page, "agent-ada", kind, text);

      await endTurn(page, "agent-ada");

      await expect(listItem(page, "Ada")).toHaveAccessibleName(
        new RegExp(
          `^Ada, No project, Decisions, finished its turn, waiting \\d+ s, ${kind}: ${text}$`,
        ),
      );
      await expect(reportLineOf(page, "Ada")).toHaveText(`${kind}: ${text}`);
    });
  }

  test("a later failure and a permission ask keep their words beside the report", async ({
    page,
  }) => {
    await openPanel(page);
    await sendReport(page, "agent-ada", "done", SHORT_TEXT);
    await sendReport(page, "agent-bo", "info", SHORT_TEXT);

    await page.evaluate(() => {
      window.__mockCore.attention("agent-ada", "failed", "exit 2");
      window.__mockCore.attention("agent-bo", "permission_asked");
    });

    await expect(listItem(page, "Ada")).toContainText("failed: exit 2");
    await expect(reportLineOf(page, "Ada")).toBeVisible();
    await expect(listItem(page, "Bo")).toContainText("asks permission");
    await expect(reportLineOf(page, "Bo")).toBeVisible();
  });

  for (const width of [360, 1300]) {
    test(`at ${width} px a long report stays on one line of its row and shows its start, in both directions of reading and with a wide font`, async ({
      page,
    }) => {
      await openPanel(page);
      await page.setViewportSize({ width, height: 800 });
      // A wide window opens the detail of the first report over the list.
      await waitForLayout(page);
      await page.addStyleTag({
        content: "[data-report-line] { letter-spacing: 1.5px }",
      });
      await sendReport(page, "agent-ada", "done", `First.\n\n${LONG_TEXT}`);
      await sendReport(
        page,
        "agent-bo",
        "done",
        "انتهى العمل على الفرعين. ".repeat(20),
      );

      for (const [name, direction] of [
        ["Ada", "ltr"],
        ["Bo", "rtl"],
      ] as const) {
        const line = reportLineOf(page, name);
        const text = line.locator("[dir=auto]");
        await expect(text).toHaveCSS("direction", direction);
        const fit = await line.evaluate((element) => {
          const row = element.closest("button")!.getBoundingClientRect();
          const part = element.querySelector("[dir=auto]")!;
          const box = element.getBoundingClientRect();
          const letter = document.createRange();
          letter.setStart(part.firstChild!, 0);
          letter.setEnd(part.firstChild!, 1);
          const start = letter.getBoundingClientRect();
          return {
            lines: box.height / parseFloat(getComputedStyle(part).lineHeight),
            isInRow: box.left >= row.left && box.right <= row.right,
            isStartShown: start.left >= box.left && start.right <= box.right,
          };
        });
        expect(fit).toEqual({
          lines: 1,
          isInRow: true,
          isStartShown: true,
        });
      }
      expect(
        await page.evaluate(
          () => document.documentElement.scrollWidth <= window.innerWidth,
        ),
      ).toBe(true);
    });
  }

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
    await expect(listItems(page)).toHaveCount(1);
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
