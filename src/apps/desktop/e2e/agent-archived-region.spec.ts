// SPDX-License-Identifier: AGPL-3.0-or-later

// The agent region of an archived agent (0044/FR-005, US2 scenario 3, US3
// scenario 1; plan T14): read only, with the last stored output, the archive
// facts, Restore, and Delete permanently, and no Start, Wake, Stop, or
// Continue.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent, Session } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import { sentTerminalInputs } from "./support/mock-core";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

// Terminal frames carry the agent id as a UUID.
const LEA_ID = "11111111-2222-4333-8444-555555555555";
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const TREE: HierarchyTree = {
  ceo: null,
  teams: [],
  unassigned: [
    { id: LEA_ID, role: null },
    { id: "agent-bob", role: null },
  ],
};
const LEA_WORKTREE = {
  repository: "/work/site",
  base: "main",
  branch: "office-harness/lea",
  folder: `/data/worktrees/${LEA_ID}`,
};
const LAST_OUTPUT = "last stored output";

function session(id: string, startedAt: number): Session {
  return {
    id,
    agent_id: LEA_ID,
    cli_session_id: `cli-${id}`,
    continued_from: null,
    additions_snapshot: { flags: [], env: [], startup_prompt: null },
    started_at: startedAt,
    ended_at: startedAt + 600_000,
    exit_result: "0",
    can_continue: true,
  };
}

async function openOrganization(
  page: Page,
  leaStatus: "stopped" | "working" = "stopped",
  leaExtra: Partial<Agent> = {},
): Promise<void> {
  await openWindow(page, {
    agents: [
      agent(LEA_ID, "Lea", leaStatus, { project_id: SITE.id, ...leaExtra }),
      agent("agent-bob", "Bob", "stopped", { project_id: SITE.id }),
    ],
    projects: [SITE],
    hierarchy: TREE,
    sessions: {
      [LEA_ID]: [
        session("session-new", 1_700_001_000_000),
        session("session-old", 1_700_000_000_000),
      ],
    },
    snapshots: { [LEA_ID]: LAST_OUTPUT },
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

async function archiveElsewhere(page: Page, agentId: string): Promise<void> {
  await page.evaluate(
    (id) => window.__mockCore.archive.archiveElsewhere(id),
    agentId,
  );
}

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });
const spoken = (page: Page): Locator =>
  page.locator("p.sr-only[aria-live='polite']:not([role='status'])");
const terminalInputOf = (page: Page): Locator =>
  page.getByLabel("Terminal of Lea", { exact: true });

const tab = (page: Page, name: string): Locator =>
  agentRegion(page).getByRole("tab", { name });

async function openGroup(page: Page): Promise<void> {
  await group(page).focus();
  await page.keyboard.press("Enter");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
}

/** Archives Lea in another window and opens her archived row with Enter. */
async function openArchivedLea(
  page: Page,
  leaExtra: Partial<Agent> = {},
): Promise<void> {
  await openOrganization(page, "stopped", leaExtra);
  await archiveElsewhere(page, LEA_ID);
  await openGroup(page);
  await agentTreeRow(page, "Lea").focus();
  await page.keyboard.press("Enter");
  await expect(agentHeading(page)).toHaveText("Lea");
}

test("0044/US2 scenario 3: an archived agent opens with a header that offers no Start, Wake, Stop, or Hold", async ({
  page,
}) => {
  await openArchivedLea(page);
  const region = agentRegion(page);

  await expect(agentHeading(page)).toBeFocused();
  await expect(
    region.getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(region.locator("header").first()).toContainText("archived");
  await expect(region.locator("header").first()).toContainText(
    "Everything is kept. Restore to use it again.",
  );
  for (const name of [
    "Stop agent",
    "Hold agent",
    "Start agent",
    "Wake",
    "Start new task",
    "Files of this agent",
  ]) {
    await expect(region.getByRole("button", { name })).toHaveCount(0);
  }
  await expect(region.getByRole("tab")).toHaveText(["Terminal", "Details"]);
});

test("0044/US2 scenario 3: the Terminal tab of an archived agent shows its last stored output and takes no input", async ({
  page,
}) => {
  await openArchivedLea(page);

  await expect(tab(page, "Terminal")).toHaveAttribute("aria-selected", "true");
  await expect(
    agentRegion(page).getByText("The terminal takes no input."),
  ).toBeVisible();
  await page.locator(".xterm").scrollIntoViewIfNeeded();
  await expect(page.locator(".xterm-rows")).toContainText(LAST_OUTPUT);
  await terminalInputOf(page).focus();
  await page.keyboard.type("hello");
  await page.keyboard.press("Enter");
  expect(await sentTerminalInputs(page)).toEqual([]);
});

test("0044/US2 scenario 3: the Details tab of an archived agent shows the archive, the action record, and the sessions without Continue", async ({
  page,
}) => {
  await openArchivedLea(page);
  await tab(page, "Details").click();
  const region = agentRegion(page);

  const archive = region.getByRole("region", { name: "Archive" });
  await expect(archive).toContainText("by the person");
  await expect(archive).toContainText("was in No team, project: Site");
  await expect(archive).toContainText("this agent alone");
  await expect(
    region.getByRole("region", { name: "Action record" }),
  ).toContainText("Archived by user");
  const sessions = region.getByRole("region", { name: "Sessions" });
  await expect(sessions.getByRole("listitem")).toHaveCount(2);
  await expect(sessions).toContainText(
    "Sessions of an archived agent cannot be continued. Restore the agent first.",
  );
  await expect(region.getByRole("button", { name: /Continue/ })).toHaveCount(0);
  await expect(region.getByRole("button", { name: "Restore" })).toBeVisible();
  await expect(
    region.getByRole("button", { name: "Delete permanently" }),
  ).toBeVisible();
  for (const name of ["Archive", "Delete agent", "Save as template"]) {
    await expect(region.getByRole("button", { name })).toHaveCount(0);
  }
  await expectNoViolations(page);
});

test("0044/US1 scenario 3: the Details tab of an archived agent shows the branch and the folder of the worktree that stays", async ({
  page,
}) => {
  await openArchivedLea(page, { worktree: LEA_WORKTREE });
  await tab(page, "Details").click();

  const archive = agentRegion(page).getByRole("region", { name: "Archive" });
  await expect(archive).toContainText(LEA_WORKTREE.branch);
  await expect(archive).toContainText(LEA_WORKTREE.folder);
});

test("0044/US3 scenario 1: the Details tab of an active agent offers Archive and not Delete permanently", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await tab(page, "Details").click();

  const region = agentRegion(page);
  await expect(region.getByRole("button", { name: "Archive" })).toBeVisible();
  await expect(
    region.getByRole("button", { name: "Delete permanently" }),
  ).toHaveCount(0);
});

test("0044/US2 scenario 3: an open agent archived in another window turns into the archived region on the same tab, and says so", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await tab(page, "Details").click();
  const region = agentRegion(page);
  await expect(region.getByRole("button", { name: "Archive" })).toBeVisible();

  await archiveElsewhere(page, LEA_ID);

  await expect(
    region.getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(tab(page, "Details")).toHaveAttribute("aria-selected", "true");
  await expect(region.getByRole("button", { name: "Restore" })).toBeVisible();
  await expect(region.getByRole("button", { name: "Archive" })).toHaveCount(0);
  await expect(page.getByText("Agent deleted")).toHaveCount(0);
  await expect(spoken(page)).toHaveText("Lea was archived.");
});

test("0044 design: focus on a control that the archive removes goes to the region heading, and the tree does not take it", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await tab(page, "Details").click();
  await agentRegion(page).getByRole("button", { name: "Archive" }).focus();

  await archiveElsewhere(page, LEA_ID);

  await expect(agentHeading(page)).toBeFocused();
});

test("0044 design: focus on a tree row stays there when the open agent is archived in another window", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await agentTreeRow(page, "Bob").focus();

  await archiveElsewhere(page, LEA_ID);

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(agentTreeRow(page, "Bob")).toBeFocused();
});

test("0044 design: focus that the page lost is not handed to the tree when the open agent is archived in another window", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").focus();
  await page.keyboard.press("Space");
  await page.evaluate(() => (document.activeElement as HTMLElement).blur());

  await archiveElsewhere(page, LEA_ID);

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(agentHeading(page)).toBeFocused();
  await expect(spoken(page)).not.toHaveText("Lea left the tree.");
});

test("0044 design: an agent archived on its Settings tab shows the Details tab, since an archived agent has no settings or files", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await tab(page, "Settings").click();

  await archiveElsewhere(page, LEA_ID);

  await expect(tab(page, "Details")).toHaveAttribute("aria-selected", "true");
  await expect(agentRegion(page).getByRole("tab")).toHaveText([
    "Terminal",
    "Details",
  ]);
  await expect(
    agentRegion(page).getByRole("button", { name: "Restore" }),
  ).toBeVisible();
});

test("0044/US2 scenario 3: Space on an archived row shows its region and keeps focus on the row", async ({
  page,
}) => {
  await openOrganization(page);
  await archiveElsewhere(page, LEA_ID);
  await openGroup(page);
  await agentTreeRow(page, "Lea").focus();

  await page.keyboard.press("Space");

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(agentTreeRow(page, "Lea")).toBeFocused();
});

test("0044/FR-005: Space on the Archived group toggles it as Enter does", async ({
  page,
}) => {
  await openOrganization(page);
  await archiveElsewhere(page, LEA_ID);

  await group(page).focus();
  await page.keyboard.press("Space");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("Space");
  await expect(group(page)).toHaveAttribute("aria-expanded", "false");
});

test("0044/US2 scenario 4: Restore from the Details tab asks, then the region is the agent's own again with focus on its heading", async ({
  page,
}) => {
  await openArchivedLea(page);
  await tab(page, "Details").click();

  await agentRegion(page).getByRole("button", { name: "Restore" }).click();
  const box = page.getByRole("dialog", { name: "Restore Lea?" });
  await expect(box.getByRole("button", { name: "Cancel" })).toBeFocused();
  await box.getByRole("button", { name: "Restore", exact: true }).click();

  await expect(box).toHaveCount(0);
  await expect(spoken(page)).toHaveText("Lea was restored.");
  await expect(agentHeading(page)).toBeFocused();
  await expect(tab(page, "Settings")).toBeVisible();
  await expect(
    agentRegion(page).getByRole("button", { name: "Archive" }),
  ).toBeVisible();
});

test("0044/US3 scenario 2: Delete permanently from the Details tab asks, has Cancel first, and Cancel keeps the agent", async ({
  page,
}) => {
  await openArchivedLea(page);
  await tab(page, "Details").click();

  const button = agentRegion(page).getByRole("button", {
    name: "Delete permanently",
  });
  await button.click();
  const box = page.getByRole("dialog", { name: "Delete Lea permanently?" });
  await expect(box).toContainText("This cannot be undone.");
  await expect(box.getByRole("button", { name: "Cancel" })).toBeFocused();
  await box.getByRole("button", { name: "Cancel" }).click();

  await expect(box).toHaveCount(0);
  await expect(button).toBeFocused();
  await expect(group(page)).toBeVisible();
});

test("0044/Accessibility: Archive on the Details tab asks, then the region is the archived one with focus on its heading", async ({
  page,
}) => {
  await openOrganization(page);
  await agentTreeRow(page, "Lea").click();
  await tab(page, "Details").click();

  await agentRegion(page).getByRole("button", { name: "Archive" }).click();
  const box = page.getByRole("dialog", { name: "Archive Lea?" });
  await box.getByRole("button", { name: "Archive", exact: true }).click();

  await expect(box).toHaveCount(0);
  await expect(
    agentRegion(page).getByRole("button", { name: "Restore" }),
  ).toBeVisible();
  await expect(agentHeading(page)).toBeFocused();
  await expect(spoken(page)).toHaveText("Lea was archived.");
});

test("0044 design: focus in the terminal of a running agent goes to the region heading when another window archives the agent", async ({
  page,
}) => {
  await openOrganization(page, "working");
  await agentTreeRow(page, "Lea").click();
  await expect(terminalInputOf(page)).toBeFocused();

  await archiveElsewhere(page, LEA_ID);

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(agentHeading(page)).toBeFocused();
});

test("0044/US2 scenario 3: a selected archived agent stays selected while the office changes", async ({
  page,
}) => {
  await openOrganization(page);
  await archiveElsewhere(page, LEA_ID);
  await openGroup(page);
  await agentTreeRow(page, "Lea").focus();
  await page.keyboard.press("Space");

  await archiveElsewhere(page, "agent-bob");

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toBeVisible();
  await expect(agentTreeRow(page, "Lea")).toHaveAttribute(
    "aria-selected",
    "true",
  );
});

test("0044/US2 scenario 4: an open archived agent that another window restores shows its own region again", async ({
  page,
}) => {
  await openArchivedLea(page);

  await page.evaluate(
    (id) => window.__mockCore.archive.restoreElsewhere(id),
    LEA_ID,
  );

  await expect(
    agentRegion(page).getByRole("group", { name: "Archived agent Lea" }),
  ).toHaveCount(0);
  await expect(agentHeading(page)).toHaveText("Lea");
  await expect(tab(page, "Settings")).toBeVisible();
});

test("0044/US3 scenario 3: Delete permanently from the Details tab removes the agent and says so", async ({
  page,
}) => {
  await openArchivedLea(page);
  await tab(page, "Details").click();

  await agentRegion(page)
    .getByRole("button", { name: "Delete permanently" })
    .click();
  await page
    .getByRole("dialog", { name: "Delete Lea permanently?" })
    .getByRole("button", { name: "Delete permanently", exact: true })
    .click();

  await expect(agentRegion(page)).toContainText("Lea was deleted.");
  await expect(spoken(page)).toHaveText("Lea was deleted.");
  await expect(group(page)).toHaveCount(0);
});

test("0044/FR-005: the archived region runs axe clean on both tabs", async ({
  page,
}) => {
  await openArchivedLea(page);
  await expectNoViolations(page);
  await tab(page, "Details").click();
  await expectNoViolations(page);
});
