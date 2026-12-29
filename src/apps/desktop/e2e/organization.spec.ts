// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  expectNoViolations,
  item,
  openWindow,
  searchField,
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

test("an icon tells a project, a team, and a group row apart, and the row says its kind in text", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [
      ...AGENTS,
      agent("agent-solo", "Di", "stopped", { project_id: SITE.id }),
      agent("agent-loose", "Ed"),
    ],
  });
  const iconOf = (within: Locator) => within.locator("[data-place-icon]");

  for (const [name, icon] of [
    [/^Project Site,/, "project"],
    [/^Team Web,/, "team"],
    [/^Group No project,/, "no_project"],
  ] as const) {
    await expect(iconOf(row(page, name))).toHaveAttribute(
      "data-place-icon",
      icon,
    );
  }
  await expect(iconOf(row(page, /^Group No team,/).first())).toHaveAttribute(
    "data-place-icon",
    "no_team",
  );
  await expect(iconOf(row(page, /^Ada,/))).toHaveCount(0);

  await row(page, /^Team Web,/).click();
  const heading = agentRegion(page).getByRole("heading", { name: "Team Web" });
  await expect(iconOf(heading)).toHaveAttribute("data-place-icon", "team");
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
    detail.getByRole("button", { name: "Add member" }),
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

test("0040/FR-002: an office with a project and no agent shows the project, which can be shown and renamed", async ({
  page,
}) => {
  await openOrganization(page, {
    agents: [],
    hierarchy: { ceo: null, teams: [], unassigned: [] },
  });

  await expect(page.getByText("The office is empty")).toHaveCount(0);
  await row(page, /^Project Site,/).click();
  await expect(agentHeading(page)).toHaveText("Project Site");
  await row(page, /^Project Site,/).focus();
  await page.keyboard.press("F2");
  await expect(
    page.getByRole("textbox", { name: "New name for project Site" }),
  ).toBeFocused();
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

  // The discarded settings left with the agent: the next place asks nothing.
  await row(page, /^Project Site,/).click();
  await expect(agentHeading(page)).toHaveText("Project Site");
  await expect(
    page.getByRole("dialog", { name: "Discard changes?" }),
  ).toHaveCount(0);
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
    "Move to",
    "Change lead",
    "Add member",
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
  ).toHaveText(["Open", "Start", "Rename", "Change lead", "Archive"]);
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

test("0040/FR-003: the tabs of an agent go away when a team is selected after it", async ({
  page,
}) => {
  await openOrganization(page);
  const tabs = page.getByRole("tablist", { name: "Agent parts" });
  await row(page, /^Bo,/).click();
  await expect(tabs).toBeVisible();
  await row(page, /^Team Web,/).click();
  await expect(tabs).toHaveCount(0);
});

test("0040/US3 scenario 2: Add member in a team row's menu opens the New agent form for that team", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();

  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Add member" }).click();

  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
});

test("0040/US3 scenario 3: F2 on an agent row renames the agent and it keeps running", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Cy,/).focus();

  await page.keyboard.press("F2");
  const field = page.getByRole("textbox", { name: "New name for agent Cy" });
  await expect(field).toBeFocused();
  await page.keyboard.insertText("Dee");
  await page.keyboard.press("Enter");

  await expect(row(page, /^Dee, waiting for input/)).toBeFocused();
  const calls = await page.evaluate(() => window.__mockCore.calls);
  const update = calls.find(
    (call) =>
      call.command === "send_request" && call.args.kind === "agent.update",
  );
  expect(update?.args.fields).toEqual({
    agent_id: "agent-member",
    name: "Dee",
    expected_name: "Cy",
  });
  expect(
    calls.filter(
      (call) =>
        call.command === "send_request" &&
        ["agent.start", "agent.stop"].includes(String(call.args.kind)),
    ),
  ).toEqual([]);
});

test("0040/SC-005: an agent renamed to another agent's name, ignoring case, shows the reason and keeps the old name", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Cy,/).focus();

  await page.keyboard.press("F2");
  const field = page.getByRole("textbox", { name: "New name for agent Cy" });
  await page.keyboard.insertText("bo");
  await page.keyboard.press("Enter");

  await expect(field).toHaveAccessibleDescription(
    "another agent already has this name",
  );
  await page.keyboard.press("Escape");
  await expect(row(page, /^Cy,/)).toBeFocused();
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

test("0040/FR-005: a rename field left for another control keeps the old name and leaves focus there", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("F2");
  await page.keyboard.insertText("Frontend");

  await searchField(page).click();

  await expect(searchField(page)).toBeFocused();
  await expect(row(page, /^Team Web,/)).toBeVisible();
});

test("0040/FR-003: a collapse key during a search changes nothing that stays after it", async ({
  page,
}) => {
  await openOrganization(page);
  await searchField(page).fill("Cy");
  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(row(page, /^Cy,/)).toBeVisible();

  await searchField(page).fill("");

  await expect(row(page, /^Team Web,/)).toHaveAttribute(
    "aria-expanded",
    "true",
  );
  await expect(row(page, /^Cy,/)).toBeVisible();
});

test("0040/SC-005: 10 renames of a project, a team, and an agent each show at once and leave every agent running", async ({
  page,
}) => {
  await openOrganization(page);
  const statuses = async () =>
    tree(page)
      .getByRole("treeitem", { name: /^(Ada|Bo|Cy|Agent\d+),/ })
      .evaluateAll((items) =>
        items.map((item) =>
          item.getAttribute("aria-label")?.replace(/^Agent\d+/, "Cy"),
        ),
      );
  const before = await statuses();

  const RENAMES_PER_KIND = 10;
  const shown = { Team: "Web", Project: "Site", Agent: "Cy" };
  const rowName = (kind: keyof typeof shown, name: string): RegExp =>
    new RegExp(kind === "Agent" ? `^${name},` : `^${kind} ${name},`);
  for (let round = 1; round <= RENAMES_PER_KIND; round += 1) {
    for (const kind of ["Team", "Project", "Agent"] as const) {
      const to = `${kind}${round}`;
      await row(page, rowName(kind, shown[kind])).focus();
      await page.keyboard.press("F2");
      await page.keyboard.insertText(to);
      await page.keyboard.press("Enter");
      await expect(row(page, rowName(kind, to))).toBeFocused();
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

test("0040/FR-007: a team deleted in another window closes its open delete question and says so", async ({
  page,
}) => {
  await openOrganization(page);
  await row(page, /^Team Web,/).focus();
  await page.keyboard.press("Delete");
  await expect(
    page.getByRole("dialog", { name: "Delete team Web?" }),
  ).toBeVisible();

  await page.evaluate(() => window.__mockCore.deleteTeamElsewhere("team-web"));

  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(placeResult(page)).toHaveText(
    "Team Web was deleted in another window.",
  );
  await expect
    .poll(() =>
      page.evaluate(() => document.activeElement?.getAttribute("role")),
    )
    .toBe("treeitem");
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

test("0040/FR-008: focus goes back to the row after the stop question, and to the next row of the tree after an archive", async ({
  page,
}) => {
  await openPlaces(page);
  await row(page, /^Cy,/).focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Stop" }).click();
  await page
    .getByRole("dialog", { name: "Stop Cy?" })
    .getByRole("button", { name: "Cancel" })
    .click();
  await expect(row(page, /^Cy,/)).toBeFocused();

  const keysBefore = await tree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => item.getAttribute("data-row-key")),
    );
  const cyKey = await row(page, /^Cy,/).getAttribute("data-row-key");
  const nextKey = keysBefore[keysBefore.indexOf(cyKey) + 1];
  expect(nextKey).toBeDefined();

  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Archive" }).click();
  await page
    .getByRole("dialog", { name: "Archive Cy?" })
    .getByRole("button", { name: "Archive", exact: true })
    .click();

  await expect(row(page, /^Cy,/)).toHaveCount(0);
  await expect
    .poll(() =>
      page.evaluate(() => document.activeElement?.getAttribute("data-row-key")),
    )
    .toBe(nextKey);
});

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };

/** Web (lead Bo, member Cy) in Site, API (lead Eve) in Site, Di without a
 * role in Site, and a temp of Bo. */
const PLACES_TREE: HierarchyTree = {
  ...TREE,
  teams: [
    ...TREE.teams,
    {
      id: "team-api",
      name: "API",
      project_id: SITE.id,
      created_at: 2,
      lead: { id: "agent-eve", role: "lead" },
      members: [],
    },
  ],
  unassigned: [{ id: "agent-di", role: null }],
};

const PLACES_AGENTS = [
  ...AGENTS,
  agent("agent-eve", "Eve", "working", { project_id: SITE.id }),
  agent("agent-di", "Di", "stopped", { project_id: SITE.id }),
  agent("agent-tim", "Tim", "working", {
    project_id: SITE.id,
    temp: { objective: "Check", creator: "agent-lead" },
  }),
];

async function openPlaces(
  page: Page,
  holds: {
    agent_id: string;
    set_by: "user";
    reason: null;
    since: number;
  }[] = [],
): Promise<void> {
  await openWindow(page, {
    agents: PLACES_AGENTS,
    projects: [SITE, DOCS],
    hierarchy: PLACES_TREE,
    holds: { office: null, agents: holds },
  });
  await openView(page, "Organization");
  await expect(tree(page)).toBeVisible();
}

async function pickFromMenu(page: Page, rowName: RegExp, action: string) {
  await row(page, rowName).focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: action, exact: true }).click();
}

const placeResult = (page: Page): Locator =>
  page.locator("[data-place-result]");

const radioLabels = (dialog: Locator, legend: string) =>
  dialog.getByRole("group", { name: legend }).getByRole("radio");

/** The labels of a radio group, in order. */
const radioNames = (dialog: Locator, legend: string): Promise<string[]> =>
  radioLabels(dialog, legend).evaluateAll((inputs) =>
    inputs.map(
      (input) =>
        (input as HTMLInputElement).labels?.[0]?.textContent?.trim() ?? "",
    ),
  );

test("0040/US4 scenario 1: Move to on a member offers the other teams and No team of its project, not its place", async ({
  page,
}) => {
  await openPlaces(page);

  await pickFromMenu(page, /^Cy,/, "Move to");

  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await expect(radioLabels(dialog, "Move to")).toHaveCount(2);
  await expect(
    dialog.getByRole("radio", { name: "Team API, parent Eve" }),
  ).toBeVisible();
  await expect(
    dialog.getByRole("radio", { name: "No team of project Site, no parent" }),
  ).toBeVisible();
  await expectNoViolations(page);
});

test("0040/US4 scenario 2: a member moved to team API is its member under Eve, stays selected, and keeps focus", async ({
  page,
}) => {
  await openPlaces(page);
  await row(page, /^Cy,/).focus();
  await page.keyboard.press("Space");

  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await dialog.getByRole("radio", { name: "Team API, parent Eve" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();

  const moved = row(page, /^Cy,/);
  await expect(moved).toHaveAccessibleName(/member, parent Eve$/);
  await expect(moved).toBeFocused();
  await expect(moved).toHaveAttribute("aria-selected", "true");
  await expect(placeResult(page)).toHaveText("Cy moved to team API.");
  const order = await tree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => item.getAttribute("aria-label")?.split(",")[0]),
    );
  expect(order.indexOf("Cy")).toBe(order.indexOf("Eve") + 1);
});

test("0040/US4 scenario 3: a team moved to another project shows there with its agents, who keep their own project", async ({
  page,
}) => {
  await openPlaces(page);

  await pickFromMenu(page, /^Team Web,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move team Web" });
  await expect(dialog.getByRole("radio", { name: "Project Site" })).toHaveCount(
    0,
  );
  await dialog.getByRole("radio", { name: "Project Docs" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(row(page, /^Team Web,/)).toHaveAttribute("aria-level", "2");
  const order = await tree(page)
    .getByRole("treeitem")
    .evaluateAll((items) =>
      items.map((item) => item.getAttribute("aria-label")?.split(",")[0]),
    );
  expect(order.indexOf("Team Web")).toBe(order.indexOf("Project Docs") + 1);
  await expect(row(page, /^Bo,/)).toHaveAccessibleName(/project: Site/);
});

test("0040/US4 scenario 4 and US6 scenario 6: the CEO, a lead, and a temp have no Move to, and the CEO and a temp no lead change", async ({
  page,
}) => {
  await openPlaces(page);

  for (const [name, label] of [
    [/^Ada,/, "Actions for agent Ada"],
    [/^Bo,/, "Actions for agent Bo"],
    [/^Tim,/, "Actions for agent Tim"],
  ] as const) {
    await row(page, name).focus();
    await page.keyboard.press("Shift+F10");
    const actions = menu(page, label).getByRole("menuitem");
    await expect(actions.first()).toBeVisible();
    await expect(actions.filter({ hasText: "Move to" })).toHaveCount(0);
    await expect(actions.filter({ hasText: "Make lead" })).toHaveCount(0);
    if (label !== "Actions for agent Bo") {
      await expect(actions.filter({ hasText: "Change lead" })).toHaveCount(0);
    }
    await page.keyboard.press("Escape");
  }
});

test("0040/US4 scenario 6: a target team deleted in another window is refused with the reason and the current teams", async ({
  page,
}) => {
  await openPlaces(page);
  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await dialog.getByRole("radio", { name: "Team API, parent Eve" }).check();

  await page.evaluate(() => window.__mockCore.deleteTeamElsewhere("team-api"));
  await expect(
    dialog.getByRole("radio", { name: "Team API, parent Eve" }),
  ).toHaveCount(0);
  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(dialog).toContainText("the team does not exist");
  await expect(radioLabels(dialog, "Move to")).toHaveCount(1);
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/member, parent Bo$/);
});

test("0040/FR-006: an agent moved into a collapsed team keeps focus, with the team expanded", async ({
  page,
}) => {
  await openPlaces(page);
  await row(page, /^Team API,/).focus();
  await page.keyboard.press("ArrowLeft");
  await expect(row(page, /^Team API,/)).toHaveAttribute(
    "aria-expanded",
    "false",
  );

  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await dialog.getByRole("radio", { name: "Team API, parent Eve" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(row(page, /^Cy,/)).toBeFocused();
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/parent Eve$/);
  await expect(row(page, /^Team API,/)).toHaveAttribute(
    "aria-expanded",
    "true",
  );
});

test("0040/FR-006: after a refusal for a place changed in another window, a new choice goes through", async ({
  page,
}) => {
  await openPlaces(page);
  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });

  await page.evaluate(() =>
    window.__mockCore.moveAgentElsewhere("agent-member", "team-api"),
  );
  await dialog.getByRole("radio", { name: "Team Web, parent Bo" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();
  await expect(dialog).toContainText("The agent is no longer at that place");

  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(placeResult(page)).toHaveText("Cy moved to team Web.");
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/member, parent Bo$/);
});

test("0040/US4 scenario 8: a member moved away from its held lead keeps a hold of its own, named in the result", async ({
  page,
}) => {
  await openPlaces(page, [
    { agent_id: "agent-lead", set_by: "user", reason: null, since: 1 },
  ]);

  await pickFromMenu(page, /^Cy,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  await dialog.getByRole("radio", { name: "Team API, parent Eve" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(placeResult(page)).toHaveText(
    "Cy moved to team API. Cy keeps a hold of its own.",
  );
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/, On hold,/);
});

test("0040/US4 scenario 9: an agent moved under a held lead is covered by that hold, named in the result", async ({
  page,
}) => {
  await openPlaces(page, [
    { agent_id: "agent-eve", set_by: "user", reason: null, since: 1 },
  ]);

  await pickFromMenu(page, /^Di,/, "Move to");
  const dialog = page.getByRole("dialog", { name: "Move Di" });
  await dialog.getByRole("radio", { name: "Team API, parent Eve" }).check();
  await dialog.getByRole("button", { name: "Move" }).click();

  await expect(placeResult(page)).toHaveText(
    "Di moved to team API. The hold on Eve now covers Di.",
  );
});

test("0040/US6 scenarios 1 and 2: Change lead offers the members and the agents without a role, and a member that takes the lead keeps the old lead as its member", async ({
  page,
}) => {
  await openPlaces(page);

  await pickFromMenu(page, /^Team Web,/, "Change lead");
  const dialog = page.getByRole("dialog", {
    name: "Change the lead of team Web",
  });
  expect(await radioNames(dialog, "New lead")).toEqual([
    "Cy, member",
    "Di, no role",
  ]);
  await expect(
    dialog.getByRole("radio", { name: "Bo stays in the team as a member" }),
  ).toBeChecked();
  await dialog.getByRole("radio", { name: "Cy, member" }).check();
  await dialog.getByRole("button", { name: "Change lead" }).click();

  await expect(row(page, /^Cy,/)).toHaveAccessibleName(
    /^Cy, lead, .*parent Ada$/,
  );
  await expect(row(page, /^Bo,/)).toHaveAccessibleName(/member, parent Cy$/);
  await expect(placeResult(page)).toHaveText("Cy is the lead of team Web.");
});

test("0040/US6 scenario 3: an old lead that leaves shows without a role in the No team group of its project", async ({
  page,
}) => {
  await openPlaces(page);

  await pickFromMenu(page, /^Team Web,/, "Change lead");
  const dialog = page.getByRole("dialog", {
    name: "Change the lead of team Web",
  });
  await dialog.getByRole("radio", { name: "Cy, member" }).check();
  await dialog
    .getByRole("radio", { name: "Bo leaves the team, without a role" })
    .check();
  await dialog.getByRole("button", { name: "Change lead" }).click();

  await expect(row(page, /^Bo,/)).toHaveAccessibleName(/no role/);
  await expect(row(page, /^Bo,/)).toHaveAttribute("aria-level", "3");
});

test("0040/US6 scenarios 4 and 5: Make lead on an agent without a role makes it the lead of the picked team, and Move to No team takes a member's role", async ({
  page,
}) => {
  await openPlaces(page);

  await pickFromMenu(page, /^Di,/, "Make lead");
  const dialog = page.getByRole("dialog", { name: "Make Di a lead" });
  await dialog.getByRole("radio", { name: "Team API, lead Eve" }).check();
  await expect(
    dialog.getByRole("radio", { name: "Eve stays in the team as a member" }),
  ).toBeChecked();
  await dialog.getByRole("button", { name: "Change lead" }).click();
  await expect(row(page, /^Di,/)).toHaveAccessibleName(/^Di, lead,/);

  await pickFromMenu(page, /^Cy,/, "Move to");
  const move = page.getByRole("dialog", { name: "Move Cy" });
  await move
    .getByRole("radio", { name: "No team of project Site, no parent" })
    .check();
  await move.getByRole("button", { name: "Move" }).click();
  await expect(row(page, /^Cy,/)).toHaveAccessibleName(/no role/);
});

test("0040/US6 scenario 8: a team with no member and no agent without a role says that no agent can take the lead", async ({
  page,
}) => {
  await openOrganization(page, teamOf(0));

  await pickFromMenu(page, /^Team Web,/, "Change lead");
  const dialog = page.getByRole("dialog", {
    name: "Change the lead of team Web",
  });
  await expect(radioLabels(dialog, "New lead")).toHaveCount(0);
  await expect(dialog).toContainText(
    "No agent can take the lead of this team.",
  );
});

test("0040/FR-006: Make lead in an office without a team offers no change", async ({
  page,
}) => {
  await openOrganization(page, {
    hierarchy: {
      ceo: { id: "agent-ceo", role: "ceo" },
      teams: [],
      unassigned: [
        { id: "agent-lead", role: null },
        { id: "agent-member", role: null },
      ],
    },
  });

  await pickFromMenu(page, /^Cy,/, "Make lead");

  const dialog = page.getByRole("dialog", { name: "Make Cy a lead" });
  await expect(dialog).toContainText("No team exists yet.");
  await expect(dialog.getByRole("button", { name: "Change lead" })).toHaveCount(
    0,
  );
});

test("0040/US6 scenario 9: an agent moved in another window while the choice is open is refused with the reason and the current agents", async ({
  page,
}) => {
  await openPlaces(page);
  await pickFromMenu(page, /^Team Web,/, "Change lead");
  const dialog = page.getByRole("dialog", {
    name: "Change the lead of team Web",
  });
  await dialog.getByRole("radio", { name: "Cy, member" }).check();

  await page.evaluate(() =>
    window.__mockCore.moveAgentElsewhere("agent-member", "team-api"),
  );
  await expect(dialog.getByRole("radio", { name: "Cy, member" })).toHaveCount(
    0,
  );
  await dialog.getByRole("button", { name: "Change lead" }).click();

  await expect(dialog).toContainText("Cy can no longer take the lead");
  expect(await radioNames(dialog, "New lead")).toEqual(["Di, no role"]);
  await expect(row(page, /^Bo,/)).toHaveAccessibleName(/^Bo, lead,/);
});

test("at 360 px the CEO, a lead, and a team keep a readable name, and the status words are cut first", async ({
  page,
}) => {
  await page.setViewportSize({ width: 360, height: 800 });
  const READABLE_NAME_PX = 40;
  await openWindow(page, {
    agents: [
      agent("agent-ceo", "Margaret", "waiting_for_input"),
      agent("agent-lead", "Bartholomew", "waiting_for_input", {
        project_id: SITE.id,
      }),
      agent("agent-member", "Cy", "waiting_for_input", {
        project_id: SITE.id,
      }),
    ],
    projects: [SITE],
    hierarchy: {
      ...TREE,
      teams: TREE.teams.map((team) => ({ ...team, name: "Web platform" })),
    },
    needsYou: ["agent-ceo", "agent-lead", "agent-member"].map((id) =>
      item(id, "waiting_for_input", 5_000),
    ),
  });
  await openView(page, "Organization");

  for (const name of ["Margaret", "Bartholomew", "Web platform"]) {
    const shown = await tree(page)
      .getByText(name, { exact: true })
      .boundingBox();
    expect(shown?.width, name).toBeGreaterThan(READABLE_NAME_PX);
  }
  // The whole status stays in the name that a screen reader says.
  await expect(row(page, /^Bartholomew,/)).toHaveAccessibleName(
    /^Bartholomew, lead, waiting for input/,
  );
  // A short name takes no more than its own width.
  const status = row(page, /^Cy,/).getByText("waiting for input");
  const shortName = await tree(page)
    .getByText("Cy", { exact: true })
    .boundingBox();
  const statusBox = await status.boundingBox();
  expect(statusBox!.x - (shortName!.x + shortName!.width)).toBeLessThan(10);
  expect(
    await tree(page).evaluate((node) => node.scrollWidth - node.clientWidth),
  ).toBe(0);
});
