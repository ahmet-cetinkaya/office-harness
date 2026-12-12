// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import { installMockCore, sentTerminalInputs } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agentTreeRowWithStatus,
  organizationTree,
} from "./support/window-fixtures";

// 0003/SC-001 and SC-007 name 30 agents in 3 projects: 3 projects of 10.
const PROJECT_COUNT = 3;
const AGENTS_PER_PROJECT = 10;
const AGENT_COUNT = PROJECT_COUNT * AGENTS_PER_PROJECT;
const WAITING_AGENT_INDEX = 17;
/** SC-007: the person finds the waiting agent and types within 10 seconds. */
const FIND_AND_TYPE_LIMIT_MS = 10_000;

const PROJECTS = Array.from({ length: PROJECT_COUNT }, (_, floor) => ({
  id: `project-${floor}`,
  name: `Floor ${floor}`,
  folder: `/work/floor-${floor}`,
}));

function agentName(index: number): string {
  return `Agent ${String(index).padStart(2, "0")}`;
}

const AGENTS: Agent[] = Array.from({ length: AGENT_COUNT }, (_, index) => ({
  id: `agent-${index}`,
  name: agentName(index),
  command: "claude",
  working_folder: `/work/${index}`,
  project_id: PROJECTS[Math.floor(index / AGENTS_PER_PROJECT)].id,
  machine_id: "machine",
  status: "working",
  created_at: 1_700_000_000_000 + index,
  last_line: null,
}));

function agentRow(page: Page, index: number, status?: string): Locator {
  const name = agentName(index);
  return status
    ? agentTreeRowWithStatus(page, name, status)
    : organizationTree(page).getByRole("treeitem", {
        name: new RegExp(`^${name},`),
      });
}

/** Each agent's id with the key of the last project row above it, in tree order. */
async function projectKeyOfEachAgent(page: Page): Promise<string[][]> {
  const keys = await organizationTree(page)
    .getByRole("treeitem")
    .evaluateAll((rows) => rows.map((row) => row.getAttribute("data-row-key")));
  let projectKey = "";
  const pairs: string[][] = [];
  for (const key of keys) {
    if (key?.startsWith("project:")) projectKey = key;
    if (key?.startsWith("agent:")) {
      pairs.push([key.slice("agent:".length), projectKey]);
    }
  }
  return pairs;
}

async function openPanelWith30Agents(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENTS, projects: PROJECTS },
  });
  await page.goto("/");
  await openView(page, "Organization");
}

test("the panel lists 30 agents of 3 projects, each with its project and status", async ({
  page,
}) => {
  await openPanelWith30Agents(page);

  for (let index = 0; index < AGENT_COUNT; index += 1) {
    await expect(agentRow(page, index, "working")).toBeVisible();
  }
  // The project of each agent is the project row above it in the tree.
  expect(await projectKeyOfEachAgent(page)).toEqual(
    AGENTS.map((known) => [known.id, `project:${known.project_id}`]),
  );
  const report = await new AxeBuilder({ page }).analyze();
  expect(
    report.violations.filter((violation) =>
      ["serious", "critical"].includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
});

test("a burst of status changes updates the rows in place and keeps selection and focus (SC-001)", async ({
  page,
}) => {
  await openPanelWith30Agents(page);
  const selected = agentRow(page, 5, "working");
  await selected.click();
  await expect(selected).toHaveAttribute("aria-selected", "true");
  await selected.focus();

  await page.evaluate((count) => {
    for (let index = 0; index < count; index += 1) {
      window.__mockCore.pushEvent({
        type: "agent.status",
        agent_id: `agent-${index}`,
        status: index % 2 === 0 ? "waiting_for_input" : "stopped",
      });
    }
  }, AGENT_COUNT);

  for (let index = 0; index < AGENT_COUNT; index += 1) {
    const status = index % 2 === 0 ? "waiting for input" : "stopped";
    await expect(agentRow(page, index, status)).toBeVisible();
  }
  const updated = agentRow(page, 5, "stopped");
  await expect(updated).toHaveAttribute("aria-selected", "true");
  await expect(updated).toBeFocused();
});

test("the person finds the waiting agent among 30 and types within 10 seconds (SC-007)", async ({
  page,
}) => {
  await openPanelWith30Agents(page);
  const started = Date.now();

  await page.evaluate((agentId) => {
    window.__mockCore.pushEvent({
      type: "agent.status",
      agent_id: agentId,
      status: "waiting_for_input",
    });
  }, `agent-${WAITING_AGENT_INDEX}`);
  const waiting = agentRow(page, WAITING_AGENT_INDEX, "waiting for input");
  await waiting.focus();
  await page.keyboard.press("Enter");

  const input = page.getByLabel(
    `Terminal of ${agentName(WAITING_AGENT_INDEX)}`,
    {
      exact: true,
    },
  );
  await expect(input).toBeFocused();
  await page.keyboard.type("y");

  await expect
    .poll(async () => (await sentTerminalInputs(page)).join(""))
    .toBe("y");
  expect(Date.now() - started).toBeLessThan(FIND_AND_TYPE_LIMIT_MS);
});
