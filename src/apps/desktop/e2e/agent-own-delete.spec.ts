// SPDX-License-Identifier: AGPL-3.0-or-later

// A delete that this window asks for is its own: the window does not tell the
// person that "another client removed the agent you had open" (0044/FR-007,
// US3 scenario 3). A delete that another window does still says so.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const LEA_ID = "agent-lea";
const BOB_ID = "agent-bob";
const SCOUT_ID = "agent-scout";
const OTHER_CLIENT_NOTICE = "Another client removed the agent you had open.";

/** Lea leads the team Web, with Bob as its member; Cy has no role. */
const TEAM_TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: null,
      created_at: 1,
      lead: { id: LEA_ID, role: "lead" },
      members: [{ id: BOB_ID, role: "member" }],
    },
  ],
  unassigned: [{ id: "agent-cy", role: null }],
};

/** A temp that leads a team: the faked office counts agents below from the tree. */
const TEMP_LEAD_TREE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: "team-scouts",
      name: "Scouts",
      project_id: null,
      created_at: 1,
      lead: { id: SCOUT_ID, role: "lead" },
      members: [{ id: BOB_ID, role: "member" }],
    },
  ],
  unassigned: [],
};

const group = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Archived,/ });
const otherClientNotice = (page: Page): Locator =>
  page.getByText(OTHER_CLIENT_NOTICE);

async function openOrganization(
  page: Page,
  agents: ReturnType<typeof agent>[],
  hierarchy: HierarchyTree,
): Promise<void> {
  await openWindow(page, { agents, hierarchy });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

const teamAgents = () => [
  agent(LEA_ID, "Lea", "stopped"),
  agent(BOB_ID, "Bob", "stopped"),
  agent("agent-cy", "Cy", "stopped"),
];

/** Archives the team Web in another window and opens the archived group. */
async function openArchivedTeam(page: Page): Promise<void> {
  await openOrganization(page, teamAgents(), TEAM_TREE);
  await page.evaluate(
    (id) => window.__mockCore.archive.archiveElsewhere(id),
    LEA_ID,
  );
  await group(page).focus();
  await page.keyboard.press("Enter");
  await expect(group(page)).toHaveAttribute("aria-expanded", "true");
}

async function openRow(page: Page, name: string): Promise<void> {
  await agentTreeRow(page, name).focus();
  await page.keyboard.press("Enter");
  await expect(agentHeading(page)).toHaveText(name);
}

async function confirmPermanentDelete(page: Page, name: string): Promise<void> {
  await page
    .getByRole("dialog", { name: new RegExp(`^Delete ${name}`) })
    .getByRole("button", { name: "Delete permanently", exact: true })
    .click();
}

test("0044/US3 scenario 3: Delete permanently of the open archived agent from its Details tab is this window's own delete, with no notice of another client", async ({
  page,
}) => {
  await openArchivedTeam(page);
  await openRow(page, "Bob");
  await agentRegion(page).getByRole("tab", { name: "Details" }).click();

  await agentRegion(page)
    .getByRole("button", { name: "Delete permanently" })
    .click();
  await confirmPermanentDelete(page, "Bob");

  await expect(agentRegion(page)).toContainText("Bob was deleted.");
  await expect(agentTreeRow(page, "Bob")).toHaveCount(0);
  await expect(otherClientNotice(page)).toHaveCount(0);
});

test("0044/US3 scenario 3: Delete permanently of the open archived agent from its tree row is this window's own delete, with no notice of another client", async ({
  page,
}) => {
  await openArchivedTeam(page);
  await openRow(page, "Bob");

  await agentTreeRow(page, "Bob").focus();
  await page.keyboard.press("Delete");
  await confirmPermanentDelete(page, "Bob");

  await expect(agentTreeRow(page, "Bob")).toHaveCount(0);
  await expect(page.locator("[data-place-result]")).toHaveText(
    "Bob was deleted.",
  );
  await expect(otherClientNotice(page)).toHaveCount(0);
});

test("0044/US3 scenario 3: Delete permanently of an archived lead removes its open archived member without the notice of another client", async ({
  page,
}) => {
  await openArchivedTeam(page);
  await openRow(page, "Bob");

  await agentTreeRow(page, "Lea").focus();
  await page.keyboard.press("Delete");
  await confirmPermanentDelete(page, "Lea");

  await expect(group(page)).toHaveCount(0);
  await expect(agentTreeRow(page, "Bob")).toHaveCount(0);
  await expect(otherClientNotice(page)).toHaveCount(0);
});

test("0044/US3 scenario 3: a delete of the open archived agent in another window says that another client removed it", async ({
  page,
}) => {
  await openArchivedTeam(page);
  await openRow(page, "Bob");

  await page.evaluate(
    (id) => window.__mockCore.archive.deleteElsewhere(id),
    BOB_ID,
  );

  await expect(agentTreeRow(page, "Bob")).toHaveCount(0);
  await expect(otherClientNotice(page)).toBeVisible();
});

test("0044/US3 scenario 3: a delete of a temp with agents below it, from its Details tab, is this window's own delete too", async ({
  page,
}) => {
  await openOrganization(
    page,
    [
      agent(SCOUT_ID, "Scout", "stopped", {
        temp: { objective: "one job", creator: "user" },
      }),
      agent(BOB_ID, "Bob", "stopped"),
    ],
    TEMP_LEAD_TREE,
  );
  await openRow(page, "Scout");
  await agentRegion(page).getByRole("tab", { name: "Details" }).click();

  await agentRegion(page).getByRole("button", { name: "Delete agent" }).click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: "Delete agent", exact: true })
    .click();

  await expect(agentTreeRow(page, "Scout")).toHaveCount(0);
  await expect(agentTreeRow(page, "Bob")).toHaveCount(0);
  await expect(otherClientNotice(page)).toHaveCount(0);
});
