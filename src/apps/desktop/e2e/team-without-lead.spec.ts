// SPDX-License-Identifier: AGPL-3.0-or-later

// 0098: a project, a team, and its agents are made one at a time, each agent
// in the one New agent dialog.

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  officeScene,
  openWindow,
  organizationTree,
} from "./support/window-fixtures";

const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const WEB_ID = "team-web";
const LEAD_TEMPLATE = {
  id: "template-lead",
  name: "Team lead",
  kind: "agent" as const,
  updated_at: 1,
  body: {
    body_version: 1,
    name_pattern: "{team}-lead",
    command: "claude",
    working_folder: SITE.folder,
    additions: { flags: [], env: [], startup_prompt: null },
    role: "lead",
    own_worktree: false,
  },
};

/** An office with a CEO and the team Web without a lead, which has the member Cy. */
const OFFICE: OfficeSeed = {
  projects: [SITE],
  agents: [
    agent("agent-ada", "Ada"),
    agent("agent-cy", "Cy", "working", { project_id: SITE.id }),
  ],
  hierarchy: {
    ceo: { id: "agent-ada", role: "ceo" },
    teams: [
      {
        id: WEB_ID,
        name: "Web",
        project_id: SITE.id,
        created_at: 1,
        lead: null,
        members: [{ id: "agent-cy", role: "member" }],
      },
    ],
    unassigned: [],
  },
};

const teamRow = (page: Page): Locator =>
  organizationTree(page).getByRole("treeitem", { name: /^Team Web,/ });
const newAgentDialog = (page: Page): Locator =>
  page.getByRole("dialog", { name: "New agent" });
const nameField = (page: Page): Locator =>
  page.getByRole("dialog").getByLabel("Name", { exact: true });

async function openOrganization(page: Page, office = OFFICE): Promise<void> {
  await openWindow(page, office);
  await openView(page, "Organization");
}

/** Opens the menu of a row and runs one of its actions, with the keys alone. */
async function runRowAction(
  page: Page,
  row: Locator,
  action: string,
): Promise<void> {
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: action, exact: true }).focus();
  await page.keyboard.press("Enter");
}

/** Types the name into the focused field and sends the form. */
async function createNamed(page: Page, name: string): Promise<void> {
  await expect(nameField(page)).toBeFocused();
  await page.keyboard.type(name);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("dialog")).toHaveCount(0);
}

function sentFields(page: Page, kind: string): Promise<unknown[]> {
  return page.evaluate(
    (wanted) =>
      window.__mockCore.calls
        .filter((call) => call.args.kind === wanted)
        .map((call) => call.args.fields),
    kind,
  );
}

test("SC-001, SC-007: a team, a member, and then its lead are made with the keyboard alone", async ({
  page,
}) => {
  await openOrganization(page, {
    projects: [SITE],
    agents: [agent("agent-ada", "Ada")],
    hierarchy: {
      ceo: { id: "agent-ada", role: "ceo" },
      teams: [],
      unassigned: [],
    },
  });
  const project = organizationTree(page).getByRole("treeitem", {
    name: /^Project Site,/,
  });

  await runRowAction(page, project, "New team");
  const teamDialog = page.getByRole("dialog", { name: "New team" });
  await expect(teamDialog.getByRole("textbox")).toHaveCount(1);
  await expect(teamDialog.getByRole("combobox")).toHaveCount(1);
  await expect(teamDialog).toContainText(
    "You add a lead and members after this.",
  );
  await createNamed(page, "Web");
  await expect(teamRow(page)).toBeFocused();
  await expect(teamRow(page)).toHaveAccessibleName(
    "Team Web, no lead, 0 agents",
  );
  await expect(teamRow(page)).toHaveAttribute("aria-selected", "true");

  await runRowAction(page, teamRow(page), "Add member");
  await createNamed(page, "Cy");
  await expect(agentTreeRow(page, "Cy")).toBeFocused();
  await expect(agentTreeRow(page, "Cy")).toHaveAccessibleName(
    /, member, parent Ada$/,
  );

  await runRowAction(page, teamRow(page), "Add lead");
  await createNamed(page, "Bo");
  await expect(agentTreeRow(page, "Bo")).toBeFocused();
  await expect(agentTreeRow(page, "Cy")).toHaveAccessibleName(
    /, member, parent Bo$/,
  );
  await expect(teamRow(page)).toHaveAccessibleName("Team Web, 2 agents");
});

test("SC-001: the new project form has exactly 2 fields", async ({ page }) => {
  await openOrganization(page);
  await page.getByRole("button", { name: "New project" }).click();
  await expect(
    page.getByRole("dialog", { name: "New project" }).getByRole("textbox"),
  ).toHaveCount(2);
});

/** The labels of the fields and choices of the open form, in their order. */
function fieldLabels(page: Page): Promise<string[]> {
  return newAgentDialog(page)
    .locator("label")
    .evaluateAll((labels) =>
      labels.map((label) => label.textContent?.trim() ?? ""),
    );
}

async function presetNames(page: Page): Promise<string[]> {
  await newAgentDialog(page)
    .getByRole("combobox", { name: "Command preset" })
    .click();
  const names = await page.getByRole("option").allTextContents();
  await page.keyboard.press("Escape");
  return names.map((name) => name.trim());
}

test("SC-002, SC-007: the 4 ways to the New agent dialog differ only in the place, the project, and the temp choice", async ({
  page,
}) => {
  await openOrganization(page, {
    ...OFFICE,
    hierarchy: { ...OFFICE.hierarchy!, ceo: null },
  });
  const header = page.locator("header");
  const ways = [
    {
      open: () => header.getByRole("button", { name: "New agent" }).click(),
      place: [],
      hidden: [],
    },
    {
      open: () => runRowAction(page, teamRow(page), "Add lead"),
      place: ["Place", "Lead of team Web", "Project", "Site"],
      hidden: ["Project", "Temporary agent (one job)"],
    },
    {
      open: () => runRowAction(page, teamRow(page), "Add member"),
      place: ["Place", "Member of team Web", "Project", "Site"],
      hidden: ["Project", "Temporary agent (one job)"],
    },
    {
      open: () => header.getByRole("button", { name: "Create CEO" }).click(),
      place: ["Place", "CEO of the office"],
      hidden: ["Temporary agent (one job)"],
    },
  ];
  let presets: string[] = [];
  let labels: string[] = [];
  for (const [index, way] of ways.entries()) {
    await way.open();
    await expect(nameField(page)).toBeFocused();
    const shownPlace = await newAgentDialog(page)
      .locator("dt, dd")
      .allTextContents();
    expect(shownPlace.map((text) => text.trim())).toEqual(way.place);
    if (index === 0) {
      presets = await presetNames(page);
      labels = await fieldLabels(page);
      expect(presets.length).toBeGreaterThan(1);
      expect(labels).toContain("Temporary agent (one job)");
      expect(labels).toEqual(
        expect.arrayContaining(["Model", "Thinking level"]),
      );
    }
    expect(await presetNames(page)).toEqual(presets);
    expect(await fieldLabels(page)).toEqual(
      labels.filter((label) => !way.hidden.includes(label)),
    );
    await expectNoViolations(page);
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
});

test("FR-003, SC-007: the detail region says that a team has no lead and adds one", async ({
  page,
}) => {
  await openOrganization(page);
  await teamRow(page).click();
  const detail = agentRegion(page);
  await expect(detail.getByText("no lead")).toBeVisible();
  await expect(detail.getByRole("button", { name: "Change lead" })).toHaveCount(
    0,
  );
  await expectNoViolations(page);

  await detail.getByRole("button", { name: "Add lead" }).press("Enter");
  await createNamed(page, "Bo");

  await expect(agentTreeRow(page, "Bo")).toBeFocused();
  await expect(detail.getByText("Bo, stopped")).toBeVisible();
  await expect(
    detail.getByRole("button", { name: "Change lead" }),
  ).toBeVisible();
  expect(await sentFields(page, "agent.create")).toEqual([
    {
      name: "Bo",
      command: "claude",
      role: { kind: "lead", team_id: WEB_ID },
    },
  ]);
});

test("FR-004: a team that got a lead after the dialog opened makes no agent and names the lead", async ({
  page,
}) => {
  await openOrganization(page);
  await runRowAction(page, teamRow(page), "Add lead");
  await expect(nameField(page)).toBeFocused();
  await page.evaluate(
    (teamId) => window.__mockCore.agentMade.lead(teamId, "Gil"),
    WEB_ID,
  );
  await expect(agentTreeRow(page, "Gil")).toHaveCount(1);
  await page.keyboard.type("Bo");
  await page.keyboard.press("Enter");

  await expect(newAgentDialog(page).getByRole("alert")).toContainText(
    "the team already has a lead: Gil",
  );
  await expect(agentTreeRow(page, "Bo")).toHaveCount(0);
});

test("0040/FR-006: Make lead in a team without a lead asks nothing about an old lead", async ({
  page,
}) => {
  await openOrganization(page);
  await runRowAction(page, agentTreeRow(page, "Cy"), "Make lead");
  const dialog = page.getByRole("dialog", { name: "Make Cy a lead" });
  await expect(dialog.getByText("Team Web, no lead")).toBeVisible();
  await expect(dialog.getByText("The old lead")).toHaveCount(0);
  await dialog.getByRole("button", { name: "Make lead" }).press("Enter");

  await expect(agentTreeRow(page, "Cy")).toHaveAccessibleName(/^Cy, lead,/);
  expect(await sentFields(page, "team.change_lead")).toEqual([
    { team_id: WEB_ID, new_lead_id: "agent-cy", expected_lead_id: null },
  ]);
});

test("FR-004: a template fills the place of the lead", async ({ page }) => {
  await openOrganization(page, { ...OFFICE, templates: [LEAD_TEMPLATE] });
  await runRowAction(page, teamRow(page), "From template");
  const dialog = page.getByRole("dialog", { name: "Create from template" });
  await dialog.getByRole("button", { name: "Create agent" }).press("Enter");

  await expect(agentTreeRow(page, "Web-lead")).toHaveAccessibleName(
    /^Web-lead, lead,/,
  );
  await runRowAction(page, teamRow(page), "From template");
  await expect(dialog).toContainText("The team Web has a lead.");
});

test("From template on a team keeps that team when the template changes", async ({
  page,
}) => {
  const memberTemplate = {
    ...LEAD_TEMPLATE,
    id: "template-member",
    name: "Tester",
    body: { ...LEAD_TEMPLATE.body, name_pattern: "Tia", role: "member" },
  };
  const api = {
    id: "team-api",
    name: "Api",
    project_id: SITE.id,
    created_at: 2,
    lead: { id: "agent-gil", role: "lead" as const },
    members: [],
  };
  await openOrganization(page, {
    ...OFFICE,
    agents: [
      ...OFFICE.agents!,
      agent("agent-gil", "Gil", "working", { project_id: SITE.id }),
    ],
    hierarchy: {
      ...OFFICE.hierarchy!,
      teams: [...OFFICE.hierarchy!.teams, api],
    },
    templates: [LEAD_TEMPLATE, memberTemplate],
  });
  const apiRow = organizationTree(page).getByRole("treeitem", {
    name: /^Team Api,/,
  });
  await runRowAction(page, apiRow, "From template");
  const dialog = page.getByRole("dialog", { name: "Create from template" });
  await expect(dialog).toContainText("The team Api has a lead.");

  await dialog.getByRole("combobox", { name: "Template" }).click();
  await page.getByRole("option", { name: /^Tester/ }).click();
  await expect(dialog.getByRole("combobox", { name: "Team" })).toHaveText(
    "Api",
  );
  await dialog.getByRole("button", { name: "Create agent" }).press("Enter");

  await expect(agentTreeRow(page, "Tia")).toHaveAccessibleName(/parent Gil$/);
});

test("FR-003, 0075/FR-003: the Office view shows the empty lead office, and its floor menu adds the lead", async ({
  page,
}) => {
  await openWindow(page, OFFICE);
  const floor = officeScene(page).locator(`[data-floor="${WEB_ID}"]`);
  await expect(floor.getByText("no lead", { exact: true })).toBeVisible();

  await floor
    .locator("[data-floor-caption]")
    .click({ button: "right", position: { x: 4, y: 4 } });
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitem")).toHaveText([
    "Add lead",
    "Add member",
    "From template",
  ]);
  await menu.getByRole("menuitem", { name: "Add lead" }).press("Enter");
  await createNamed(page, "Bo");

  await expect(floor.getByText("no lead", { exact: true })).toHaveCount(0);
  await expect(floor).toBeFocused();
});
