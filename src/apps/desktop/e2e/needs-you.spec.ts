// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type {
  NeedsYouItem,
  NeedsYouKind,
} from "../src/modules/needs-you/models/needs-you";
import {
  installMockCore,
  sentTerminalInputs,
  type OfficeSeed,
} from "./support/mock-core";
import { openView, shownView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";
import {
  agentRegion,
  agentTreeRow,
  organizationTree,
} from "./support/window-fixtures";
import {
  arrived,
  listItem,
  listItems,
  needsYouDetail,
  needsYouList,
  showItem,
} from "./support/needs-you";

const SERIOUS_IMPACTS = ["serious", "critical"];
const JUMP_KEY = "Control+Shift+J";
const JUMP_KEY_LABEL = "Ctrl+Shift+J";
const EMPTY_TEXT = "No agent needs you";
const FAILED_DETAIL = "the command ended with exit code 2";
const SECOND_MS = 1_000;
const FIRST_JUMP_BUDGET_MS = 1_000;

function agent(overrides: Partial<Agent> = {}): Agent {
  return {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

const PROJECTS = [
  { id: "project-site", name: "Site", folder: "/work/site" },
  { id: "project-api", name: "Api", folder: "/work/api" },
];
const EMPTY_PROJECT = {
  id: "project-empty",
  name: "Empty",
  folder: "/work/empty",
};

/** Six agents; Zed never has an item, so its terminal can be open first. */
const AGENTS = [
  agent({ project_id: "project-site" }),
  agent({ id: "agent-bo", name: "Bo", project_id: "project-api" }),
  agent({ id: "agent-cy", name: "Cy", status: "waiting_for_input" }),
  agent({ id: "agent-di", name: "Di" }),
  agent({ id: "agent-ed", name: "Ed", status: "exited" }),
  agent({ id: "agent-zed", name: "Zed" }),
];

function item(
  agentId: string,
  kind: NeedsYouKind,
  waitedMs: number,
  detail: string | null = null,
): NeedsYouItem {
  const firstEventAt = Date.now() - waitedMs;
  return {
    agent_id: agentId,
    kind,
    detail,
    first_event_at: firstEventAt,
    latest_at: firstEventAt,
    origin_notification_id: null,
    report: null,
  };
}

/** Five items of mixed kinds; the server's order is Cy, Ada, Bo, Di, Ed. */
function fiveItems(): NeedsYouItem[] {
  return [
    item("agent-ed", "exited", 10 * SECOND_MS),
    item("agent-di", "auto_hold", 20 * SECOND_MS, "directives_per_agent"),
    item("agent-bo", "bell", 30 * SECOND_MS),
    item("agent-ada", "waiting_for_input", 40 * SECOND_MS, "5000"),
    item("agent-cy", "failed", 50 * SECOND_MS, FAILED_DETAIL),
  ];
}
const FIVE_NAMES = ["Cy", "Ada", "Bo", "Di", "Ed"];
/** Ed has exited: its read-only terminal cannot take focus (0001), so the
 * jump puts focus on the agent region's heading, which names the agent
 * (0008 FR-007, 0031 FR-005). */
const NOT_RUNNING_NAMES = new Set(["Ed"]);

/** The agent region's focusable heading (agent-header.svelte). */
function agentHeading(page: Page): Locator {
  return page.locator("#agent-heading");
}

async function openPanel(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENTS, projects: PROJECTS, ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(shortList(page)).toBeVisible();
}

/** The short list in the navigation region (0031/FR-002). */
function shortList(page: Page) {
  return page.getByRole("region", { name: "Waiting on you" });
}

async function openNeedsYouView(page: Page): Promise<void> {
  await openView(page, /^Needs you/);
  await expect(needsYouList(page)).toBeVisible();
}

/** The app's live region; the scene's own region has the status role. */
function liveRegion(page: Page) {
  return page.locator("p.sr-only[aria-live='polite']:not([role='status'])");
}

function terminalInput(page: Page, name: string) {
  return page.getByLabel(`Terminal of ${name}`, { exact: true });
}

async function openTerminalOf(page: Page, name: string): Promise<void> {
  await agentTreeRow(page, name).click();
  await expect(terminalInput(page, name)).toBeFocused();
}

async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  const serious = report.violations.filter((violation) =>
    SERIOUS_IMPACTS.includes(violation.impact ?? ""),
  );
  expect(serious).toEqual([]);
}

/** The count of every `set_window_title` invoke, oldest first. */
function titleCounts(page: Page): Promise<number[]> {
  return page.evaluate(() =>
    window.__mockCore.calls
      .filter((call) => call.command === "set_window_title")
      .map((call) => Number(call.args.count)),
  );
}

function requestsOf(page: Page, kind: string): Promise<unknown[]> {
  return page.evaluate(
    (requested) =>
      window.__mockCore.calls
        .filter(
          (call) =>
            call.command === "send_request" && call.args.kind === requested,
        )
        .map((call) => call.args.fields),
    kind,
  );
}

async function readAgentIds(page: Page): Promise<string[]> {
  const fields = (await requestsOf(page, "notification.read_agent")) as {
    agent_id: string;
  }[];
  return fields.map((field) => field.agent_id);
}

test.describe("the Needs you section", () => {
  test("shows name, project, event, and wait time as text, in the server's order", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: fiveItems() });
    await openNeedsYouView(page);
    const section = needsYouList(page);

    // Project groups by name with "No project" last, each in queue order.
    await expect(section.getByRole("heading", { level: 2 })).toHaveText([
      "Api 1",
      "Site 1",
      "No project 3",
    ]);
    const rows = listItems(page);
    await expect(rows).toHaveCount(5);
    const names = await rows.evaluateAll((elements) =>
      elements.map((element) => element.querySelector(".sr-only")?.textContent),
    );
    expect(names[0]).toMatch(/^Bo, project Api, Reports, bell, waiting \d+ s$/);
    expect(names[1]).toMatch(
      /^Ada, project Site, Reports, quiet for 5 s, waiting \d+ s$/,
    );
    expect(names[2]).toMatch(
      new RegExp(
        `^Cy, No project, Problems, failed: ${FAILED_DETAIL}, waiting \\d+ s$`,
      ),
    );
    expect(names[3]).toMatch(
      /^Di, No project, Problems, put on hold by the office, limit: directives_per_agent, waiting \d+ s$/,
    );
    expect(names[4]).toMatch(
      /^Ed, No project, Problems, exited, waiting \d+ s$/,
    );
    await expect(
      section.getByRole("heading", { name: "Needs you (5)" }),
    ).toBeVisible();
    await expectNoSeriousViolations(page);
  });

  test("says that no agent needs the user when the list is empty", async ({
    page,
  }) => {
    await openPanel(page);
    await openNeedsYouView(page);

    await expect(
      needsYouList(page).getByText(EMPTY_TEXT, { exact: true }),
    ).toBeVisible();
    await expect(
      shortList(page).getByText(EMPTY_TEXT, { exact: true }),
    ).toBeVisible();
    await expectNoSeriousViolations(page);
    expect(await titleCounts(page)).toEqual([]);
  });

  test("reaches every item of a long list, and the title shows the full count", async ({
    page,
  }) => {
    const manyAgents = Array.from({ length: 30 }, (_, index) =>
      agent({ id: `agent-${index}`, name: `Agent ${index}` }),
    );
    const manyItems = manyAgents.map((known, index) =>
      item(known.id, "bell", (index + 1) * SECOND_MS),
    );
    await openPanel(page, { agents: manyAgents, needsYou: manyItems });
    await openNeedsYouView(page);

    await listItems(page).first().focus();
    await page.keyboard.press("End");

    await expect(listItems(page).last()).toBeFocused();
    await expect(listItems(page).last()).toBeInViewport();
    await expect.poll(() => titleCounts(page)).toEqual([30]);
  });

  test("a dismiss by keyboard removes the item and leaves the agent's status", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: fiveItems() });
    const cyRow = agentTreeRow(page, "Cy");
    // The row says the item as text (0040/FR-001), so the name changes by
    // exactly that mark and the event, and the status stays.
    await expect(cyRow).toHaveAccessibleName(
      /^Cy, waiting for input, needs you, no role, latest event: /,
    );
    await openNeedsYouView(page);
    await showItem(page, "Cy");
    await arrived(page);

    await page.getByRole("button", { name: "Dismiss Cy" }).focus();
    await page.keyboard.press("Enter");

    await expect(listItems(page)).toHaveCount(4);
    await expect(listItem(page, "Cy")).toHaveCount(0);
    expect(await requestsOf(page, "needs_you.dismiss")).toEqual([
      expect.objectContaining({ agent_id: "agent-cy" }),
    ]);
    // The next item of the list shows and takes the focus.
    await expect(
      needsYouDetail(page).locator("[data-detail-heading]"),
    ).toBeFocused();
    await openView(page, "Organization");
    await expect(cyRow).toHaveAccessibleName("Cy, waiting for input, no role");
  });

  test("the dismiss button shows a focus ring", async ({ page }) => {
    await openPanel(page, { needsYou: fiveItems() });
    await openNeedsYouView(page);
    await showItem(page, "Cy");
    const dismiss = page.getByRole("button", { name: "Dismiss Cy" });

    // A key press makes the next focus a keyboard focus, which shows the ring.
    await page.keyboard.press("Shift");
    await dismiss.focus();

    const outline = await dismiss.evaluate((element) => {
      const style = getComputedStyle(element);
      return { width: style.outlineWidth, style: style.outlineStyle };
    });
    expect(outline.style).not.toBe("none");
    expect(Number.parseFloat(outline.width)).toBeGreaterThanOrEqual(2);
  });
});

test.describe("the jump shortcut", () => {
  test("five presses from a focused terminal open the five terminals in order and empty the list", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: fiveItems() });
    await openTerminalOf(page, "Zed");

    for (const [index, name] of FIVE_NAMES.entries()) {
      await page.keyboard.press(JUMP_KEY);
      const timeout = index === 0 ? FIRST_JUMP_BUDGET_MS : undefined;
      if (NOT_RUNNING_NAMES.has(name)) {
        await expect(terminalInput(page, name)).toBeAttached({ timeout });
        await expect(agentHeading(page)).toBeFocused({ timeout });
        await expect(agentHeading(page)).toHaveAccessibleName(name);
        continue;
      }
      // SC-001: the top agent's terminal has focus within one second.
      await expect(terminalInput(page, name)).toBeFocused({ timeout });
    }

    await expect(
      shortList(page).getByText(EMPTY_TEXT, { exact: true }),
    ).toBeVisible();
    // The key never reaches the CLI.
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("with an empty list the view stays and the live region says so", async ({
    page,
  }) => {
    await openPanel(page);
    await openTerminalOf(page, "Zed");

    await page.keyboard.press(JUMP_KEY);

    await expect(liveRegion(page)).toHaveText(EMPTY_TEXT);
    await expect(terminalInput(page, "Zed")).toBeFocused();
    expect(await readAgentIds(page)).toEqual(["agent-zed"]);
  });

  test("opens an agent of a project that the choice hides, as the switcher does", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: [item("agent-ada", "bell", SECOND_MS)] });
    await chooseOption(page.getByLabel("Project", { exact: true }), {
      label: "Api",
    });
    await expect(agentTreeRow(page, "Ada")).toHaveCount(0);

    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, "Ada")).toBeFocused();
  });

  test("an agent deleted at the press is skipped for the next item", async ({
    page,
  }) => {
    await openPanel(page, {
      needsYou: [
        item("agent-ada", "failed", 20 * SECOND_MS),
        item("agent-bo", "bell", 10 * SECOND_MS),
      ],
    });
    await page.evaluate(() =>
      window.__mockCore.pushEvent({
        type: "agent.deleted",
        agent_id: "agent-ada",
      }),
    );

    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, "Bo")).toBeFocused();
  });

  test("two fast presses before the server answers open the first and then the second item", async ({
    page,
  }) => {
    await openPanel(page, {
      readAgentDelayMs: 1_500,
      needsYou: [
        item("agent-cy", "failed", 20 * SECOND_MS, FAILED_DETAIL),
        item("agent-ada", "bell", 10 * SECOND_MS),
      ],
    });

    await page.keyboard.press(JUMP_KEY);
    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, "Ada")).toBeFocused();
    expect(await readAgentIds(page)).toEqual(["agent-cy", "agent-ada"]);
  });

  test("a stored focus shortcut equal to the jump key keeps the key and unbinds the jump", async ({
    page,
  }) => {
    await openPanel(page, {
      focusShortcut: JUMP_KEY_LABEL,
      needsYou: [item("agent-ada", "bell", SECOND_MS)],
    });
    await openNeedsYouView(page);
    await expect(
      needsYouList(page).getByText(/shortcut is off because/),
    ).toContainText(
      'The "Next that needs you" shortcut is off because "Leave the terminal" uses the same keys. Change one of them in Settings, under Shortcuts.',
    );
    await expectNoSeriousViolations(page);

    // In the window the key opens no agent.
    await page.keyboard.press(JUMP_KEY);
    await expect(terminalInput(page, "Ada")).toHaveCount(0);

    // In a focused terminal it moves focus out, as the focus shortcut does.
    await openView(page, "Organization");
    await openTerminalOf(page, "Zed");
    await page.keyboard.press(JUMP_KEY);
    await expect(agentTreeRow(page, "Zed")).toBeFocused();
    expect(await readAgentIds(page)).toEqual(["agent-zed"]);
    expect(await sentTerminalInputs(page)).toEqual([]);
  });

  test("the collision line is absent with the default focus shortcut", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: [item("agent-ada", "bell", SECOND_MS)] });
    // The shared load has settled once a terminal shows its focus key.
    await openTerminalOf(page, "Zed");
    await expect(page.getByText("Alt+0").first()).toBeVisible();
    await openNeedsYouView(page);

    await expect(
      needsYouList(page).getByText(/shortcut is off because/),
    ).toHaveCount(0);
  });

  test("from the Office view it opens the top agent in the agent region and keeps the view and the project", async ({
    page,
  }) => {
    await openPanel(page, { needsYou: fiveItems() });
    await openView(page, "Office");
    const projectBefore = await page
      .getByLabel("Project", { exact: true })
      .getAttribute("data-value");

    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, "Cy")).toBeFocused();
    await expect(shownView(page, "Office")).toBeVisible();
    expect(
      await page
        .getByLabel("Project", { exact: true })
        .getAttribute("data-value"),
    ).toBe(projectBefore);
    await expect(
      page
        .getByRole("button", { name: /^Cy,/ })
        .and(page.locator("[data-agent-id]")),
    ).toHaveAttribute("aria-current", "true");
  });
});

test.describe("with an empty project chosen", () => {
  async function chooseEmptyProject(page: Page): Promise<void> {
    await openPanel(page, {
      projects: [...PROJECTS, EMPTY_PROJECT],
      needsYou: [item("agent-ada", "bell", SECOND_MS)],
    });
    await chooseOption(page.getByLabel("Project", { exact: true }), {
      label: "Empty",
    });
    await organizationTree(page)
      .getByRole("treeitem", { name: /^Project Empty,/ })
      .click();
    await expect(
      agentRegion(page).getByRole("heading", { name: "Project Empty" }),
    ).toBeVisible();
    await expect(
      agentRegion(page).getByText("0 agents", { exact: true }),
    ).toBeVisible();
  }

  test("Needs you still covers every project", async ({ page }) => {
    await chooseEmptyProject(page);
    await openNeedsYouView(page);

    await expect(
      needsYouList(page).getByRole("heading", { name: "Needs you (1)" }),
    ).toBeVisible();
    await arrived(page);
    await page.getByRole("button", { name: "Dismiss Ada" }).click();
    await expect(
      needsYouList(page).getByText(EMPTY_TEXT, { exact: true }),
    ).toBeVisible();
  });

  test("the jump opens the agent in the agent region and keeps the project choice", async ({
    page,
  }) => {
    await chooseEmptyProject(page);

    await page.keyboard.press(JUMP_KEY);

    await expect(terminalInput(page, "Ada")).toBeFocused();
    await expect(page.getByLabel("Project", { exact: true })).toHaveAttribute(
      "data-value",
      EMPTY_PROJECT.id,
    );
    expect(await readAgentIds(page)).toEqual(["agent-ada"]);
  });
});

test.describe("the window title count", () => {
  test("follows the dismissals in the Needs you view", async ({ page }) => {
    await openPanel(page, {
      needsYou: [
        item("agent-cy", "failed", 30 * SECOND_MS, FAILED_DETAIL),
        item("agent-ada", "bell", 20 * SECOND_MS),
        item("agent-bo", "bell", 10 * SECOND_MS),
      ],
    });
    await expect.poll(() => titleCounts(page)).toEqual([3]);
    await openNeedsYouView(page);

    await showItem(page, "Cy");
    await arrived(page);
    await page.getByRole("button", { name: "Dismiss Cy" }).click();
    await expect.poll(() => titleCounts(page)).toEqual([3, 2]);

    await showItem(page, "Ada");
    await arrived(page);
    await page.getByRole("button", { name: "Dismiss Ada" }).click();
    await showItem(page, "Bo");
    await arrived(page);
    await page.getByRole("button", { name: "Dismiss Bo" }).click();
    await expect.poll(() => titleCounts(page)).toEqual([3, 2, 1, 0]);
  });

  test("follows the jumps in the scene", async ({ page }) => {
    await openPanel(page, {
      needsYou: [
        item("agent-cy", "failed", 30 * SECOND_MS, FAILED_DETAIL),
        item("agent-ada", "bell", 20 * SECOND_MS),
        item("agent-bo", "bell", 10 * SECOND_MS),
      ],
    });
    await expect.poll(() => titleCounts(page)).toEqual([3]);
    await openView(page, "Office");

    await page.keyboard.press(JUMP_KEY);
    await expect(terminalInput(page, "Cy")).toBeFocused();
    await page.keyboard.press(JUMP_KEY);
    await expect(terminalInput(page, "Ada")).toBeFocused();
    await page.keyboard.press(JUMP_KEY);
    await expect(terminalInput(page, "Bo")).toBeFocused();

    await expect.poll(() => titleCounts(page)).toEqual([3, 2, 1, 0]);
  });
});

test.describe("announcements", () => {
  test("a count change is announced once and a new item is not announced twice", async ({
    page,
  }) => {
    await openPanel(page);
    await page.evaluate(() => {
      const spoken: string[] = [];
      Object.assign(window, { spoken });
      const region = document.querySelector("p.sr-only[aria-live='polite']");
      new MutationObserver(() =>
        spoken.push(region?.textContent ?? ""),
      ).observe(region as Node, {
        childList: true,
        characterData: true,
        subtree: true,
      });
    });

    await page.evaluate(() =>
      window.__mockCore.attention("agent-cy", "waiting_for_input", "5000"),
    );
    await expect(liveRegion(page)).toHaveText("Needs you: 1 agent");
    // A later event of the same agent changes the item, not the count.
    await page.evaluate(() =>
      window.__mockCore.attention("agent-cy", "failed", "exit"),
    );
    await expect(liveRegion(page)).toContainText("Notification: Cy failed");

    const spoken = await page.evaluate(
      () => (window as unknown as { spoken: string[] }).spoken,
    );
    expect(spoken.filter((text) => text === "Needs you: 1 agent")).toHaveLength(
      1,
    );
    expect(spoken.some((text) => text.includes("needs you"))).toBe(false);
  });

  test("a view switch does not speak the standing count again", async ({
    page,
  }) => {
    await openPanel(page, {
      needsYou: [
        item("agent-ada", "bell", SECOND_MS),
        item("agent-bo", "bell", SECOND_MS),
      ],
    });
    await openNeedsYouView(page);
    await showItem(page, "Ada");
    await arrived(page);
    await page.getByRole("button", { name: "Dismiss Ada" }).click();
    await expect(liveRegion(page)).toHaveText("Item of Ada dismissed.");
    const spoken = await liveRegion(page).locator("span").elementHandle();

    await openView(page, "Office");
    await expect(shownView(page, "Office")).toBeVisible();
    await openView(page, "Organization");
    await expect(shownView(page, "Organization")).toBeVisible();

    // The region stays mounted, so its text node is the one spoken before.
    expect(await spoken?.evaluate((node) => node.isConnected)).toBe(true);
    await expect(liveRegion(page)).toHaveText("Item of Ada dismissed.");
  });

  test("the count is announced in a view that is not Organization", async ({
    page,
  }) => {
    await openPanel(page);
    await openView(page, "Templates");

    await page.evaluate(() =>
      window.__mockCore.attention("agent-cy", "waiting_for_input", "5000"),
    );

    await expect(liveRegion(page)).toHaveText("Needs you: 1 agent");
  });

  test("an event for the on-screen agent in the focused window leaves no item, title, or count announcement", async ({
    page,
  }) => {
    await openPanel(page);
    await openTerminalOf(page, "Cy");

    await page.evaluate(() =>
      window.__mockCore.attention("agent-cy", "waiting_for_input", "5000"),
    );

    // The desktop reads the notification on arrival, which clears the item.
    await expect
      .poll(() => requestsOf(page, "notification.read"))
      .toHaveLength(1);
    await expect(
      shortList(page).getByText(EMPTY_TEXT, { exact: true }),
    ).toBeVisible();
    await expect(liveRegion(page)).not.toContainText("Needs you");
    expect(await titleCounts(page)).toEqual([]);
  });
});
