// SPDX-License-Identifier: AGPL-3.0-or-later

// The agent region asks the server about agents below an agent when the
// window's own tree does not show any yet (review notes of the hierarchy
// actions, L1), and it words the stop of a temp as an end (L2).

import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import { agentTreeRow } from "./support/window-fixtures";
import { openView } from "./support/navigation";
import { installMockCore } from "./support/mock-core";

const LEAD_ID = "agent-lead";
const MEMBER_IDS = ["agent-member-one", "agent-member-two"];

function agent(overrides: Partial<Agent>): Agent {
  return {
    id: LEAD_ID,
    name: "Lena",
    command: "claude",
    working_folder: "/work/lena",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
    ...overrides,
  };
}

const LEAD_ALONE: HierarchyTree = {
  ceo: null,
  teams: [
    {
      id: "team-one",
      name: "One",
      project_id: null,
      created_at: 1,
      lead: { id: LEAD_ID, role: "lead" },
      members: [],
    },
  ],
  unassigned: [],
};

const LEAD_WITH_MEMBERS: HierarchyTree = {
  ...LEAD_ALONE,
  teams: [
    {
      ...LEAD_ALONE.teams[0],
      members: MEMBER_IDS.map((id) => ({ id, role: "member" as const })),
    },
  ],
};

const agentRegion = (page: Page) =>
  page.getByRole("complementary", { name: "Agent" });

/** Opens the lead's agent region while the window's tree shows no member, and
 * the server then gains two. No event reaches the window: its tree is stale. */
async function openLeadWithStaleTree(page: Page): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [
        agent({}),
        agent({ id: MEMBER_IDS[0], name: "Mo", status: "stopped" }),
        agent({ id: MEMBER_IDS[1], name: "Max", status: "stopped" }),
      ],
      hierarchy: LEAD_ALONE,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Lena").click();
  await page.evaluate(
    (tree) => window.__mockCore.setHierarchy(tree),
    LEAD_WITH_MEMBERS,
  );
}

test("Stop asks the server and offers the agents below when the window's tree is stale", async ({
  page,
}) => {
  await openLeadWithStaleTree(page);

  await agentRegion(page).getByRole("button", { name: "Stop agent" }).click();
  const confirmation = page.getByRole("dialog", { name: "Stop Lena?" });
  await confirmation.getByRole("button", { name: "Stop agent" }).click();

  const dialog = page.getByRole("dialog", { name: "Stop Lena?" });
  await expect(dialog.getByRole("radio")).toHaveCount(2);
  await expect(dialog).toContainText("2 agents below Lena keep running");
  const stops = await page.evaluate(() =>
    window.__mockCore.calls.filter(
      (call) =>
        call.command === "send_request" && call.args.kind === "agent.stop",
    ),
  );
  expect(stops).toHaveLength(0);
});

test("Archive asks again with the agents below when the window's tree is stale", async ({
  page,
}) => {
  await openLeadWithStaleTree(page);
  await agentRegion(page).getByRole("tab", { name: "Details" }).click();

  await agentRegion(page).getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByRole("dialog", { name: "Archive Lena?" });
  await expect(dialog).not.toContainText("below it");
  await dialog.getByRole("button", { name: "Archive", exact: true }).click();

  await expect(dialog).toContainText("Lena and 2 agents below it");
  await expect(dialog).toContainText("3 agents in all");
  await expect(
    dialog.getByText(
      "The agents changed. The question shows the current ones.",
    ),
  ).toBeVisible();
});

test("a temp with agents below says End temp in the stop question", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [
        agent({
          id: LEAD_ID,
          name: "Tia",
          temp: { objective: "Help", creator: "user" },
        }),
        agent({ id: MEMBER_IDS[0], name: "Mo", status: "stopped" }),
      ],
      hierarchy: LEAD_ALONE,
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await agentTreeRow(page, "Tia").click();
  await page.evaluate(
    (tree) => window.__mockCore.setHierarchy(tree),
    LEAD_WITH_MEMBERS,
  );

  await agentRegion(page).getByRole("button", { name: "Stop agent" }).click();
  await page
    .getByRole("dialog", { name: "End Tia?" })
    .getByRole("button", { name: "End temp" })
    .click();

  const dialog = page.getByRole("dialog", { name: "End Tia?" });
  await expect(
    dialog.getByRole("radio", { name: /End only Tia/ }),
  ).toBeVisible();
});
