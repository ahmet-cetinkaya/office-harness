// SPDX-License-Identifier: AGPL-3.0-or-later

// 0052 task sessions: the task id and name before the task line, one line
// per task session with its name, id, times, and states, a reopen from the
// list, and the new action record entries. Every step runs by keyboard, and
// axe scans the session list in each state.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent, Session } from "../src/modules/agent/models/agent";
import type { ActionEntry } from "../src/modules/audit/models/action-entry";
import { installMockCore } from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const STARTED_AT = 1_700_000_000_000;
const MINUTE_MS = 60_000;

interface Member {
  id: string;
  name: string;
  command: string;
  /** The CLI keeps the name in the office only (FR-003). */
  namesInOffice: boolean;
  /** The CLI cannot reopen the earlier task session (FR-005). */
  lostFirstSession: boolean;
}

const MEMBERS: Member[] = [
  {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    namesInOffice: false,
    lostFirstSession: false,
  },
  {
    id: "agent-bob",
    name: "Bob",
    command: "codex",
    namesInOffice: true,
    lostFirstSession: true,
  },
  {
    id: "agent-cy",
    name: "Cy",
    command: "gemini",
    namesInOffice: true,
    lostFirstSession: false,
  },
];

const TASKS = [
  { id: "T-1", name: "fix login" },
  { id: "T-2", name: "add search" },
];

function agentOf(member: Member): Agent {
  const current = TASKS[1];
  return {
    id: member.id,
    name: member.name,
    command: member.command,
    working_folder: `/work/${member.name.toLowerCase()}`,
    project_id: null,
    machine_id: "machine",
    status: "stopped",
    created_at: STARTED_AT,
    last_line: null,
    task: { text: "Add a search box", set_at: Date.now(), source: "directive" },
    task_id: current.id,
    task_name: current.name,
  };
}

function sessionsOf(member: Member): Session[] {
  return TASKS.map((task, index) => ({
    id: `${member.id}-${task.id}`,
    agent_id: member.id,
    cli_session_id: `cli-${member.id}-${task.id}`,
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: STARTED_AT + index * 10 * MINUTE_MS,
    ended_at: STARTED_AT + (index * 10 + 5) * MINUTE_MS,
    exit_result: "0",
    can_continue: true,
    session_name: `web ${task.name} ${task.id}`,
    task_id: task.id,
    task_name: task.name,
    last_used_at: STARTED_AT + (index * 10 + 4) * MINUTE_MS,
    name_in_cli: !member.namesInOffice,
    can_reopen: !(member.lostFirstSession && index === 0),
  })).reverse();
}

function entry(id: number, action: string, detail: string): ActionEntry {
  return {
    id,
    actor: "agent:agent-lead",
    agent_id: "agent-ada",
    action,
    result: "ok",
    at: STARTED_AT + id * MINUTE_MS,
    detail,
  };
}

const ADA_ACTIONS: ActionEntry[] = [
  entry(1, "task_session_opened", "task T-1: new run"),
  entry(2, "task_session_named", "task T-1"),
  entry(3, "task_session_opened", "task T-2: new run"),
  entry(4, "task_name_in_office", "task T-2: name kept in the office"),
  entry(5, "task_cut_off", "task T-2"),
];

async function openOffice(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: MEMBERS.map(agentOf),
      sessions: Object.fromEntries(
        MEMBERS.map((member) => [member.id, sessionsOf(member)]),
      ),
      actions: ADA_ACTIONS,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(agentTreeRow(page, "Ada")).toBeVisible();
}

async function openDetailsByKeyboard(page: Page, name: string): Promise<void> {
  await agentTreeRow(page, name).focus();
  await page.keyboard.press("Enter");
  await openAgentTab(page, "Details");
  await expect(page.getByRole("heading", { name: "Sessions" })).toBeVisible();
}

function sessionList(page: Page): Locator {
  return page.getByRole("region", { name: "Sessions" });
}

function sessionLine(page: Page, sessionName: string): Locator {
  return sessionList(page)
    .getByRole("listitem")
    .filter({ hasText: sessionName });
}

function actionRecord(page: Page): Locator {
  return page.getByRole("region", { name: "Action record" });
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page })
    .include('[aria-labelledby="sessions-heading"]')
    .analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

test("each member's row shows the task id and name before the task line", async ({
  page,
}) => {
  await openOffice(page);

  for (const member of MEMBERS) {
    await expect(agentTreeRow(page, member.name)).toContainText(
      "T-2 add search · Task given",
    );
  }
});

test("each task session is one line with its name, id, times, and states", async ({
  page,
}) => {
  await openOffice(page);

  for (const member of MEMBERS) {
    await openDetailsByKeyboard(page, member.name);
    await expect(sessionList(page).getByRole("listitem")).toHaveCount(
      TASKS.length,
    );
    for (const task of TASKS) {
      const line = sessionLine(page, `web ${task.name} ${task.id}`);
      await expect(line).toContainText(
        `web ${task.name} ${task.id}, task ${task.id}`,
      );
      await expect(line).toContainText("Started ");
      await expect(line).toContainText("Last used ");
      await expect(line).toHaveAccessibleName(
        new RegExp(`^web ${task.name} ${task.id}, task ${task.id} Started `),
      );
      if (member.namesInOffice) {
        await expect(line).toContainText("name not in the CLI");
        await expect(line).toHaveAccessibleName(/name not in the CLI/);
      } else {
        await expect(line).not.toContainText("name not in the CLI");
      }
    }
    await expectNoSeriousViolations(page);
  }
});

test("a line that cannot be reopened has no continue button", async ({
  page,
}) => {
  await openOffice(page);
  await openDetailsByKeyboard(page, "Bob");

  const lost = sessionLine(page, "web fix login T-1");
  await expect(lost).toContainText("cannot be reopened");
  await expect(lost).toHaveAccessibleName(/cannot be reopened$/);
  await expect(lost.getByRole("button")).toHaveCount(0);
  await expect(lost).not.toContainText("Cannot continue");

  const kept = sessionLine(page, "web add search T-2");
  await expect(kept).not.toContainText("cannot be reopened");
  await expect(
    kept.getByRole("button", { name: /^Continue session from/ }),
  ).toBeVisible();
  await expectNoSeriousViolations(page);
});

test("the person reopens an earlier task session from the list by keyboard", async ({
  page,
}) => {
  await openOffice(page);
  await openDetailsByKeyboard(page, "Ada");

  const earlier = sessionLine(page, "web fix login T-1");
  const reopen = earlier.getByRole("button", {
    name: /^Continue session from .*web fix login T-1/,
  });
  await reopen.focus();
  await page.keyboard.press("Enter");

  await expect(actionRecord(page)).toContainText(
    "Reopened a task session by user. Succeeded. Detail: task T-1",
  );
  await expect(agentTreeRow(page, "Ada")).toContainText(
    "T-1 fix login · Task given",
  );
  await expect(sessionList(page).getByRole("listitem")).toHaveCount(
    TASKS.length,
  );
  await expect(sessionLine(page, "web fix login T-1")).toContainText("Running");
  await expect(
    sessionLine(page, "web fix login T-1").getByRole("button", {
      name: /^Continue session from/,
    }),
  ).toBeFocused();
  await expectNoSeriousViolations(page);
});

test("the action record shows the task session entries as text", async ({
  page,
}) => {
  await openOffice(page);
  await openDetailsByKeyboard(page, "Ada");

  const record = actionRecord(page);
  for (const text of [
    "Opened a task session",
    "Named a task session in the CLI",
    "Kept the task session name in the office",
    "Cut off a task",
  ]) {
    await expect(record).toContainText(text);
  }
  await expect(record).toContainText(
    "Detail: task T-2: name kept in the office",
  );
});
