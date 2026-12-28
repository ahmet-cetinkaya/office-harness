// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import { chooseOption } from "./support/choice-field";
import type { MockCoreOptions, OfficeSeed } from "./support/mock-core";
import { modelField, pickModel } from "./support/model-field";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const NOT_STARTED = "";
const DONE = '{"state":"done","step":"done"}';
const SKIPPED = '{"state":"skipped","step":"cli"}';
const STEP_TITLES = [
  "Welcome",
  "Command line",
  "CEO",
  "Project and team",
  "Look",
  "Done",
];
const OTHER_WINDOW_BUDGET_MS = 2_000;
const SAVE_WAIT_MS = 600;

const wizard = (page: Page, title: string | RegExp = /./): Locator =>
  page.getByRole("dialog", { name: title });
const button = (page: Page, name: string): Locator =>
  wizard(page).getByRole("button", { name, exact: true });
const field = (page: Page, name: string): Locator =>
  wizard(page).getByRole("textbox", { name, exact: true });
const card = (page: Page): Locator =>
  page.getByRole("region", { name: "Setup guide" });

const openSetup = (
  page: Page,
  office: OfficeSeed = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> =>
  openWindow(page, office, { setupState: NOT_STARTED, ...options });

function requestsOf(page: Page, kind: string): Promise<unknown[]> {
  return page.evaluate(
    (wanted) =>
      window.__mockCore.calls
        .filter(
          (call) =>
            call.command === "send_request" && call.args.kind === wanted,
        )
        .map((call) => call.args.fields),
    kind,
  );
}

const kept = (page: Page) =>
  page.evaluate(() => window.__mockCore.setup.kept());

async function keptState(page: Page) {
  return JSON.parse((await kept(page)).setupState) as {
    state: string;
    step: string;
    values: Record<string, unknown>;
  };
}

async function checkCli(page: Page): Promise<void> {
  await button(page, "Check").click();
  await expect(
    wizard(page).locator("form").getByText("Found and signed in"),
  ).toBeVisible();
}

async function goToCeoStep(page: Page): Promise<void> {
  await button(page, "Start setup").click();
  await checkCli(page);
  await button(page, "Next").click();
  await expect(wizard(page, "CEO")).toBeVisible();
}

async function makeCeo(page: Page, name = "Ada"): Promise<void> {
  await field(page, "Name").fill(name);
  await field(page, "Working folder").fill("/work");
  await button(page, "Next").click();
  await expect(wizard(page, "Project and team")).toBeVisible();
}

async function fillProjectAndTeam(page: Page): Promise<void> {
  await field(page, "Project name").fill("Site");
  await field(page, "Project folder").fill("/work/site");
  await field(page, "Team name").fill("Web");
}

/** Closes the window and starts the app again against the same office. */
async function startAgain(page: Page): Promise<Page> {
  const { setupState, ...office } = await kept(page);
  const next = await page.context().newPage();
  await page.close();
  await openWindow(next, office, { setupState });
  return next;
}

test("SC-001: a new office gets to a running CEO in 5 steps after the welcome", async ({
  page,
}) => {
  await openSetup(page);
  await expect(wizard(page, "Welcome")).toContainText(
    "office-harness runs your AI command line agents as one office",
  );
  await goToCeoStep(page);
  await expect(field(page, "Name")).toHaveValue("CEO");
  await expect(wizard(page)).toContainText("Command: claude");
  await makeCeo(page);
  await button(page, "Next").click();
  await expect(wizard(page, "Look")).toContainText("Step 4 of 5");
  await button(page, "Next").click();
  await expect(wizard(page, "Done")).toContainText("CEO: Ada");
  await expect(wizard(page)).toContainText("default CEO guide");
  expect(await requestsOf(page, "agent.start")).toEqual([]);

  await button(page, "Open the Office view").click();

  await expect(wizard(page)).toHaveCount(0);
  const { agents } = await kept(page);
  expect(agents).toHaveLength(1);
  expect(await requestsOf(page, "agent.start")).toEqual([
    { agent_id: agents[0].id },
  ]);
  expect((await keptState(page)).state).toBe("done");
  await expect(page.locator("main h1[tabindex='-1']").first()).toBeFocused();
});

test("SC-002: each CLI result shows its text, and Next is on for 2 of 4", async ({
  page,
}) => {
  await openSetup(page);
  await button(page, "Start setup").click();
  await expect(button(page, "Next")).toBeDisabled();
  const results = [
    { outcome: "signed_in", text: "Found and signed in", isOn: true },
    {
      outcome: "not_signed_in",
      reason: 'claude says "Not logged in".',
      text: 'Found, not signed in claude says "Not logged in".',
      isOn: false,
    },
    {
      outcome: "cannot_check",
      reason: "timed_out",
      text: "Found, sign-in cannot be checked The check timed out after 5 seconds.",
      isOn: true,
    },
    {
      outcome: "not_found",
      text: "Not found The program claude is not on your path.",
      isOn: false,
    },
  ];
  for (const { text, isOn, ...check } of results) {
    await page.evaluate(
      (next) => window.__mockCore.setup.setCliCheck(next),
      check,
    );
    await wizard(page)
      .getByRole("button", { name: /^Check/ })
      .click();
    await expect(wizard(page).locator("form")).toContainText(text);
    await expect(button(page, "Next")).toBeEnabled({ enabled: isOn });
  }
});

test("a change of the command turns Next off again (FR-003)", async ({
  page,
}) => {
  await openSetup(page);
  await button(page, "Start setup").click();
  await checkCli(page);
  await expect(button(page, "Next")).toBeEnabled();

  await field(page, "Command").fill("--model opus");
  await expect(button(page, "Next")).toBeDisabled();
  await field(page, "Command").fill("");
  await expect(button(page, "Next")).toBeEnabled();

  await wizard(page).getByRole("combobox", { name: "Command preset" }).click();
  await page.getByRole("option", { name: "Codex" }).click();
  await expect(button(page, "Next")).toBeDisabled();
});

test("the CEO step says what the question of Claude Code allows, only for claude (0113/FR-004)", async ({
  page,
}) => {
  const note = "Claude Code asks before the CEO first calls the office.";
  await openSetup(page);
  await goToCeoStep(page);
  await expect(wizard(page)).toContainText(note);
  await expectNoViolations(page);
  await button(page, "Read what it allows").click();
  const opened = await page.evaluate(() =>
    window.__mockCore.calls.filter(
      (call) => call.command === "open_repository_link",
    ),
  );
  expect(JSON.stringify(opened)).toContain(
    "docs/supported-clis.md#questions-of-claude-code",
  );

  await button(page, "Back").click();
  await wizard(page).getByRole("combobox", { name: "Command preset" }).click();
  await page.getByRole("option", { name: "Codex" }).click();
  await checkCli(page);
  await button(page, "Next").click();
  await expect(wizard(page)).toContainText("Command: codex");
  await expect(wizard(page)).not.toContainText(note);
});

test("the model and the level of the CEO step change only the CEO (0078/FR-004)", async ({
  page,
}) => {
  await openSetup(page);
  await button(page, "Start setup").click();
  await expect(modelField(wizard(page))).toHaveCount(0);
  await checkCli(page);
  await button(page, "Next").click();
  await expect(wizard(page, "CEO")).toBeVisible();

  await pickModel(modelField(wizard(page)), "opus");
  await chooseOption(
    wizard(page).getByRole("combobox", { name: "Thinking level" }),
    "high",
  );
  const chosen = "claude --model opus --effort high";
  await expect(wizard(page)).toContainText(`Command: ${chosen}`);
  await expectNoViolations(page);

  await button(page, "Back").click();
  await expect(field(page, "Command")).toHaveValue("");
  await expect(button(page, "Next")).toBeEnabled();
  await button(page, "Next").click();
  await expect(modelField(wizard(page))).toHaveText("opus");
  await makeCeo(page);
  expect(await requestsOf(page, "agent.create")).toMatchObject([
    { command: chosen },
  ]);
});

test.describe("SC-004: the wizard does not show by itself", () => {
  const cases: Array<[string, OfficeSeed, Partial<MockCoreOptions>]> = [
    ["in an office with an agent", { agents: [agent("a", "Ada")] }, {}],
    ["after it is done", {}, { setupState: DONE }],
    ["after it was skipped", {}, { setupState: SKIPPED }],
    [
      "without a connection",
      {},
      {
        initialState: {
          status: "not_reachable",
        } as MockCoreOptions["initialState"],
      },
    ],
  ];
  for (const [label, office, options] of cases) {
    test(label, async ({ page }) => {
      await openSetup(page, office, options);
      await expect(page.locator("main").first()).toBeVisible();
      await page.waitForTimeout(SAVE_WAIT_MS);
      await expect(wizard(page)).toHaveCount(0);
    });
  }
});

test.describe("SC-005: a return finds the same step and values, and nothing is made twice", () => {
  const LEAVES: Array<[string, (page: Page) => Promise<Page>]> = [
    ["a closed window", startAgain],
    [
      "a dropped connection",
      async (page) => {
        await page.evaluate(() =>
          window.__mockCore.push({ status: "loading" }),
        );
        await expect(wizard(page)).toHaveCount(0);
        await page.evaluate(() =>
          window.__mockCore.push({ status: "connected" }),
        );
        return page;
      },
    ],
  ];
  for (const [label, leave] of LEAVES) {
    test(`after ${label}`, async ({ page }) => {
      await openSetup(page);
      await goToCeoStep(page);
      await field(page, "Name").fill("Ada");
      await field(page, "Working folder").fill("/work");
      await expect
        .poll(async () => (await keptState(page)).values.folder)
        .toBe("/work");

      let shown = await leave(page);
      await expect(wizard(shown, "CEO")).toContainText("Step 2 of 5");
      await expect(field(shown, "Name")).toHaveValue("Ada");
      await expect(field(shown, "Working folder")).toHaveValue("/work");
      await button(shown, "Next").click();
      await expect(wizard(shown, "Project and team")).toBeVisible();
      await fillProjectAndTeam(shown);
      await button(shown, "Next").click();
      await expect(wizard(shown, "Look")).toBeVisible();

      shown = await leave(shown);
      await expect(wizard(shown, "Look")).toBeVisible();
      await button(shown, "Back").click();
      await expect(wizard(shown)).toContainText("Project Site is made.");
      await expect(wizard(shown)).toContainText("Team Web is made.");
      await button(shown, "Next").click();
      await button(shown, "Next").click();
      await button(shown, "Open the Office view").click();
      await expect(wizard(shown)).toHaveCount(0);
      const { agents, projects, hierarchy } = await kept(shown);
      expect([agents.length, projects.length, hierarchy.teams.length]).toEqual([
        1, 1, 1,
      ]);
    });
  }
});

test("SC-006: Skip setup works on all 6 screens and starts nothing", async ({
  page,
}) => {
  const made = { ceoId: "ceo" };
  const steps = ["welcome", "cli", "ceo", "project", "look", "done"];
  let shown = page;
  for (const [index, step] of steps.entries()) {
    await openWindow(
      shown,
      {
        agents: [agent("ceo", "Ada", "stopped")],
        hierarchy: {
          ceo: { id: "ceo", role: "ceo" },
          teams: [],
          unassigned: [],
        },
      },
      { setupState: JSON.stringify({ state: "in_progress", step, made }) },
    );
    await expect(wizard(shown, STEP_TITLES[index])).toBeVisible();
    await button(shown, "Skip setup").click();
    await expect(wizard(shown)).toHaveCount(0);
    expect((await keptState(shown)).state).toBe("skipped");
    expect(await requestsOf(shown, "agent.start")).toEqual([]);
    expect((await kept(shown)).agents).toHaveLength(1);

    shown = await startAgain(shown);
    await expect(shown.locator("main").first()).toBeVisible();
    await shown.waitForTimeout(SAVE_WAIT_MS);
    await expect(wizard(shown)).toHaveCount(0);
    const next = await shown.context().newPage();
    await shown.close();
    shown = next;
  }
});

test.describe("SC-007: the Setup guide card", () => {
  const cases = [
    [NOT_STARTED, "Not started", "Start setup", "Welcome"],
    [SKIPPED, "Skipped", "Continue setup", "Command line"],
    [DONE, "Done", "Run setup again", "Welcome"],
  ];
  for (const [setupState, text, action, title] of cases) {
    test(`says ${text} and offers ${action}`, async ({ page }) => {
      await openSetup(page, { agents: [agent("a", "Ada")] }, { setupState });
      await openView(page, "Settings");
      await expect(card(page)).toContainText(text);
      await card(page).getByRole("button", { name: action }).click();
      await expect(wizard(page, title)).toBeVisible();
      expect(await requestsOf(page, "agent.create")).toEqual([]);
    });
  }

  test("keeps the unsaved settings of the open agent, and ends on the Office heading", async ({
    page,
  }) => {
    await openSetup(
      page,
      { agents: [agent("a", "Ada")] },
      { setupState: SKIPPED },
    );
    await openView(page, "Organization");
    await agentTreeRow(page, "Ada").click();
    await openAgentTab(page, "Settings");
    const name = agentRegion(page)
      .getByRole("form", { name: "Agent definition" })
      .getByLabel("Name");
    await name.fill("Ada Two");
    await openView(page, "Settings");

    await card(page).getByRole("button", { name: "Continue setup" }).click();
    await expect(wizard(page, "Command line")).toBeVisible();
    await button(page, "Skip setup").click();

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(
      page.getByRole("heading", { name: "Office", level: 1 }),
    ).toBeFocused();
    await expect(name).toHaveValue("Ada Two");
  });

  test("says the step of a setup that another window started, first in its group", async ({
    page,
  }) => {
    await openSetup(page, { agents: [agent("a", "Ada")] });
    await openView(page, "Settings");
    await page.evaluate(() =>
      window.__mockCore.setup.storeElsewhere(
        '{"state":"in_progress","step":"ceo"}',
      ),
    );
    await expect(card(page)).toContainText("In progress at step 2");
    await expect(
      card(page).getByRole("button", { name: "Continue setup" }),
    ).toBeVisible();
    await expect(wizard(page)).toHaveCount(0);
    await expect(
      page
        .getByRole("region", { name: "Agents", exact: true })
        .getByRole("heading", { level: 3 })
        .first(),
    ).toHaveText("Setup guide");
  });
});

test("SC-008: a refused CEO shows the reason under its field and makes nothing", async ({
  page,
}) => {
  await openSetup(page);
  await goToCeoStep(page);
  const refusals = [
    ["Name", "name must not be empty"],
    ["Name", "name Folder is already used"],
    ["Name", "name must be at most 64 characters"],
    ["Working folder", "working folder must be an absolute path"],
  ];
  for (const [label, message] of refusals) {
    await page.evaluate(
      (reason) => window.__mockCore.setup.refuseNext("agent.create", reason),
      message,
    );
    await button(page, "Next").click();
    await expect(wizard(page).getByRole("alert")).toContainText(message);
    await expect(field(page, label)).toHaveAccessibleDescription(
      new RegExp(message),
    );
    await expect(field(page, label)).toHaveAttribute("aria-invalid", "true");
    await expect(wizard(page, "CEO")).toBeVisible();
  }
  expect((await kept(page)).agents).toHaveLength(0);
});

test("SC-009: the project and the team without a lead show in the Organization view", async ({
  page,
}) => {
  await openSetup(page);
  await goToCeoStep(page);
  await makeCeo(page);
  await expect(field(page, "Team name")).toBeDisabled();
  await fillProjectAndTeam(page);
  await button(page, "Next").click();
  await expect(wizard(page, "Look")).toBeVisible();
  await button(page, "Skip setup").click();

  await openView(page, "Organization");
  for (const name of [
    /^Ada,/,
    /^Project Site,/,
    /^Team Web, no lead, 0 agents$/,
  ]) {
    await expect(
      organizationTree(page).getByRole("treeitem", { name }),
    ).toBeVisible();
  }
});

test("the Done step names a custom CEO guide that the person saved (FR-007)", async ({
  page,
}) => {
  await openSetup(
    page,
    {},
    {
      setupState: '{"state":"in_progress","step":"done"}',
      ceoGuide: { customText: "My guide." },
    },
  );
  await expect(wizard(page, "Done")).toContainText("custom CEO guide");
});

test("Skip this step makes no project and no team", async ({ page }) => {
  await openSetup(page);
  await goToCeoStep(page);
  await makeCeo(page);
  await fillProjectAndTeam(page);
  await button(page, "Skip this step").click();
  await expect(wizard(page, "Look")).toBeVisible();
  expect(await requestsOf(page, "project.create")).toEqual([]);
  expect(await requestsOf(page, "team.create")).toEqual([]);
});

for (const [setting, text] of [
  ["on", "It is on now."],
  ["off", "It is off now"],
]) {
  test(`SC-011: with the structure setting ${setting}, the CEO and the Done step say so`, async ({
    page,
  }) => {
    await openSetup(page, { limits: { agents_change_structure: setting } });
    await goToCeoStep(page);
    await expect(wizard(page)).toContainText(text);
    await makeCeo(page);
    await button(page, "Next").click();
    await button(page, "Next").click();
    await expect(wizard(page, "Done")).toContainText(text);
  });
}

test("US2: a theme and a palette apply at once and stay", async ({ page }) => {
  await openSetup(
    page,
    {},
    { setupState: '{"state":"in_progress","step":"look"}' },
  );
  await wizard(page).getByRole("radio", { name: "Dark", exact: true }).check();
  await wizard(page).getByRole("radio", { name: "Nord" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "dark");
  await expect(wizard(page).getByRole("radio", { name: "Nord" })).toBeChecked();
  await page.reload();
  await expect(
    wizard(page).getByRole("radio", { name: "Dark", exact: true }),
  ).toBeChecked();
  await expect(wizard(page).getByRole("radio", { name: "Nord" })).toBeChecked();
});

test("an end in another window closes the wizard within 2 seconds (FR-009)", async ({
  page,
}) => {
  await openSetup(page);
  await goToCeoStep(page);
  await page.evaluate(
    (done) => window.__mockCore.setup.storeElsewhere(done),
    DONE,
  );
  await expect(wizard(page)).toHaveCount(0, {
    timeout: OTHER_WINDOW_BUDGET_MS,
  });
});

test("an office with a CEO shows it and makes no second one (FR-004)", async ({
  page,
}) => {
  await openWindow(
    page,
    {
      agents: [agent("ceo", "Ada")],
      hierarchy: {
        ceo: { id: "ceo", role: "ceo" },
        teams: [],
        unassigned: [],
      },
    },
    { setupState: '{"state":"in_progress","step":"ceo"}' },
  );
  await expect(wizard(page, "CEO")).toContainText(
    "This office has a CEO: Ada.",
  );
  await expect(field(page, "Name")).toHaveCount(0);
  await button(page, "Next").click();
  await expect(wizard(page, "Project and team")).toBeVisible();
  expect(await requestsOf(page, "agent.create")).toEqual([]);
});

test("the keyboard alone goes through the steps, focus starts on each heading, and Escape skips nothing", async ({
  page,
}) => {
  const heading = (title: string) =>
    wizard(page).getByRole("heading", { name: title, level: 2 });
  await openSetup(page);
  await expect(heading("Welcome")).toBeFocused();
  await expectNoViolations(page);
  // Twice: Chromium closes a dialog on a second Escape.
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(heading("Welcome")).toBeVisible();
  await page.keyboard.press("Tab");
  await expect(button(page, "Start setup")).toBeFocused();
  await page.keyboard.press("Enter");

  await expect(heading("Command line")).toBeFocused();
  await button(page, "Check").focus();
  await page.keyboard.press("Enter");
  await expect(button(page, "Next")).toBeEnabled();
  await expectNoViolations(page);
  await field(page, "Command").press("Enter");

  await expect(heading("CEO")).toBeFocused();
  await expectNoViolations(page);
  await field(page, "Working folder").fill("/work");
  await page.keyboard.press("Enter");

  await expect(heading("Project and team")).toBeFocused();
  await expectNoViolations(page);
  await button(page, "Next").press("Enter");
  await expect(heading("Look")).toBeFocused();
  await expectNoViolations(page);
  await button(page, "Next").press("Enter");
  await expect(heading("Done")).toBeFocused();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");
  await expect(heading("Done")).toBeVisible();
});

test("Escape closes an open list and leaves the wizard open", async ({
  page,
}) => {
  await openSetup(page);
  await button(page, "Start setup").click();
  await wizard(page).getByRole("combobox", { name: "Command preset" }).click();
  await expect(page.getByRole("option", { name: "Codex" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("option", { name: "Codex" })).toHaveCount(0);
  await expect(wizard(page, "Command line")).toBeVisible();
});
