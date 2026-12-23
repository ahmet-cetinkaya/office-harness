// SPDX-License-Identifier: AGPL-3.0-or-later

// 0064/T12: the desk props of the Isometric Office (US2; FR-003, SC-003 desk
// part, SC-004), read from the `data-desk-props` text of each desk's scene art
// (side, kind, and the parts that the layout built for each prop), not from
// pixels. The text is empty where the layout draws no props.

import { randomUUID } from "node:crypto";
import { expect, test, type Page } from "@playwright/test";
import type { Agent } from "../src/modules/agent/models/agent";
import type { HierarchyTreeAgent } from "../src/modules/hierarchy/models/hierarchy";
import {
  agentId,
  agentName,
  allDesks,
  CEO_ID,
  company,
  deskOf,
  pushStatus,
  STATUS_WORDS,
  type CompanyShape,
} from "./support/building-fixtures";
import { chooseOption } from "./support/choice-field";
import { openWithoutProps, sceneCanvas } from "./support/isometric-fixtures";
import type { OfficeSeed } from "./support/mock-core";
import {
  openWindow,
  projectSwitcher,
  searchField,
} from "./support/window-fixtures";

const TEAM_SIZE = 8;
/** One team floor of 8 and a second team to move an agent to. */
const TEAM_FLOOR_SHAPE: CompanyShape = {
  teamSizes: [TEAM_SIZE, 3],
  looseAgents: 0,
};
const FOURTEEN_DESKS_SHAPE: CompanyShape = {
  teamSizes: [14],
  looseAgents: 0,
};
const FOURTEEN = 14;
const NEW_OFFICES = 10;
const OFFICES_WITH_VARIETY = 9;
const MIN_DIFFERENT_SETS = 5;
const MOVED_AGENT = agentId(3);
const OTHER_TEAM_ID = "team-2";
const RENAMED = "Renamed agent";
const OTHER_COMMAND = "codex";
const OTHER_STATUS = "waiting_for_input";
const SITE_PROJECT = { id: "project-site", name: "Site", folder: "/work/site" };
const SCENE_ART_SELECTOR = "button[data-agent-id] > [data-scene-art]";
const LONG_TEST_MS = 180_000;
/** One prop is `side:kind:part+part`; a desk holds one or two of them, left then right. */
const PROP_TEXT = "(left|right):[a-z0-9-]+:[a-z0-9-]+(\\+[a-z0-9-]+)*";
const DESK_PROPS_TEXT = new RegExp(`^${PROP_TEXT}(\\|${PROP_TEXT})?$`);

type PropSets = Record<string, string>;

function seedOf(shape: CompanyShape): OfficeSeed {
  const { agents, hierarchy } = company(shape);
  return { agents, projects: [], hierarchy };
}

/** The same office with every agent id replaced by a new random one. */
function withRandomIds(office: OfficeSeed): OfficeSeed {
  const prefix = randomUUID();
  const renamed = (id: string) => `${prefix}-${id}`;
  const { agents = [], hierarchy } = office;
  if (hierarchy === undefined) throw new Error("the office needs a hierarchy");
  const member = (entry: HierarchyTreeAgent) => ({
    ...entry,
    id: renamed(entry.id),
  });
  return {
    ...office,
    agents: agents.map((entry) => ({ ...entry, id: renamed(entry.id) })),
    hierarchy: {
      ceo: hierarchy.ceo === null ? null : member(hierarchy.ceo),
      unassigned: hierarchy.unassigned.map(member),
      teams: hierarchy.teams.map((team) => ({
        ...team,
        lead: team.lead === null ? null : member(team.lead),
        members: team.members.map(member),
      })),
    },
  };
}

/** The same office with its agents and the members of each team in reverse. */
function reversed(office: OfficeSeed): OfficeSeed {
  const { agents = [], hierarchy } = office;
  if (hierarchy === undefined) throw new Error("the office needs a hierarchy");
  return {
    ...office,
    agents: [...agents].reverse(),
    hierarchy: {
      ...hierarchy,
      teams: hierarchy.teams.map((team) => ({
        ...team,
        members: [...team.members].reverse(),
      })),
    },
  };
}

/** The desk props text of every desk in the window, by agent id. */
function readPropSets(page: Page): Promise<PropSets> {
  return page
    .locator(SCENE_ART_SELECTOR)
    .evaluateAll((arts) =>
      Object.fromEntries(
        arts.map((art) => [
          art.parentElement?.getAttribute("data-agent-id") ?? "",
          art.getAttribute("data-desk-props") ?? "",
        ]),
      ),
    );
}

async function openOffice(page: Page, office: OfficeSeed): Promise<PropSets> {
  await openWindow(page, office);
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(office.agents?.length ?? 0);
  return readPropSets(page);
}

function pushAgent(page: Page, changed: Agent): Promise<void> {
  return page.evaluate(
    (agent) => window.__mockCore.pushEvent({ type: "agent.changed", agent }),
    changed,
  );
}

function agentOf(office: OfficeSeed, id: string): Agent {
  const found = office.agents?.find((entry) => entry.id === id);
  if (found === undefined) throw new Error(`no agent ${id}`);
  return found;
}

/** Every desk of `before` that still shows keeps its set. */
function expectSetsKept(before: PropSets, after: PropSets): void {
  for (const [id, key] of Object.entries(after)) {
    expect(key, id).toBe(before[id]);
  }
}

test("FR-003: every desk of a team floor of 8 shows a set that is not empty", async ({
  page,
}) => {
  const sets = await openOffice(page, seedOf(TEAM_FLOOR_SHAPE));

  expect(Object.keys(sets).length).toBeGreaterThan(TEAM_SIZE);
  for (const [id, key] of Object.entries(sets)) {
    expect(key, id).toMatch(DESK_PROPS_TEXT);
  }
});

test.describe("the set of each desk stays equal across the events of SC-003", () => {
  test("a restart keeps the set of every agent", async ({ page }) => {
    const first = await openOffice(page, seedOf(TEAM_FLOOR_SHAPE));

    await page.reload();
    await expect(allDesks(page)).toHaveCount(Object.keys(first).length);

    expect(await readPropSets(page)).toEqual(first);
  });

  test("a new order of the agents keeps the set of every agent", async ({
    page,
  }) => {
    const office = seedOf(TEAM_FLOOR_SHAPE);
    const first = await openOffice(page, office);

    const twin = await page.context().newPage();
    expect(await openOffice(twin, reversed(office))).toEqual(first);
  });

  test("a rename of an agent keeps the set of every agent", async ({
    page,
  }) => {
    const office = seedOf(TEAM_FLOOR_SHAPE);
    const first = await openOffice(page, office);

    await pushAgent(page, { ...agentOf(office, MOVED_AGENT), name: RENAMED });
    await expect(deskOf(page, MOVED_AGENT)).toContainText(RENAMED);

    expect(await readPropSets(page)).toEqual(first);
  });

  test("a move of an agent to another team keeps the set of every agent", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(TEAM_FLOOR_SHAPE));

    await page.evaluate(
      ({ id, teamId }) => window.__mockCore.moveAgentElsewhere(id, teamId),
      { id: MOVED_AGENT, teamId: OTHER_TEAM_ID },
    );
    await expect(
      page.locator(
        `[data-floor="${OTHER_TEAM_ID}"] [data-agent-id="${MOVED_AGENT}"]`,
      ),
    ).toHaveCount(1);

    expect(await readPropSets(page)).toEqual(first);
  });

  test("a change of the command keeps the set of every agent", async ({
    page,
  }) => {
    const office = seedOf(TEAM_FLOOR_SHAPE);
    const first = await openOffice(page, office);

    await pushAgent(page, {
      ...agentOf(office, MOVED_AGENT),
      command: OTHER_COMMAND,
    });
    // The window takes events in order, so the rename of the CEO shows only
    // after the change of the command has been taken.
    await pushAgent(page, { ...agentOf(office, CEO_ID), name: RENAMED });
    await expect(deskOf(page, CEO_ID)).toContainText(RENAMED);

    expect(await readPropSets(page)).toEqual(first);
  });

  test("a change of the status keeps the props, and the plate shows the new status", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(TEAM_FLOOR_SHAPE));
    const plateOf = (id: string) =>
      deskOf(page, id).locator("[data-plate-name]");
    const nameBefore = await plateOf(MOVED_AGENT).textContent();

    await pushStatus(page, MOVED_AGENT, OTHER_STATUS);
    await expect(
      deskOf(page, MOVED_AGENT).locator("[data-plate-status]"),
    ).toHaveText(STATUS_WORDS[OTHER_STATUS]);

    expect(await plateOf(MOVED_AGENT).textContent()).toBe(nameBefore);
    await expect(deskOf(page, MOVED_AGENT)).toHaveAccessibleName(
      new RegExp(`${agentName(3)}.*${STATUS_WORDS[OTHER_STATUS]}`, "i"),
    );
    expect(await readPropSets(page)).toEqual(first);
  });
});

test("SC-003: a floor of 14 desks shows props on each desk", async ({
  page,
}) => {
  const sets = await openOffice(page, seedOf(FOURTEEN_DESKS_SHAPE));

  const teamDesks = Object.entries(sets).filter(([id]) => id !== CEO_ID);
  expect(teamDesks).toHaveLength(FOURTEEN);
  for (const [id, key] of teamDesks) expect(key, id).toMatch(DESK_PROPS_TEXT);
});

test.describe("the project choice and the search", () => {
  test("a project choice and its removal keep the set of every desk that shows", async ({
    page,
  }) => {
    const { agents, hierarchy } = company(TEAM_FLOOR_SHAPE);
    const inProject = agents.map((entry, index) =>
      index % 2 === 0 ? { ...entry, project_id: SITE_PROJECT.id } : entry,
    );
    const first = await openOffice(page, {
      agents: inProject,
      projects: [SITE_PROJECT],
      hierarchy,
    });

    await chooseOption(projectSwitcher(page), { label: SITE_PROJECT.name });
    await expect(allDesks(page)).toHaveCount(
      inProject.filter((entry) => entry.project_id !== null).length,
    );
    expectSetsKept(first, await readPropSets(page));
  });

  test("a search that narrows the floor and is cleared keeps the set of every desk", async ({
    page,
  }) => {
    const first = await openOffice(page, seedOf(TEAM_FLOOR_SHAPE));

    await searchField(page).fill(agentName(3));
    await expect(allDesks(page)).toHaveCount(1);
    expectSetsKept(first, await readPropSets(page));

    await searchField(page).fill("");
    await expect(allDesks(page)).toHaveCount(Object.keys(first).length);
    expect(await readPropSets(page)).toEqual(first);
  });
});

test("SC-004: at least 5 different sets among 8 agents in 9 of 10 new offices", async ({
  page,
}) => {
  test.setTimeout(LONG_TEST_MS);
  let officesWithVariety = 0;
  for (let office = 0; office < NEW_OFFICES; office += 1) {
    const twin = await page.context().newPage();
    const sets = await openOffice(
      twin,
      withRandomIds(seedOf({ teamSizes: [TEAM_SIZE], looseAgents: 0 })),
    );
    const teamKeys = Object.entries(sets)
      .filter(([id]) => !id.endsWith(`-${CEO_ID}`))
      .map(([, key]) => key);
    expect(teamKeys).toHaveLength(TEAM_SIZE);
    if (new Set(teamKeys).size >= MIN_DIFFERENT_SETS) officesWithVariety += 1;
    await twin.close();
  }

  test.info().annotations.push({
    type: "offices with at least 5 sets",
    description: `${officesWithVariety} of ${NEW_OFFICES}`,
  });
  console.log(
    `offices with at least ${MIN_DIFFERENT_SETS} sets: ${officesWithVariety} of ${NEW_OFFICES}`,
  );
  expect(officesWithVariety).toBeGreaterThanOrEqual(OFFICES_WITH_VARIETY);
});

test("A14: with the props hidden every desk text is empty", async ({
  page,
}) => {
  const office = seedOf(TEAM_FLOOR_SHAPE);
  await openWithoutProps(page, office);
  await expect(sceneCanvas(page)).toBeVisible();
  await expect(allDesks(page)).toHaveCount(office.agents?.length ?? 0);

  const sets = await readPropSets(page);
  expect(Object.keys(sets).length).toBeGreaterThan(0);
  for (const key of Object.values(sets)) expect(key).toBe("");
});
