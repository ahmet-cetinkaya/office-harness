// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  expectNoViolations,
  openWindow,
} from "./support/window-fixtures";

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
  agent("agent-lead", "Bo", "stopped", { project_id: SITE.id }),
  agent("agent-member", "Cy", "waiting_for_input", { project_id: SITE.id }),
];

const tree = (page: Page): Locator =>
  page.getByRole("tree", { name: "Organization" });
const row = (page: Page, name: RegExp): Locator =>
  tree(page).getByRole("treeitem", { name });

/** One region shows at a time below 960 CSS px (0033/FR-004). */
const ONE_REGION_VIEWPORT = { width: 800, height: 900 };

async function openOrganization(
  page: Page,
  { agents = AGENTS, hierarchy = TREE } = {},
): Promise<void> {
  await openWindow(page, { agents, projects: [SITE], hierarchy });
  await openView(page, "Organization");
  await expect(tree(page)).toBeVisible();
}

test("0040 smoke: the tree shows the CEO, the project, the team, its lead, and its member", async ({
  page,
}) => {
  await openOrganization(page);

  const levels = await tree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map(
        (item) =>
          `${item.getAttribute("aria-level")} ${item.getAttribute("aria-label")?.split(",")[0]}`,
      ),
    );
  expect(levels).toEqual([
    "1 Ada",
    "1 Project Site",
    "2 Team Web",
    "3 Bo",
    "3 Cy",
  ]);
  await expect(
    row(page, /^Cy, waiting for input, member, parent Bo$/),
  ).toBeVisible();
  await expectNoViolations(page);
});

test("0040 smoke: a click on an agent row opens the agent and marks the row as selected", async ({
  page,
}) => {
  await openOrganization(page);

  await row(page, /^Bo,/).click();

  await expect(agentHeading(page)).toHaveText(/Bo/);
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-selected", "true");
});

test("0040 smoke: Enter opens the agent and Space selects one with focus kept on the row", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Ada,/).focus();

  await page.keyboard.press("End");
  await expect(row(page, /^Cy,/)).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Space");
  await expect(row(page, /^Bo,/)).toBeFocused();
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-selected", "true");
  await expect(agentHeading(page)).toHaveText(/Bo/);

  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(agentHeading(page)).toHaveText(/Cy/);
});

test("0040 smoke: Left collapses a team row and Right expands it again", async ({
  page,
}) => {
  await openOrganization(page);
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("ArrowLeft");
  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(row(page, /^Bo,/)).toHaveCount(0);
  await page.keyboard.press("ArrowRight");
  await expect(team).toHaveAttribute("aria-expanded", "true");
  await expect(row(page, /^Bo,/)).toBeVisible();
});

test("0040/US2 scenario 1: Space or a click on a team row shows the team detail and no terminal, with focus kept on the row", async ({
  page,
}) => {
  await openOrganization(page);
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("Space");

  await expect(agentHeading(page)).toHaveText("Team Web");
  await expect(team).toBeFocused();
  await expect(team).toHaveAttribute("aria-selected", "true");
  const detail = agentRegion(page);
  await expect(detail.getByText("Bo, stopped")).toBeVisible();
  await expect(detail.getByText("2 agents, 1 running")).toBeVisible();
  await expect(
    detail.getByRole("button", { name: "New member" }),
  ).toBeVisible();
  await expect(detail.getByRole("textbox", { name: /Terminal/ })).toHaveCount(
    0,
  );
  await expectNoViolations(page);

  await row(page, /^Bo,/).click();
  await team.click();
  await expect(agentHeading(page)).toHaveText("Team Web");
});

test("0040/US2 scenario 2: a project row shows the name, the folder, the counts, the teams, and the project actions", async ({
  page,
}) => {
  await openOrganization(page);

  await row(page, /^Project Site,/).click();

  const detail = agentRegion(page);
  await expect(agentHeading(page)).toHaveText("Project Site");
  await expect(detail.getByText("/work/site")).toBeVisible();
  await expect(detail.getByText("2 agents, 1 running")).toBeVisible();
  await expect(detail.getByText("Web", { exact: true })).toBeVisible();
  for (const action of ["New team", "New agent", "Delete project"]) {
    await expect(detail.getByRole("button", { name: action })).toBeVisible();
  }
});

test("0040/US2 scenario 3: Enter on a project or team row expands or collapses it and keeps the selected item", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Bo,/).click();
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("Enter");

  await expect(team).toHaveAttribute("aria-expanded", "false");
  await expect(agentHeading(page)).toHaveText(/Bo/);
});

test("0040/US2 scenario 4: an agent opened while a team is selected replaces the team", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).click();
  await expect(agentHeading(page)).toHaveText("Team Web");

  await row(page, /^Cy,/).click();

  await expect(agentHeading(page)).toHaveText(/Cy/);
  await expect(row(page, /^Team Web,/)).toHaveAttribute(
    "aria-selected",
    "false",
  );
});

test("0040/US2 scenario 5: unsaved settings ask before a team replaces the agent, and Cancel keeps them", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Bo,/).click();
  const region = agentRegion(page);
  await region.getByRole("tab", { name: "Settings" }).click();
  await region.getByText("Edit additions").click();
  await region.getByLabel("Flags").fill("--verbose");

  await row(page, /^Team Web,/).click();
  const dialog = page.getByRole("dialog", { name: "Discard changes?" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();

  await expect(region.getByLabel("Flags")).toHaveValue("--verbose");
  await expect(region.getByRole("tab", { name: "Settings" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await row(page, /^Team Web,/).click();
  await page
    .getByRole("dialog", { name: "Discard changes?" })
    .getByRole("button", { name: "Discard changes" })
    .click();
  await expect(agentHeading(page)).toHaveText("Team Web");
});

test("0040/US2 scenario 6: in one region, Space on a team row shows its detail with Back and focus on the heading, and Back returns to the row", async ({
  page,
}) => {
  await page.setViewportSize(ONE_REGION_VIEWPORT);
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("Space");

  await expect(agentHeading(page)).toBeFocused();
  await expect(agentHeading(page)).toHaveText("Team Web");
  await agentRegion(page).getByRole("button", { name: "Back" }).click();
  await expect(row(page, /^Team Web,/)).toBeFocused();
});

const menu = (page: Page, name: string): Locator =>
  page.getByRole("menu", { name });

/** The CEO with one team of a lead and `memberCount` members, all running. */
function teamOf(memberCount: number): {
  agents: ReturnType<typeof agent>[];
  hierarchy: HierarchyTree;
} {
  const members = Array.from({ length: memberCount }, (_, index) =>
    agent(`agent-m${index}`, `Member${index}`, "working", {
      project_id: SITE.id,
    }),
  );
  return {
    agents: [
      agent("agent-ceo", "Ada"),
      agent("agent-lead", "Bo", "working", { project_id: SITE.id }),
      ...members,
    ],
    hierarchy: {
      ...TREE,
      teams: [
        {
          ...TREE.teams[0],
          members: members.map(({ id }) => ({ id, role: "member" })),
        },
      ],
    },
  };
}

test("0040 smoke: the row menu opens by Shift+F10, the Menu key, a secondary click, and the menu sign, and Escape returns focus", async ({
  page,
}) => {
  await openOrganization(page);
  const team = row(page, /^Team Web,/);
  await team.focus();

  await page.keyboard.press("Shift+F10");
  const teamMenu = menu(page, "Actions for team Web");
  await expect(teamMenu.getByRole("menuitem")).toHaveText([
    "Rename",
    "New member",
    "From template",
    "Delete team",
  ]);
  await expect(teamMenu.getByRole("separator")).toHaveCount(2);
  await expect(teamMenu.getByRole("menuitem").first()).toBeFocused();
  await expectNoViolations(page);
  await page.keyboard.press("Escape");
  await expect(teamMenu).toHaveCount(0);
  await expect(team).toBeFocused();

  const lead = row(page, /^Bo,/);
  await lead.focus();
  await page.keyboard.press("ContextMenu");
  await expect(
    menu(page, "Actions for agent Bo").getByRole("menuitem"),
  ).toHaveText(["Open", "Start", "Archive"]);
  await page.keyboard.press("Escape");
  await expect(lead).toBeFocused();

  await row(page, /^Project Site,/).click({ button: "right" });
  await expect(menu(page, "Actions for project Site")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(row(page, /^Project Site,/)).toBeFocused();

  await lead.hover();
  await lead.getByText("⋯").click();
  await expect(menu(page, "Actions for agent Bo")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(lead).toBeFocused();
});

test("0040/US3 scenario 1: New team in a project row's menu opens the team form with that project filled in", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Project Site,/).focus();

  await page.keyboard.press("Shift+F10");
  await menu(page, "Actions for project Site")
    .getByRole("menuitem", { name: "New team" })
    .click();

  const dialog = page.getByRole("dialog");
  await expect(
    dialog.getByRole("combobox", { name: "Project", exact: true }),
  ).toHaveText("Site");
});

test("0040/US3 scenario 2: New member in a team row's menu opens the member form for that team", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "New member" }).click();

  await expect(
    page.getByRole("dialog", { name: "New member of team Web" }),
  ).toBeVisible();
});

test("0040/US3 scenario 4: a team renamed to a name another team has, ignoring case, shows the reason and keeps the old name", async ({
  page,
}) => {
  const api = {
    ...TREE.teams[0],
    id: "team-api",
    name: "API",
    created_at: 2,
    lead: { id: "agent-ceo-api", role: "lead" as const },
    members: [],
  };
  await openOrganization(page, {
    agents: [...AGENTS, agent("agent-ceo-api", "Eve", "stopped")],
    hierarchy: { ...TREE, teams: [...TREE.teams, api] },
  });
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("F2");
  const field = page.getByRole("textbox", { name: "New name for team Web" });
  await expect(field).toBeFocused();
  await field.fill("api");
  await page.keyboard.press("Enter");

  await expect(field).toHaveAccessibleDescription(
    "a team named api already exists",
  );
  await expect(field).toHaveAttribute("aria-invalid", "true");
  await page.keyboard.press("Escape");
  await expect(row(page, /^Team Web,/)).toBeFocused();
});

test("0040/SC-005: 10 renames of a project and of a team each show at once and leave every agent running", async ({
  page,
}) => {
  await openOrganization(page);
  const statuses = async () =>
    tree(page)
      .getByRole("treeitem", { name: /^(Ada|Bo|Cy),/ })
      .evaluateAll((items) =>
        items.map((item) => item.getAttribute("aria-label")),
      );
  const before = await statuses();

  const RENAMES_PER_KIND = 10;
  const shown = { Team: "Web", Project: "Site" };
  for (let round = 1; round <= RENAMES_PER_KIND; round += 1) {
    for (const kind of ["Team", "Project"] as const) {
      const to = `${kind}${round}`;
      await row(page, new RegExp(`^${kind} ${shown[kind]},`)).focus();
      await page.keyboard.press("F2");
      await page.keyboard.insertText(to);
      await page.keyboard.press("Enter");
      await expect(row(page, new RegExp(`^${kind} ${to},`))).toBeFocused();
      shown[kind] = to;
    }
  }

  expect(await statuses()).toEqual(before);
  const calls = await page.evaluate(() => window.__mockCore.calls);
  const lifecycle = calls.filter(
    (call) =>
      call.command === "send_request" &&
      ["agent.start", "agent.stop"].includes(String(call.args.kind)),
  );
  expect(lifecycle).toEqual([]);
});

test("0040/FR-005: a rename in another window after the field opened saves nothing and names the newer name", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("F2");

  await page.evaluate(() =>
    window.__mockCore.renameTeamElsewhere("team-web", "Platform"),
  );
  await page.keyboard.insertText("Frontend");
  await page.keyboard.press("Enter");

  const field = page.getByRole("textbox", { name: /^New name for team/ });
  await expect(field).toHaveAccessibleDescription(
    "the team is now named Platform",
  );
  await page.keyboard.press("Escape");
  await expect(row(page, /^Team Platform,/)).toBeFocused();
});

test("0040/US3 scenario 5: a deleted team of 5 agents leaves them running without a role in the No team group of their project", async ({
  page,
}) => {
  await openOrganization(page, teamOf(4));
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("Delete");
  const question = page.getByRole("dialog", { name: "Delete team Web?" });
  await expect(question).toContainText("5 agents lose their team");
  await question.getByRole("button", { name: "Delete team" }).click();

  await expect(row(page, /^Team Web,/)).toHaveCount(0);
  const noTeam = row(page, /^Group No team,/);
  await expect(noTeam).toHaveAttribute("aria-level", "2");
  for (const name of ["Bo", "Member0", "Member3"]) {
    const moved = row(page, new RegExp(`^${name},`));
    await expect(moved).toHaveAttribute("aria-level", "3");
    await expect(moved).toHaveAccessibleName(`${name}, working, no role`);
  }
});

test("0040/US3 scenario 6: deleting a project that 3 agents use is refused, names them, and changes nothing", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [
      ...AGENTS,
      agent("agent-loose", "Di", "stopped", { project_id: SITE.id }),
    ],
    hierarchy: { ...TREE, unassigned: [{ id: "agent-loose", role: null }] },
  });
  await row(page, /^Project Site,/).focus();

  await page.keyboard.press("Delete");
  await page
    .getByRole("dialog", { name: "Delete project Site?" })
    .getByRole("button", { name: "Delete project" })
    .click();

  await expect(
    page.getByText(/still used by the agents Bo, Cy, Di/),
  ).toBeVisible();
  await expect(row(page, /^Project Site,/)).toBeVisible();
});

test("0040/US3 scenario 7: Stop on a running agent with 2 agents below asks whether to stop only it or all three", async ({
  page,
}) => {
  await openOrganization(page, teamOf(2));
  await row(page, /^Bo,/).focus();

  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Stop" }).click();

  const question = page.getByRole("dialog", { name: "Stop Bo?" });
  await expect(question.getByRole("radio")).toHaveCount(2);
  await expect(
    question.getByRole("radio", { name: /^Stop only Bo / }),
  ).toBeChecked();
  await expect(
    question.getByRole("radio", { name: /^Stop Bo and 2 agents / }),
  ).toBeVisible();
});
