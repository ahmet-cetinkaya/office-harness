// SPDX-License-Identifier: AGPL-3.0-or-later

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type {
  NeedsYouItem,
  NeedsYouKind,
} from "../src/modules/needs-you/models/needs-you";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import {
  navigationRow,
  openAgentTab,
  openView,
  shownView,
} from "./support/navigation";
import { agentTreeRow } from "./support/window-fixtures";

const SERIOUS_IMPACTS = ["serious", "critical"];
const SECOND_MS = 1_000;
const ITEM_UPDATE_BUDGET_MS = 2_000;

function agent(id: string, name: string, status = "working"): Agent {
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
  };
}

const AGENTS = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo"),
  agent("agent-cy", "Cy", "waiting_for_input"),
  agent("agent-di", "Di"),
  agent("agent-ed", "Ed", "exited"),
  agent("agent-zed", "Zed"),
];

function item(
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

/** Five items in the three groups: failed, waiting (three), exited. */
function fiveItems(): NeedsYouItem[] {
  return [
    item("agent-ed", "exited", 10 * SECOND_MS),
    item("agent-di", "auto_hold", 20 * SECOND_MS),
    item("agent-bo", "bell", 30 * SECOND_MS),
    item("agent-ada", "waiting_for_input", 40 * SECOND_MS),
    item("agent-cy", "failed", 50 * SECOND_MS),
  ];
}

async function openWindow(page: Page, office: OfficeSeed = {}): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENTS, projects: [], ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
}

const shortList = (page: Page) =>
  page.getByRole("region", { name: "Waiting on you" });
const agentRegion = (page: Page) =>
  page.getByRole("complementary", { name: "Agent" });
const terminalInput = (page: Page, name: string) =>
  page.getByLabel(`Terminal of ${name}`, { exact: true });

function readAgentIds(page: Page): Promise<string[]> {
  return page.evaluate(() =>
    window.__mockCore.calls
      .filter(
        (call) =>
          call.command === "send_request" &&
          call.args.kind === "notification.read_agent",
      )
      .map((call) =>
        String((call.args.fields as { agent_id?: string }).agent_id),
      ),
  );
}

test.describe("the short Needs you list (0031/FR-002)", () => {
  test("0031/SC-004: shows 3 headings in the order of the groups, with counts, names, and wait times", async ({
    page,
  }) => {
    await openWindow(page, { needsYou: fiveItems() });
    const list = shortList(page);

    await expect(list.getByRole("heading")).toHaveText([
      "Failed 1",
      "Waiting 3",
      "Exited 1",
    ]);
    const names = await list
      .getByRole("button")
      .evaluateAll((buttons) =>
        buttons.map((button) => button.getAttribute("aria-label")),
      );
    expect(names).toHaveLength(5);
    expect(names[0]).toMatch(/^Cy, \d+s, waiting \d+ seconds?, failed$/);
    expect(names[1]).toMatch(
      /^Ada, \d+s, waiting \d+ seconds?, waits for your input$/,
    );
    expect(names[4]).toMatch(/^Ed, \d+s, waiting \d+ seconds?, exited$/);
    await expect(list.getByText(/^\d+s$/)).toHaveCount(5);
    const report = await new AxeBuilder({ page }).analyze();
    expect(
      report.violations.filter((found) =>
        SERIOUS_IMPACTS.includes(found.impact ?? ""),
      ),
    ).toEqual([]);
  });

  test("says that no agent needs the user when it is empty", async ({
    page,
  }) => {
    await openWindow(page);

    await expect(shortList(page)).toHaveText("No agent needs you");
  });

  test("0031/SC-004: activating each of 5 items opens its agent with focus in the terminal and removes the item", async ({
    page,
  }) => {
    await openWindow(page, { needsYou: fiveItems() });

    for (const [index, name] of ["Cy", "Ada", "Bo", "Di", "Ed"].entries()) {
      await shortList(page)
        .getByRole("button", { name: new RegExp(`^${name},`) })
        .click();
      if (name === "Ed") {
        await expect(page.locator("#agent-heading")).toBeFocused();
      } else {
        await expect(terminalInput(page, name)).toBeFocused();
      }
      await expect(
        shortList(page).getByRole("button", { name: new RegExp(`^${name},`) }),
      ).toHaveCount(0, { timeout: ITEM_UPDATE_BUDGET_MS });
      await expect(shortList(page).getByRole("button")).toHaveCount(4 - index);
    }
    await expect(shownView(page, "Organization")).toBeVisible();
  });
});

/** Shows the Details tab of Zed, who has no item, so the tab is not the default. */
async function showDetailsTab(page: Page): Promise<void> {
  await agentTreeRow(page, "Zed").click();
  await openAgentTab(page, "Details");
}

test.describe("select with Space and open with Enter", () => {
  test("Space on an agent row selects it, keeps focus and the item, and shows the banner", async ({
    page,
  }) => {
    await openWindow(page, { needsYou: fiveItems() });
    await showDetailsTab(page);
    const row = agentTreeRow(page, "Bo");

    await row.focus();
    await page.keyboard.press("Space");

    await expect(row).toBeFocused();
    await expect(row).toHaveAttribute("aria-selected", "true");
    await expect(
      agentRegion(page).getByRole("tab", { name: "Details" }),
    ).toHaveAttribute("aria-selected", "true");
    await expect(
      agentRegion(page).getByRole("heading", { name: "Bo" }),
    ).toBeVisible();
    await expect(
      agentRegion(page).getByRole("region", { name: "Needs you" }),
    ).toBeVisible();
    await expect(shortList(page).getByRole("button")).toHaveCount(5);
    // Only the opening of Zed read rows; the selection of Bo read none.
    expect(await readAgentIds(page)).toEqual(["agent-zed"]);
  });

  test("switching the selected agent to its Terminal tab removes its item", async ({
    page,
  }) => {
    await openWindow(page, { needsYou: fiveItems() });
    await showDetailsTab(page);
    const row = agentTreeRow(page, "Bo");
    await row.focus();
    await page.keyboard.press("Space");

    await openAgentTab(page, "Terminal");

    await expect(
      shortList(page).getByRole("button", { name: /^Bo,/ }),
    ).toHaveCount(0, { timeout: ITEM_UPDATE_BUDGET_MS });
    expect(await readAgentIds(page)).toEqual(["agent-zed", "agent-bo"]);
  });

  test("Space on a desk selects the agent, and Enter opens it", async ({
    page,
  }) => {
    await openWindow(page, { needsYou: fiveItems() });
    await showDetailsTab(page);
    await openView(page, "Office");
    const desk = page
      .getByRole("region", { name: "Office building" })
      .getByRole("button", { name: /^Bo,/ });

    await desk.focus();
    await page.keyboard.press("Space");
    await expect(desk).toBeFocused();
    await expect(desk).toHaveAttribute("aria-current", "true");
    await expect(
      agentRegion(page).getByRole("heading", { name: "Bo" }),
    ).toBeVisible();
    expect(await readAgentIds(page)).toEqual(["agent-zed"]);

    await page.keyboard.press("Enter");
    await expect(terminalInput(page, "Bo")).toBeFocused();
    await expect(shownView(page, "Office")).toBeVisible();
    await expect(
      shortList(page).getByRole("button", { name: /^Bo,/ }),
    ).toHaveCount(0, { timeout: ITEM_UPDATE_BUDGET_MS });
  });
});

test.describe("the attention rule reads the window", () => {
  test("an event for the agent whose Terminal tab shows adds no item", async ({
    page,
  }) => {
    await openWindow(page);
    await agentTreeRow(page, "Zed").click();
    await expect(terminalInput(page, "Zed")).toBeFocused();

    await page.evaluate(() =>
      window.__mockCore.attention("agent-zed", "waiting_for_input", "5000"),
    );

    await expect
      .poll(() =>
        page.evaluate(
          () =>
            window.__mockCore.calls.filter(
              (call) =>
                call.command === "send_request" &&
                call.args.kind === "notification.read",
            ).length,
        ),
      )
      .toBe(1);
    await expect(shortList(page)).toHaveText("No agent needs you");
  });

  test("an event for the selected agent on the Details tab adds its item and the banner", async ({
    page,
  }) => {
    await openWindow(page);
    await agentTreeRow(page, "Zed").click();
    await openAgentTab(page, "Details");

    await page.evaluate(() =>
      window.__mockCore.attention("agent-zed", "waiting_for_input", "5000"),
    );

    await expect(
      shortList(page).getByRole("button", { name: /^Zed,/ }),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    await expect(
      agentRegion(page).getByRole("region", { name: "Needs you" }),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    await expect(navigationRow(page, "Needs you 1")).toBeVisible();
  });
});

test.describe("the status bar hints and the terminal line", () => {
  test("the status bar lists the shortcuts of the table with their keys", async ({
    page,
  }) => {
    await openWindow(page);
    const status = page.getByRole("contentinfo");

    await expect(status.locator("kbd")).toHaveText([
      "Ctrl+Shift+J",
      "Ctrl+Shift+K",
    ]);
    await expect(status).toContainText("Next that needs you");
  });

  test("the status bar has no hint for the jump while the focus shortcut holds its key", async ({
    page,
  }) => {
    await openWindow(page, { focusShortcut: "Ctrl+Shift+J" });
    const status = page.getByRole("contentinfo");

    await expect(status.locator("kbd")).toHaveCount(1);
    await expect(status).not.toContainText("Next that needs you");
  });

  test("the terminal line names the agent and the current focus shortcut", async ({
    page,
  }) => {
    await openWindow(page, { focusShortcut: "Ctrl+Alt+K" });
    await agentTreeRow(page, "Zed").click();

    const line = agentRegion(page).getByText("Typing goes to Zed.");
    await expect(line).toBeVisible();
    await expect(line.locator("kbd").first()).toHaveText("Ctrl+Alt+K");
  });
});

test("the jump from the Templates view opens the top agent and keeps the view", async ({
  page,
}) => {
  await openWindow(page, { needsYou: fiveItems() });
  await openView(page, "Templates");

  await page.keyboard.press("Control+Shift+J");

  await expect(terminalInput(page, "Cy")).toBeFocused();
  await expect(shownView(page, "Templates")).toBeVisible();
});

test.describe("unsaved settings and another agent (0031, Edge cases)", () => {
  const UNSAVED_TEXT = "Not saved yet";
  const JUMP_KEY = "Control+Shift+J";
  const SWITCHER_KEY = "Control+Shift+K";

  const personaField = (page: Page) =>
    agentRegion(page).getByRole("textbox", { name: "Persona" });
  const question = (page: Page) =>
    page.getByRole("dialog", { name: "Discard changes?" });
  const answer = (page: Page, name: "Cancel" | "Discard changes") =>
    question(page).getByRole("button", { name, exact: true }).click();

  /** Ada is open on her Settings tab, with a persona that is not saved. */
  async function openWithUnsavedPersona(page: Page): Promise<void> {
    await openWindow(page, {
      needsYou: [item("agent-cy", "waiting_for_input", 50 * SECOND_MS)],
    });
    await agentTreeRow(page, "Ada").click();
    await openAgentTab(page, "Settings");
    await personaField(page).fill(UNSAVED_TEXT);
  }

  const WAYS_TO_OPEN_CY: Array<{
    way: string;
    openCy: (page: Page) => Promise<void>;
  }> = [
    {
      way: "a click on its row in the tree",
      openCy: (page) => agentTreeRow(page, "Cy").click(),
    },
    {
      way: "Space on its row in the tree",
      openCy: async (page) => {
        await agentTreeRow(page, "Cy").focus();
        await page.keyboard.press("Space");
      },
    },
    {
      way: "the jump shortcut",
      openCy: (page) => page.keyboard.press(JUMP_KEY),
    },
    {
      way: "the agent switcher",
      openCy: async (page) => {
        await page.keyboard.press(SWITCHER_KEY);
        await page.keyboard.type("Cy");
        await page.keyboard.press("Enter");
      },
    },
    {
      way: "its Needs you item",
      openCy: (page) => shortList(page).getByRole("button").first().click(),
    },
    {
      way: "a tap on its notification",
      openCy: (page) =>
        page.evaluate(() => window.__mockCore.pushNotificationTap("agent-cy")),
    },
  ];

  for (const { way, openCy } of WAYS_TO_OPEN_CY) {
    test(`${way} asks first; Cancel keeps the text, and Discard changes opens the agent`, async ({
      page,
    }) => {
      await openWithUnsavedPersona(page);

      await openCy(page);
      await expect(question(page)).toContainText("The settings of Ada");
      await answer(page, "Cancel");
      await expect(personaField(page)).toHaveValue(UNSAVED_TEXT);
      await expect(shortList(page).getByRole("button")).toHaveCount(1);

      await openCy(page);
      await answer(page, "Discard changes");
      await expect(agentRegion(page).locator("#agent-heading")).toHaveText(
        "Cy",
      );

      // The discarded text left with Ada: the next agent asks nothing.
      await agentTreeRow(page, "Bo").click();
      await expect(terminalInput(page, "Bo")).toBeFocused();
      await expect(question(page)).toHaveCount(0);
    });
  }

  test("after Discard changes, focus goes where an opening puts it", async ({
    page,
  }) => {
    await openWithUnsavedPersona(page);

    await agentTreeRow(page, "Cy").click();
    await answer(page, "Discard changes");
    await expect(terminalInput(page, "Cy")).toBeFocused();

    await openAgentTab(page, "Settings");
    await personaField(page).fill(UNSAVED_TEXT);
    await agentTreeRow(page, "Ed").click();
    await answer(page, "Discard changes");
    await expect(agentRegion(page).locator("#agent-heading")).toHaveText("Ed");
    await expect(agentRegion(page).locator("#agent-heading")).toBeFocused();
  });

  test("the open agent itself asks when its terminal would replace the text, and not when its tab stays", async ({
    page,
  }) => {
    await openWithUnsavedPersona(page);

    await agentTreeRow(page, "Ada").focus();
    await page.keyboard.press("Space");
    await expect(personaField(page)).toHaveValue(UNSAVED_TEXT);
    await expect(question(page)).toHaveCount(0);

    await agentTreeRow(page, "Ada").click();
    await answer(page, "Discard changes");
    await expect(terminalInput(page, "Ada")).toBeFocused();

    // Text typed after that is guarded again.
    await openAgentTab(page, "Settings");
    await personaField(page).fill(UNSAVED_TEXT);
    await agentTreeRow(page, "Cy").click();
    await expect(question(page)).toBeVisible();
  });

  test("Cancel after the agent switcher puts focus back in the field", async ({
    page,
  }) => {
    await openWithUnsavedPersona(page);
    await expect(personaField(page)).toBeFocused();

    await page.keyboard.press(SWITCHER_KEY);
    await page.keyboard.type("Cy");
    await page.keyboard.press("Enter");
    await answer(page, "Cancel");

    await expect(personaField(page)).toBeFocused();
  });

  const deleteAdaElsewhere = (page: Page) =>
    page.evaluate(() =>
      window.__mockCore.pushEvent({
        type: "agent.deleted",
        agent_id: "agent-ada",
      }),
    );

  test("a deletion from another window asks nothing", async ({ page }) => {
    await openWithUnsavedPersona(page);

    await deleteAdaElsewhere(page);

    await expect(agentRegion(page)).toContainText("Ada was deleted.");
    await expect(question(page)).toHaveCount(0);
  });

  test("a deletion of the open agent closes the question and opens nothing", async ({
    page,
  }) => {
    await openWithUnsavedPersona(page);
    await agentTreeRow(page, "Cy").click();
    await expect(question(page)).toBeVisible();

    await deleteAdaElsewhere(page);

    await expect(question(page)).toHaveCount(0);
    await expect(agentRegion(page)).toContainText("Ada was deleted.");
    await expect(page.locator("body")).not.toBeFocused();
  });
});
