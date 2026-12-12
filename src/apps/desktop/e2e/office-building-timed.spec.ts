// SPDX-License-Identifier: AGPL-3.0-or-later

// The modified 0005 criteria that 0032 sets for the building: SC-001 (12
// agents in 3 teams), SC-002 (50 changes of each kind), SC-003 (50 samples
// against the Agents view), SC-004 (100 agents in 10 teams), and SC-007
// (reduce motion).

import { expect, test, type Page } from "@playwright/test";
import {
  agentId,
  agentName,
  allDesks,
  company,
  deskOf,
  EYE_SHAPES,
  pushStatus,
  STATUS_WORDS,
  openFlatWindow,
} from "./support/building-fixtures";
import { openView } from "./support/navigation";
import {
  agentsList,
  ITEM_UPDATE_BUDGET_MS,
  officeScene,
  searchField,
  SECOND_MS,
  terminalInput,
} from "./support/window-fixtures";

const FIND_AND_OPEN_BUDGET_MS = 10 * SECOND_MS;
const SCALE_SHOW_BUDGET_MS = 2 * SECOND_MS;
const SCALE_FIND_AND_OPEN_BUDGET_MS = 15 * SECOND_MS;
const CHANGES = 50;
const TWELVE_AGENTS = { teamSizes: [3, 3, 3], looseAgents: 2 };
const AGENT_COUNT = 12;
const STATUS_ORDER = Object.keys(STATUS_WORDS);

const lineOf = (step: number): string => `step ${step} done`;

test("0005/SC-001: from the Agents view, one of 12 agents is found and opened in under 10 seconds", async ({
  page,
}) => {
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await openView(page, "Agents");

  const startedAt = Date.now();
  await openView(page, "Office");
  await deskOf(page, agentId(7)).click();
  await expect(terminalInput(page, agentName(7))).toBeFocused();

  expect(Date.now() - startedAt).toBeLessThan(FIND_AND_OPEN_BUDGET_MS);
});

test("0005/SC-002: 50 changes of status show on the plate, and 50 changes of line show in the name and the focus card, each within 2 seconds", async ({
  page,
}) => {
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await expect(allDesks(page)).toHaveCount(AGENT_COUNT);
  const changesOfAgent = new Map<number, number>();

  for (let change = 0; change < CHANGES; change += 1) {
    const index = change % AGENT_COUNT;
    const count = (changesOfAgent.get(index) ?? 0) + 1;
    changesOfAgent.set(index, count);
    const status = STATUS_ORDER[count % STATUS_ORDER.length];
    await pushStatus(page, agentId(index), status);
    await expect(
      deskOf(page, agentId(index)).locator("[data-plate-status]"),
    ).toHaveText(STATUS_WORDS[status], { timeout: ITEM_UPDATE_BUDGET_MS });
  }

  for (let change = 0; change < CHANGES; change += 1) {
    const desk = deskOf(page, agentId(change % AGENT_COUNT));
    await desk.focus();
    await page.evaluate(
      ({ id, line }) => window.__mockCore.pushAgentLine(id, line),
      { id: agentId(change % AGENT_COUNT), line: lineOf(change) },
    );
    await expect(desk).toHaveAccessibleName(
      new RegExp(`last output: ${lineOf(change)}$`),
      { timeout: ITEM_UPDATE_BUDGET_MS },
    );
    await expect(officeScene(page).locator("[data-focus-card]")).toContainText(
      lineOf(change),
      { timeout: ITEM_UPDATE_BUDGET_MS },
    );
  }
});

const SAMPLE_ROUNDS = 5;
const MIN_SAMPLES = 50;

async function pushRound(page: Page, round: number): Promise<void> {
  const status = STATUS_ORDER[(round + 1) % STATUS_ORDER.length];
  await page.evaluate(
    ({ ids, next, count }) => {
      ids.forEach((id, index) => {
        window.__mockCore.pushEvent({
          type: "agent.status",
          agent_id: id,
          status: next,
        });
        window.__mockCore.pushAgentLine(id, `round ${count} agent ${index}`);
      });
    },
    {
      ids: Array.from({ length: AGENT_COUNT }, (_, index) => agentId(index)),
      next: status,
      count: round,
    },
  );
}

test("0005/SC-003: the Office and Agents views show the same status and last line in 50 samples", async ({
  page,
}) => {
  const { agents, hierarchy } = company(TWELVE_AGENTS);
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  let samples = 0;

  for (let round = 0; round < SAMPLE_ROUNDS; round += 1) {
    await pushRound(page, round);
    const word = STATUS_WORDS[STATUS_ORDER[(round + 1) % STATUS_ORDER.length]];
    const lastDesk = deskOf(page, agentId(AGENT_COUNT - 1));
    await expect(lastDesk).toHaveAccessibleName(
      new RegExp(`last output: round ${round} agent ${AGENT_COUNT - 1}$`),
    );

    for (let index = 0; index < AGENT_COUNT; index += 1) {
      const line = `round ${round} agent ${index}`;
      const desk = deskOf(page, agentId(index));
      await expect(desk.locator("[data-plate-status]")).toHaveText(word);
      await expect(desk).toHaveAccessibleName(
        new RegExp(`last output: ${line}$`),
      );
      await desk.focus();
      await expect(
        officeScene(page).locator("[data-focus-card]"),
      ).toContainText(line);
    }

    await openView(page, "Agents");
    for (let index = 0; index < AGENT_COUNT; index += 1) {
      const row = agentsList(page).locator(
        `button[data-agent-id="${agentId(index)}"]`,
      );
      await expect(row).toHaveAccessibleName(
        new RegExp(`, ${word}.*, round ${round} agent ${index}$`),
      );
      samples += 1;
    }
    await openView(page, "Office");
  }

  expect(samples).toBeGreaterThanOrEqual(MIN_SAMPLES);
});

test("0005/SC-004: 100 agents in 10 teams show in under 2 seconds, and one is found and opened in under 15 seconds", async ({
  page,
}) => {
  const { agents, hierarchy } = company({
    teamSizes: Array.from({ length: 10 }, () => 9),
    looseAgents: 9,
  });
  expect(agents).toHaveLength(100);
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  await openView(page, "Agents");

  // The clock runs in the page, so the test's own round trips do not count.
  const showMs = await page.evaluate(async (deskCount) => {
    const link = [...document.querySelectorAll<HTMLElement>("nav a")].find(
      (candidate) => candidate.textContent?.trim() === "Office",
    );
    const startedAt = performance.now();
    link!.click();
    while (
      document.querySelectorAll("[data-building-view] [data-agent-id]").length <
      deskCount
    ) {
      await new Promise((resolve) => requestAnimationFrame(resolve));
    }
    return performance.now() - startedAt;
  }, agents.length);
  expect(showMs).toBeLessThan(SCALE_SHOW_BUDGET_MS);

  const startedAt = Date.now();
  await searchField(page).fill(agentName(87));
  await deskOf(page, agentId(87)).click();
  await expect(terminalInput(page, agentName(87))).toBeFocused();
  expect(Date.now() - startedAt).toBeLessThan(SCALE_FIND_AND_OPEN_BUDGET_MS);
});

test.describe("0005/SC-007: reduce motion", () => {
  test.use({ reducedMotion: "reduce" });

  test("12 agents change status and nothing moves, and each character keeps the eyes of its status", async ({
    page,
  }) => {
    const { agents, hierarchy } = company(TWELVE_AGENTS);
    await openFlatWindow(page, { agents, projects: [], hierarchy });
    await expect(allDesks(page)).toHaveCount(AGENT_COUNT);

    const changed = agents.map((entry, index) => ({
      id: entry.id,
      status: STATUS_ORDER[index % STATUS_ORDER.length],
    }));
    await page.evaluate((changes) => {
      for (const { id, status } of changes) {
        window.__mockCore.pushEvent({
          type: "agent.status",
          agent_id: id,
          status,
        });
      }
    }, changed);

    for (const { id, status } of changed) {
      await expect(deskOf(page, id).locator("[data-plate-status]")).toHaveText(
        STATUS_WORDS[status],
      );
      await expect(deskOf(page, id).locator("[data-shape]")).toHaveAttribute(
        "data-shape",
        EYE_SHAPES[status],
      );
    }

    const moving = await page.evaluate(() => ({
      running: document
        .getAnimations()
        .filter((animation) => animation.playState === "running").length,
      animated: [...document.querySelectorAll("[data-building-view] *")].filter(
        (element) => getComputedStyle(element).animationName !== "none",
      ).length,
    }));
    expect(moving).toEqual({ running: 0, animated: 0 });
  });
});
