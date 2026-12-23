// SPDX-License-Identifier: AGPL-3.0-or-later

// 0037: the definition form in the Settings tab of an agent. The mock core
// keeps the rules of the server (plan D12), so these tests read the form, its
// field errors, its locks, and the events that reach every window.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Session } from "../src/modules/agent/models/agent";
import { chooseOption } from "./support/choice-field";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  agentTreeRowWithStatus,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  officeScene,
  openWindow,
  terminalInput,
} from "./support/window-fixtures";

const ADA = "agent-ada";
const BO = "agent-bo";
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const STATUS_LOCK_TEXT =
  "Stop the agent to change its command, folder, or project.";
const SAVED_TEXT = "Definition saved.";
const CHANGED_ELSEWHERE_TEXT = "The definition changed in another window.";
const OTHER_ORIGIN_REASON =
  "Started with another command or folder; it cannot be continued.";
const NAME_LIMIT = 64;
const LOCKING_STATUSES = [
  { status: "starting", text: "starting" },
  { status: "working", text: "working" },
  { status: "waiting_for_input", text: "waiting for input" },
  { status: "asleep", text: "asleep" },
];

const OFFICE: OfficeSeed = {
  agents: [
    agent(ADA, "Ada", "stopped", { command: "claude" }),
    agent(BO, "Bo", "stopped"),
  ],
  projects: [SITE],
  hierarchy: {
    ceo: { id: ADA, role: "ceo" },
    teams: [],
    unassigned: [{ id: BO, role: null }],
  },
};

function session(overrides: Partial<Session> = {}): Session {
  return {
    id: "session-old",
    agent_id: ADA,
    cli_session_id: "cli-1",
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: 1_700_000_000_000,
    ended_at: 1_700_000_600_000,
    exit_result: "0",
    can_continue: true,
    ...overrides,
  };
}

const form = (page: Page): Locator =>
  agentRegion(page).getByRole("form", { name: "Agent definition" });
const saveButton = (page: Page): Locator =>
  form(page).getByRole("button", { name: "Save definition" });
const nameField = (page: Page): Locator => form(page).getByLabel("Name");
const commandField = (page: Page): Locator =>
  form(page).getByLabel("Command", { exact: true });
const presetField = (page: Page): Locator =>
  form(page).getByLabel("Command preset");
const folderField = (page: Page): Locator =>
  form(page).getByLabel("Working folder", { exact: true });
const projectField = (page: Page): Locator =>
  form(page).getByLabel("Project", { exact: true });

/** Writes the whole command, program included, as Custom takes it. */
async function fillWholeCommand(page: Page, command: string): Promise<void> {
  await chooseOption(presetField(page), { label: "Custom" });
  await commandField(page).fill(command);
}

/** The `agent.update` requests that the window sent, as their fields. */
async function updateRequests(page: Page): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "agent.update",
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

async function selectAgent(page: Page, name: string): Promise<void> {
  await openView(page, "Organization");
  await agentTreeRow(page, name).click();
}

async function openDefinition(
  page: Page,
  office: OfficeSeed = OFFICE,
  name = "Ada",
): Promise<void> {
  await openWindow(page, office);
  await selectAgent(page, name);
  await openAgentTab(page, "Settings");
  await expect(form(page)).toBeVisible();
}

async function saveDefinition(page: Page): Promise<void> {
  await saveButton(page).click();
}

test("the person changes the command of a stopped agent, saves, and starts it (SC-001)", async ({
  page,
}) => {
  await openDefinition(page, {
    ...OFFICE,
    agents: [agent(ADA, "Ada", "stopped", { command: "not-a-cli" })],
  });
  await expect(saveButton(page)).toBeDisabled();

  await commandField(page).fill("claude --model opus");
  await saveDefinition(page);

  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expect(commandField(page)).toHaveValue("claude --model opus");
  expect(await updateRequests(page)).toEqual([
    { agent_id: ADA, command: "claude --model opus" },
  ]);

  await openAgentTab(page, "Details");
  await agentRegion(page).getByRole("button", { name: "Start agent" }).click();
  await expect(agentHeading(page)).toHaveText("Ada");
  await openAgentTab(page, "Settings");
  await expect(form(page).getByText("claude --model opus")).toBeVisible();
  await expect(form(page).getByText(STATUS_LOCK_TEXT)).toHaveCount(3);
});

test("a rename of a working agent shows in the lists, header, terminal label, organization tree, and office view of two windows (SC-002)", async ({
  page,
  context,
}) => {
  const office: OfficeSeed = {
    ...OFFICE,
    agents: [agent(ADA, "Ada", "working"), agent(BO, "Bo", "stopped")],
  };
  const second = await context.newPage();
  await openDefinition(page, office);
  await openWindow(second, office);
  await selectAgent(second, "Ada");

  await nameField(page).fill("Ada Lovelace");
  await saveDefinition(page);

  for (const window of [page, second]) {
    const budget = { timeout: ITEM_UPDATE_BUDGET_MS };
    await expect(agentHeading(window)).toHaveText("Ada Lovelace", budget);
    await openView(window, "Organization");
    await expect(
      agentTreeRowWithStatus(window, "Ada Lovelace", "working"),
    ).toBeVisible(budget);
    await openAgentTab(window, "Terminal");
    await expect(terminalInput(window, "Ada Lovelace")).toBeAttached(budget);
    await openView(window, "Office");
    await expect(
      officeScene(window)
        .locator("button[data-agent-id]")
        .filter({ hasText: "Ada Lovelace" }),
    ).toBeVisible(budget);
  }
  const statuses = await page.evaluate(() => window.__mockCore.calls);
  expect(
    statuses.filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "agent.stop",
    ),
  ).toEqual([]);
});

test("two windows that save different fields both keep their change (SC-009)", async ({
  page,
  context,
}) => {
  const office: OfficeSeed = {
    ...OFFICE,
    agents: [agent(ADA, "Ada", "stopped")],
  };
  const second = await context.newPage();
  await openDefinition(page, office);
  await openWindow(second, office);
  await selectAgent(second, "Ada");
  await openAgentTab(second, "Settings");

  await chooseOption(presetField(second), { label: "Codex" });
  await commandField(second).fill("--fast");
  await nameField(page).fill("Ada Lovelace");
  await saveDefinition(page);
  await expect(nameField(second)).toHaveValue("Ada Lovelace", {
    timeout: ITEM_UPDATE_BUDGET_MS,
  });
  await expect(form(second).getByText(CHANGED_ELSEWHERE_TEXT)).toHaveCount(0);
  await expect(commandField(second)).toHaveValue("--fast");
  await saveDefinition(second);

  for (const window of [page, second]) {
    const budget = { timeout: ITEM_UPDATE_BUDGET_MS };
    await expect(nameField(window)).toHaveValue("Ada Lovelace", budget);
    await expect(presetField(window)).toHaveText("Codex", budget);
    await expect(commandField(window)).toHaveValue("--fast", budget);
  }
  expect(await updateRequests(second)).toEqual([
    { agent_id: ADA, command: "codex --fast" },
  ]);
});

interface RefusedInput {
  title: string;
  field: string;
  focus: (page: Page) => Locator;
  message: string;
  edit: (page: Page) => Promise<void>;
}

const REFUSED_INPUTS: RefusedInput[] = [
  {
    title: "an empty name",
    field: "name",
    focus: nameField,
    message: "name must not be empty",
    edit: (page) => nameField(page).fill(""),
  },
  {
    title: "a name over the length limit",
    field: "name",
    focus: nameField,
    message: `name must be at most ${NAME_LIMIT} characters`,
    edit: (page) => nameField(page).fill("a".repeat(NAME_LIMIT + 1)),
  },
  {
    title: "a taken name, in other letter case",
    field: "name",
    focus: nameField,
    message: "another agent already has this name",
    edit: (page) => nameField(page).fill("BO"),
  },
  {
    title: "an empty command",
    field: "command",
    focus: commandField,
    message: "command must not be empty",
    edit: (page) => fillWholeCommand(page, ""),
  },
  {
    title: "a relative working folder",
    field: "working_folder",
    focus: folderField,
    message: "working folder must be an absolute path",
    edit: (page) => folderField(page).fill("relative/folder"),
  },
  {
    title: "no working folder and no project",
    field: "working_folder",
    focus: folderField,
    message: "an agent needs a working folder or a project",
    edit: (page) => folderField(page).fill(""),
  },
];

for (const input of REFUSED_INPUTS) {
  test(`${input.title} is refused with its reason under the field and focus on it (SC-003)`, async ({
    page,
  }) => {
    await openDefinition(page);
    await input.edit(page);
    await saveDefinition(page);

    const field = form(page).locator(`[data-field="${input.field}"]`);
    await expect(field).toContainText(input.message);
    await expect(input.focus(page)).toBeFocused();
    await expect(form(page)).toContainText("1 field was refused.");
    await expect(form(page).getByText(SAVED_TEXT)).toHaveCount(0);
    await expect(agentHeading(page)).toHaveText("Ada");
  });
}

test("a deleted project is refused under the Project field, and focus moves there (SC-003)", async ({
  page,
}) => {
  await openDefinition(page);
  await chooseOption(projectField(page), { label: "Site" });
  await page.evaluate(() =>
    window.__mockCore.board.deleteProjectElsewhere("project-site"),
  );
  await saveDefinition(page);

  await expect(form(page).locator('[data-field="project_id"]')).toContainText(
    "the project does not exist",
  );
  await expect(projectField(page)).toBeFocused();
});

test("two refused fields are counted, and focus goes to the first one in form order", async ({
  page,
}) => {
  await openDefinition(page);
  await fillWholeCommand(page, "");
  await nameField(page).fill("");
  await saveDefinition(page);

  await expect(form(page)).toContainText("2 fields were refused.");
  await expect(nameField(page)).toBeFocused();
  await expect(form(page).locator('[data-field="command"]')).toContainText(
    "command must not be empty",
  );
});

for (const { status, text } of LOCKING_STATUSES) {
  test(`an agent that is ${text} shows its command, folder, and project as locked values with the reason (SC-004)`, async ({
    page,
  }) => {
    await openDefinition(page, {
      ...OFFICE,
      agents: [agent(ADA, "Ada", status, { project_id: SITE.id })],
    });

    await expect(nameField(page)).toBeEditable();
    await expect(commandField(page)).toHaveCount(0);
    await expect(folderField(page)).toHaveCount(0);
    await expect(projectField(page)).toHaveCount(0);
    await expect(form(page).getByText(STATUS_LOCK_TEXT)).toHaveCount(3);
    await expect(form(page).getByText("claude", { exact: true })).toBeVisible();
    await expect(form(page).getByText("/work/agent-ada")).toBeVisible();
    await expect(form(page).getByText("Site", { exact: true })).toBeVisible();
  });
}

test("a direct request to change a locked field is refused for each locking status (SC-004)", async ({
  page,
}) => {
  await openWindow(page, OFFICE);
  const answers = [];
  for (const { status } of LOCKING_STATUSES) {
    await page.evaluate(
      ([id, next]) => window.__mockCore.setAgentStatus(id, next),
      [ADA, status],
    );
    answers.push(
      await page.evaluate(async (id) => {
        try {
          const internals = (
            window as unknown as {
              __TAURI_INTERNALS__: {
                invoke(command: string, args: object): Promise<unknown>;
              };
            }
          ).__TAURI_INTERNALS__;
          await internals.invoke("send_request", {
            kind: "agent.update",
            fields: { agent_id: id, command: "other" },
          });
          return "kept";
        } catch (rejection) {
          return (rejection as { code: string }).code;
        }
      }, ADA),
    );
  }
  expect(answers).toEqual(["refused", "refused", "refused", "refused"]);
});

test("a lock that arrives with unsaved values keeps them beside the locked fields, and a save of the name alone is kept (FR-003, FR-009)", async ({
  page,
}) => {
  await openDefinition(page);
  await fillWholeCommand(page, "my-cli --flag");
  await folderField(page).fill("/work/elsewhere");

  await page.evaluate(() =>
    window.__mockCore.setAgentStatus("agent-ada", "working"),
  );

  await expect(commandField(page)).toHaveCount(0);
  await expect(form(page).getByText(STATUS_LOCK_TEXT)).toHaveCount(3);
  await expect(form(page).getByText("Unsaved value, not sent:")).toHaveCount(2);
  await expect(form(page)).toContainText("my-cli --flag");
  await expect(form(page)).toContainText("/work/elsewhere");
  await expect(saveButton(page)).toBeDisabled();

  await nameField(page).fill("Ada Lovelace");
  await expect(saveButton(page)).toBeEnabled();
  await saveDefinition(page);

  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expect(form(page).getByText(CHANGED_ELSEWHERE_TEXT)).toHaveCount(0);
  expect(await updateRequests(page)).toEqual([
    { agent_id: ADA, name: "Ada Lovelace" },
  ]);
  await expect(form(page)).toContainText("my-cli --flag");
});

test("an agent with its own worktree shows its folder and project as locked, and a rename is kept", async ({
  page,
}) => {
  await openDefinition(page, {
    ...OFFICE,
    agents: [
      agent(ADA, "Ada", "stopped", {
        worktree: {
          repository: "/work/repo",
          base: "main",
          branch: "ada-branch",
          folder: "/data/worktrees/agent-ada",
        },
      }),
    ],
  });

  await expect(commandField(page)).toBeEditable();
  await expect(folderField(page)).toHaveCount(0);
  await expect(projectField(page)).toHaveCount(0);
  await expect(
    form(page).getByText("Locked because this agent has its own worktree."),
  ).toHaveCount(2);

  await nameField(page).fill("Ada Two");
  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expect(form(page)).toContainText("ada-branch");
});

test("a session from before a command change shows the reason and no Continue (SC-005)", async ({
  page,
}) => {
  await openDefinition(page, {
    ...OFFICE,
    sessions: { [ADA]: [session()] },
  });
  await openAgentTab(page, "Details");
  await expect(
    agentRegion(page).getByRole("button", { name: /^Continue session from/ }),
  ).toHaveCount(1);

  await openAgentTab(page, "Settings");
  await fillWholeCommand(page, "other-cli");
  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await selectAgent(page, "Bo");
  await selectAgent(page, "Ada");
  await openAgentTab(page, "Details");

  await expect(
    agentRegion(page).getByText(`Cannot continue: ${OTHER_ORIGIN_REASON}`),
  ).toBeVisible();
  await expect(
    agentRegion(page).getByRole("button", { name: /^Continue session from/ }),
  ).toHaveCount(0);
});

test("a change of the flags only keeps an earlier session continuable, a seeded session of another origin does not (SC-005)", async ({
  page,
}) => {
  await openDefinition(page, {
    ...OFFICE,
    sessions: {
      [ADA]: [
        session({ id: "session-new", started_at: 1_700_001_000_000 }),
        session({ id: "session-old" }),
      ],
    },
    sessionsOfOtherOrigin: ["session-old"],
  });
  await commandField(page).fill("claude --verbose");
  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await selectAgent(page, "Bo");
  await selectAgent(page, "Ada");
  await openAgentTab(page, "Details");

  await expect(
    agentRegion(page).getByRole("button", { name: /^Continue session from/ }),
  ).toHaveCount(1);
  await expect(
    agentRegion(page).getByText(`Cannot continue: ${OTHER_ORIGIN_REASON}`),
  ).toHaveCount(1);
});

test("a save from another window shows the note and keeps the draft (FR-009)", async ({
  page,
  context,
}) => {
  const second = await context.newPage();
  await openDefinition(page);
  await openDefinition(second);

  await nameField(page).fill("Ada Draft");
  await nameField(second).fill("Ada Lovelace");
  await saveDefinition(second);
  await expect(form(second).getByText(SAVED_TEXT)).toBeVisible();

  await expect(form(page).getByText(CHANGED_ELSEWHERE_TEXT)).toBeVisible();
  await expect(nameField(page)).toHaveValue("Ada Draft");
  await expectNoViolations(page);

  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expect(form(page).getByText(CHANGED_ELSEWHERE_TEXT)).toHaveCount(0);
  await expect(agentHeading(second)).toHaveText("Ada Draft");
});

test("the form has no serious violation in its default, locked, refused, and saved states (SC-008)", async ({
  page,
}) => {
  await openDefinition(page);
  await expectNoViolations(page);

  await nameField(page).fill("");
  await saveDefinition(page);
  await expect(form(page)).toContainText("1 field was refused.");
  await expectNoViolations(page);

  await nameField(page).fill("Ada Lovelace");
  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expectNoViolations(page);

  await page.evaluate(() =>
    window.__mockCore.setAgentStatus("agent-ada", "working"),
  );
  await expect(form(page).getByText(STATUS_LOCK_TEXT).first()).toBeVisible();
  await expectNoViolations(page);
});

test("the name is changed and saved with the keyboard alone (SC-008)", async ({
  page,
}) => {
  await openDefinition(page);

  await nameField(page).focus();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("Ada Keys");
  await page.keyboard.press("Enter");

  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();
  await expect(agentHeading(page)).toHaveText("Ada Keys");
  expect(await updateRequests(page)).toEqual([
    { agent_id: ADA, name: "Ada Keys" },
  ]);
});

test("a kept change adds one action record entry without the command (SC-007)", async ({
  page,
}) => {
  await openDefinition(page);
  await fillWholeCommand(page, "secret-looking --token abc");
  await nameField(page).fill("Ada Two");
  await saveDefinition(page);
  await expect(form(page).getByText(SAVED_TEXT)).toBeVisible();

  await openAgentTab(page, "Details");
  const entry = agentRegion(page).getByText("Changed the definition");
  await expect(entry).toHaveCount(1);
  await expect(agentRegion(page)).toContainText("name: Ada -> Ada Two");
  await expect(agentRegion(page)).not.toContainText("--token");
});

test("the Settings tab asks before it discards unsaved definition changes (PB-4)", async ({
  page,
}) => {
  await openDefinition(page);
  await fillWholeCommand(page, "changed-cli");

  await openAgentTab(page, "Details");
  const dialog = page.getByRole("dialog", { name: "Discard changes?" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(commandField(page)).toHaveValue("changed-cli");

  await openAgentTab(page, "Details");
  await dialog.getByRole("button", { name: "Discard changes" }).click();
  await expect(agentRegion(page).locator("#agent-tab-details")).toHaveAttribute(
    "aria-selected",
    "true",
  );
});

test.describe("the Safety switch", () => {
  const SECTION = "Definitions edited by agents";
  const SWITCH = "Agents may edit agent definitions";

  test("reads on by default and saves off (FR-010)", async ({ page }) => {
    await openWindow(page, OFFICE);
    await openView(page, "Settings");
    const section = page.getByRole("region", { name: SECTION });
    const toggle = section.getByRole("switch", { name: SWITCH });

    await expect(toggle).toBeChecked();
    await expect(section).toContainText(
      "On: agents may edit agent definitions.",
    );
    await toggle.focus();
    await page.keyboard.press("Space");
    await expect(section).toContainText(
      "Off: agents cannot edit agent definitions.",
    );
    await section
      .getByRole("button", { name: "Save definition setting" })
      .click();

    await expect(
      section.getByText("The definition setting was saved."),
    ).toBeVisible();
    const settings = await page.evaluate(() => window.__mockCore.settings);
    expect(
      settings.filter((setting) => setting.key === "agents_edit_definitions"),
    ).toEqual([{ key: "agents_edit_definitions", value: "off" }]);
    await expectNoViolations(page);
  });

  test("reads a stored off", async ({ page }) => {
    await installMockCore(page, {
      initialState: { status: "connected" },
      office: { ...OFFICE, limits: { agents_edit_definitions: "off" } },
    });
    await page.goto("/");
    await openView(page, "Settings");
    const section = page.getByRole("region", { name: SECTION });

    await expect(
      section.getByRole("switch", { name: SWITCH }),
    ).not.toBeChecked();
    await expect(section).toContainText(
      "Off: agents cannot edit agent definitions.",
    );
  });
});
