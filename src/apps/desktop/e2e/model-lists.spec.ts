// SPDX-License-Identifier: AGPL-3.0-or-later

// 0103: the lists that a program gives for the Model and the Thinking level
// field. The program is asked only when a list opens or on Refresh.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { chooseOption } from "./support/choice-field";
import type { ModelListSeed, OfficeSeed } from "./support/mock-core";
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
const PROJECT_FOLDER_TEXT =
  "Models that only a project folder sets up are not in this list.";
const TWO_MINUTES_MS = 2 * 60 * 1000;
const CODEX: ModelListSeed = {
  models: [
    {
      name: "m-1",
      label: "Model One",
      levels: ["low", "high"],
      default_level: "low",
    },
    { name: "own/m-2", levels: ["max"] },
    { name: "m-3" },
  ],
  read_at: Date.now() - TWO_MINUTES_MS,
};

const FAILURES = [
  ["codex", "Codex", "not_found", "codex was not found."],
  [
    "antigravity",
    "Antigravity CLI",
    "not_signed_in",
    "agy is not signed in. Sign in to it in your own terminal, then press Refresh.",
  ],
  [
    "opencode",
    "OpenCode",
    "no_connection",
    "opencode could not reach its service.",
  ],
  ["codex", "Codex", "timed_out", "codex took longer than 10 seconds."],
  ["pi", "Pi", "ended_with_error", "pi ended with an error."],
  [
    "pi",
    "Pi",
    "no_models",
    "pi lists no model, because it is not signed in to a provider. Sign in to it in your own terminal, then press Refresh.",
  ],
  ["codex", "Codex", "unreadable", "The answer of codex could not be read."],
  [
    "codex",
    "Codex",
    "not_hidden",
    "codex did not run, because the office could not hide its private files from it. Press Refresh to try again.",
  ],
] as const;

const levelField = (form: Locator): Locator =>
  form.getByRole("combobox", { name: "Thinking level", exact: true });
const commandBox = (form: Locator): Locator =>
  form.getByRole("textbox", { name: "Command", exact: true });
const refreshButton = (page: Page): Locator =>
  page.getByRole("button", { name: "Refresh", exact: true });
const popover = (page: Page): Locator =>
  page.getByRole("dialog", { name: "Choose a model" });

async function openNewAgent(
  page: Page,
  modelLists: Record<string, ModelListSeed>,
  preset = "Codex",
): Promise<Locator> {
  await openWindow(page, { agents: [] }, { modelLists });
  await openView(page, "Organization");
  await page.getByRole("button", { name: "New agent", exact: true }).click();
  const form = page.getByRole("dialog", { name: "New agent" });
  await form.getByLabel("Name", { exact: true }).fill("Bo");
  await chooseOption(form.getByLabel("Command preset"), { label: preset });
  return form;
}

function listRequests(page: Page): Promise<unknown[]> {
  return page.evaluate(() =>
    window.__mockCore.calls
      .filter((call) => call.args.kind === "agent.model_list")
      .map((call) => call.args.fields),
  );
}

const setList = (
  page: Page,
  preset: string,
  answer: ModelListSeed,
): Promise<void> =>
  page.evaluate(
    ([name, next]) => window.__mockCore.modelLists.set(name, next),
    [preset, answer] as const,
  );

const release = (page: Page): Promise<void> =>
  page.evaluate(() => window.__mockCore.modelLists.release());

test("US2/S1, SC-004: the list is asked when it opens, and never by the form", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: { ...CODEX, isHeld: true } });
  expect(await listRequests(page)).toEqual([]);

  await modelField(form).click();
  await expect(popover(page)).toContainText("Asking codex for its models");
  await expect(modelOptions(modelField(form))).toHaveText([PROGRAM_DEFAULT]);
  await expectNoViolations(page);
  await release(page);

  await expect(modelOptions(modelField(form))).toHaveText([
    PROGRAM_DEFAULT,
    /m-1\s+Model One/,
    "own/m-2",
    "m-3",
  ]);
  await expect(popover(page)).toContainText("From codex, 2 min ago");
  await expect(popover(page)).toContainText(PROJECT_FOLDER_TEXT);
  await expect(form.getByText("codex lists 3 models.")).toHaveCount(1);
  await expectNoViolations(page);
  expect(await listRequests(page)).toEqual([{ preset: "codex" }]);
});

test("US2/S2, SC-008: a Codex model offers exactly its levels, with its default marked", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: CODEX });
  await modelField(form).click();
  await modelOptions(modelField(form)).filter({ hasText: "m-1" }).click();
  await levelField(form).click();
  await expect(page.getByRole("option")).toHaveText([
    PROGRAM_DEFAULT,
    "low (default of the model)",
    "high",
  ]);
  await page.getByRole("option", { name: "high" }).click();
  await expect(commandBox(form)).toHaveValue(
    "-m m-1 -c model_reasoning_effort=high",
  );

  await pickModel(modelField(form), "m-3");
  await expect(levelField(form)).toHaveText("high");
  await expect(levelField(form)).toHaveAccessibleDescription(
    /high is not in the list\. m-3 has no thinking level\./,
  );
});

test("FR-006: the Thinking level list of Codex asks too, and offers the levels of every model", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: { ...CODEX, isHeld: true } });
  await levelField(form).click();
  await expect(page.getByRole("option")).toHaveText([
    PROGRAM_DEFAULT,
    "Asking codex for its models",
  ]);
  await release(page);
  await expect(page.getByRole("option")).toHaveText([
    PROGRAM_DEFAULT,
    "low",
    "high",
    "max",
  ]);
  await page.keyboard.press("Escape");
  expect(await listRequests(page)).toHaveLength(1);
});

test("FR-005: the levels of the other programs need no ask", async ({
  page,
}) => {
  const form = await openNewAgent(page, {}, "Pi");
  await levelField(form).click();
  await expect(page.getByRole("option")).toHaveCount(8);
  expect(await listRequests(page)).toEqual([]);
});

test("US2/S4: Refresh asks the program again, and the focus stays on it", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: CODEX });
  await modelField(form).click();
  await expect(popover(page)).toContainText("2 min ago");
  await setList(page, "codex", {
    models: [{ name: "m-9" }],
    read_at: Date.now(),
    isHeld: true,
  });
  await refreshButton(page).focus();
  await page.keyboard.press("Enter");
  await expect(popover(page)).toContainText("Asking codex for its models");
  await expect(refreshButton(page)).toBeFocused();
  await page.keyboard.press("Enter");
  await release(page);
  await expect(popover(page)).toContainText("From codex, 0 min ago");
  await expect(refreshButton(page)).toBeFocused();
  await expect(modelOptions(modelField(form))).toHaveText([
    PROGRAM_DEFAULT,
    "m-9",
  ]);
  expect(await listRequests(page)).toEqual([
    { preset: "codex" },
    { preset: "codex", refresh: true },
  ]);
});

for (const [preset, label, failure, text] of FAILURES) {
  test(`US4, SC-005: ${label} with ${failure} says why, and a typed model still makes an agent`, async ({
    page,
  }) => {
    const form = await openNewAgent(page, { [preset]: { failure } }, label);
    await modelField(form).click();
    await expect(popover(page)).toContainText(text);
    await expect(modelOptions(modelField(form))).toHaveText([PROGRAM_DEFAULT]);
    await expect(refreshButton(page)).toBeVisible();
    await expectNoViolations(page);
    await page.keyboard.press("Escape");

    await useModel(modelField(form), "p/typed");
    await page.getByRole("button", { name: "Create agent" }).click();
    await expect(page.getByRole("dialog")).toHaveCount(0);
    // The failure is not kept, so the second opening asked again.
    expect(await listRequests(page)).toHaveLength(2);
  });
}

test("US4/S2: a failed Refresh keeps the last known list with its age", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: CODEX });
  await modelField(form).click();
  await setList(page, "codex", { ...CODEX, failure: "timed_out" });
  await refreshButton(page).click();
  await expect(popover(page)).toContainText(
    "codex took longer than 10 seconds.",
  );
  await expect(popover(page)).toContainText("From codex, 2 min ago");
  await expect(modelOptions(modelField(form))).toHaveCount(4);

  await setList(page, "codex", { isOfficeGone: true });
  await refreshButton(page).click();
  await expect(popover(page)).toContainText(
    "The office server did not answer.",
  );
  await expect(modelOptions(modelField(form))).toHaveCount(4);
});

test("SC-005: an agent with a typed model is made while the program gives no answer", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: { ...CODEX, isHeld: true } });
  await useModel(modelField(form), "typed");
  await expect(commandBox(form)).toHaveValue("-m typed");
  await page.getByRole("button", { name: "Create agent" }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
});

test("an answer for an earlier preset changes nothing", async ({ page }) => {
  const form = await openNewAgent(page, {
    codex: { ...CODEX, isHeld: true },
    pi: { models: [{ name: "p/one" }], read_at: Date.now() },
  });
  await modelField(form).click();
  await page.keyboard.press("Escape");
  await chooseOption(form.getByLabel("Command preset"), { label: "Pi" });
  await modelField(form).click();
  await expect(modelOptions(modelField(form))).toHaveText([
    PROGRAM_DEFAULT,
    "p/one",
  ]);
  await release(page);
  await expect(popover(page)).toContainText("From pi");
  await expect(modelOptions(modelField(form))).toHaveCount(2);
});

test("FR-004: a search finds a label, and a value outside the list is named", async ({
  page,
}) => {
  const form = await openNewAgent(page, { codex: CODEX });
  await modelField(form).click();
  await page.getByRole("combobox", { name: "Search models" }).fill("ONE");
  await expect(modelOptions(modelField(form))).toHaveText([
    /m-1\s+Model One/,
    'Use "ONE"',
  ]);
  await page.keyboard.press("Escape");
  await useModel(modelField(form), "other");
  await expect(modelField(form)).toHaveAccessibleDescription(
    "other is not in the list.",
  );
  await pickModel(modelField(form), "own/m-2");
  await expect(modelField(form)).toHaveAccessibleDescription("");
});

test("FR-007: only the Settings tab names its agent in the request", async ({
  page,
}) => {
  const office: OfficeSeed = {
    agents: [agent(ADA, "Ada", "stopped", { command: "codex -m m-1" })],
    hierarchy: { ceo: null, teams: [], unassigned: [{ id: ADA, role: null }] },
  };
  await openWindow(page, office, { modelLists: { codex: CODEX } });
  await openView(page, "Organization");
  await agentTreeRow(page, "Ada").click();
  await openAgentTab(page, "Settings");
  const form = agentRegion(page).getByRole("form", {
    name: "Agent definition",
  });
  await expect(modelField(form)).toHaveText("m-1");
  expect(await listRequests(page)).toEqual([]);
  await pickModel(modelField(form), "m-3");
  await expect(commandBox(form)).toHaveValue("-m m-3");
  expect(await listRequests(page)).toEqual([
    { preset: "codex", agent_id: ADA },
  ]);
});
