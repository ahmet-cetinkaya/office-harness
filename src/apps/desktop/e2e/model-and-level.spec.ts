// SPDX-License-Identifier: AGPL-3.0-or-later

// 0103: the Model and the Thinking level field. They show what the command
// holds, and a pick writes the command.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { chooseOption } from "./support/choice-field";
import type { OfficeSeed } from "./support/mock-core";
import {
  modelField,
  modelOptions,
  pickModel,
  useModel,
} from "./support/model-field";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

const ADA = "agent-ada";
const PROGRAM_DEFAULT = "Program default";
const PRESET_CHANGED_TEXT =
  "Model and thinking level are back to Program default.";
const WINDOWS_USER_AGENT =
  "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";
const NO_ADDITIONS = {
  flags: [],
  env: [],
  startup_prompt: null,
  updated_at: 1,
  applies_next_session: false,
};

function officeWith(command: string, status = "stopped"): OfficeSeed {
  return {
    agents: [agent(ADA, "Ada", status, { command })],
    hierarchy: { ceo: null, teams: [], unassigned: [{ id: ADA, role: null }] },
  };
}

const levelField = (form: Locator, label = "Thinking level"): Locator =>
  form.getByRole("combobox", { name: label, exact: true });
const commandBox = (form: Locator): Locator =>
  form.getByRole("textbox", { name: "Command", exact: true });
const presetField = (form: Locator): Locator =>
  form.getByRole("combobox", { name: "Command preset" });

async function openNewAgent(page: Page, office?: OfficeSeed): Promise<Locator> {
  await openWindow(page, office ?? { agents: [] });
  await openView(page, "Organization");
  await page.getByRole("button", { name: "New agent", exact: true }).click();
  const form = page.getByRole("dialog", { name: "New agent" });
  await form.getByLabel("Name", { exact: true }).fill("Bo");
  return form;
}

async function openSettings(page: Page, office: OfficeSeed): Promise<Locator> {
  await openWindow(page, office);
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  return agentRegion(page).getByRole("form", { name: "Agent definition" });
}

function sentCommands(page: Page, kind: string): Promise<unknown[]> {
  return page.evaluate(
    (wanted) =>
      window.__mockCore.calls
        .filter((call) => call.args.kind === wanted)
        .map((call) => (call.args.fields as { command?: string }).command),
    kind,
  );
}

/** Asks the office as another window of the person would. */
async function sendRequest(
  page: Page,
  kind: string,
  fields: Record<string, unknown>,
): Promise<void> {
  await page.evaluate(
    async (request) => {
      const { __TAURI_INTERNALS__: internals } = window as unknown as {
        __TAURI_INTERNALS__: {
          invoke(command: string, args: object): Promise<unknown>;
        };
      };
      await internals.invoke("send_request", request);
    },
    { kind, fields },
  );
}

async function createdCommand(page: Page): Promise<unknown> {
  await page.getByRole("button", { name: "Create agent" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  return (await sentCommands(page, "agent.create")).at(-1);
}

test("US1/S1 to S3: a pick writes the option, and Program default takes it out", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await expect(modelField(form)).toHaveText(PROGRAM_DEFAULT);
  await expect(levelField(form)).toHaveText(PROGRAM_DEFAULT);
  await expect(commandBox(form)).toHaveValue("");

  await pickModel(modelField(form), "opus");
  await chooseOption(levelField(form), "high");
  await expect(commandBox(form)).toHaveValue("--model opus --effort high");
  await expect(modelField(form)).toHaveText("opus");
  await expect(levelField(form)).toHaveText("high");

  await pickModel(modelField(form), PROGRAM_DEFAULT);
  await chooseOption(levelField(form), { label: PROGRAM_DEFAULT });
  await expect(commandBox(form)).toHaveValue("");

  await pickModel(modelField(form), "opus");
  await chooseOption(levelField(form), "high");
  expect(await createdCommand(page)).toBe("claude --model opus --effort high");
});

test("US1/S5: OpenCode keeps the model in the command and says when it counts", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await chooseOption(presetField(form), { label: "OpenCode" });
  await expect(modelField(form)).toHaveAccessibleDescription(
    /Sets the model of a new session\. A continued session keeps the model/,
  );
  await expect(levelField(form)).toHaveAccessibleDescription(
    /Type one after the model name, as in provider\/model#high\.$/,
  );

  await useModel(modelField(form), "p/m#high");
  await expect(modelField(form)).toHaveText("p/m");
  await expect(levelField(form)).toHaveText("high");
  await expect(form.getByText("not in the list")).toHaveCount(0);
  await levelField(form).click();
  await expect(page.getByRole("option")).toHaveText([PROGRAM_DEFAULT]);
  await page.keyboard.press("Escape");
  expect(await createdCommand(page)).toBe("opencode --model p/m#high");
});

test("US1/S6: another preset takes only the model and the level out, and says so", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await commandBox(form).fill("--x --model opus --effort=high --y");
  await chooseOption(presetField(form), { label: "Codex" });
  await expect(commandBox(form)).toHaveValue("--x --y");
  await expect(form.getByText(PRESET_CHANGED_TEXT)).toBeVisible();

  await chooseOption(presetField(form), { label: "Pi" });
  await expect(form.getByText(PRESET_CHANGED_TEXT)).toHaveCount(0);
  expect(await createdCommand(page)).toBe("pi --x --y");
});

test("US3/S1: the fields follow the typed arguments, and a pick changes one value", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await chooseOption(presetField(form), { label: "Codex" });
  await commandBox(form).fill(
    '-m m1 -c model_reasoning_effort="high" --search',
  );
  await expect(modelField(form)).toHaveText("m1");
  await expect(levelField(form)).toHaveText("high");
  await expect(levelField(form)).toHaveAccessibleDescription(
    /No model list of codex is known/,
  );

  await useModel(modelField(form), "m2");
  await expect(commandBox(form)).toHaveValue(
    '-m m2 -c model_reasoning_effort="high" --search',
  );
  await chooseOption(levelField(form), { label: PROGRAM_DEFAULT });
  await expect(commandBox(form)).toHaveValue("-m m2 --search");
});

test("US3/S2: a repeated option shows the one that counts, and a pick leaves one", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await commandBox(form).fill("--model a --model b");
  await expect(modelField(form)).toHaveText("b");
  await expect(modelField(form)).toHaveAccessibleDescription(
    /name the model 2 times/,
  );
  await useModel(modelField(form), "c");
  await expect(commandBox(form)).toHaveValue("--model c");
});

test("FR-003: an option without a name says so, and unreadable arguments turn both fields off", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  await commandBox(form).fill("--model --x");
  await expect(modelField(form)).toHaveText("The option has no name");
  await pickModel(modelField(form), "opus");
  await expect(commandBox(form)).toHaveValue("--model opus --x");

  await commandBox(form).fill('--model "opus');
  for (const field of [modelField(form), levelField(form)]) {
    await expect(field).toBeDisabled();
    await expect(field).toHaveAccessibleDescription(
      /quotation mark is not closed/,
    );
  }
  await commandBox(form).fill('--model "opus"');
  await expect(modelField(form)).toBeEnabled();
});

test("US2/S5, SC-008: the names of the office's own commands are offered once and go with their owners", async ({
  page,
}) => {
  // A temp can be deleted without an archive before it.
  const temp = { objective: "One job", creator: "user" as const };
  const form = await openNewAgent(page, {
    agents: [
      agent(ADA, "Ada", "stopped", {
        command: "claude --model my-model",
        temp,
      }),
      agent("agent-cy", "Cy", "stopped", { command: "claude --model opus" }),
      agent("agent-di", "Di", "stopped", {
        command: "claude --model=my-model",
        temp,
      }),
    ],
    archivedAgents: [
      {
        ...agent("agent-old", "Old", "stopped", {
          command: "claude --model archived-model",
        }),
        archive: {
          archived_at: 1,
          archived_by: "human",
          set_id: "set-1",
          last_place: { role: null, team: null, parent: null },
        },
      } as unknown as NonNullable<OfficeSeed["archivedAgents"]>[number],
    ],
    templates: [
      {
        id: "template-1",
        name: "Reviewer",
        kind: "agent",
        updated_at: 1,
        body: {
          body_version: 1,
          name_pattern: "r-{n}",
          command: "claude --model template-model",
          working_folder: null,
          additions: { flags: [], env: [], startup_prompt: null },
          role: null,
          own_worktree: false,
        },
      },
    ] as unknown as OfficeSeed["templates"],
  });
  await modelField(form).click();
  await expect(modelOptions(modelField(form))).toHaveText([
    PROGRAM_DEFAULT,
    "fable",
    "opus",
    "sonnet",
    "haiku",
    "archived-model",
    "my-model",
    "template-model",
  ]);
  await expect(page.getByText("Built-in list of 2026-12-23")).toBeVisible();
  await expect(page.getByText("Used in this office")).toBeVisible();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");

  for (const agentId of [ADA, "agent-di", "agent-old"])
    await sendRequest(page, "agent.delete", { agent_id: agentId });
  await sendRequest(page, "template.delete", { template_id: "template-1" });
  await modelField(form).click();
  await expect(modelOptions(modelField(form))).toHaveText([
    PROGRAM_DEFAULT,
    "fable",
    "opus",
    "sonnet",
    "haiku",
  ]);
  await expect(page.getByText("Used in this office")).toHaveCount(0);
});

test("FR-004: a search keeps the names that hold the text, and a name that a command cannot take is refused", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  const field = modelField(form);
  await field.click();
  const search = page.getByRole("combobox", { name: "Search models" });
  await search.fill("  ");
  await expect(modelOptions(field)).toHaveCount(5);
  await search.fill("OP");
  await expect(modelOptions(field)).toHaveText(["opus", 'Use "OP"']);
  await search.fill("opus");
  await expect(modelOptions(field)).toHaveText(["opus"]);
  await search.fill("new-model");
  await expect(modelOptions(field)).toHaveText(['Use "new-model"']);
  await expect(page.getByText("No model matches.")).toBeVisible();
  for (const [name, reason] of [
    ["-x", 'A name cannot start with "-".'],
    ["a b", "A name cannot hold a space"],
  ]) {
    await search.fill(name);
    await expect(modelOptions(field)).toHaveCount(0);
    await expect(page.getByText(reason)).toBeVisible();
    // Enter has nothing to pick and must not send the form.
    await search.press("Enter");
  }
  await expect(form).toBeVisible();
  expect(await sentCommands(page, "agent.create")).toEqual([]);
});

test.describe("on Windows", () => {
  test.use({ userAgent: WINDOWS_USER_AGENT });

  test("FR-004: a name that a start there refuses is refused in the list", async ({
    page,
  }) => {
    const form = await openNewAgent(page);
    const field = modelField(form);
    await field.click();
    await page.getByRole("combobox", { name: "Search models" }).fill("a%b");
    await expect(modelOptions(field)).toHaveCount(0);
    await expect(page.getByText("A start on Windows refuses")).toBeVisible();
  });
});

test("SC-009: a model and a level are picked with the keyboard alone", async ({
  page,
}) => {
  const form = await openNewAgent(page);
  const search = page.getByRole("combobox", { name: "Search models" });
  await modelField(form).focus();
  await page.keyboard.press("Enter");
  await expect(search).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(form).toBeVisible();
  await expect(modelField(form)).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(search).toBeFocused();
  await page.keyboard.type("son");
  await page.keyboard.press("Enter");
  await expect(modelField(form)).toBeFocused();
  await expect(modelField(form)).toHaveText("sonnet");

  await page.keyboard.press("Tab");
  await expect(levelField(form)).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(levelField(form)).toHaveText("low");
  await expect(commandBox(form)).toHaveValue("--model sonnet --effort low");
});

test("US5/S1: the Settings tab shows and changes the model of a stopped agent", async ({
  page,
}) => {
  const form = await openSettings(page, {
    ...officeWith("claude --effort=high --model opus"),
    additions: {
      [ADA]: { ...NO_ADDITIONS, flags: ["--model", "flag-model"] },
    },
  });
  await expect(presetField(form)).toHaveText("Claude Code");
  await expect(modelField(form)).toHaveText("opus");
  await expect(modelField(form)).toHaveAccessibleDescription(
    /flags of the office additions set a model too\. Used from the next start, also for a continued session\./,
  );
  const save = form.getByRole("button", { name: "Save definition" });
  await expect(save).toBeDisabled();

  await pickModel(modelField(form), "haiku");
  await save.click();
  await expect(form.getByText("Definition saved.")).toBeVisible();
  expect(await sentCommands(page, "agent.update")).toEqual([
    "claude --effort=high --model haiku",
  ]);

  await chooseOption(presetField(form), { label: "Custom" });
  await commandBox(form).fill("my-cli");
  await form.getByRole("button", { name: "Discard" }).click();
  await expect(presetField(form)).toHaveText("Claude Code");
  await expect(modelField(form)).toHaveText("haiku");
});

test("US5/S2, SC-009: a running agent shows the model and the level as text", async ({
  page,
}) => {
  const form = await openSettings(
    page,
    officeWith("claude --model opus --effort high", "working"),
  );
  await expect(form.getByText("opus", { exact: true })).toBeVisible();
  await expect(form.getByText("high", { exact: true })).toBeVisible();
  await expect(modelField(form)).toHaveCount(0);
  await expect(levelField(form)).toHaveCount(0);
  await expectNoViolations(page);
});

test("US5/S3: a template keeps the model of each entry", async ({ page }) => {
  await openWindow(page, { agents: [] });
  await openView(page, "Templates");
  await page.getByRole("button", { name: "New template" }).click();
  const form = page.getByRole("dialog", { name: "New template" });
  await expect(modelField(form, "Agent: model")).toBeVisible();
  await expect(levelField(form, "Agent: thinking level")).toBeVisible();

  await form.getByLabel("Template name").fill("Squad");
  await chooseOption(form.getByLabel("Kind"), "team");
  await pickModel(modelField(form, "Lead: model"), "opus");
  await chooseOption(
    levelField(form, "Member entry 1: thinking level"),
    "medium",
  );
  await form.getByRole("button", { name: "Save template" }).click();
  await expect(form).toHaveCount(0);
  const body = await page.evaluate(
    () =>
      window.__mockCore.calls.find((call) => call.args.kind === "template.save")
        ?.args.fields as { body: unknown },
  );
  expect(body.body).toMatchObject({
    lead: { command: "claude --model opus" },
    members: [{ entry: { command: "claude --effort medium" } }],
  });
});

test("SC-007: Custom shows neither field", async ({ page }) => {
  const form = await openNewAgent(page);
  await pickModel(modelField(form), "opus");
  await chooseOption(presetField(form), { label: "Custom" });
  await expect(commandBox(form)).toHaveValue("claude --model opus");
  await expect(modelField(form)).toHaveCount(0);
  await expect(levelField(form)).toHaveCount(0);
});

test("PB-2: opening a form or the Settings tab changes no command", async ({
  page,
}) => {
  const form = await openSettings(
    page,
    officeWith("claude --model a  --model b"),
  );
  await expect(modelField(form)).toHaveText("b");
  await modelField(form).click();
  await page.keyboard.press("Escape");
  await expect(
    form.getByRole("button", { name: "Save definition" }),
  ).toBeDisabled();
  await expect(form.getByRole("button", { name: "Discard" })).toHaveCount(0);
});
