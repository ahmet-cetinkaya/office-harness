// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";
import type { Agent } from "../../src/modules/agent/models/agent";
import type {
  HierarchyTree,
  HierarchyTreeTeam,
} from "../../src/modules/hierarchy/models/hierarchy";
import {
  checkedUnavailable,
  MOCK_APP_VERSION,
  storedOfficeView,
  type MockCoreOptions,
  type OfficeSeed,
} from "./mock-core";
import { agent, officeScene, openWindow } from "./window-fixtures";

/** The full word of each status of 0001/FR-014, as the plate shows it. */
export const STATUS_WORDS: Record<string, string> = {
  working: "working",
  waiting_for_input: "waiting for input",
  failed: "failed",
  asleep: "asleep",
  stopped: "stopped",
  starting: "starting",
  exited: "exited",
  interrupted: "interrupted",
};

/** The eyes that the table "Eyes by status" gives each status. */
export const EYE_SHAPES: Record<string, string> = {
  working: "open",
  waiting_for_input: "open",
  failed: "cross",
  asleep: "closed",
  stopped: "open",
  starting: "half",
  exited: "closed",
  interrupted: "half",
};

export const CEO_ID = "agent-0";

export const agentId = (index: number): string => `agent-${index}`;
export const agentName = (index: number): string =>
  `Agent ${String(index).padStart(3, "0")}`;

export interface CompanyShape {
  /** The number of agents of each team, the lead included. Oldest team first. */
  teamSizes: number[];
  /** Agents without a role. */
  looseAgents: number;
  /** The names of the teams, oldest first; "Team 1" and up when left out. */
  teamNames?: string[];
}

export interface Company {
  agents: Agent[];
  hierarchy: HierarchyTree;
}

/**
 * A CEO, the teams of the shape, and the agents without a role, numbered in
 * that order: agent 0 is the CEO, the next one leads the oldest team.
 */
export function company(shape: CompanyShape): Company {
  let next = 1;
  const teams: HierarchyTreeTeam[] = shape.teamSizes.map((size, order) => {
    const ids = Array.from({ length: size }, () => agentId(next++));
    return {
      id: `team-${order + 1}`,
      name: shape.teamNames?.[order] ?? `Team ${order + 1}`,
      project_id: null,
      created_at: order + 1,
      lead: { id: ids[0], role: "lead" },
      members: ids.slice(1).map((id) => ({ id, role: "member" })),
    };
  });
  const total = next + shape.looseAgents;
  return {
    agents: Array.from({ length: total }, (_, index) =>
      agent(agentId(index), agentName(index)),
    ),
    hierarchy: { ceo: { id: CEO_ID, role: "ceo" }, teams, unassigned: [] },
  };
}

export const floorOf = (page: Page, label: string): Locator =>
  officeScene(page).getByRole("group", { name: `Floor ${label}` });

/** The desk of an agent, wherever it stands in the building. */
export const deskOf = (page: Page, id: string): Locator =>
  officeScene(page).locator(`button[data-agent-id="${id}"]`);

/** Every desk of the building, in reading order. */
export const allDesks = (page: Page): Locator =>
  officeScene(page).locator("button[data-agent-id]");

/** Sends the status of an agent to the window, as the server does. */
export function pushStatus(
  page: Page,
  id: string,
  status: string,
): Promise<void> {
  return page.evaluate(
    ({ agentId: target, next }) =>
      window.__mockCore.pushEvent({
        type: "agent.status",
        agent_id: target,
        status: next,
      }),
    { agentId: id, next: status },
  );
}

/**
 * Opens the window with the Office in the Flat fallback, for the specs of the
 * Flat building, which keeps its behavior (0051/PB-1): the scene is stored as
 * not able to start on this app version, so the fallback shows at once with
 * its notice and no check (0070/D8). A spec's own stored view still wins.
 */
export function openFlatWindow(
  page: Page,
  office: OfficeSeed = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  const appVersion = options.appVersion ?? MOCK_APP_VERSION;
  return openWindow(
    page,
    {
      lastView: storedOfficeView(
        checkedUnavailable("cannot_start", appVersion),
      ),
      ...office,
    },
    options,
  );
}
