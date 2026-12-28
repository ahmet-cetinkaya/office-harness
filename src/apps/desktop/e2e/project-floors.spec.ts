// SPDX-License-Identifier: AGPL-3.0-or-later

import { expect, test, type Locator, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import {
  openOfficeWindow,
  recordLiveTexts,
  timesSaid,
} from "./support/isometric-fixtures";
import {
  agent,
  expectNoViolations,
  item,
  officeScene,
  SECOND_MS,
} from "./support/window-fixtures";

const GARDEN = { id: "project-garden", name: "Garden", folder: "/work/garden" };
const SHOP = { id: "project-shop", name: "shop", folder: "/work/shop" };

/** Teams of two projects and of none, made in turns; each has one lead. */
const TEAMS = [
  { id: "g1", projectId: GARDEN.id },
  { id: "s1", projectId: SHOP.id },
  { id: "g2", projectId: GARDEN.id },
  { id: "free", projectId: null },
  { id: "g3", projectId: GARDEN.id },
];

const leadIdOf = (teamId: string): string => `lead-${teamId}`;

function treeOf(teams: typeof TEAMS): HierarchyTree {
  return {
    ceo: { id: "ceo", role: "ceo" },
    teams: teams.map(({ id, projectId }, index) => ({
      id,
      name: id,
      project_id: projectId,
      created_at: index + 1,
      // Only the teams of the start have a lead.
      lead: TEAMS.some((team) => team.id === id)
        ? { id: leadIdOf(id), role: "lead" }
        : null,
      members: [],
    })),
    unassigned: [],
  };
}

const AGENTS = [
  agent("ceo", "Ada"),
  ...TEAMS.map(({ id }) => agent(leadIdOf(id), `Lead ${id}`)),
];

const GROUPS = [
  ["Project Garden, 3 teams", "5 · g3", "4 · g2", "3 · g1"],
  ["Project shop, 1 team", "2 · s1"],
];
const PLAIN_FLOOR = "1 · free";

const floorsList = (page: Page): Locator =>
  page.getByRole("region", { name: "Floors" });

/** The name of each project group with the labels of its floors, from the top. */
function groupsIn(area: Locator, labelSelector: string): Promise<string[][]> {
  return area
    .getByRole("group", { name: /, \d+ teams?$/ })
    .evaluateAll(
      (groups, selector) =>
        groups.map((group) => [
          group.getAttribute("aria-label") ?? "",
          ...[...group.querySelectorAll(selector)].map((label) =>
            (label.textContent ?? "").trim(),
          ),
        ]),
      labelSelector,
    );
}

const groupsInScene = (page: Page) => groupsIn(officeScene(page), "h2");
const groupsInList = (page: Page) =>
  groupsIn(floorsList(page), "[data-floor-row] > span:first-child");

async function openProjects(page: Page): Promise<void> {
  await openOfficeWindow(page, "scene", {
    agents: AGENTS,
    projects: [SHOP, GARDEN],
    hierarchy: treeOf(TEAMS),
  });
}

const withProjectOf = (teamId: string, projectId: string | null) =>
  TEAMS.map((team) => (team.id === teamId ? { ...team, projectId } : team));

/** Another window changes the teams of the office. */
async function changeTeams(page: Page, teams: typeof TEAMS): Promise<void> {
  await page.evaluate((tree) => {
    window.__mockCore.setHierarchy(tree);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "team.moved",
    });
  }, treeOf(teams));
}

/** The changes of SC-002, each with the labels of the floors that follow it. */
const CHANGES = [
  {
    name: "a team moves to another project",
    make: (page: Page) => changeTeams(page, withProjectOf("g1", SHOP.id)),
    floors: ["5 · g3", "4 · g2", "3 · s1", "2 · g1", "1 · free"],
  },
  {
    name: "a team leaves its project",
    make: (page: Page) => changeTeams(page, withProjectOf("g1", null)),
    floors: ["5 · g3", "4 · g2", "3 · s1", "2 · free", "1 · g1"],
  },
  {
    name: "a team is added",
    make: (page: Page) =>
      changeTeams(page, [...TEAMS, { id: "s2", projectId: SHOP.id }]),
    floors: ["6 · g3", "5 · g2", "4 · g1", "3 · s2", "2 · s1", "1 · free"],
  },
  {
    name: "a team is deleted",
    make: (page: Page) =>
      changeTeams(
        page,
        TEAMS.filter((team) => team.id !== "g3"),
      ),
    floors: ["4 · g2", "3 · g1", "2 · s1", "1 · free", "0 · No team"],
  },
  {
    name: "a project gets another name",
    make: (page: Page) =>
      page.evaluate(
        (id) => window.__mockCore.board.renameProjectElsewhere(id, "Zoo"),
        GARDEN.id,
      ),
    floors: ["5 · s1", "4 · g3", "3 · g2", "2 · g1", "1 · free"],
  },
];

const floorLabels = async (page: Page): Promise<string[]> =>
  (await officeScene(page).locator("[data-floor] h2").allTextContents()).map(
    (label) => label.trim(),
  );

test("SC-001: the Office view and the Floors list show the same project groups in the same order", async ({
  page,
}) => {
  await openProjects(page);

  await expect.poll(() => groupsInScene(page)).toEqual(GROUPS);
  expect(await groupsInList(page)).toEqual(GROUPS);
  await expect(floorsList(page).getByRole("listitem")).toHaveText([
    /^6 · CEO office/,
    ...GROUPS.flatMap(([, ...floors]) =>
      floors.map((label) => new RegExp(`^${label}`)),
    ),
    new RegExp(`^${PLAIN_FLOOR}`),
  ]);
  const plainFloor = officeScene(page).getByRole("group", {
    name: `Floor ${PLAIN_FLOOR}`,
  });
  await expect(plainFloor.locator("[data-floor-caption]")).toHaveAttribute(
    "title",
    "Floor 1 · free · 1 agent",
  );
  for (const area of [officeScene(page), floorsList(page)])
    await expect(area).not.toContainText("No project");
  await expectNoViolations(page);
});

for (const { name, make, floors } of CHANGES) {
  test(`SC-002: ${name}: the floors are numbered without a gap, and a focused desk keeps focus in view`, async ({
    page,
  }) => {
    await openProjects(page);
    const desk = officeScene(page).getByRole("button", { name: /^Lead g1/ });
    await desk.focus();
    await recordLiveTexts(page);

    await make(page);

    await expect
      .poll(async () => (await floorLabels(page)).slice(1))
      .toEqual(floors);
    await expect(desk).toBeFocused();
    await expect(desk).toBeInViewport();
    const ANY_TEXT = "";
    expect(await timesSaid(page, ANY_TEXT)).toBe(0);
  });

  test(`FR-006: ${name}: a focused row of the Floors list keeps focus`, async ({
    page,
  }) => {
    await openProjects(page);
    const row = floorsList(page).getByRole("button", { name: /· g1/ });
    await row.focus();

    await make(page);

    await expect(floorsList(page).getByRole("listitem")).toHaveText([
      /CEO office/,
      ...floors.map((label) => new RegExp(`^${label}`)),
    ]);
    await expect(row).toBeFocused();
  });
}

for (const { target, projectId } of [
  { target: "another project", projectId: SHOP.id },
  { target: "no project", projectId: null },
]) {
  test(`FR-006: with the Floors list hidden, a focused floor without a desk keeps focus in view when its team moves to ${target}`, async ({
    page,
  }) => {
    const ICON_LAYOUT = { width: 1100, height: 800 };
    const withEmptyTeam = (project: string | null) => [
      ...TEAMS,
      { id: "empty", projectId: project },
    ];
    await page.setViewportSize(ICON_LAYOUT);
    await openProjects(page);
    await changeTeams(page, withEmptyTeam(GARDEN.id));
    await expect(floorsList(page)).toHaveCount(0);
    const floor = officeScene(page).getByRole("group", {
      name: /^Floor \d+ · empty$/,
    });
    await expect(floor).toHaveAttribute("tabindex", "0");
    await floor.focus();
    const labelBefore = await floor.getAttribute("aria-label");

    await changeTeams(page, withEmptyTeam(projectId));

    await expect(floor).not.toHaveAttribute("aria-label", labelBefore!);
    await expect(floor).toBeFocused();
    await expect(floor).toBeInViewport();
  });
}

test("the Floors list sets a project apart by a ground without a line, and by a line in forced colors", async ({
  page,
}) => {
  await openProjects(page);
  const group = floorsList(page).getByRole("group", { name: /^Project shop/ });
  await expect(group).toHaveCSS("border-top-width", "0px");
  await expect(group).not.toHaveCSS("background-color", "rgba(0, 0, 0, 0)");
  const row = group.getByRole("button");
  const count = row.locator("span").nth(1);
  const mainText = await row.evaluate(
    (element) => getComputedStyle(element).color,
  );
  await expect(count).not.toHaveCSS("color", mainText);
  await row.hover();
  // The ground of a hovered row: main text at 9 percent, not the usual surface.
  await expect(row).toHaveCSS("background-color", /0\.09\)$/);
  await expect(count).toHaveCSS("color", mainText);

  await page.emulateMedia({ forcedColors: "active" });

  await expect(group).toHaveCSS("border-top-width", "1px");
});

const expectAgentsCountWhole = async (caption: Locator) =>
  expect(
    await caption
      .getByText("3 agents", { exact: true })
      .evaluate((element) => element.scrollWidth <= element.clientWidth),
  ).toBe(true);

for (const width of [360, 700, 1200]) {
  test(`SC-003: at ${width} px the caption cuts only two long names and keeps a part of both`, async ({
    page,
  }) => {
    await page.setViewportSize({ width, height: 800 });
    const team =
      "Mobile and Offline Reading Team for Garden and Harbor Users 1";
    const project =
      "Harbor Map and Tide Tables for Boats and Small Ships 2027 A";
    await openOfficeWindow(page, "scene", {
      agents: [agent("lead", "Lea"), agent("m1", "Mo"), agent("m2", "Mia")],
      projects: [{ id: "p", name: project, folder: "/work/harbor" }],
      hierarchy: {
        ceo: null,
        teams: [
          {
            id: "t",
            name: team,
            project_id: "p",
            created_at: 1,
            lead: { id: "lead", role: "lead" },
            members: [
              { id: "m1", role: "member" },
              { id: "m2", role: "member" },
            ],
          },
        ],
        unassigned: [],
      },
      needsYou: [item("m1", "waiting_for_input", 5 * SECOND_MS)],
    });

    const caption = officeScene(page).locator(
      '[data-floor="t"] [data-floor-caption]',
    );
    await expect(caption).toHaveAttribute(
      "title",
      `Floor 1 · ${team} · ${project} · 3 agents · 1 need you`,
    );
    await expect(caption).toContainText(team);
    const box = (await caption.boundingBox())!;
    const needsYou = (await caption
      .locator("[data-floor-needs-you]")
      .boundingBox())!;
    expect(needsYou.x + needsYou.width).toBeLessThanOrEqual(box.x + box.width);
    expect(needsYou.height).toBeLessThanOrEqual(box.height);
    await expectAgentsCountWhole(caption);
    // The width of the first 3 letters and the ellipsis of each name.
    for (const name of [team, project]) {
      const { shown, readable } = await caption
        .getByText(name, { exact: true })
        .evaluate((element) => {
          const context = document.createElement("canvas").getContext("2d")!;
          context.font = getComputedStyle(element).font;
          const start = `${element.textContent!.slice(0, 3)}…`;
          return {
            shown: element.getBoundingClientRect().width,
            readable: context.measureText(start).width,
          };
        });
      expect(shown).toBeGreaterThanOrEqual(readable);
    }

    // The letters of a wide system font: the caption stays in its width.
    await page.addStyleTag({
      content: "[data-floor-caption] { letter-spacing: 0.5px }",
    });
    const wide = await caption.evaluate((element) => ({
      end: element.getBoundingClientRect().right,
      needsYouEnd: element
        .querySelector("[data-floor-needs-you]")!
        .getBoundingClientRect().right,
    }));
    expect(wide.needsYouEnd).toBeLessThanOrEqual(wide.end);
  });
}
