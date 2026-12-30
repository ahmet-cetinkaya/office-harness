// SPDX-License-Identifier: AGPL-3.0-or-later

// 0073: the CEO guide card of Settings: the read-only guide with its source,
// the approval before an edit, the rules of a save, the reset, and the note
// of a newer default guide.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type CeoGuideOptions,
  type OfficeSeed,
} from "./support/mock-core";
import { navigationRow, openAgentTab, openView } from "./support/navigation";
import { agent, agentRegion, agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const DEFAULT_TEXT = "The default CEO guide.\n\nIt teaches the office.";
const CUSTOM_TEXT = "My own guide for this office.";
const NEAR_LIMIT_LENGTH = 3801;
const MAX_LENGTH = 4000;
const RULES = {
  tooLong: "A guide has at most 4,000 characters",
  control: "A guide holds line breaks and no other control character",
  blank: "A guide cannot be blank",
};

async function openCard(
  page: Page,
  ceoGuide: CeoGuideOptions = { defaultText: DEFAULT_TEXT },
): Promise<Locator> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    ceoGuide: { defaultText: DEFAULT_TEXT, ...ceoGuide },
  });
  await page.goto("/");
  await navigationRow(page, "Settings").focus();
  await page.keyboard.press("Enter");
  return page.getByRole("region", { name: "CEO guide", exact: true });
}

function guideText(card: Locator): Locator {
  return card.getByRole("textbox", { name: "CEO guide" });
}

async function sentGuideKinds(page: Page): Promise<string[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter((call) => String(call.args.kind ?? "").startsWith("ceo_guide."))
    .map((call) => String(call.args.kind));
}

async function approveEdit(page: Page, card: Locator): Promise<void> {
  await card.getByRole("button", { name: "Edit" }).click();
  await page.getByRole("button", { name: "I understand, edit" }).click();
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

test("the guide is the second card of the Agents group, after the Setup guide, read-only, with its source and Reset off", async ({
  page,
}) => {
  const card = await openCard(page);
  const agents = page.getByRole("region", { name: "Agents", exact: true });
  await expect(agents.getByRole("region").nth(1)).toHaveAccessibleName(
    "CEO guide",
  );
  await expect(card.getByText("Source: Default")).toBeVisible();
  await expect(guideText(card)).toHaveValue(DEFAULT_TEXT);
  await expect(guideText(card)).not.toBeEditable();
  await expect(
    card.getByRole("button", { name: "Reset to default" }),
  ).toBeDisabled();
  await expect(
    card.getByText("The guide is already the default"),
  ).toBeVisible();
  await expect(
    card.getByRole("button", { name: "Reset to default" }),
  ).toHaveAccessibleDescription("The guide is already the default");
});

test("the text is editable in 0 cases before the approval and in 1 of 1 after it (SC-003)", async ({
  page,
}) => {
  const card = await openCard(page);
  const edit = card.getByRole("button", { name: "Edit" });

  await edit.click();
  const dialog = page.getByRole("dialog", { name: "Edit the CEO guide?" });
  await expect(dialog).toContainText(
    "A wrong edit can make every CEO misread the office.",
  );
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  await expect(guideText(card)).not.toBeEditable();

  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toBeHidden();
  await expect(guideText(card)).not.toBeEditable();
  await expect(edit).toBeFocused();

  await edit.click();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(guideText(card)).not.toBeEditable();

  await edit.click();
  await expect(dialog).toBeVisible();
  await page.getByRole("button", { name: "I understand, edit" }).click();
  await expect(guideText(card)).toBeEditable();
  await expect(guideText(card)).toBeFocused();
});

test("a cancelled edit drops the approval, so the next Edit asks again", async ({
  page,
}) => {
  const card = await openCard(page);
  await approveEdit(page, card);
  await guideText(card).fill("Half done.");
  await card.getByRole("button", { name: "Cancel" }).click();
  await expect(guideText(card)).not.toBeEditable();
  await expect(guideText(card)).toHaveValue(DEFAULT_TEXT);
  await card.getByRole("button", { name: "Edit" }).click();
  await expect(
    page.getByRole("dialog", { name: "Edit the CEO guide?" }),
  ).toBeVisible();
  expect(await sentGuideKinds(page)).toEqual(["ceo_guide.get"]);
});

test("Save is off until the text differs, so a click never makes the default guide custom", async ({
  page,
}) => {
  const card = await openCard(page);
  await approveEdit(page, card);
  const save = card.getByRole("button", { name: "Save" });
  await expect(save).toBeDisabled();
  await guideText(card).fill(CUSTOM_TEXT);
  await expect(save).toBeEnabled();
  await guideText(card).fill(DEFAULT_TEXT);
  await expect(save).toBeDisabled();
});

test("a valid save makes the guide custom, shows its length, and asks again for the next edit", async ({
  page,
}) => {
  const card = await openCard(page);
  await approveEdit(page, card);
  await guideText(card).fill(CUSTOM_TEXT);
  await expect(card.getByText(`${CUSTOM_TEXT.length} of 4,000`)).toBeVisible();
  await card.getByRole("button", { name: "Save" }).click();

  await expect(
    card.getByText(`Source: Custom, ${CUSTOM_TEXT.length} of 4,000 characters`),
  ).toBeVisible();
  await expect(guideText(card)).toHaveValue(CUSTOM_TEXT);
  await expect(guideText(card)).not.toBeEditable();
  await expect(
    card.getByRole("button", { name: "Reset to default" }),
  ).toBeEnabled();
  await expect(card.getByRole("button", { name: "Edit" })).toBeFocused();
  expect(await sentGuideKinds(page)).toEqual([
    "ceo_guide.get",
    "ceo_guide.save",
  ]);

  await card.getByRole("button", { name: "Edit" }).click();
  await expect(
    page.getByRole("dialog", { name: "Edit the CEO guide?" }),
  ).toBeVisible();
});

test("5 refused drafts name their rule, turn Save off, and keep the earlier guide (SC-005)", async ({
  page,
}) => {
  const card = await openCard(page);
  await approveEdit(page, card);
  const save = card.getByRole("button", { name: "Save" });
  const drafts: [string, string][] = [
    ["a".repeat(MAX_LENGTH + 1), RULES.tooLong],
    ["a\u0001b", RULES.control],
    ["a\u007Fb", RULES.control],
    ["a\u0085b", RULES.control],
    ["   \n  ", RULES.blank],
  ];
  for (const [draft, rule] of drafts) {
    await guideText(card).fill(draft);
    await expect(
      card.getByRole("alert").filter({ hasText: rule }),
    ).toBeVisible();
    await expect(save).toBeDisabled();
  }
  await card.getByRole("button", { name: "Cancel" }).click();
  await expect(guideText(card)).toHaveValue(DEFAULT_TEXT);
  expect(await sentGuideKinds(page)).toEqual(["ceo_guide.get"]);
});

test("a refusal of the office keeps the text and names the rule; a failed save names the reason", async ({
  page,
}) => {
  const card = await openCard(page, { saveRefusal: RULES.blank });
  await approveEdit(page, card);
  await guideText(card).fill("Text the office refuses.");
  await card.getByRole("button", { name: "Save" }).click();
  await expect(
    card.getByRole("alert").filter({ hasText: RULES.blank }),
  ).toBeVisible();
  await expect(guideText(card)).toHaveValue("Text the office refuses.");
  await expect(guideText(card)).toBeEditable();

  const busy = await openCard(page, {
    saveFailure: { code: "failed", message: "The office is busy." },
  });
  await approveEdit(page, busy);
  await guideText(busy).fill("Text.");
  await busy.getByRole("button", { name: "Save" }).click();
  await expect(
    busy.getByRole("alert").filter({ hasText: "The office is busy." }),
  ).toBeVisible();
  await expect(busy.getByText("Source: Default")).toBeVisible();
});

test("Reset asks first: Cancel keeps the custom guide, Reset restores the default (SC-004)", async ({
  page,
}) => {
  const card = await openCard(page, { customText: CUSTOM_TEXT });
  await expect(
    card.getByText(`Source: Custom, ${CUSTOM_TEXT.length} of 4,000 characters`),
  ).toBeVisible();
  const reset = card.getByRole("button", { name: "Reset to default" });

  await reset.click();
  const dialog = page.getByRole("dialog", { name: "Reset the CEO guide?" });
  await expect(dialog).toContainText(
    "Every CEO gets the default guide at its next briefing update.",
  );
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(guideText(card)).toHaveValue(CUSTOM_TEXT);

  await reset.click();
  await dialog.getByRole("button", { name: "Reset" }).click();
  await expect(card.getByText("Source: Default")).toBeVisible();
  await expect(guideText(card)).toHaveValue(DEFAULT_TEXT);
  await expect(reset).toBeDisabled();
  expect(await sentGuideKinds(page)).toEqual([
    "ceo_guide.get",
    "ceo_guide.reset",
  ]);
});

test("a failed reset names the reason and keeps the custom guide", async ({
  page,
}) => {
  const card = await openCard(page, {
    customText: CUSTOM_TEXT,
    resetFailure: { code: "failed", message: "The office is busy." },
  });
  await card.getByRole("button", { name: "Reset to default" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Reset" }).click();
  await expect(
    card.getByRole("alert").filter({ hasText: "The office is busy." }),
  ).toBeVisible();
  await expect(guideText(card)).toHaveValue(CUSTOM_TEXT);
});

test("a newer default shows its note beside a custom guide, can be read, and is gone after a save", async ({
  page,
}) => {
  const card = await openCard(page, {
    customText: CUSTOM_TEXT,
    hasNewerDefault: true,
  });
  await expect(card.getByText("A newer default guide exists.")).toBeVisible();
  await card.getByRole("button", { name: "Read it" }).click();
  const dialog = page.getByRole("dialog", { name: "The newer default guide" });
  const defaultText = dialog.getByRole("textbox", {
    name: "The newer default guide",
  });
  await expect(defaultText).toHaveValue(DEFAULT_TEXT);
  await expect(defaultText).not.toBeEditable();
  await dialog.getByRole("button", { name: "Done" }).click();
  await expect(guideText(card)).toHaveValue(CUSTOM_TEXT);

  await approveEdit(page, card);
  // The own text stays as it is: a save is the answer to the note.
  await card.getByRole("button", { name: "Save" }).click();
  await expect(
    card.getByText("Source: Custom", { exact: false }),
  ).toBeVisible();
  await expect(card.getByText("A newer default guide exists.")).toBeHidden();
});

test("a failed read shows the reason and offers Try again", async ({
  page,
}) => {
  const card = await openCard(page, {
    getFailure: { code: "failed", message: "The office is not ready." },
  });
  await expect(
    card.getByRole("alert").filter({ hasText: "The office is not ready." }),
  ).toBeVisible();
  await card.getByRole("button", { name: "Try again" }).click();
  await expect(
    card.getByRole("alert").filter({ hasText: "The office is not ready." }),
  ).toBeVisible();
  expect(await sentGuideKinds(page)).toEqual([
    "ceo_guide.get",
    "ceo_guide.get",
  ]);
});

test("the whole flow works by keyboard, the count is spoken near the limit, and every state passes the accessibility check", async ({
  page,
}) => {
  // Slow on a loaded machine: 6 accessibility scans.
  test.slow();
  const card = await openCard(page);
  await expectNoSeriousViolations(page);

  await card.getByRole("button", { name: "Edit" }).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("button", { name: "Cancel" })).toBeFocused();
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Shift+Tab");
  await expect(
    page.getByRole("button", { name: "I understand, edit" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(guideText(card)).toBeFocused();
  const spoken = card.getByRole("status").filter({ hasText: "near the limit" });
  await guideText(card).fill("a".repeat(NEAR_LIMIT_LENGTH - 1));
  await expect(spoken).toHaveCount(0);
  await guideText(card).fill("a".repeat(NEAR_LIMIT_LENGTH));
  await expect(spoken).toHaveCount(1);
  await expect(
    card.getByText(`${NEAR_LIMIT_LENGTH.toLocaleString("en-US")} of 4,000`),
  ).toBeVisible();
  await expectNoSeriousViolations(page);

  await guideText(card).fill("a".repeat(MAX_LENGTH + 1));
  await expectNoSeriousViolations(page);
  await guideText(card).fill("Typed by keyboard.");
  await card.getByRole("button", { name: "Save" }).focus();
  await page.keyboard.press("Enter");
  await expect(
    card.getByText("Source: Custom", { exact: false }),
  ).toBeVisible();
  await expectNoSeriousViolations(page);

  await card.getByRole("button", { name: "Reset to default" }).focus();
  await page.keyboard.press("Enter");
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Escape");
  await expect(guideText(card)).toHaveValue("Typed by keyboard.");
});

test("the Details tab of a CEO shows the guide inside its briefing, and names a cut guide", async ({
  page,
}) => {
  const facts = "You are Ada, the CEO of no team.";
  const office: OfficeSeed = {
    agents: [agent("agent-ada", "Ada", "stopped")],
    briefings: {
      "agent-ada": {
        state: "briefed",
        text: `${facts}\n${DEFAULT_TEXT}`,
        way: "first_prompt",
        given_at: 1_700_000_000_000,
        cut_parts: ["persona", "guide"],
      },
    },
  };
  await installMockCore(page, {
    initialState: { status: "connected" },
    office,
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Details");

  const section = agentRegion(page).getByRole("region", {
    name: "Briefing",
    exact: true,
  });
  const text = await section
    .getByRole("textbox", { name: "Briefing text" })
    .evaluate((element) => element.textContent);
  expect(text).toBe(`${facts}\n${DEFAULT_TEXT}`);
  await expect(
    section.getByText("The briefing was shortened: persona, guide"),
  ).toBeVisible();
});
