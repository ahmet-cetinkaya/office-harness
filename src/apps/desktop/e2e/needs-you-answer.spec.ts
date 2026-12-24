// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type {
  ItemAnswer,
  NeedsYouItem,
  NeedsYouKind,
} from "../src/modules/needs-you/models/needs-you";
import {
  installMockCore,
  sentTerminalInputs,
  type OfficeSeed,
} from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  focusMarkClippedBy,
  SECOND_MS,
  terminalInput,
} from "./support/window-fixtures";

const REQUEST_KIND = "needs_you.answer";
const TAB_LIMIT = 40;
/** Open, Dismiss, and Answer. */
const CONTROLS_PER_ROW = 3;
const MAX_CHARACTERS = 8192;
const RULE_HINT = "1 to 8,192 characters on one line";
const LINE_BREAK_RULE =
  "the answer holds a line break or another control character";
const REPORT_TEXT = "The migration is done and the tests pass.";
const WITHDRAWN_TEXT = "Answer not delivered: withdrawn by the person";
const NEW_SESSION_REASON = "the agent started a new session";
const UNDELIVERED_TEXT = "use the second index";
const FIVE_NAMES = ["Ada", "Bo", "Cy", "Di", "Ed"];
const WAITING_HEADING = "Waiting entries";

const AGENTS = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo"),
  agent("agent-cy", "Cy"),
  agent("agent-di", "Di"),
  agent("agent-ed", "Ed"),
  agent("agent-zed", "Zed"),
];

function agentId(name: string): string {
  return `agent-${name.toLowerCase()}`;
}

/** An item that holds a report; its report id and event id are what Send carries. */
function reportItem(
  name: string,
  waitedMs: number,
  text = REPORT_TEXT,
): NeedsYouItem {
  const firstEventAt = Date.now() - waitedMs;
  return {
    agent_id: agentId(name),
    kind: "report",
    detail: "done",
    first_event_at: firstEventAt,
    latest_at: firstEventAt,
    origin_notification_id: null,
    report: {
      id: `report-${name.toLowerCase()}`,
      kind: "done",
      text,
      at: firstEventAt,
      choices: [],
      document: null,
    },
  };
}

function plainItem(name: string, kind: NeedsYouKind): NeedsYouItem {
  const firstEventAt = Date.now() - SECOND_MS;
  return {
    agent_id: agentId(name),
    kind,
    detail: null,
    first_event_at: firstEventAt,
    latest_at: firstEventAt,
    origin_notification_id: null,
    report: null,
  };
}

async function openNeedsYou(page: Page, office: OfficeSeed): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENTS, ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await openView(page, /^Needs you/);
  await expect(needsYouSection(page)).toBeVisible();
}

function needsYouSection(page: Page): Locator {
  return page.getByRole("region", { name: /^Needs you/ });
}

function rowOf(page: Page, name: string): Locator {
  return needsYouSection(page).getByRole("group", {
    name: new RegExp(`^${name},`),
  });
}

function answerButton(page: Page, name: string): Locator {
  return rowOf(page, name).getByRole("button", { name: `Answer ${name}` });
}

function answerField(page: Page, name: string): Locator {
  return rowOf(page, name).getByRole("textbox", {
    name: `Answer to ${name}`,
    exact: true,
  });
}

function sendButton(page: Page, name: string): Locator {
  return rowOf(page, name).getByRole("button", { name: "Send", exact: true });
}

async function openField(page: Page, name: string): Promise<Locator> {
  await answerButton(page, name).click();
  const field = answerField(page, name);
  await expect(field).toBeFocused();
  return field;
}

/** Presses Tab until `target` has focus, as a keyboard user reaches it. */
async function tabTo(page: Page, target: Locator): Promise<void> {
  for (let presses = 0; presses < TAB_LIMIT; presses++) {
    const isFocused = await target.evaluate(
      (element) => element === document.activeElement,
    );
    if (isFocused) return;
    await page.keyboard.press("Tab");
  }
  await expect(target).toBeFocused();
}

/** The fields of each answer request that the window sent. */
function sentAnswers(page: Page): Promise<Record<string, unknown>[]> {
  return page.evaluate(
    (wanted) =>
      window.__mockCore.calls
        .filter(
          (call) =>
            call.command === "send_request" && call.args.kind === wanted,
        )
        .map((call) => call.args.fields as Record<string, unknown>),
    REQUEST_KIND,
  );
}

function setAnswer(
  page: Page,
  name: string,
  fields: Partial<ItemAnswer>,
): Promise<void> {
  return page.evaluate(
    ([id, changed]) =>
      window.__mockCore.answers.set(id as string, changed as ItemAnswer),
    [agentId(name), fields] as const,
  );
}

function submitAnswer(page: Page, name: string): Promise<void> {
  return page.evaluate(
    (id) => window.__mockCore.answers.submit(id),
    agentId(name),
  );
}

/** Types the text and sends it with Enter, as the keyboard user does. */
async function typeAndSend(page: Page, text: string): Promise<void> {
  await page.keyboard.type(text);
  await page.keyboard.press("Enter");
}

async function openActionRecord(page: Page, name: string): Promise<Locator> {
  await openView(page, "Organization");
  await agentTreeRow(page, name).click();
  await openAgentTab(page, "Details");
  return agentRegion(page).getByRole("region", { name: "Action record" });
}

function waitingList(page: Page): Locator {
  return agentRegion(page).getByRole("region", {
    name: WAITING_HEADING,
    exact: true,
  });
}

test.describe("answering with the keyboard (SC-010)", () => {
  test("five items are answered in a row, and each field is named and described", async ({
    page,
  }) => {
    await openNeedsYou(page, {
      needsYou: FIVE_NAMES.map((name, index) =>
        reportItem(name, (50 - index * 10) * SECOND_MS, `Report of ${name}.`),
      ),
    });
    await tabTo(page, answerButton(page, "Ada"));

    for (const [index, name] of FIVE_NAMES.entries()) {
      await expect(answerButton(page, name)).toBeFocused();
      await page.keyboard.press("Enter");
      const field = answerField(page, name);
      await expect(field).toBeFocused();
      await expect(field).toHaveAccessibleName(`Answer to ${name}`);
      await expect(field).toHaveAccessibleDescription(
        new RegExp(
          `^Answers the done report of .+: Report of ${name}\\. ${RULE_HINT}$`,
        ),
      );

      await typeAndSend(page, `go ${index}`);
      await expect(rowOf(page, name)).toContainText("Answer waits");
    }

    await expect(
      needsYouSection(page).getByRole("heading", { name: /^Needs you/ }),
    ).toBeFocused();
    const sent = await sentAnswers(page);
    expect(sent.map((fields) => [fields.agent_id, fields.text])).toEqual(
      FIVE_NAMES.map((name, index) => [agentId(name), `go ${index}`]),
    );
  });

  for (const { list, names } of [
    { list: "one row", names: FIVE_NAMES.slice(0, 1) },
    { list: "a list that scrolls", names: FIVE_NAMES },
  ]) {
    test(`the focus mark of every control is whole in ${list}, forward and back`, async ({
      page,
    }) => {
      await openNeedsYou(page, {
        needsYou: names.map((name, index) =>
          reportItem(name, (50 - index * 10) * SECOND_MS),
        ),
      });
      const firstControl = rowOf(page, names[0]).getByRole("button").first();
      const lastControl = answerButton(page, names[names.length - 1]);
      await tabTo(page, firstControl);

      const steps = names.length * CONTROLS_PER_ROW - 1;
      const cut: string[] = [];
      for (const [key, end] of [
        ["Tab", lastControl],
        ["Shift+Tab", firstControl],
      ] as const) {
        for (let step = 0; step < steps; step += 1) {
          const clippedBy = await focusMarkClippedBy(page);
          if (clippedBy !== null) cut.push(`${key} ${step}: ${clippedBy}`);
          await page.keyboard.press(key);
        }
        await expect(end).toBeFocused();
      }
      if ((await focusMarkClippedBy(page)) !== null)
        cut.push("the first control");

      expect(cut).toEqual([]);
    });
  }

  test("an item with no report is described as quoting none", async ({
    page,
  }) => {
    await openNeedsYou(page, {
      needsYou: [plainItem("Ada", "waiting_for_input")],
    });

    const field = await openField(page, "Ada");

    await expect(field).toHaveAccessibleName("Answer to Ada");
    await expect(field).toHaveAccessibleDescription(
      `This answer quotes no report ${RULE_HINT}`,
    );
  });
});

test("an item that waits for a permission, or has failed, offers no Answer", async ({
  page,
}) => {
  await openNeedsYou(page, {
    needsYou: [
      plainItem("Ada", "permission_asked"),
      plainItem("Bo", "bell"),
      plainItem("Cy", "failed"),
      plainItem("Di", "waiting_for_input"),
    ],
  });

  await expect(answerButton(page, "Di")).toBeVisible();
  for (const name of ["Ada", "Bo", "Cy"]) {
    await expect(rowOf(page, name)).toBeVisible();
    await expect(
      rowOf(page, name).getByRole("button", { name: /^Answer/ }),
    ).toHaveCount(0);
  }
});

test.describe("a refused answer keeps its text", () => {
  const REFUSALS = [
    "the agent shows another session",
    "the item changed",
    "the item is gone",
    "the agent is stopped",
  ];

  for (const reason of REFUSALS) {
    test(`refused with "${reason}"`, async ({ page }) => {
      await openNeedsYou(page, {
        needsYou: [reportItem("Ada", SECOND_MS)],
        refusals: { [REQUEST_KIND]: { code: "refused", message: reason } },
      });
      const field = await openField(page, "Ada");

      await typeAndSend(page, "keep this");

      await expect(rowOf(page, "Ada")).toContainText(`Not sent: ${reason}`);
      await expect(field).toHaveValue("keep this");
      await expect(field).toHaveAttribute("aria-invalid", "true");
      await expect(sendButton(page, "Ada")).toBeEnabled();

      await page.keyboard.press("Escape");
      await expect(field).toHaveCount(0);
      await answerButton(page, "Ada").click();
      await expect(answerField(page, "Ada")).toHaveValue("keep this");
    });
  }

  test("a text over the limit and a blank text are refused by the office and kept", async ({
    page,
  }) => {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
    const field = await openField(page, "Ada");
    const tooLong = "x".repeat(MAX_CHARACTERS + 1);

    await field.fill(tooLong);
    await field.press("Enter");

    await expect(rowOf(page, "Ada")).toContainText(
      "Not sent: the answer has more than 8,192 characters",
    );
    await expect(field).toHaveValue(tooLong);

    await field.fill("   ");
    await field.press("Enter");

    await expect(rowOf(page, "Ada")).toContainText(
      "Not sent: the answer is blank",
    );
    await expect(field).toHaveValue("   ");
  });
});

test("a pasted line break is kept as pasted and Send is refused with the rule", async ({
  page,
}) => {
  await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
  const field = await openField(page, "Ada");

  await page.keyboard.insertText("a\nb");

  await expect(field).toHaveValue("a\nb");
  await expect(rowOf(page, "Ada")).toContainText(
    `Will be refused: ${LINE_BREAK_RULE}`,
  );

  await sendButton(page, "Ada").click();

  await expect(rowOf(page, "Ada")).toContainText(
    `Not sent: ${LINE_BREAK_RULE}`,
  );
  await expect(field).toHaveValue("a\nb");
  expect((await sentAnswers(page)).map((fields) => fields.text)).toEqual([
    "a\nb",
  ]);

  const record = await openActionRecord(page, "Ada");
  await expect(record).toContainText(`answer refused: ${LINE_BREAK_RULE}`);
});

test.describe("what an item shows of its answer", () => {
  test("a sent answer waits with its place and reason, and the field closes", async ({
    page,
  }) => {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
    await openField(page, "Ada");

    await typeAndSend(page, "use the index");

    const row = rowOf(page, "Ada");
    await expect(row.getByText(/^Answer waits, place 1: /)).toBeVisible();
    await expect(row).toHaveAccessibleName(/Answer waits, place 1/);
    await expect(answerField(page, "Ada")).toHaveCount(0);
    expect((await sentAnswers(page))[0]).toMatchObject({
      agent_id: "agent-ada",
      text: "use the index",
      report_id: "report-ada",
    });
  });

  test("an answer to an asleep agent waits for the wake", async ({ page }) => {
    await installMockCore(page, {
      initialState: { status: "connected" },
      office: {
        agents: [agent("agent-ada", "Ada", "asleep")],
        needsYou: [reportItem("Ada", SECOND_MS)],
      },
    });
    await page.goto("/");
    await openView(page, "Organization");
    await openView(page, /^Needs you/);
    await openField(page, "Ada");

    await expect(rowOf(page, "Ada")).toContainText(RULE_HINT);
    await page.keyboard.type("wake up");
    await expect(rowOf(page, "Ada")).toContainText("Sending wakes the agent");
    await page.keyboard.press("Enter");

    await expect(rowOf(page, "Ada")).toContainText(
      "Answer waits, place 1: waits for the wake",
    );
    await expect(rowOf(page, "Ada")).toContainText("Wake: Checking");
  });

  test("an answer typed but not sent shows its state and offers no Answer", async ({
    page,
  }) => {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });

    await setAnswer(page, "Ada", { state: "typed_not_sent" });

    await expect(rowOf(page, "Ada")).toContainText(
      "Answer typed but not sent: open the terminal to send or clear it",
    );
    await expect(answerButton(page, "Ada")).toHaveCount(0);
  });

  test("an answer not delivered shows its text, Copy puts it on the clipboard, and Answer opens it in the field", async ({
    page,
  }) => {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });

    await setAnswer(page, "Ada", {
      state: "not_delivered",
      reason: NEW_SESSION_REASON,
      undelivered_text: UNDELIVERED_TEXT,
    });

    const row = rowOf(page, "Ada");
    await expect(row).toContainText(
      `Answer not delivered: ${NEW_SESSION_REASON}`,
    );
    await expect(
      row.getByRole("textbox", { name: "Undelivered answer to Ada" }),
    ).toHaveValue(UNDELIVERED_TEXT);
    await row.getByRole("button", { name: "Copy" }).click();
    await expect
      .poll(() => page.evaluate(() => window.__mockCore.readClipboard()))
      .toBe(UNDELIVERED_TEXT);
    // Nothing but a draft makes the button, so the text is not put in unasked.
    await expect(
      row.getByRole("button", { name: "Put the text in the field" }),
    ).toHaveCount(0);

    await answerButton(page, "Ada").click();

    await expect(answerField(page, "Ada")).toHaveValue(UNDELIVERED_TEXT);
  });

  test("put in field replaces the draft with the undelivered text", async ({
    page,
  }) => {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
    const field = await openField(page, "Ada");
    await page.keyboard.type("my own words");
    await page.keyboard.press("Escape");
    await expect(field).toHaveCount(0);

    await setAnswer(page, "Ada", {
      state: "not_delivered",
      reason: NEW_SESSION_REASON,
      undelivered_text: UNDELIVERED_TEXT,
    });
    await rowOf(page, "Ada")
      .getByRole("button", { name: "Put the text in the field" })
      .click();

    await expect(answerField(page, "Ada")).toHaveValue(UNDELIVERED_TEXT);
  });

  test("an answer not delivered to an agent that exited has its text and Copy, and no Answer", async ({
    page,
  }) => {
    await installMockCore(page, {
      initialState: { status: "connected" },
      office: {
        agents: [agent("agent-ada", "Ada", "exited")],
        needsYou: [plainItem("Ada", "exited")],
      },
    });
    await page.goto("/");
    await openView(page, "Organization");
    await openView(page, /^Needs you/);

    await setAnswer(page, "Ada", {
      state: "not_delivered",
      reason: "the agent exited",
      undelivered_text: UNDELIVERED_TEXT,
    });

    const row = rowOf(page, "Ada");
    await expect(row).toContainText("Answer not delivered: the agent exited");
    await expect(
      row.getByRole("textbox", { name: "Undelivered answer to Ada" }),
    ).toHaveValue(UNDELIVERED_TEXT);
    await expect(row.getByRole("button", { name: "Copy" })).toBeVisible();
    await expect(answerButton(page, "Ada")).toHaveCount(0);
  });

  test("the item leaves when the office submits the answer", async ({
    page,
  }) => {
    await openNeedsYou(page, {
      needsYou: [reportItem("Ada", 2 * SECOND_MS), reportItem("Bo", SECOND_MS)],
    });
    await openField(page, "Ada");
    await typeAndSend(page, "do it");
    await expect(rowOf(page, "Ada")).toContainText("Answer waits");

    await submitAnswer(page, "Ada");

    await expect(rowOf(page, "Ada")).toHaveCount(0);
    await expect(rowOf(page, "Bo")).toBeVisible();
    await expect(
      needsYouSection(page).getByRole("heading", { name: "Needs you (1)" }),
    ).toBeVisible();
  });
});

test("typing in the answer field sends no terminal input (FR-001)", async ({
  page,
}) => {
  await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
  await openView(page, "Organization");
  await agentTreeRow(page, "Zed").click();
  await expect(terminalInput(page, "Zed")).toBeFocused();
  await openView(page, /^Needs you/);
  await openField(page, "Ada");

  await page.keyboard.type("a long answer typed with the terminal open");
  await page.keyboard.press("Backspace");

  expect(await sentTerminalInputs(page)).toEqual([]);
  await expect(answerField(page, "Ada")).toHaveValue(
    "a long answer typed with the terminal open".slice(0, -1),
  );
});

test.describe("the waiting list", () => {
  async function answerAda(page: Page, text: string): Promise<void> {
    await openNeedsYou(page, { needsYou: [reportItem("Ada", SECOND_MS)] });
    await openField(page, "Ada");
    await typeAndSend(page, text);
    await expect(rowOf(page, "Ada")).toContainText("Answer waits");
  }

  test("shows the answer with Edit and Withdraw", async ({ page }) => {
    await answerAda(page, "use the index");

    await openActionRecord(page, "Ada");

    const entry = waitingList(page).getByRole("group", { name: /^Place 1,/ });
    await expect(entry).toContainText("answer");
    await expect(entry).toContainText("use the index");
    await expect(entry.getByRole("button", { name: /^Edit/ })).toBeVisible();
    await expect(
      entry.getByRole("button", { name: /^Withdraw/ }),
    ).toBeVisible();
  });

  test("a withdrawal there shows the answer as not delivered on the item", async ({
    page,
  }) => {
    await answerAda(page, "use the index");
    await openActionRecord(page, "Ada");
    // Opening the agent removed the item (0008/FR-004); a new report brings
    // one back, and the withdrawal then has an item to show the answer on.
    await page.evaluate(() =>
      window.__mockCore.report("agent-ada", "done", "Back again."),
    );

    await waitingList(page)
      .getByRole("group", { name: /^Place 1,/ })
      .getByRole("button", { name: /^Withdraw/ })
      .click();
    await page
      .getByRole("dialog")
      .getByRole("button", { name: "Withdraw", exact: true })
      .click();
    await openView(page, /^Needs you/);

    const row = rowOf(page, "Ada");
    await expect(row).toContainText(WITHDRAWN_TEXT);
    await expect(
      row.getByRole("textbox", { name: "Undelivered answer to Ada" }),
    ).toHaveValue("use the index");
  });
});

test("the Needs you section has no serious accessibility violation in each answer state", async ({
  page,
}) => {
  await openNeedsYou(page, {
    needsYou: [
      reportItem("Ada", 4 * SECOND_MS),
      reportItem("Bo", 3 * SECOND_MS),
      reportItem("Cy", 2 * SECOND_MS),
      plainItem("Di", "permission_asked"),
    ],
  });

  await test.step("with Answer offered", () => expectNoViolations(page));

  await test.step("with a field open and the rule", async () => {
    await openField(page, "Ada");
    await expectNoViolations(page);
  });

  await test.step("with a line break pasted", async () => {
    await page.keyboard.insertText("a\nb");
    await expect(rowOf(page, "Ada")).toContainText("Will be refused:");
    await expectNoViolations(page);
  });

  await test.step("with a refusal shown", async () => {
    await page.keyboard.press("Enter");
    await expect(rowOf(page, "Ada")).toContainText("Not sent:");
    await expectNoViolations(page);
  });

  await test.step("with an answer waiting", async () => {
    await answerField(page, "Ada").fill("ok");
    await page.keyboard.press("Enter");
    await expect(rowOf(page, "Ada")).toContainText("Answer waits");
    await expectNoViolations(page);
  });

  await test.step("with an answer typed but not sent", async () => {
    await setAnswer(page, "Bo", { state: "typed_not_sent" });
    await expect(rowOf(page, "Bo")).toContainText("typed but not sent");
    await expectNoViolations(page);
  });

  await test.step("with an answer not delivered", async () => {
    await setAnswer(page, "Cy", {
      state: "not_delivered",
      reason: NEW_SESSION_REASON,
      undelivered_text: UNDELIVERED_TEXT,
    });
    await expect(rowOf(page, "Cy")).toContainText("Answer not delivered");
    await expectNoViolations(page);
  });
});
