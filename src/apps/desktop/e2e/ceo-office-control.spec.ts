// SPDX-License-Identifier: AGPL-3.0-or-later

// 0074: what the person sees when agents run the office structure: the
// structure switch, structure changes that agents make, confirmation items
// with Accept and Decline, grant marks, and a pending change of an agent.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type ConfirmationSeed,
  type OfficeSeed,
  type SeededArchivedAgent,
} from "./support/mock-core";
import { openAgentTab, openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentTreeRow,
  expectNoViolations,
  ITEM_UPDATE_BUDGET_MS,
  officeScene,
  organizationTree,
} from "./support/window-fixtures";
import {
  arrived,
  listItems,
  needsYouDetail,
  needsYouList,
} from "./support/needs-you";

const CEO_ID = "agent-ada";
const BO_ID = "agent-bo";
const CY_ID = "agent-cy";
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const MINUTE_MS = 60_000;

const DEX_ID = "agent-dex";
const ARCHIVE_ITEM_ID = "confirmation-archive";
const GRANT_ITEM_ID = "confirmation-grant";
const RESTORE_ITEM_ID = "confirmation-restore";

const ARCHIVED_DEX: SeededArchivedAgent = {
  ...agent(DEX_ID, "Dex", "stopped"),
  archive: {
    at: Date.UTC(2026, 11, 12),
    by: "user",
    set_id: "set-dex",
    last_place: {
      role: null,
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
    },
  },
};

const OFFICE: OfficeSeed = {
  agents: [
    agent(CEO_ID, "Ada", "working"),
    agent(BO_ID, "Bo", "stopped"),
    agent(CY_ID, "Cy", "stopped"),
  ],
  projects: [SITE],
  hierarchy: {
    ceo: { id: CEO_ID, role: "ceo" },
    teams: [],
    unassigned: [
      { id: BO_ID, role: null },
      { id: CY_ID, role: null },
    ],
  },
};

function archiveItem(overrides: Partial<ConfirmationSeed> = {}) {
  return {
    kind: "confirmation",
    item_id: ARCHIVE_ITEM_ID,
    asker_id: CEO_ID,
    asker_name: "Ada",
    action: "archive_agent",
    state: "open",
    created_at: Date.now() - MINUTE_MS,
    target_kind: "agent",
    target_id: BO_ID,
    target_name: "Bo",
    expected_agent_ids: [CY_ID],
    ...overrides,
  } satisfies ConfirmationSeed;
}

function grantItem(overrides: Partial<ConfirmationSeed> = {}) {
  return {
    kind: "confirmation",
    item_id: GRANT_ITEM_ID,
    asker_id: CEO_ID,
    asker_name: "Ada",
    action: "grant_secret",
    state: "open",
    created_at: Date.now() - 2 * MINUTE_MS,
    target_kind: "agent",
    target_id: BO_ID,
    target_name: "Bo",
    secret_name: "deploy key",
    shown_command: "claude --fast",
    command_mark: "never_approved",
    shown_folder: "/work/bo",
    folder_mark: "changed_by_agent",
    mark_detail: `Ada at ${Date.now() - 5 * MINUTE_MS}`,
    ...overrides,
  } satisfies ConfirmationSeed;
}

async function openWindow(page: Page, office: OfficeSeed): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { ...OFFICE, ...office },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

async function openNeedsYou(page: Page, office: OfficeSeed): Promise<void> {
  await openWindow(page, office);
  await openView(page, /^Needs you/);
  await expect(needsYouList(page)).toBeVisible();
}

function decisionNotice(page: Page): Locator {
  return needsYouDetail(page).locator("[data-outcome]");
}

function itemOf(page: Page, itemId: string): Locator {
  return needsYouDetail(page).filter({
    has: page.locator(`[data-confirmation-state="${itemId}"]`),
  });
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

test.describe("the structure switch", () => {
  const SECTION = "Office structure changed by agents";
  const SWITCH = "Agents may change the office structure";

  test("sits directly after the definitions switch in the Safety group", async ({
    page,
  }) => {
    await openWindow(page, {});
    await openView(page, "Settings");

    const headings = await page
      .getByRole("heading", { level: 3 })
      .allTextContents();
    const definitions = headings.indexOf("Definitions edited by agents");
    expect(definitions).toBeGreaterThanOrEqual(0);
    expect(headings[definitions + 1]).toBe(SECTION);
  });

  test("reads on by default, shows its state as text, and stores off", async ({
    page,
  }) => {
    await openWindow(page, {});
    await openView(page, "Settings");
    const section = page.getByRole("region", { name: SECTION });
    const toggle = section.getByRole("switch", { name: SWITCH });

    await expect(toggle).toBeChecked();
    await expect(section).toContainText(
      "On: agents may change the office structure.",
    );
    await toggle.focus();
    await page.keyboard.press("Space");
    await expect(section).toContainText(
      "Off: agents cannot change the office structure.",
    );
    await section
      .getByRole("button", { name: "Save structure setting" })
      .click();

    await expect(
      section.getByText("The structure setting was saved."),
    ).toBeVisible();
    const settings = await page.evaluate(() => window.__mockCore.settings);
    expect(
      settings.filter((setting) => setting.key === "agents_change_structure"),
    ).toEqual([{ key: "agents_change_structure", value: "off" }]);
    await expectNoViolations(page);
  });

  test("reads a stored off", async ({ page }) => {
    await openWindow(page, { limits: { agents_change_structure: "off" } });
    await openView(page, "Settings");
    const section = page.getByRole("region", { name: SECTION });

    await expect(
      section.getByRole("switch", { name: SWITCH }),
    ).not.toBeChecked();
    await expect(section).toContainText(
      "Off: agents cannot change the office structure.",
    );
    await expect(section).toContainText(
      "A team lead can still create members of its own team",
    );
  });
});

test.describe("structure changes that agents make", () => {
  test("a project, a team, and a member show in the Organization view without a reload", async ({
    page,
  }) => {
    await openWindow(page, {});
    const switcher = page.getByLabel("Project", { exact: true });

    await page.evaluate(() =>
      window.__mockCore.agentMade.project("Harbor", "/work/harbor"),
    );
    await switcher.click();
    await expect(
      page.getByRole("option", { name: "Harbor", exact: true }),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    await page.keyboard.press("Escape");

    const teamId = await page.evaluate(() =>
      window.__mockCore.agentMade.team("Platform", "Lead One"),
    );
    await expect(
      organizationTree(page).getByRole("treeitem", { name: /^Team Platform/ }),
    ).toBeVisible({ timeout: ITEM_UPDATE_BUDGET_MS });
    await expect(agentTreeRow(page, "Lead One")).toBeVisible({
      timeout: ITEM_UPDATE_BUDGET_MS,
    });

    await page.evaluate(
      (id) => window.__mockCore.agentMade.member(id, "Member One"),
      teamId,
    );
    await expect(agentTreeRow(page, "Member One")).toBeVisible({
      timeout: ITEM_UPDATE_BUDGET_MS,
    });
  });

  test("a team and a member show in the Office view without a reload", async ({
    page,
  }) => {
    await openWindow(page, {});
    await openView(page, "Office");
    const scene = officeScene(page);
    const desks = scene.locator("button[data-agent-id]");
    const before = await desks.count();

    const teamId = await page.evaluate(() =>
      window.__mockCore.agentMade.team("Platform", "Lead One"),
    );
    await expect(scene.getByText("Platform").first()).toBeVisible({
      timeout: ITEM_UPDATE_BUDGET_MS,
    });
    await expect(desks).toHaveCount(before + 1, {
      timeout: ITEM_UPDATE_BUDGET_MS,
    });

    await page.evaluate(
      (id) => window.__mockCore.agentMade.member(id, "Member One"),
      teamId,
    );
    await expect(desks).toHaveCount(before + 2, {
      timeout: ITEM_UPDATE_BUDGET_MS,
    });
  });
});

test.describe("confirmation items", () => {
  test("show the asker, the action, the target, the agents it affects, and Accept and Decline", async ({
    page,
  }) => {
    await openNeedsYou(page, { confirmations: [archiveItem()] });
    const item = itemOf(page, ARCHIVE_ITEM_ID);

    await expect(item).toContainText("Ada");
    await expect(item).toContainText("asks to archive agent Bo");
    await expect(item).toContainText("Also archives agents: Cy");
    await expect(item).toContainText("State: Waiting for you");
    await expect(
      item.getByRole("button", { name: /^Accept the request of Ada/ }),
    ).toBeVisible();
    await expect(
      item.getByRole("button", { name: /^Decline the request of Ada/ }),
    ).toBeVisible();
    await expectNoViolations(page);
  });

  test("an item that arrives shows within the budget", async ({ page }) => {
    await openNeedsYou(page, {});

    await page.evaluate(
      (entry) => window.__mockCore.confirmations.add(entry),
      archiveItem(),
    );

    await expect(itemOf(page, ARCHIVE_ITEM_ID)).toBeVisible({
      timeout: ITEM_UPDATE_BUDGET_MS,
    });
  });

  test("Accept works by keyboard alone", async ({ page }) => {
    await openNeedsYou(page, { confirmations: [archiveItem()] });
    const item = itemOf(page, ARCHIVE_ITEM_ID);
    const accept = item.getByRole("button", { name: /^Accept/ });

    await arrived(page);
    await item.locator("[data-detail-heading]").focus();
    await page.keyboard.press("Tab");
    await expect(accept).toBeFocused();
    await page.keyboard.press("Enter");

    await expect(decisionNotice(page)).toHaveText(
      "Ada asks to archive agent Bo: Accepted",
    );
    expect(await requestsOf(page, "needs_you.confirm")).toEqual([
      { item_id: ARCHIVE_ITEM_ID, accept: true },
    ]);
    await expect(item).toHaveCount(0);
    await expect(
      needsYouList(page).getByRole("heading", { name: /^Needs you/ }),
    ).toBeFocused();
  });

  test("a refused decision shows its reason as text after the item left", async ({
    page,
  }) => {
    await openNeedsYou(page, {
      confirmations: [archiveItem()],
      confirmOutcomes: {
        [ARCHIVE_ITEM_ID]: { state: "refused", reason: "Bo is on hold" },
      },
    });

    await arrived(page);

    await itemOf(page, ARCHIVE_ITEM_ID)
      .getByRole("button", { name: /^Accept/ })
      .click();

    await expect(decisionNotice(page)).toHaveText(
      "Ada asks to archive agent Bo: Refused: Bo is on hold",
    );
    await expect(itemOf(page, ARCHIVE_ITEM_ID)).toHaveCount(0);
    await expect(
      needsYouList(page).getByRole("heading", { name: /^Needs you/ }),
    ).toBeFocused();
    await expectNoViolations(page);
  });

  test("a stale decision shows its reason as text", async ({ page }) => {
    await openNeedsYou(page, {
      confirmations: [archiveItem()],
      confirmOutcomes: {
        [ARCHIVE_ITEM_ID]: { state: "stale", reason: "Cy left the office" },
      },
    });

    await arrived(page);

    await itemOf(page, ARCHIVE_ITEM_ID)
      .getByRole("button", { name: /^Accept/ })
      .click();

    await expect(decisionNotice(page)).toHaveText(
      "Ada asks to archive agent Bo: Stale: Cy left the office",
    );
  });

  test("Decline works by keyboard alone", async ({ page }) => {
    await openNeedsYou(page, { confirmations: [archiveItem()] });
    const item = itemOf(page, ARCHIVE_ITEM_ID);
    const decline = item.getByRole("button", { name: /^Decline/ });

    await arrived(page);
    await item.getByRole("button", { name: /^Accept/ }).focus();
    await page.keyboard.press("Tab");
    await expect(decline).toBeFocused();
    await page.keyboard.press("Space");

    await expect(decisionNotice(page)).toHaveText(
      "Ada asks to archive agent Bo: Declined",
    );
    expect(await requestsOf(page, "needs_you.confirm")).toEqual([
      { item_id: ARCHIVE_ITEM_ID, accept: false },
    ]);
    await expect(item).toHaveCount(0);
  });

  test("a restore item names an archived agent that it brings back", async ({
    page,
  }) => {
    await openNeedsYou(page, {
      archivedAgents: [ARCHIVED_DEX],
      confirmations: [
        archiveItem({
          item_id: RESTORE_ITEM_ID,
          action: "restore_agent",
          target_id: DEX_ID,
          target_name: "Dex",
          expected_agent_ids: [DEX_ID],
        }),
      ],
    });
    const item = itemOf(page, RESTORE_ITEM_ID);

    await expect(item).toContainText("Also restores agents: Dex");
    await expect(item).not.toContainText("gone");
  });

  test("opening the asking agent leaves the item in the list", async ({
    page,
  }) => {
    await openNeedsYou(page, { confirmations: [archiveItem()] });
    const item = itemOf(page, ARCHIVE_ITEM_ID);

    await item.getByRole("button", { name: "Open terminal of Ada" }).click();

    await expect(agentHeading(page)).toHaveText(/Ada/);
    await expect(listItems(page)).toHaveCount(1);
    await listItems(page).click();
    await expect(item).toContainText("State: Waiting for you");
    await expect(item.getByRole("button", { name: /^Accept/ })).toBeVisible();
  });

  test("a grant item shows the marks of its values as text", async ({
    page,
  }) => {
    await openNeedsYou(page, { confirmations: [grantItem()] });
    const item = itemOf(page, GRANT_ITEM_ID);

    await expect(item).toContainText("asks to grant a secret to agent Bo");
    await expect(item).toContainText("Secret: deploy key");
    await expect(item).toContainText(
      "Command: claude --fast (set by an agent, never approved)",
    );
    await expect(item).toContainText(
      /Working folder: \/work\/bo \(changed by an agent: Ada, /,
    );
    await expectNoViolations(page);
  });
});

test.describe("a pending change of an agent", () => {
  const PENDING_TEXT =
    "Pending change of command: claude --fast. Applies after the agent stops.";

  async function openSettingsTab(page: Page): Promise<Locator> {
    await openWindow(page, {
      pendingChanges: {
        [BO_ID]: { pending_command: "claude --fast", pending_folder: null },
      },
    });
    await agentTreeRow(page, "Bo").click();
    await openAgentTab(page, "Settings");
    return page.getByRole("region", { name: "Pending change" });
  }

  test("shows with Cancel change, and Cancel clears it", async ({ page }) => {
    const pending = await openSettingsTab(page);

    await expect(pending).toContainText(PENDING_TEXT);
    await expectNoViolations(page);
    await pending.getByRole("button", { name: "Cancel change" }).click();

    await expect(pending).toHaveCount(0);
    expect(await requestsOf(page, "agent.cancel_pending_change")).toEqual([
      { agent_id: BO_ID },
    ]);
  });
});
