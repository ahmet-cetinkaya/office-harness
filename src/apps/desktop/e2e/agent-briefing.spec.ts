// SPDX-License-Identifier: AGPL-3.0-or-later

// 0068: the Persona field (new agent form and Settings tab) and the Briefing
// section of the Details tab. The mock core keeps the persona rules and
// answers `agent.briefing.get` as the server does.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { BriefingView } from "../src/modules/agent/models/briefing";
import type { OfficeSeed } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const ADA = "agent-ada";
const BO = "agent-bo";
const CY = "agent-cy";
const PERSONA_LIMIT = 2000;
const NEAR_LIMIT = 1900;
const GIVEN_AT = 1_700_000_000_000;
const RULE_CONTROL =
  "A persona holds line breaks and no other control character";
const RULE_LENGTH = "A persona has at most 2,000 characters";
const GIVEN_LINE = /^Given by first prompt on /;

const OFFICE: OfficeSeed = {
  agents: [
    agent(ADA, "Ada", "stopped"),
    agent(BO, "Bo", "stopped"),
    agent(CY, "Cy", "stopped"),
  ],
};

const BRIEFED: Partial<BriefingView> = {
  state: "briefed",
  text: "You are Ada, a member of no team.\nUse the office channel.",
  way: "first_prompt",
  given_at: GIVEN_AT,
};

const section = (page: Page): Locator =>
  agentRegion(page).getByRole("region", { name: "Briefing", exact: true });

const briefingText = (page: Page): Locator =>
  section(page).getByRole("textbox", { name: "Briefing text" });

const personaField = (scope: Locator): Locator =>
  scope.getByRole("textbox", { name: "Persona", exact: true });

async function selectAgent(page: Page, name: string): Promise<void> {
  await openView(page, "Organization");
  await agentTreeRow(page, name).click();
}

async function openDetails(
  page: Page,
  office: OfficeSeed = OFFICE,
  name = "Ada",
): Promise<void> {
  await openWindow(page, office);
  await selectAgent(page, name);
  await openAgentTab(page, "Details");
}

async function openSettings(page: Page): Promise<void> {
  await openWindow(page, OFFICE);
  await selectAgent(page, "Ada");
  await openAgentTab(page, "Settings");
}

async function requestsOf(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

async function openNewAgentForm(page: Page): Promise<Locator> {
  await openWindow(page, { agents: [] });
  await openView(page, "Organization");
  await page.getByRole("button", { name: "New agent", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "New agent" });
  await dialog.getByLabel("Name", { exact: true }).fill("Ada");
  return dialog;
}

test.describe("the Persona field in the new agent form", () => {
  test("an agent made with a persona sends it as typed", async ({ page }) => {
    const dialog = await openNewAgentForm(page);
    await expect(dialog.getByText("0 of 2,000 characters")).toBeVisible();

    await personaField(dialog).fill("Be brief.\nAsk before you delete.");
    await expect(dialog.getByText("32 of 2,000 characters")).toBeVisible();
    await dialog.getByRole("button", { name: "Create agent" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    const [created] = await requestsOf(page, "agent.create");
    expect(created?.persona).toBe("Be brief.\nAsk before you delete.");
  });

  test("an empty or blank persona sends none", async ({ page }) => {
    const dialog = await openNewAgentForm(page);
    await personaField(dialog).fill("  \n ");
    await dialog.getByRole("button", { name: "Create agent" }).click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    const [created] = await requestsOf(page, "agent.create");
    expect(created).not.toHaveProperty("persona");
  });

  test("a refused persona keeps the text and names the rule", async ({
    page,
  }) => {
    const dialog = await openNewAgentForm(page);
    const text = "a".repeat(PERSONA_LIMIT + 1);
    await personaField(dialog).fill(text);
    await dialog.getByRole("button", { name: "Create agent" }).click();

    await expect(dialog.getByText(RULE_LENGTH)).toBeVisible();
    await expect(personaField(dialog)).toHaveValue(text);
    await expect(personaField(dialog)).toHaveAttribute("aria-invalid", "true");
    expect(await requestsOf(page, "agent.create")).toHaveLength(0);
  });
});

test.describe("the Persona block of the Settings tab", () => {
  test("saves a persona of 2,000 characters and clears it", async ({
    page,
  }) => {
    await openSettings(page);
    const field = personaField(agentRegion(page));
    const save = agentRegion(page).getByRole("button", {
      name: "Save persona",
    });
    await expect(save).toBeDisabled();

    const text = "a".repeat(PERSONA_LIMIT);
    await field.fill(text);
    await save.click();
    await expect(save).toBeDisabled();
    await expect(field).toHaveValue(text);

    await field.fill("");
    await save.click();
    await expect(save).toBeDisabled();
    expect(await requestsOf(page, "agent.persona.set")).toEqual([
      { agent_id: ADA, persona: text },
      { agent_id: ADA, persona: "" },
    ]);
  });

  test("a persona of 2,001 characters or with a control character is refused and the old persona stays", async ({
    page,
  }) => {
    await openSettings(page);
    const field = personaField(agentRegion(page));
    const save = agentRegion(page).getByRole("button", {
      name: "Save persona",
    });
    await field.fill("Kept");
    await save.click();
    await expect(save).toBeDisabled();

    const refusals = [
      { text: "a".repeat(PERSONA_LIMIT + 1), rule: RULE_LENGTH },
      { text: "a\u0007b", rule: RULE_CONTROL },
      { text: "a\u007fb", rule: RULE_CONTROL },
      { text: "a\u0085b", rule: RULE_CONTROL },
    ];
    for (const { text, rule } of refusals) {
      await field.fill(text);
      await save.click();
      await expect(agentRegion(page).getByText(rule)).toBeVisible();
      await expect(field).toHaveValue(text);
    }
    expect(await requestsOf(page, "agent.persona.set")).toHaveLength(1);
  });

  test("leaving the tab with an unsaved persona asks before it discards it", async ({
    page,
  }) => {
    await openSettings(page);
    await personaField(agentRegion(page)).fill("Not saved yet");

    await openAgentTab(page, "Details");
    const question = page.getByRole("dialog", { name: "Discard changes?" });
    await expect(question).toBeVisible();
    await question.getByRole("button", { name: "Discard changes" }).click();

    await expect(
      agentRegion(page).getByRole("heading", { name: "Details", level: 3 }),
    ).toBeVisible();
  });

  test("a persona saved in another window fills an untouched field", async ({
    page,
  }) => {
    await openSettings(page);
    const field = personaField(agentRegion(page));
    await page.evaluate(() =>
      window.__mockCore.pushEvent({
        type: "agent.definition.changed",
        agent: {
          id: "agent-ada",
          name: "Ada",
          command: "claude",
          working_folder: "/work/agent-ada",
          project_id: null,
          machine_id: "machine",
          status: "stopped",
          created_at: 1_700_000_000_000,
          persona: "From another window",
        },
      }),
    );

    await expect(field).toHaveValue("From another window");
    await expect(
      agentRegion(page).getByRole("button", { name: "Save persona" }),
    ).toBeDisabled();
  });

  test("the count is spoken once the text passes 1,900 characters", async ({
    page,
  }) => {
    await openSettings(page);
    const region = agentRegion(page);
    const spoken = region.getByRole("status").filter({ hasText: "of 2,000" });

    await personaField(region).fill("a".repeat(NEAR_LIMIT));
    await expect(spoken).toHaveCount(0);

    await personaField(region).fill("a".repeat(NEAR_LIMIT + 1));
    await expect(spoken).toHaveText("1,901 of 2,000 characters");

    await personaField(region).fill("a".repeat(NEAR_LIMIT + 50));
    await expect(spoken).toHaveText("1,950 of 2,000 characters");

    await personaField(region).fill("a".repeat(NEAR_LIMIT - 1));
    await expect(spoken).toHaveCount(0);
  });

  test("a bidirectional format character shows as a visible sign in the field", async ({
    page,
  }) => {
    await openSettings(page);
    const region = agentRegion(page);

    await personaField(region).fill("safe ‮gnp.exe");

    await expect(
      region.getByText("Shown in visible form: safe \\u202Egnp.exe"),
    ).toBeVisible();
  });

  test("has no serious accessibility violations", async ({ page }) => {
    await openSettings(page);
    await personaField(agentRegion(page)).fill("a".repeat(NEAR_LIMIT + 1));

    await expectNoViolations(page);
  });
});

test.describe("the Briefing section of the Details tab", () => {
  test("a never briefed agent shows the briefing it gets at its next start", async ({
    page,
  }) => {
    await openDetails(page);

    await expect(
      section(page).getByText("The agent gets this briefing at its next start"),
    ).toBeVisible();
    await expect(briefingText(page)).toHaveText("You are Ada.");
    await expect(section(page).getByText("Given by")).toHaveCount(0);
  });

  test("shows the persona of the agent in the text it will get", async ({
    page,
  }) => {
    await openSettings(page);
    const region = agentRegion(page);
    await personaField(region).fill("Be brief.");
    await region.getByRole("button", { name: "Save persona" }).click();
    await openAgentTab(page, "Details");

    await expect(briefingText(page)).toContainText("Be brief.");
  });

  test("a briefed agent shows the way and the time before the text, and the text as given", async ({
    page,
  }) => {
    await openDetails(page, { ...OFFICE, briefings: { [ADA]: BRIEFED } });

    await expect(section(page).getByText(GIVEN_LINE)).toBeVisible();
    const text = await briefingText(page).evaluate(
      (element) => element.textContent,
    );
    expect(text).toBe(BRIEFED.text);
    const tree = await section(page).ariaSnapshot();
    expect(tree.indexOf("Given by first prompt")).toBeGreaterThan(-1);
    expect(tree.indexOf("Given by first prompt")).toBeLessThan(
      tree.indexOf("Briefing text"),
    );
  });

  test("the person reads and copies the briefing with the keyboard alone", async ({
    page,
  }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: { ...BRIEFED, text: "Briefing of Ada" },
        [BO]: { ...BRIEFED, text: "Briefing of Bo" },
        [CY]: { ...BRIEFED, text: "Briefing of Cy" },
      },
    });

    for (const name of ["Ada", "Bo", "Cy"]) {
      await agentTreeRow(page, name).focus();
      await page.keyboard.press("Enter");
      await agentRegion(page).getByRole("tab", { name: "Details" }).focus();
      await page.keyboard.press("Enter");
      await expect(briefingText(page)).toHaveText(`Briefing of ${name}`);
      await briefingText(page).focus();
      await page.keyboard.press("Tab");
      await expect(
        section(page).getByRole("button", { name: "Copy briefing" }),
      ).toBeFocused();
      await page.keyboard.press("Enter");
      await expect(section(page).getByRole("status")).toHaveText("Copied");
      expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
        `Briefing of ${name}`,
      );
    }
  });

  test("a clipboard that refuses says that nothing was copied", async ({
    page,
  }) => {
    await openWindow(
      page,
      { ...OFFICE, briefings: { [ADA]: BRIEFED } },
      { clipboardRefused: true },
    );
    await selectAgent(page, "Ada");
    await openAgentTab(page, "Details");
    await section(page).getByRole("button", { name: "Copy briefing" }).click();

    await expect(section(page).getByRole("status")).toHaveText(
      "Not copied. Select the text to copy it.",
    );
  });

  test("a changed briefing says when the agent gets the new one", async ({
    page,
  }) => {
    await openDetails(page, { ...OFFICE, briefings: { [ADA]: BRIEFED } });
    await expect(briefingText(page)).toBeVisible();

    await page.evaluate(() =>
      window.__mockCore.setBriefing("agent-ada", {
        state: "changed",
        current_text: "You are Ada, now a team lead.",
        delivery: "next_update",
      }),
    );

    await expect(
      section(page).getByText(
        "The briefing changed after the agent got it. The agent gets the new one with the next briefing update",
      ),
    ).toBeVisible();
    await expect(
      section(page).getByRole("textbox", {
        name: "Briefing the agent gets next",
      }),
    ).toHaveText("You are Ada, now a team lead.");
    await expect(briefingText(page)).toHaveText(BRIEFED.text as string);

    await page.evaluate(() =>
      window.__mockCore.setBriefing("agent-ada", { delivery: "next_start" }),
    );
    await expect(section(page).getByText(/at its next start$/)).toBeVisible();
  });

  test("a change note shows below the whole text, with its time and a copy action", async ({
    page,
  }) => {
    const note = "The office changed what you were told (lead).";
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: { ...BRIEFED, note_text: note, noted_at: GIVEN_AT },
      },
    });

    await expect(
      section(page).getByRole("heading", { name: /^Last change note on / }),
    ).toBeVisible();
    await expect(
      section(page).getByRole("textbox", { name: "Last change note" }),
    ).toHaveText(note);
    await section(page)
      .getByRole("button", { name: "Copy change note" })
      .click();
    expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
      note,
    );
    await expectNoViolations(page);
  });

  test("an agent of the way none says that it gets no briefing, and why", async ({
    page,
  }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: {
          state: "no_briefing",
          text: "",
          way: "none",
          reason: "its program is not a known kind",
        },
      },
    });

    await expect(
      section(page).getByText("This agent gets no briefing"),
    ).toBeVisible();
    await expect(
      section(page).getByText("Reason: its program is not a known kind"),
    ).toBeVisible();
    await expect(briefingText(page)).toHaveCount(0);
    await expect(
      section(page).getByRole("button", { name: "Copy briefing" }),
    ).toHaveCount(0);
  });

  test("a briefing that could not be given says so with the reason", async ({
    page,
  }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: {
          state: "could_not_be_given",
          text: "",
          reason: "the tree could not be read",
        },
      },
    });

    await expect(
      section(page).getByText("The briefing could not be given"),
    ).toBeVisible();
    await expect(
      section(page).getByText("Reason: the tree could not be read"),
    ).toBeVisible();
  });

  test("a shortened briefing names the cut parts", async ({ page }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: { ...BRIEFED, cut_parts: ["member_names", "persona"] },
      },
    });

    await expect(
      section(page).getByText(
        "The briefing was shortened: member names, persona",
      ),
    ).toBeVisible();
  });

  test("a bidirectional format character in the text shows as a visible sign", async ({
    page,
  }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: { [ADA]: { ...BRIEFED, text: "Be safe ‮gnp.exe" } },
    });

    await expect(briefingText(page)).toHaveText("Be safe \\u202Egnp.exe");
  });

  test("loads, shows a failure with Retry, and then the briefing", async ({
    page,
  }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: { [ADA]: BRIEFED },
      briefingFailures: 1,
    });

    await expect(
      section(page).getByText("The briefing could not be read."),
    ).toBeVisible();
    await expect(
      section(page).getByText("the office could not read the briefing"),
    ).toBeVisible();
    await section(page).getByRole("button", { name: "Retry" }).click();

    await expect(briefingText(page)).toHaveText(BRIEFED.text as string);
    await expect(section(page).getByText(GIVEN_LINE)).toBeVisible();
  });

  test("has no serious accessibility violations", async ({ page }) => {
    await openDetails(page, {
      ...OFFICE,
      briefings: {
        [ADA]: {
          ...BRIEFED,
          state: "changed",
          current_text: "new",
          delivery: "next_update",
          cut_parts: ["persona"],
        },
      },
    });
    await expect(briefingText(page)).toBeVisible();

    await expectNoViolations(page);
  });
});
