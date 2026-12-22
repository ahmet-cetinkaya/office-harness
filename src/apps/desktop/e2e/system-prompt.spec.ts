// SPDX-License-Identifier: AGPL-3.0-or-later

// 0079: the System prompt field group of the Settings tab: the text of the
// role with its source, Expert mode with its warning, the rules of a save,
// and Restore default. The mock core keeps the rules as the server does.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  countRequests,
  ROLE_TEXTS,
  type MockCoreOptions,
  type OfficeSeed,
} from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const ADA = "agent-ada";
const LEE = "agent-lee";
const BO = "agent-bo";
const CUSTOM_TEXT = "Answer in one line.\nAsk before you delete.";
const MAX_LENGTH = 4000;
const NEAR_LIMIT = 3800;
const RULES = {
  tooLong: "A system prompt has at most 4,000 characters",
  control: "A system prompt holds line breaks and no other control character",
  blank: "A system prompt must not be blank; restore the default instead",
};
const BUSY = { code: "failed", message: "The office is busy." };

const OFFICE: OfficeSeed = {
  agents: [
    agent(ADA, "Ada", "stopped"),
    agent(LEE, "Lee", "stopped"),
    agent(BO, "Bo", "stopped"),
  ],
  hierarchy: {
    ceo: { id: ADA, role: "ceo" },
    teams: [
      {
        id: "team-web",
        name: "Web",
        project_id: null,
        created_at: 1,
        lead: { id: LEE, role: "lead" },
        members: [{ id: BO, role: "member" }],
      },
    ],
    unassigned: [],
  },
};

const group = (page: Page): Locator =>
  agentRegion(page).getByRole("region", { name: "System prompt" });
const text = (page: Page): Locator =>
  group(page).getByRole("textbox", { name: "System prompt" });
const expertMode = (page: Page): Locator =>
  group(page).getByRole("switch", { name: "Expert mode" });
const button = (page: Page, name: string): Locator =>
  group(page).getByRole("button", { name, exact: true });
const warning = (page: Page): Locator =>
  page.getByRole("dialog", { name: /^Turn on Expert mode for / });
const restoreQuestion = (page: Page): Locator =>
  page.getByRole("dialog", { name: /^Restore the default system prompt of / });

async function showSettings(page: Page, name: string): Promise<void> {
  await openView(page, "Organization");
  await agentTreeRow(page, name).click();
  await openAgentTab(page, "Settings");
}

async function openSettings(
  page: Page,
  name = "Bo",
  office: Partial<OfficeSeed> = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await openWindow(page, { ...OFFICE, ...office }, options);
  await showSettings(page, name);
}

async function turnOnExpertMode(page: Page): Promise<void> {
  await expertMode(page).click();
  await warning(page)
    .getByRole("button", { name: "Turn on Expert mode" })
    .click();
  await expect(text(page)).toBeEditable();
}

test("the text of each role shows disabled below the persona, with its source and length", async ({
  page,
}) => {
  await openSettings(page, "Ada");
  for (const [name, roleText] of [
    ["Ada", ROLE_TEXTS.ceo],
    ["Lee", ROLE_TEXTS.lead],
    ["Bo", ROLE_TEXTS.member],
  ]) {
    await showSettings(page, name);
    await expect(text(page)).toHaveValue(roleText);
    await expect(text(page)).toBeDisabled();
    await expect(text(page)).not.toBeEditable();
    await expect(
      group(page).getByText(
        `Source: Default, ${roleText.length} of 4,000 characters`,
      ),
    ).toBeVisible();
  }
  await expect(expertMode(page)).not.toBeChecked();
  await expect(group(page).getByText("Expert mode is off")).toBeVisible();
  await expect(expertMode(page)).toHaveAccessibleDescription(
    "Expert mode is off Turn on Expert mode to edit this text",
  );
  await expect(button(page, "Restore default")).toBeDisabled();
  await expect(button(page, "Restore default")).toHaveAccessibleDescription(
    "The text is already the default",
  );
  await expect(button(page, "Save system prompt")).toHaveCount(0);

  const persona = agentRegion(page).getByRole("textbox", { name: "Persona" });
  const personaBox = await persona.boundingBox();
  const textBox = await text(page).boundingBox();
  expect(textBox?.y).toBeGreaterThan(personaBox?.y ?? Infinity);
});

test("a cancelled warning keeps Expert mode off, and a confirmed one lets the person edit and save (US2)", async ({
  page,
}) => {
  await openSettings(page);

  await expertMode(page).click();
  await expect(warning(page)).toContainText("misread its role or the office");
  await expect(warning(page)).toContainText("The office facts stay");
  await expect(
    warning(page).getByRole("button", { name: "Cancel" }),
  ).toBeFocused();
  await expect(expertMode(page)).not.toBeChecked();
  await warning(page).getByRole("button", { name: "Cancel" }).click();
  await expect(warning(page)).toBeHidden();
  await expect(expertMode(page)).not.toBeChecked();
  await expect(expertMode(page)).toBeFocused();
  await expertMode(page).click();
  await page.keyboard.press("Escape");
  await expect(expertMode(page)).not.toBeChecked();
  await expect(text(page)).not.toBeEditable();
  expect(await countRequests(page, "agent.expert_mode.set")).toBe(0);

  await turnOnExpertMode(page);
  await expect(expertMode(page)).toBeChecked();
  await expect(group(page).getByText("Expert mode is on")).toBeVisible();
  await expect(text(page)).toBeFocused();
  await expect(text(page)).toHaveValue(ROLE_TEXTS.member);

  await text(page).fill(CUSTOM_TEXT);
  await expect(
    group(page).getByText(`${CUSTOM_TEXT.length} of 4,000 characters`, {
      exact: true,
    }),
  ).toBeVisible();
  await button(page, "Save system prompt").click();
  await expect(
    group(page).getByText(
      `Source: Custom, ${CUSTOM_TEXT.length} of 4,000 characters`,
    ),
  ).toBeVisible();
  await expect(button(page, "Cancel")).toBeDisabled();

  await openAgentTab(page, "Details");
  await expect(
    agentRegion(page).getByRole("textbox", { name: "Briefing text" }),
  ).toHaveText(`${CUSTOM_TEXT}\nYou are Bo.`);
});

test("Expert mode of one agent changes no other agent (SC-003)", async ({
  page,
}) => {
  await openSettings(page);
  await turnOnExpertMode(page);
  for (const other of ["Ada", "Lee"]) {
    await showSettings(page, other);
    await expect(expertMode(page)).not.toBeChecked();
    await expect(text(page)).not.toBeEditable();
  }
  await showSettings(page, "Bo");
  await expect(expertMode(page)).toBeChecked();
});

test("turning Expert mode off asks nothing and keeps the custom text in use, disabled", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { customText: CUSTOM_TEXT, isExpertMode: true } },
  });
  await expertMode(page).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(expertMode(page)).not.toBeChecked();
  await expect(text(page)).toBeDisabled();
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
  await expect(group(page).getByText("Source: Custom")).toBeVisible();
});

test("Restore default names the agent and its role, works with Expert mode off, and a cancel keeps the text (US3)", async ({
  page,
}) => {
  await openSettings(page, "Lee", {
    systemPrompts: { [LEE]: { customText: CUSTOM_TEXT } },
  });
  await expect(expertMode(page)).not.toBeChecked();

  await button(page, "Restore default").click();
  await expect(restoreQuestion(page)).toContainText("Lee (team lead)");
  const cancel = restoreQuestion(page).getByRole("button", { name: "Cancel" });
  await expect(cancel).toBeFocused();
  await cancel.click();
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
  expect(await countRequests(page, "agent.system_prompt.restore")).toBe(0);

  await button(page, "Restore default").click();
  await restoreQuestion(page)
    .getByRole("button", { name: "Restore default" })
    .click();
  await expect(text(page)).toHaveValue(ROLE_TEXTS.lead);
  await expect(group(page).getByText("Source: Default")).toBeVisible();
  await expect(button(page, "Restore default")).toBeDisabled();
  await expect(text(page)).toBeFocused();
});

test("5 refused texts name their rule and turn Save off, 4,000 characters are kept, and Cancel brings the text back (SC-004)", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  for (const [refused, rule] of [
    ["a".repeat(MAX_LENGTH + 1), RULES.tooLong],
    ["a\u0001b", RULES.control],
    ["a\u007Fb", RULES.control],
    ["a\u0085b", RULES.control],
    ["\n\n", RULES.blank],
  ]) {
    await text(page).fill(refused);
    await expect(
      group(page).getByRole("alert").filter({ hasText: rule }),
    ).toBeVisible();
    await expect(text(page)).toHaveAccessibleDescription(new RegExp(rule));
    await expect(text(page)).toHaveValue(refused);
    await expect(button(page, "Save system prompt")).toBeDisabled();
  }
  await button(page, "Cancel").click();
  await expect(text(page)).toHaveValue(ROLE_TEXTS.member);
  await expect(text(page)).toBeFocused();
  expect(await countRequests(page, "agent.system_prompt.set")).toBe(0);

  await text(page).fill("a".repeat(MAX_LENGTH));
  await button(page, "Save system prompt").click();
  await expect(
    group(page).getByText("Source: Custom, 4,000 of 4,000 characters"),
  ).toBeVisible();
});

test("a save that the office refuses because Expert mode went off keeps the text and names the reason", async ({
  page,
}) => {
  const reason = "Expert mode is off for this agent";
  await openSettings(
    page,
    "Bo",
    { systemPrompts: { [BO]: { isExpertMode: true } } },
    {
      systemPromptFailures: {
        "agent.system_prompt.set": { code: "refused", message: reason },
      },
    },
  );
  await text(page).fill(CUSTOM_TEXT);
  await button(page, "Save system prompt").click();
  await expect(
    group(page).getByRole("alert").filter({ hasText: reason }),
  ).toBeVisible();
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
  await expect(group(page).getByText("Source: Default")).toBeVisible();
});

test("Expert mode that goes off in another window disables the text and loses no typed word", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  await text(page).fill(CUSTOM_TEXT);
  await page.evaluate(
    (id) => window.__mockCore.setSystemPrompt(id, { isExpertMode: false }),
    BO,
  );
  await expect(expertMode(page)).not.toBeChecked();
  await expect(text(page)).not.toBeEditable();
  await expect(text(page)).toHaveValue(ROLE_TEXTS.member);

  await turnOnExpertMode(page);
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
});

test("a failed switch and a failed restore show an error and change nothing", async ({
  page,
}) => {
  await openSettings(
    page,
    "Bo",
    { systemPrompts: { [BO]: { customText: CUSTOM_TEXT } } },
    {
      systemPromptFailures: {
        "agent.expert_mode.set": BUSY,
        "agent.system_prompt.restore": BUSY,
      },
    },
  );
  await expertMode(page).click();
  await warning(page)
    .getByRole("button", { name: "Turn on Expert mode" })
    .click();
  await expect(group(page).getByRole("alert")).toHaveText(
    "Expert mode was not changed. The office is busy.",
  );
  await expect(expertMode(page)).not.toBeChecked();

  await button(page, "Restore default").click();
  await restoreQuestion(page)
    .getByRole("button", { name: "Restore default" })
    .click();
  await expect(group(page).getByRole("alert")).toHaveText(
    "The default text was not restored. The office is busy.",
  );
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
});

test("a failed read says so, and Retry reads the text", async ({ page }) => {
  await openSettings(
    page,
    "Bo",
    {},
    { systemPromptFailures: { "agent.system_prompt.get": BUSY } },
  );
  await expect(group(page).getByRole("alert")).toHaveText(
    "The system prompt could not be read. The office is busy.",
  );
  await expect(text(page)).toHaveCount(0);
  await page.evaluate(() => window.__mockCore.clearSystemPromptFailures());
  await button(page, "Retry").click();
  await expect(text(page)).toHaveValue(ROLE_TEXTS.member);
  await expect(group(page).getByRole("alert")).toHaveCount(0);
});

test("an unsaved text asks before the person leaves the tab", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  await text(page).fill(CUSTOM_TEXT);
  await openAgentTab(page, "Details");
  const question = page.getByRole("dialog");
  await expect(question).toBeVisible();
  await question.getByRole("button", { name: "Cancel" }).click();
  await expect(text(page)).toHaveValue(CUSTOM_TEXT);
});

test("an unsaved text asks before the person leaves the tab or opens a team, also after Expert mode went off", async ({
  page,
}) => {
  const goesOff: Record<string, () => Promise<void>> = {
    "the person turns Expert mode off": () => expertMode(page).click(),
    "another window turns Expert mode off": () =>
      page.evaluate(
        (id) => window.__mockCore.setSystemPrompt(id, { isExpertMode: false }),
        BO,
      ),
  };
  const question = page.getByRole("dialog", { name: "Discard changes?" });
  const keepText = () => question.getByRole("button", { name: "Cancel" });
  for (const [cause, turnOff] of Object.entries(goesOff)) {
    await openSettings(page, "Bo", {
      systemPrompts: { [BO]: { isExpertMode: true } },
    });
    await text(page).fill(CUSTOM_TEXT);
    await turnOff();
    await expect(text(page), cause).not.toBeEditable();

    await openAgentTab(page, "Details");
    await expect(question, cause).toBeVisible();
    await keepText().click();
    await agentTreeRow(page, "Team Web").click();
    await expect(question, cause).toBeVisible();
    await keepText().click();

    await turnOnExpertMode(page);
    await expect(text(page), cause).toHaveValue(CUSTOM_TEXT);
  }
});

test("Save is off until the text differs, so a click never makes the default text custom", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  const save = button(page, "Save system prompt");
  await expect(save).toBeDisabled();
  await text(page).fill(CUSTOM_TEXT);
  await expect(save).toBeEnabled();
  await text(page).fill(ROLE_TEXTS.member);
  await expect(save).toBeDisabled();
  expect(await countRequests(page, "agent.system_prompt.set")).toBe(0);
});

test("the keyboard alone turns on Expert mode, edits, saves, and restores (SC-009)", async ({
  page,
}) => {
  await openSettings(page);
  await expectNoViolations(page);
  await text(page).focus();
  await expect(text(page)).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(expertMode(page)).toBeFocused();
  await page.keyboard.press("Space");
  await expect(
    warning(page).getByRole("button", { name: "Cancel" }),
  ).toBeFocused();
  await expectNoViolations(page);
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Enter");

  await expect(text(page)).toBeFocused();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("Be brief.");
  await page.keyboard.press("Tab");
  await expect(button(page, "Save system prompt")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(group(page).getByText("Source: Custom")).toBeVisible();
  // Save turns off with the save, so the person goes on in the text.
  await expect(text(page)).toBeFocused();
  await expectNoViolations(page);

  await page.keyboard.press("Tab");
  await expect(expertMode(page)).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(button(page, "Restore default")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(
    restoreQuestion(page).getByRole("button", { name: "Cancel" }),
  ).toBeFocused();
  await page.keyboard.press("Shift+Tab");
  await page.keyboard.press("Enter");
  await expect(text(page)).toHaveValue(ROLE_TEXTS.member);
  await expect(text(page)).toBeFocused();
});

test("the source reads before the text, and the count is spoken only past 3,800", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  const tree = await group(page).ariaSnapshot();
  expect(tree.indexOf("Source: Default")).toBeGreaterThan(-1);
  expect(tree.indexOf("Source: Default")).toBeLessThan(tree.indexOf("textbox"));

  const spoken = group(page).getByRole("status");
  await text(page).fill("a".repeat(NEAR_LIMIT));
  await expect(spoken).toHaveText("");
  await text(page).fill("a".repeat(NEAR_LIMIT + 1));
  await expect(spoken).toHaveText("3,801 of 4,000 characters");
});

test("the text scrolls into view inside the tab, and the window stays in place", async ({
  page,
}) => {
  await openSettings(page, "Bo", {
    systemPrompts: { [BO]: { isExpertMode: true } },
  });
  const heading = agentRegion(page).getByRole("heading", { name: "Bo" });
  const before = await heading.boundingBox();
  await text(page).evaluate((element) =>
    element.scrollIntoView({ block: "center" }),
  );
  await expect(text(page)).toBeInViewport();
  expect(await heading.boundingBox()).toEqual(before);
});
