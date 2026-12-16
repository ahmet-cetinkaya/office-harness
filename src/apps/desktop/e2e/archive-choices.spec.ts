// SPDX-License-Identifier: AGPL-3.0-or-later

// What the window offers and counts while archived agents and an archived team
// exist (0044/FR-002, FR-003): the Needs you view and its count, the lead
// choice of Change lead and Make lead, the Move to choice, and the team,
// target, and parent choices of the forms. Every test seeds the archived
// agents and the archived team in the faked office, so a choice that read them
// would show them.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { ArchiveMark } from "../src/modules/agent/models/archive";
import type { HierarchyTree } from "../src/modules/hierarchy";
import type { NeedsYouItem } from "../src/modules/needs-you/models/needs-you";
import { chooseOption } from "./support/choice-field";
import type {
  ArchivedTeamSeed,
  OfficeSeed,
  SeededArchivedAgent,
  TemplateSeed,
} from "./support/mock-core";
import { openView, shownView } from "./support/navigation";
import { filterCounts } from "./support/organization-counts";
import {
  agent,
  agentTreeRow,
  item,
  openWindow,
  organizationTree,
  SECOND_MS,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const ARCHIVED_AT = Date.UTC(2026, 11, 12, 10, 0, 0);
const WAIT_MS = 30 * SECOND_MS;

/** The company: a CEO, the teams Web (Bo, Cy) and API (Eve), and Di without a role. */
const TREE: HierarchyTree = {
  ceo: { id: "agent-ada", role: "ceo" },
  teams: [
    {
      id: "team-web",
      name: "Web",
      project_id: SITE.id,
      created_at: 1,
      lead: { id: "agent-bo", role: "lead" },
      members: [{ id: "agent-cy", role: "member" }],
    },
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

const ACTIVE: Agent[] = [
  agent("agent-ada", "Ada"),
  agent("agent-bo", "Bo", "working", { project_id: SITE.id }),
  agent("agent-cy", "Cy", "waiting_for_input", { project_id: SITE.id }),
  agent("agent-eve", "Eve", "waiting_for_input", { project_id: SITE.id }),
  agent("agent-di", "Di", "stopped", { project_id: SITE.id }),
];
const ACTIVE_NAMES = ACTIVE.map(({ name }) => name);

function archived(
  id: string,
  name: string,
  lastPlace: Partial<ArchiveMark["last_place"]>,
): SeededArchivedAgent {
  return {
    ...agent(id, name, "stopped", { project_id: SITE.id }),
    archive: {
      at: ARCHIVED_AT,
      by: "user",
      set_id: "set-1",
      last_place: {
        role: null,
        parent_id: null,
        parent_name: null,
        team_id: null,
        team_name: null,
        project_id: SITE.id,
        ...lastPlace,
      },
    },
  };
}

/** The archived team Ops: its lead Lia and its member Max. Zed, a member of the active team Web, and Quin, without a role, are archived too. */
const OPS_TEAM: ArchivedTeamSeed = {
  id: "team-ops",
  name: "Ops",
  project_id: SITE.id,
  lead_id: "agent-lia",
  member_ids: ["agent-max"],
};
const ARCHIVED_AGENTS: SeededArchivedAgent[] = [
  archived("agent-lia", "Lia", {
    role: "lead",
    parent_id: "agent-ada",
    parent_name: "Ada",
    team_id: OPS_TEAM.id,
    team_name: OPS_TEAM.name,
  }),
  archived("agent-max", "Max", {
    role: "member",
    parent_id: "agent-lia",
    parent_name: "Lia",
    team_id: OPS_TEAM.id,
    team_name: OPS_TEAM.name,
  }),
  archived("agent-zed", "Zed", {
    role: "member",
    parent_id: "agent-bo",
    parent_name: "Bo",
    team_id: "team-web",
    team_name: "Web",
  }),
  archived("agent-quin", "Quin", {}),
];
const ARCHIVED_NAMES = ARCHIVED_AGENTS.map(({ name }) => name);

async function openOrganization(
  page: Page,
  office: OfficeSeed = {},
): Promise<void> {
  await openWindow(page, {
    agents: ACTIVE,
    archivedAgents: ARCHIVED_AGENTS,
    archivedTeams: [OPS_TEAM],
    projects: [SITE],
    hierarchy: TREE,
    ...office,
  });
  await openView(page, "Organization");
  await expect(organizationTree(page)).toBeVisible();
}

async function pickFromMenu(row: Locator, action: string): Promise<void> {
  const page = row.page();
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: action, exact: true }).click();
}

const radioNames = (dialog: Locator, legend: string): Promise<string[]> =>
  dialog
    .getByRole("group", { name: legend })
    .getByRole("radio")
    .evaluateAll((inputs) =>
      inputs.map(
        (input) =>
          (input as HTMLInputElement).labels?.[0]?.textContent?.trim() ?? "",
      ),
    );

/** The labels of the options of a choice field, read with its list open. */
async function optionNames(field: Locator): Promise<string[]> {
  await field.click();
  const options = field.page().getByRole("listbox").getByRole("option");
  await expect(options.first()).toBeVisible();
  const names = (await options.allTextContents()).map((text) => text.trim());
  await field.page().keyboard.press("Escape");
  await expect(field.page().getByRole("listbox")).toHaveCount(0);
  return names;
}

function expectNoArchivedName(names: string[]): void {
  for (const archivedName of ARCHIVED_NAMES.concat(OPS_TEAM.name)) {
    expect(names.join(" | ")).not.toContain(archivedName);
  }
}

// ---- 0044/FR-002 ------------------------------------------------------------

const needsYouItems = (): NeedsYouItem[] => [
  item("agent-cy", "waiting_for_input", WAIT_MS),
  item("agent-eve", "waiting_for_input", 2 * WAIT_MS),
];

test("0044/FR-002: the Needs you view and its count leave out an agent once the archive removes its item, and keep the others", async ({
  page,
}) => {
  await openOrganization(page, { needsYou: needsYouItems() });
  await expect(
    page.getByRole("button", { name: /^Needs you 2$/ }),
  ).toBeVisible();

  await pickFromMenu(agentTreeRow(page, "Eve"), "Archive");
  await page
    .getByRole("dialog", { name: "Archive Eve?" })
    .getByRole("button", { name: "Archive", exact: true })
    .click();
  await expect(agentTreeRow(page, "Eve")).toHaveCount(0);
  await expect(
    page.getByRole("button", { name: /^Needs you 1$/ }),
  ).toBeVisible();

  await openView(page, /^Needs you/);
  const section = page.getByRole("region", { name: /^Needs you/ });
  await expect(
    section.getByRole("heading", { name: "Needs you (1)" }),
  ).toBeVisible();
  await expect(section.getByRole("group")).toHaveCount(1);
  await expect(section.getByRole("group", { name: /^Cy,/ })).toBeVisible();
  await expect(section.getByText("Eve")).toHaveCount(0);
  await expect(page.getByRole("link", { name: /^Needs you 1$/ })).toBeVisible();
});

test("0044/FR-002: with archived agents in the office the Needs you view and every count hold the active agents only", async ({
  page,
}) => {
  await openOrganization(page, { needsYou: needsYouItems() });
  await expect
    .poll(() => filterCounts(page))
    .toEqual({
      all: ACTIVE.length,
      running: 4,
      needsYou: 2,
    });

  await openView(page, /^Needs you/);
  const section = page.getByRole("region", { name: /^Needs you/ });
  await expect(
    section.getByRole("heading", { name: "Needs you (2)" }),
  ).toBeVisible();
  await expect(section.getByRole("group")).toHaveCount(2);
  for (const name of ARCHIVED_NAMES) {
    await expect(section.getByText(name)).toHaveCount(0);
  }
});

test("0044/FR-002: the lead choice of Change lead offers the members and the agents without a role, and no archived agent", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Team Web"), "Change lead");

  const dialog = page.getByRole("dialog", {
    name: "Change the lead of team Web",
  });
  const names = await radioNames(dialog, "New lead");
  expect(names).toEqual(["Cy, member", "Di, no role"]);
  expectNoArchivedName(names);
});

test("0044/FR-002: Make lead offers the active teams with their active leads, and no archived team or lead", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Di"), "Make lead");

  const dialog = page.getByRole("dialog", { name: "Make Di a lead" });
  const names = await radioNames(dialog, "Team");
  expect(names).toEqual(["Team API, lead Eve", "Team Web, lead Bo"]);
  expectNoArchivedName(names);
});

test("0044/FR-002: the target and the parent choice of a schedule form offer no archived agent", async ({
  page,
}) => {
  await openOrganization(page);
  await openView(page, "Schedules");
  await shownView(page, "Schedules")
    .getByRole("button", { name: "New schedule" })
    .click();
  const form = page.getByRole("dialog", { name: "New schedule" });

  const targets = await optionNames(form.getByLabel("Target", { exact: true }));
  expect(targets).toEqual(ACTIVE_NAMES);

  await chooseOption(
    form.getByRole("combobox", { name: "Target kind" }),
    "new_temp",
  );
  const parents = await optionNames(
    form.getByRole("combobox", { name: "Parent" }),
  );
  expect(parents).toEqual(["Bo (Web)", "Eve (API)"]);
  expectNoArchivedName(parents);
});

// ---- 0044/FR-003 ------------------------------------------------------------

test("0044/FR-003: Move to of a member offers the active teams and No team, and no archived team or its archived lead", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Cy"), "Move to");

  const dialog = page.getByRole("dialog", { name: "Move Cy" });
  const names = await radioNames(dialog, "Move to");
  expect(names).toEqual([
    "Team API, parent Eve",
    "No team of project Site, no parent",
  ]);
  expectNoArchivedName(names);
});

test("0044/FR-003: Move to of an agent without a role offers the active teams only", async ({
  page,
}) => {
  await openOrganization(page);

  await pickFromMenu(agentTreeRow(page, "Di"), "Move to");

  const dialog = page.getByRole("dialog", { name: "Move Di" });
  const names = await radioNames(dialog, "Move to");
  expect(names).toEqual(["Team API, parent Eve", "Team Web, parent Bo"]);
  expectNoArchivedName(names);
});

test("0044/FR-003: the team choice of the create dialog offers the active teams, and no archived team", async ({
  page,
}) => {
  const member: TemplateSeed = {
    id: "template-member",
    name: "Reviewer",
    kind: "agent",
    body: {
      body_version: 1,
      name_pattern: "reviewer-{n}",
      command: "claude",
      working_folder: SITE.folder,
      additions: { flags: [], env: [], startup_prompt: null },
      role: "member",
      own_worktree: false,
    },
  };
  await openOrganization(page, { templates: [member] });

  await shownView(page, "Organization")
    .getByRole("button", { name: "From template", exact: true })
    .click();
  const dialog = page.getByRole("dialog", { name: "Create from template" });
  await chooseOption(dialog.getByLabel("Template"), {
    label: "Reviewer (Agent template)",
  });

  const teams = await optionNames(dialog.getByLabel("Team", { exact: true }));
  expect(teams).toEqual(["Web", "API"]);
  expectNoArchivedName(teams);
});

test("0044/FR-003: the New team form takes a new lead by name and offers no agent to pick", async ({
  page,
}) => {
  await openOrganization(page);

  await shownView(page, "Organization")
    .getByRole("button", { name: "New team", exact: true })
    .click();

  const dialog = page.getByRole("dialog", { name: "New team" });
  await expect(dialog.getByLabel("Team lead name")).toBeVisible();
  const choices = await optionNames(dialog.getByLabel("Project"));
  expect(choices).toEqual(["No project", "Site"]);
  await expect(dialog.getByRole("radio")).toHaveCount(0);
  expect(await dialog.getByRole("combobox").count()).toBe(1);
});
