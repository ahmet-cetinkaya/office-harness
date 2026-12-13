// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type OfficeSeed,
  type WaitingReason,
  type WaitingSeed,
} from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
} from "./support/window-fixtures";

// The texts of contracts section 6, spelled out on purpose: the model that
// holds them imports the agent module, which loads Svelte components, and
// a test that reads the words from the code under test cannot catch a wrong word.
const HEADING = "Waiting entries";
const SHOW_WHOLE_TEXT = "Show whole text";
const EMPTY = "No directives or reports wait for this agent.";
const LOADING_ERROR = "The waiting list could not be read";
const WORKING_ON_TURN = "the agent works on a turn";
const WITHDRAW_QUESTION_END = "The office does not type it.";
const TEMP_NOTE = "The temp then has no job until its idle limit ends it.";
const DIRECTION_ENTERED =
  "The field now shows direction characters as escape text.";
const LINE_BREAK_MESSAGE = "the text has a line break";
const TYPING_BEGUN = "Not done: The typing has begun.";
const SAVED_PLACE_ONE = "Saved the new text of place 1.";
const CHANGED = "Not done: The entry changed after the list showed it.";
const BLANK = "Not done: Not saved: the text is blank";
const TOO_LONG =
  "Not done: Not saved: the text is longer than 8,192 characters";
const BIDI_OVERRIDE = "\u202E";
const BIDI_ESCAPE = "\\u202E";
const LINE_FEED_SIGN = "\u240A";
const ELLIPSIS = "\u2026";
const LINE_TEXT_MAX = 80;
const TOO_MANY_CHARACTERS = 8193;
const BUDGET_MS = 2_000;
const TAB_LIMIT = 40;
const SCHEDULE_ID = "5c1e0d2a-3b4f-4a6b-8c7d-9e0f1a2b3c4d";
const SCHEDULE_SHORT_ID = "5c1e0d2a";

const LEAD = agent("agent-lead", "Lead");
const MEMBER = agent("agent-member", "Member");
const FROM_LEAD = { kind: "agent", id: LEAD.id, name: "Lead" };
const FROM_SCHEDULE = {
  kind: "schedule",
  id: SCHEDULE_ID,
  name: "nightly",
};

function directive(text: string): WaitingSeed {
  return { text, sender: FROM_LEAD };
}

async function openOffice(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [LEAD, MEMBER], ...office },
  });
  await page.goto("/");
}

async function fill(
  page: Page,
  agentId: string,
  seeds: WaitingSeed[],
): Promise<void> {
  await page.evaluate(
    ([id, entries]) => {
      for (const seed of entries as WaitingSeed[]) {
        window.__mockCore.waiting.add(id as string, seed);
      }
    },
    [agentId, seeds],
  );
}

async function showDetails(page: Page, name: string): Promise<void> {
  await openView(page, "Organization");
  await agentTreeRow(page, name).click();
  await openAgentTab(page, "Details");
}

function section(page: Page): Locator {
  return agentRegion(page).getByRole("region", { name: HEADING, exact: true });
}

function lines(page: Page): Locator {
  return section(page).getByRole("group", { name: /^Place \d+,/ });
}

function line(page: Page, place: number): Locator {
  return section(page).getByRole("group", {
    name: new RegExp(`^Place ${place},`),
  });
}

function heading(page: Page): Locator {
  return section(page).getByRole("heading", { name: HEADING });
}

function field(page: Page, place: number): Locator {
  return page.getByLabel(`New text of place ${place}`);
}

async function openEdit(page: Page, place: number): Promise<Locator> {
  await line(page, place).getByRole("button", { name: /^Edit/ }).click();
  const input = field(page, place);
  await expect(input).toBeFocused();
  return input;
}

async function confirmWithdraw(page: Page): Promise<void> {
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Withdraw", exact: true })
    .click();
}

async function withdraw(page: Page, place: number): Promise<void> {
  await line(page, place)
    .getByRole("button", { name: /^Withdraw/ })
    .click();
  await confirmWithdraw(page);
}

/** Records each text that a polite live region gets, empty texts left out. */
async function recordSpokenTexts(page: Page): Promise<void> {
  await page.evaluate(() => {
    const spoken: string[] = [];
    (window as unknown as { waitingSpoken: string[] }).waitingSpoken = spoken;
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          const text = node.textContent ?? "";
          const region = (node as Element).parentElement;
          if (region?.getAttribute("aria-live") === "polite" && text !== "") {
            spoken.push(text);
          }
        }
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

function spokenTexts(page: Page): Promise<string[]> {
  return page.evaluate(
    () => (window as unknown as { waitingSpoken: string[] }).waitingSpoken,
  );
}

function entryIds(page: Page, agentId: string): Promise<string[]> {
  return page.evaluate((id) => window.__mockCore.waiting.ids(id), agentId);
}

function texts(page: Page, agentId: string): Promise<string[]> {
  return page.evaluate((id) => window.__mockCore.waiting.texts(id), agentId);
}

function actionRecord(page: Page): Locator {
  return agentRegion(page).getByRole("region", { name: "Action record" });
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

/** The fields of each request of this kind that the window sent. */
function sentFields(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  return page.evaluate(
    (wanted) =>
      window.__mockCore.calls
        .filter(
          (call) =>
            call.command === "send_request" && call.args.kind === wanted,
        )
        .map((call) => call.args.fields as Record<string, unknown>),
    kind,
  );
}

/** The `text` of each edit request that the window sent. */
async function sentEditTexts(page: Page): Promise<string[]> {
  const fields = await sentFields(page, "directive.waiting.edit");
  return fields.map((sent) => String(sent.text));
}

function setClipboard(page: Page, text: string): Promise<void> {
  return page.evaluate((value) => navigator.clipboard.writeText(value), text);
}

/** Makes a real drag of this text over the field and drops it there. */
async function dropText(
  page: Page,
  target: Locator,
  text: string,
): Promise<void> {
  await page.evaluate((value) => {
    const source = document.createElement("div");
    source.id = "drag-source";
    source.draggable = true;
    source.textContent = "drag me";
    source.style.cssText = "position:fixed;left:0;bottom:0;z-index:99999";
    source.addEventListener("dragstart", (event) =>
      event.dataTransfer?.setData("text/plain", value),
    );
    document.body.append(source);
  }, text);
  await page.locator("#drag-source").dragTo(target);
}

test.describe("what waits for an agent (US1)", () => {
  test("an agent with no waiting entries says so (scenario 1)", async ({
    page,
  }) => {
    await openOffice(page);
    await showDetails(page, "Member");

    await expect(section(page).getByText(EMPTY)).toBeVisible();
    await expectNoViolations(page);
  });

  test("a directive of the lead shows at the end of the list within 2 seconds (scenario 2)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("first"), directive("second")]);
    await showDetails(page, "Member");
    await expect(lines(page)).toHaveCount(2);

    await fill(page, MEMBER.id, [directive("third")]);

    const added = line(page, 3);
    await expect(added).toBeVisible({ timeout: BUDGET_MS });
    await expect(added).toContainText("directive");
    await expect(added).toContainText("from Lead");
    await expect(added).toContainText(/\d\d:\d\d, \d+ min ago/);
    await expect(added).toContainText("third");
    await expect(added).toContainText("waits behind 2 entries");
    await expect(line(page, 1)).toContainText(WORKING_ON_TURN);
    await expect(line(page, 2)).toContainText("waits behind 1 entry");
  });

  test("a long text shows its first 80 characters, and the whole text in visible form on request (scenario 3)", async ({
    page,
  }) => {
    const longText = `${"a".repeat(LINE_TEXT_MAX)}tail${BIDI_OVERRIDE}end\nsecond line`;
    await openOffice(page);
    await fill(page, MEMBER.id, [directive(longText)]);
    await showDetails(page, "Member");
    const entry = line(page, 1);

    await expect(entry).toContainText(
      `${"a".repeat(LINE_TEXT_MAX)}${ELLIPSIS}`,
    );
    await expect(entry).not.toContainText("tail");

    await entry.getByRole("button", { name: "Show whole text" }).click();

    await expect(entry).toContainText(`${"a".repeat(LINE_TEXT_MAX)}tail`);
    await expect(entry).toContainText(LINE_FEED_SIGN);
    await expect(entry).not.toContainText(BIDI_OVERRIDE);
    await entry.getByRole("button", { name: "Hide whole text" }).click();
    await expect(entry).not.toContainText("tail");
  });

  test("the head says being typed, and when it leaves the later lines move up (scenario 4)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    await page.evaluate(
      (id) => window.__mockCore.waiting.beginTyping(id),
      MEMBER.id,
    );

    await expect(line(page, 1)).toContainText("being typed", {
      timeout: BUDGET_MS,
    });
    await expect(
      line(page, 1).getByRole("button", { name: /^Withdraw/ }),
    ).toHaveCount(0);
    await expect(
      line(page, 1).getByRole("button", { name: /^Edit/ }),
    ).toHaveCount(0);

    await page.evaluate((id) => window.__mockCore.waiting.take(id), MEMBER.id);

    await expect(lines(page)).toHaveCount(1, { timeout: BUDGET_MS });
    await expect(line(page, 1)).toContainText("two");
    await expect(line(page, 1)).toContainText(WORKING_ON_TURN);
  });

  test("a report, an end notice, and a scheduled directive show their kinds and senders (scenario 5)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, LEAD.id, [
      {
        kind: "report",
        reportKind: "question",
        text: "which branch?",
        sender: { kind: "agent", id: MEMBER.id, name: "Member" },
      },
      {
        kind: "end_notice",
        text: "the temp ended",
        sender: { kind: "agent", id: "agent-temp", name: "Scratch" },
      },
      { kind: "scheduled_directive", text: "run it", sender: FROM_SCHEDULE },
    ]);
    await showDetails(page, "Lead");

    await expect(line(page, 1)).toHaveAccessibleName(
      /^Place 1, report \(question\), from Member, /,
    );
    await expect(line(page, 2)).toHaveAccessibleName(
      /^Place 2, end notice, from Scratch, /,
    );
    await expect(line(page, 3)).toHaveAccessibleName(
      /^Place 3, scheduled directive, from nightly, /,
    );
  });

  test("a member that shows starting names it on the head entry (scenario 6)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one")]);
    await showDetails(page, "Member");

    const reason: WaitingReason = { code: "not_running", status: "starting" };
    await page.evaluate(
      ([id, next]) =>
        window.__mockCore.waiting.setHeadReason(
          id as string,
          next as WaitingReason,
        ),
      [MEMBER.id, reason],
    );

    await expect(line(page, 1)).toContainText(
      "the agent does not run: starting",
      { timeout: BUDGET_MS },
    );
  });

  test("an unreadable queue shows the error with Retry, and Retry shows the entries (scenario 7)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one")]);
    await page.evaluate(() =>
      window.__mockCore.waiting.refuseNext(
        "directive.waiting.list",
        "internal",
        "the waiting list could not be read: store",
      ),
    );

    await showDetails(page, "Member");

    await expect(section(page).getByText(LOADING_ERROR)).toBeVisible();
    await section(page).getByRole("button", { name: "Retry" }).click();
    await expect(line(page, 1)).toContainText("one");
    await expect(section(page).getByText(LOADING_ERROR)).toHaveCount(0);
  });
});

test.describe("withdraw or correct a waiting entry (US2)", () => {
  test("a withdrawn directive leaves, the others move up, and both records show the person (scenario 1)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [
      directive("wrong"),
      directive("right"),
      directive("also right"),
    ]);
    await showDetails(page, "Member");

    await line(page, 1)
      .getByRole("button", { name: /^Withdraw/ })
      .click();
    const question = page.getByRole("dialog");
    await expect(question).toContainText(
      `Withdraw place 1, directive from Lead: "wrong"? ${WITHDRAW_QUESTION_END}`,
    );
    await confirmWithdraw(page);

    await expect(lines(page)).toHaveCount(2);
    await expect(line(page, 1)).toContainText("right");
    await expect(line(page, 2)).toContainText("also right");
    expect(await texts(page, MEMBER.id)).toEqual(["right", "also right"]);
    const detail = 'withdrawn by the person: directive "wrong"';
    await expect(actionRecord(page)).toContainText(
      `Withdrew a waiting entry by user. Succeeded. Detail: ${detail}`,
    );
    await showDetails(page, "Lead");
    await expect(actionRecord(page)).toContainText(detail);
  });

  test("an edit keeps place and time, shows the new text, and a stale save from a second window is refused (scenario 2)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("old"), directive("other")]);
    await showDetails(page, "Member");
    await recordSpokenTexts(page);
    const clock = (await line(page, 1).textContent())?.match(/\d\d:\d\d/)?.[0];

    const input = await openEdit(page, 1);
    await input.fill("new");
    await input.press("Enter");

    await expect(line(page, 1)).toContainText("new");
    await expect(line(page, 1)).toContainText(clock ?? "no clock");
    await expect(line(page, 2)).toContainText("other");
    expect(await texts(page, MEMBER.id)).toEqual(["new", "other"]);

    const stale = await openEdit(page, 2);
    const [, secondId] = await entryIds(page, MEMBER.id);
    await page.evaluate(
      ([id, entry]) =>
        window.__mockCore.waiting.editElsewhere(id, entry, "from elsewhere"),
      [MEMBER.id, secondId],
    );
    await stale.fill("mine");
    await stale.press("Enter");

    await expect(
      section(page).getByText("The text was not saved."),
    ).toBeVisible();
    await expect
      .poll(() => spokenTexts(page))
      .toEqual([SAVED_PLACE_ONE, CHANGED]);
    expect(await texts(page, MEMBER.id)).toEqual(["new", "from elsewhere"]);

    await expect(stale).toHaveValue("from elsewhere");
    await stale.fill("mine after all");
    await stale.press("Enter");

    await expect(line(page, 2)).toContainText("mine after all");
    expect(await texts(page, MEMBER.id)).toEqual(["new", "mine after all"]);
  });

  test("a blank text and a text of 8,193 characters are refused with their rule and the old text stays (scenario 3)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("keep")]);
    await showDetails(page, "Member");
    await recordSpokenTexts(page);
    const input = await openEdit(page, 1);

    await input.fill("");
    await input.press("Enter");

    await expect(
      section(page).getByText("The text was not saved."),
    ).toBeVisible();
    await expect(input).toHaveValue("");
    await expect.poll(() => spokenTexts(page)).toEqual([BLANK]);

    await input.fill("a".repeat(TOO_MANY_CHARACTERS));
    await input.press("Enter");

    await expect.poll(() => spokenTexts(page)).toEqual([BLANK, TOO_LONG]);
    expect(await texts(page, MEMBER.id)).toEqual(["keep"]);
  });

  test("a report and an end notice offer only Withdraw (scenario 4)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, LEAD.id, [
      {
        kind: "report",
        reportKind: "done",
        text: "finished",
        sender: { kind: "agent", id: MEMBER.id, name: "Member" },
      },
      {
        kind: "end_notice",
        text: "ended",
        sender: { kind: "agent", id: "agent-temp", name: "Scratch" },
      },
    ]);
    await showDetails(page, "Lead");

    for (const place of [1, 2]) {
      await expect(
        line(page, place).getByRole("button", { name: /^Withdraw/ }),
      ).toBeVisible();
      await expect(
        line(page, place).getByRole("button", { name: /^Edit/ }),
      ).toHaveCount(0);
    }
  });

  test("a scheduled directive is edited for this run only (scenario 5)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [
      {
        kind: "scheduled_directive",
        text: "nightly run",
        sender: FROM_SCHEDULE,
      },
    ]);
    await showDetails(page, "Member");

    const input = await openEdit(page, 1);
    await input.fill("this run only");
    await input.press("Enter");

    await expect(line(page, 1)).toContainText("this run only");
    expect(await texts(page, MEMBER.id)).toEqual(["this run only"]);
    await expect(actionRecord(page)).toContainText(
      `edited by the person: scheduled directive of schedule nightly (${SCHEDULE_SHORT_ID}) from "nightly run" to "this run only"`,
    );
  });

  test("a save after the typing began is refused with that reason and nothing changes (scenario 6)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one")]);
    await showDetails(page, "Member");
    await recordSpokenTexts(page);
    const input = await openEdit(page, 1);

    await page.evaluate(
      (id) => window.__mockCore.waiting.beginTyping(id),
      MEMBER.id,
    );
    await input.fill("two");
    await input.press("Enter");

    await expect.poll(() => spokenTexts(page)).toEqual([TYPING_BEGUN]);
    expect(await texts(page, MEMBER.id)).toEqual(["one"]);
  });

  test("a hold on the office does not refuse a withdraw or an edit (scenario 7)", async ({
    page,
  }) => {
    await openOffice(page, {
      holds: { office: { set_by: "user", since: 1_700_000_000_000 } },
    });
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    const input = await openEdit(page, 2);
    await input.fill("two edited");
    await input.press("Enter");
    await expect(line(page, 2)).toContainText("two edited");
    await withdraw(page, 1);

    await expect(lines(page)).toHaveCount(1);
    expect(await sentEditTexts(page)).toEqual(["two edited"]);
    expect(await sentFields(page, "directive.waiting.withdraw")).toHaveLength(
      1,
    );
    expect(await texts(page, MEMBER.id)).toEqual(["two edited"]);
  });

  test("the confirmation of a temp objective says that the temp then has no job (scenario 8)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [
      { kind: "temp_objective", text: "do the job", sender: FROM_LEAD },
      directive("plain"),
    ]);
    await showDetails(page, "Member");

    await line(page, 1)
      .getByRole("button", { name: /^Withdraw/ })
      .click();
    await expect(page.getByRole("dialog")).toContainText(TEMP_NOTE);
    await page.keyboard.press("Escape");
    await line(page, 2)
      .getByRole("button", { name: /^Withdraw/ })
      .click();

    await expect(page.getByRole("dialog")).not.toContainText(TEMP_NOTE);
  });

  test("a withdrawn scheduled directive is recorded with the schedule's name and short id (scenario 9)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [
      {
        kind: "scheduled_directive",
        text: "nightly run",
        sender: FROM_SCHEDULE,
      },
    ]);
    await showDetails(page, "Member");

    await withdraw(page, 1);

    await expect(section(page).getByText(EMPTY)).toBeVisible();
    await expect(actionRecord(page)).toContainText(
      `withdrawn by the person: scheduled directive of schedule nightly (${SCHEDULE_SHORT_ID}) "nightly run"`,
    );
  });

  test("two directives with the same text: the second is withdrawn, the first stays (scenario 10)", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("same"), directive("same")]);
    await showDetails(page, "Member");
    const [first] = await entryIds(page, MEMBER.id);

    await withdraw(page, 2);

    await expect(lines(page)).toHaveCount(1);
    expect(await entryIds(page, MEMBER.id)).toEqual([first]);
  });
});

test.describe("the keyboard and the screen reader (SC-005)", () => {
  test("a person reads, withdraws, and edits in 3 agents with no pointer action", async ({
    page,
  }) => {
    const names = ["Ada", "Bo", "Cy"];
    const agents = names.map((name) => agent(`agent-${name}`, name));
    await installMockCore(page, {
      initialState: { status: "connected" },
      office: { agents },
    });
    await page.goto("/");
    await openView(page, "Organization");
    for (const member of agents) {
      await fill(page, member.id, [directive("wrong"), directive("right")]);
    }
    await page.evaluate(() => {
      const pointerCount = { value: 0 };
      (
        window as unknown as { pointerCount: typeof pointerCount }
      ).pointerCount = pointerCount;
      for (const type of ["pointerdown", "mousedown"]) {
        document.addEventListener(type, () => pointerCount.value++, true);
      }
    });

    for (const member of agents) {
      await agentTreeRow(page, member.name).focus();
      await page.keyboard.press("Enter");
      await agentRegion(page).getByRole("tab", { name: "Details" }).focus();
      await page.keyboard.press("Enter");
      await expect(lines(page)).toHaveCount(2);
      await expect(line(page, 1)).toHaveAccessibleName(
        /^Place 1, directive, from Lead, \d+ min ago, the agent works on a turn$/,
      );

      await tabTo(
        page,
        line(page, 1).getByRole("button", { name: /^Withdraw/ }),
      );
      await page.keyboard.press("Enter");
      await expect(page.getByRole("dialog")).toBeVisible();
      // Cancel takes the first focus; Withdraw sits before it.
      await page.keyboard.press("Shift+Tab");
      await page.keyboard.press("Enter");

      await expect(lines(page)).toHaveCount(1);
      await expect(
        line(page, 1).getByRole("button", { name: /^Withdraw/ }),
      ).toBeFocused();
      await page.keyboard.press("Tab");
      await expect(
        line(page, 1).getByRole("button", { name: /^Edit/ }),
      ).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(field(page, 1)).toBeFocused();
      await page.keyboard.press("Control+A");
      await page.keyboard.type("corrected");
      await page.keyboard.press("Enter");

      await expect(line(page, 1)).toContainText("corrected");
      await expect(
        line(page, 1).getByRole("button", { name: /^Edit/ }),
      ).toBeFocused();
      expect(await texts(page, member.id)).toEqual(["corrected"]);
    }

    const pointerActions = await page.evaluate(
      () =>
        (window as unknown as { pointerCount: { value: number } }).pointerCount
          .value,
    );
    expect(pointerActions).toBe(0);
  });

  test("each of 10 lines is named with its place, kind, sender, age, and reason", async ({
    page,
  }) => {
    await openOffice(page);
    const person = { kind: "person", id: null, name: "" };
    const office = { kind: "office", id: null, name: "" };
    const seeds: WaitingSeed[] = [
      directive("one"),
      { text: "two", sender: person },
      {
        kind: "task_directive",
        taskId: "T-12",
        taskName: "fix",
        text: "three",
        sender: FROM_LEAD,
      },
      {
        kind: "report",
        reportKind: "question",
        text: "four",
        sender: FROM_LEAD,
      },
      { kind: "temp_objective", text: "five", sender: office },
      { kind: "end_notice", text: "six", sender: FROM_LEAD },
      { kind: "scheduled_directive", text: "seven", sender: FROM_SCHEDULE },
      directive("eight"),
      directive("nine"),
      directive("ten"),
    ];
    const expectedKinds = [
      ["directive", "Lead"],
      ["directive", "the person"],
      ["task directive T-12", "Lead"],
      ["report (question)", "Lead"],
      ["temp objective", "the office"],
      ["end notice", "Lead"],
      ["scheduled directive", "nightly"],
      ["directive", "Lead"],
      ["directive", "Lead"],
      ["directive", "Lead"],
    ];
    await fill(page, MEMBER.id, seeds);
    await showDetails(page, "Member");

    await expect(lines(page)).toHaveCount(seeds.length);
    for (const [index, [kind, sender]] of expectedKinds.entries()) {
      const place = index + 1;
      const reason =
        place === 1
          ? WORKING_ON_TURN
          : `waits behind ${place - 1} ${place === 2 ? "entry" : "entries"}`;
      await expect(line(page, place)).toHaveAccessibleName(
        `Place ${place}, ${kind}, from ${sender}, 1 min ago, ${reason}`,
      );
    }
  });

  test("when the focused line leaves, focus moves to the next line, or to the heading when none follows", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    await line(page, 1)
      .getByRole("button", { name: /^Withdraw/ })
      .focus();
    await page.keyboard.press("Enter");
    await confirmWithdraw(page);

    await expect(lines(page)).toHaveCount(1);
    await expect(
      line(page, 1).getByRole("button", { name: /^Withdraw/ }),
    ).toBeFocused();

    await withdraw(page, 1);

    await expect(section(page).getByText(EMPTY)).toBeVisible();
    await expect(heading(page)).toBeFocused();
  });

  test("when the office begins typing the focused line, focus stays on that line", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    await line(page, 1)
      .getByRole("button", { name: /^Withdraw/ })
      .focus();
    await page.evaluate(
      (id) => window.__mockCore.waiting.beginTyping(id),
      MEMBER.id,
    );

    await expect(
      line(page, 1).getByRole("button", { name: /^Withdraw/ }),
    ).toHaveCount(0);
    await expect(
      line(page, 1).getByRole("button", { name: SHOW_WHOLE_TEXT }),
    ).toBeFocused();
  });

  test("when the office takes the focused line, focus moves to the same action of the next line", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    await line(page, 1).getByRole("button", { name: /^Edit/ }).focus();
    await page.evaluate((id) => window.__mockCore.waiting.take(id), MEMBER.id);

    await expect(lines(page)).toHaveCount(1);
    await expect(
      line(page, 1).getByRole("button", { name: /^Edit/ }),
    ).toBeFocused();
  });

  test("focus that left the list for another control stays out when the list changes", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one"), directive("two")]);
    await showDetails(page, "Member");

    await line(page, 1)
      .getByRole("button", { name: /^Withdraw/ })
      .focus();
    await agentRegion(page).getByRole("tab", { name: "Details" }).focus();
    // A click on a blank part of the page leaves focus on the page itself.
    await page.evaluate(() => (document.activeElement as HTMLElement).blur());
    await fill(page, MEMBER.id, [directive("three")]);

    await expect(lines(page)).toHaveCount(3);
    expect(
      await page.evaluate(() => document.activeElement === document.body),
    ).toBe(true);
  });

  test("a status update of the agent leaves an open edit field as it is", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one")]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);
    await input.fill("half typed");

    await page.evaluate(
      (id) => window.__mockCore.setAgentStatus(id, "idle"),
      MEMBER.id,
    );
    await page.evaluate(
      (id) => window.__mockCore.setAgentStatus(id, "working"),
      MEMBER.id,
    );

    await expect(input).toBeFocused();
    await expect(input).toHaveValue("half typed");
    await expect(
      section(page).getByText("Loading waiting entries"),
    ).toHaveCount(0);
    await input.press("Enter");
    await expect(line(page, 1)).toContainText("half typed");
  });

  test("only refusals and the person's own results are announced", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("one")]);
    await showDetails(page, "Member");
    await recordSpokenTexts(page);

    await fill(page, MEMBER.id, [directive("two")]);
    await page.evaluate(
      (id) => window.__mockCore.waiting.beginTyping(id),
      MEMBER.id,
    );
    await expect(line(page, 1)).toContainText("being typed");
    await page.evaluate((id) => window.__mockCore.waiting.take(id), MEMBER.id);
    await expect(lines(page)).toHaveCount(1);
    expect(await spokenTexts(page)).toEqual([]);

    await withdraw(page, 1);

    expect(await spokenTexts(page)).toEqual([
      "Withdrawn: place 1, directive from Lead.",
    ]);
  });
});

test.describe("the edit field guards what enters it", () => {
  test.beforeEach(async ({ context }) => {
    await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  });

  test("a real paste with a line break inserts nothing and the field names it; a one-line paste inserts", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("start")]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);
    await setClipboard(page, "one\ntwo");

    await page.keyboard.press("End");
    await page.keyboard.press("Control+V");

    await expect(input).toHaveValue("start");
    await expect(section(page).getByText(LINE_BREAK_MESSAGE)).toBeVisible();
    await expect(input).toHaveAccessibleDescription(
      new RegExp(LINE_BREAK_MESSAGE),
    );

    await setClipboard(page, " tail");
    await page.keyboard.press("Control+V");

    await expect(input).toHaveValue("start tail");
  });

  test("a drop with a line break inserts nothing", async ({ page }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("start")]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);

    await dropText(page, input, "one\ntwo");

    await expect(input).toHaveValue("start");
    await expect(section(page).getByText(LINE_BREAK_MESSAGE)).toBeVisible();
  });

  test("a paste and a drop whose events never reach the field are stopped by the beforeinput fallback", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("start")]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);
    await page.evaluate(() => {
      for (const type of ["paste", "drop"]) {
        window.addEventListener(
          type,
          (event) => event.stopImmediatePropagation(),
          true,
        );
      }
    });
    await setClipboard(page, "one\ntwo");
    await page.keyboard.press("End");

    await page.keyboard.press("Control+V");

    await expect(input).toHaveValue("start");
    await expect(section(page).getByText(LINE_BREAK_MESSAGE)).toBeVisible();

    await input.press("a");
    await expect(section(page).getByText(LINE_BREAK_MESSAGE)).toHaveCount(0);
    await dropText(page, input, "three\nfour");

    await expect(input).toHaveValue("starta");
    await expect(section(page).getByText(LINE_BREAK_MESSAGE)).toBeVisible();
  });

  test("a real U+202E never stays in the field, by paste, by drop, or by an input event", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive("start")]);
    await showDetails(page, "Member");
    await recordSpokenTexts(page);
    const input = await openEdit(page, 1);
    const inserts = [
      async () => {
        await setClipboard(page, `a${BIDI_OVERRIDE}b`);
        await page.keyboard.press("End");
        await page.keyboard.press("Control+V");
      },
      () => dropText(page, input, `c${BIDI_OVERRIDE}d`),
      () =>
        input.evaluate((element: HTMLInputElement) => {
          element.value = `${element.value}e\u202Ef`;
          element.dispatchEvent(
            new InputEvent("input", { bubbles: true, inputType: "insertText" }),
          );
        }),
    ];
    const expectedField = [
      `starta${BIDI_ESCAPE}b`,
      `starta${BIDI_ESCAPE}bc${BIDI_ESCAPE}d`,
      `starta${BIDI_ESCAPE}bc${BIDI_ESCAPE}de${BIDI_ESCAPE}f`,
    ];

    for (const [index, insert] of inserts.entries()) {
      await insert();
      await expect(input).toHaveValue(expectedField[index]);
      expect(await input.inputValue()).not.toContain(BIDI_OVERRIDE);
    }

    expect(await spokenTexts(page)).toEqual([DIRECTION_ENTERED]);
    await input.press("Enter");
    await expect(line(page, 1)).toContainText("start");
    expect(await sentEditTexts(page)).toEqual([
      `starta${BIDI_OVERRIDE}bc${BIDI_OVERRIDE}de${BIDI_OVERRIDE}f`,
    ]);
  });

  test("a paste in escaped mode inserts the load form of the text", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive(`x${BIDI_OVERRIDE}y`)]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);
    await expect(input).toHaveValue(`x${BIDI_ESCAPE}y`);
    await setClipboard(page, "\\\\server");

    await page.keyboard.press("End");
    await page.keyboard.press("Control+V");

    await expect(input).toHaveValue(`x${BIDI_ESCAPE}y\\\\\\\\server`);
    await input.press("Enter");
    expect(await sentEditTexts(page)).toEqual([`x${BIDI_OVERRIDE}y\\\\server`]);
  });

  test("a paste in escaped mode whose event never reaches the field inserts the load form through the beforeinput fallback", async ({
    page,
  }) => {
    await openOffice(page);
    await fill(page, MEMBER.id, [directive(`x${BIDI_OVERRIDE}y`)]);
    await showDetails(page, "Member");
    const input = await openEdit(page, 1);
    await page.evaluate(() =>
      window.addEventListener(
        "paste",
        (event) => event.stopImmediatePropagation(),
        true,
      ),
    );
    await setClipboard(page, "\\\\server");

    await page.keyboard.press("End");
    await page.keyboard.press("Control+V");

    await expect(input).toHaveValue(`x${BIDI_ESCAPE}y\\\\\\\\server`);
    await input.press("Enter");
    expect(await sentEditTexts(page)).toEqual([`x${BIDI_OVERRIDE}y\\\\server`]);
  });
});
