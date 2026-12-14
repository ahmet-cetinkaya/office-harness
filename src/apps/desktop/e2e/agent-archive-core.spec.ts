// SPDX-License-Identifier: AGPL-3.0-or-later

// The archive requests of the mock core (0044 contract): the faked server
// that the later archive suites build on. Each request goes through the same
// path as the app's, and the window shows what its snapshot holds.

import { expect, test, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { BOB, column, openBoard } from "./support/board-page";
import { openView } from "./support/navigation";
import { agent, agentTreeRow, openWindow } from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };

const TREE: HierarchyTree = {
  ceo: { id: "agent-ceo", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-lead", role: "lead" },
      members: [{ id: "agent-member", role: "member" }],
    },
  ],
  unassigned: [],
};

const AGENTS = [
  agent("agent-ceo", "Ada"),
  agent("agent-lead", "Bo", "working", { project_id: SITE.id }),
  agent("agent-member", "Cy", "waiting_for_input", { project_id: SITE.id }),
  agent("agent-temp", "Tmp", "working", {
    temp: { objective: "one job", creator: "agent-lead" },
  }),
];

const LEAD_SET = {
  expected_agent_ids: ["agent-lead", "agent-member"],
  expected_temp_ids: ["agent-temp"],
  expected_team_ids: ["team-web"],
};

type Answer = { answer: unknown } | { code: string; fields?: unknown };

/** Sends one request as the app does, and returns the answer or the refusal. */
async function request(
  page: Page,
  kind: string,
  fields: Record<string, unknown> = {},
): Promise<Answer> {
  return await page.evaluate(
    async ([requestKind, requestFields]) => {
      const internals = (
        window as unknown as {
          __TAURI_INTERNALS__: {
            invoke(command: string, args: object): Promise<unknown>;
          };
        }
      ).__TAURI_INTERNALS__;
      try {
        return {
          answer: await internals.invoke("send_request", {
            kind: requestKind,
            fields: requestFields,
          }),
        };
      } catch (rejection) {
        return rejection as { code: string; fields?: unknown };
      }
    },
    [kind, fields] as const,
  );
}

async function openOrganization(page: Page): Promise<void> {
  await openWindow(page, {
    agents: AGENTS,
    projects: [SITE],
    hierarchy: TREE,
  });
  await openView(page, "Organization");
}

test("an archive of a lead takes its team, member, and temp out of the active tree and a restore brings them back stopped", async ({
  page,
}) => {
  await openOrganization(page);
  await expect(agentTreeRow(page, "Cy")).toBeVisible();

  const archived = await request(page, "agent.archive", {
    agent_id: "agent-lead",
    ...LEAD_SET,
  });

  expect(archived).toEqual({
    answer: {
      archived: ["agent-lead", "agent-member"],
      ended_temps: ["agent-temp"],
      teams: ["team-web"],
      kept_holds: [],
    },
  });
  await expect(agentTreeRow(page, "Bo")).toHaveCount(0);
  await expect(agentTreeRow(page, "Cy")).toHaveCount(0);
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
  await expect(agentTreeRow(page, "Ada")).toBeVisible();
  const active = (await request(page, "agent.list")) as {
    answer: { id: string }[];
  };
  const archivedList = (await request(page, "agent.list_archived")) as {
    answer: { id: string; status: string }[];
  };
  expect(active.answer.map((known) => known.id)).toEqual(["agent-ceo"]);
  expect(
    archivedList.answer.map((known) => `${known.id} ${known.status}`),
  ).toEqual(["agent-lead stopped", "agent-member stopped"]);

  const restored = await request(page, "agent.restore", {
    agent_id: "agent-lead",
    expected_agent_ids: ["agent-lead", "agent-member"],
    expected_team_id: "team-web",
  });

  expect(restored).toEqual({
    answer: {
      restored: [
        {
          agent_id: "agent-lead",
          role: "lead",
          parent_id: "agent-ceo",
          team_id: "team-web",
          reason: null,
        },
        {
          agent_id: "agent-member",
          role: "member",
          parent_id: "agent-lead",
          team_id: "team-web",
          reason: null,
        },
      ],
      team_id: "team-web",
    },
  });
  await expect(agentTreeRow(page, "Cy")).toBeVisible();
  await expect(agentTreeRow(page, "Bo")).toBeVisible();
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
});

test("an archive refuses a temp and a stale set and changes nothing, and a failed stop archives nothing but keeps the temp it ended ended", async ({
  page,
}) => {
  await openOrganization(page);

  expect(
    await request(page, "agent.archive", { agent_id: "agent-temp" }),
  ).toMatchObject({ code: "refused", fields: { reason: "is_temp" } });

  expect(
    await request(page, "agent.archive", {
      agent_id: "agent-lead",
      ...LEAD_SET,
      expected_agent_ids: ["agent-lead"],
    }),
  ).toMatchObject({
    code: "conflict",
    fields: {
      agent_ids: ["agent-lead", "agent-member"],
      temp_ids: ["agent-temp"],
      team_ids: ["team-web"],
    },
  });

  await page.evaluate(() =>
    window.__mockCore.archive.failStopOf("agent-member"),
  );
  expect(
    await request(page, "agent.archive", {
      agent_id: "agent-lead",
      ...LEAD_SET,
    }),
  ).toMatchObject({
    code: "refused",
    fields: { reason: "stop_failed", agent_ids: ["agent-member"] },
  });
  await expect(agentTreeRow(page, "Cy")).toBeVisible();
  // The office tries every stop, the temp first, before it refuses.
  await expect(agentTreeRow(page, "Tmp")).toHaveCount(0);
  const setAfterTheFailedStop = { ...LEAD_SET, expected_temp_ids: [] };

  await page.evaluate(() =>
    window.__mockCore.archive.healStopOf("agent-member"),
  );
  await page.evaluate(() => window.__mockCore.archive.staleNext());
  expect(
    await request(page, "agent.archive", {
      agent_id: "agent-lead",
      ...setAfterTheFailedStop,
    }),
  ).toMatchObject({ code: "conflict" });
  expect(
    await request(page, "agent.archive", {
      agent_id: "agent-lead",
      ...setAfterTheFailedStop,
    }),
  ).toMatchObject({ answer: { archived: ["agent-lead", "agent-member"] } });
});

test("a delete of an active agent is refused as not_archived and an archived agent is deleted with its set", async ({
  page,
}) => {
  await openOrganization(page);

  expect(
    await request(page, "agent.delete", { agent_id: "agent-member" }),
  ).toMatchObject({ code: "refused", fields: { reason: "not_archived" } });
  await request(page, "agent.archive", { agent_id: "agent-lead", ...LEAD_SET });

  expect(
    await request(page, "agent.delete", { agent_id: "agent-lead" }),
  ).toMatchObject({ code: "conflict" });
  expect(
    await request(page, "agent.delete", {
      agent_id: "agent-lead",
      include_descendants: true,
      descendant_count: 1,
    }),
  ).toMatchObject({ answer: { kept_folders: [] } });

  const listed = (await request(page, "agent.list_archived")) as {
    answer: unknown[];
  };
  expect(listed.answer).toEqual([]);
  expect(
    await request(page, "agent.restore", { agent_id: "agent-lead" }),
  ).toMatchObject({
    code: "not_found",
  });
});

test("a member restored while its lead stays archived comes back without a role, and a second CEO is refused", async ({
  page,
}) => {
  await openOrganization(page);
  await request(page, "agent.archive", { agent_id: "agent-lead", ...LEAD_SET });

  const restored = await request(page, "agent.restore", {
    agent_id: "agent-member",
    expected_agent_ids: ["agent-member"],
    expected_team_id: null,
  });

  expect(restored).toEqual({
    answer: {
      restored: [
        {
          agent_id: "agent-member",
          role: null,
          parent_id: null,
          team_id: null,
          reason: { code: "lead_not_active", text: "its lead is not active" },
        },
      ],
      team_id: null,
    },
  });
  await request(page, "agent.archive", {
    agent_id: "agent-ceo",
    expected_agent_ids: ["agent-ceo"],
    expected_temp_ids: [],
    expected_team_ids: [],
  });
  await page.evaluate(() =>
    window.__mockCore.setHierarchy({
      ceo: { id: "agent-ceo-2", role: "ceo" },
      teams: [],
      unassigned: [],
    }),
  );
  expect(
    await request(page, "agent.restore", {
      agent_id: "agent-ceo",
      expected_agent_ids: ["agent-ceo"],
      expected_team_id: null,
    }),
  ).toMatchObject({ code: "refused", fields: { reason: "ceo_exists" } });
});

test("a card keeps its assignee after the archive and shows the name as archived", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Linked", status: "todo", assigneeId: BOB.id },
  ]);
  await expect(column(page, "todo")).toContainText("Bob");

  await request(page, "agent.archive", {
    agent_id: BOB.id,
    expected_agent_ids: [BOB.id],
    expected_temp_ids: [],
    expected_team_ids: [],
  });

  await expect(column(page, "todo")).toContainText("Bob (archived)");
});
