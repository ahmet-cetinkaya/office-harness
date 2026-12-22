// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../../src/modules/agent/models/agent";
import type {
  NeedsYouItem,
  NeedsYouKind,
} from "../../src/modules/needs-you/models/needs-you";
import {
  installMockCore,
  type MockCoreOptions,
  type OfficeSeed,
} from "./mock-core";

export const SECOND_MS = 1_000;
/** Longer than the one second write window of the last view. */
export const LAST_VIEW_WRITE_MS = 1_200;
/** The budget of 0031/SC-004 and SC-009 for an item to change. */
export const ITEM_UPDATE_BUDGET_MS = 2_000;
export const JUMP_KEY = "Control+Shift+J";

export function agent(
  id: string,
  name: string,
  status = "working",
  extra: Partial<Agent> = {},
): Agent {
  return {
    id,
    name,
    command: "claude",
    working_folder: `/work/${id}`,
    project_id: null,
    machine_id: "machine",
    status,
    created_at: 1_700_000_000_000,
    last_line: null,
    ...extra,
  };
}

export function item(
  agentId: string,
  kind: NeedsYouKind,
  waitedMs: number,
): NeedsYouItem {
  const firstEventAt = Date.now() - waitedMs;
  return {
    agent_id: agentId,
    kind,
    detail: null,
    first_event_at: firstEventAt,
    latest_at: firstEventAt,
    origin_notification_id: null,
    report: null,
  };
}

/** Opens the connected window; it starts on the Office view. */
export async function openWindow(
  page: Page,
  office: OfficeSeed = {},
  options: Partial<MockCoreOptions> = {},
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [], projects: [], ...office },
    ...options,
  });
  await page.goto("/");
}

/** The agent region is a complementary landmark, or main in the one-region layout. */
export const agentRegion = (page: Page): Locator =>
  page.locator("[data-region='agent'][aria-label='Agent']");
export const shortList = (page: Page): Locator =>
  page.getByRole("region", { name: "Waiting on you" });
export const terminalInput = (page: Page, name: string): Locator =>
  page.getByLabel(`Terminal of ${name}`, { exact: true });
export const agentHeading = (page: Page): Locator =>
  page.locator("#agent-heading");
export const statusBar = (page: Page): Locator => page.getByRole("contentinfo");
export const officeScene = (page: Page): Locator =>
  page.getByRole("region", { name: "Office building" });
const escapeRegExp = (text: string): string =>
  text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

export const organizationTree = (page: Page): Locator =>
  page.getByRole("tree", { name: "Organization" });
/** An agent's row in the Organization tree, whose name starts with the agent's name. */
export const agentTreeRow = (page: Page, name: string): Locator =>
  organizationTree(page).getByRole("treeitem", {
    name: new RegExp(`^${escapeRegExp(name)},`),
  });
/** An agent's tree row whose name says this status among its parts. */
export const agentTreeRowWithStatus = (
  page: Page,
  name: string,
  status: string,
): Locator =>
  organizationTree(page).getByRole("treeitem", {
    name: new RegExp(
      `^${escapeRegExp(name)}, (?:[^,]*, )*${escapeRegExp(status)}(?:,|$)`,
    ),
  });
export const projectSwitcher = (page: Page): Locator =>
  page.getByLabel("Project", { exact: true });
export const searchField = (page: Page): Locator =>
  page.getByLabel("Search agents");

/** The `last_view` text that the window wrote last, or null. */
export async function lastWrittenView(page: Page): Promise<string | null> {
  const settings = await page.evaluate(() => window.__mockCore.settings);
  const written = settings.filter((setting) => setting.key === "last_view");
  return written.length === 0 ? null : String(written.at(-1)?.value);
}

const SERIOUS_IMPACTS = ["serious", "critical"];

/** Axe finds no serious or critical violation on the page as it shows now. */
export async function expectNoViolations(page: Page): Promise<void> {
  const results = await new AxeBuilder({ page }).analyze();
  expect(
    results.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
}

/**
 * The tag of the first ancestor that cuts the focus mark of the focused
 * element (outline and its offset), or null when the whole mark shows.
 */
export async function focusMarkClippedBy(page: Page): Promise<string | null> {
  return page.evaluate(() => {
    const element = document.activeElement as HTMLElement;
    const style = getComputedStyle(element);
    const reach =
      Number.parseFloat(style.outlineWidth) +
      Number.parseFloat(style.outlineOffset);
    const box = element.getBoundingClientRect();
    for (
      let parent = element.parentElement;
      parent !== null;
      parent = parent.parentElement
    ) {
      const parentStyle = getComputedStyle(parent);
      const edge = parent.getBoundingClientRect();
      const cutsSideways = parentStyle.overflowX !== "visible";
      const cutsVertically = parentStyle.overflowY !== "visible";
      const isCutSideways =
        cutsSideways &&
        (box.left - reach < edge.left + parent.clientLeft ||
          box.right + reach >
            edge.left + parent.clientLeft + parent.clientWidth);
      const isCutVertically =
        cutsVertically &&
        (box.top - reach < edge.top + parent.clientTop ||
          box.bottom + reach >
            edge.top + parent.clientTop + parent.clientHeight);
      if (isCutSideways || isCutVertically) return parent.tagName.toLowerCase();
    }
    return null;
  });
}
