// SPDX-License-Identifier: AGPL-3.0-or-later

// 0032 SC-001, SC-002, SC-003, SC-007, and SC-008: what the building shows.
// The keyboard, the announcements, and the motion scan are in
// office-building-use.spec.ts; the modified 0005 criteria are in
// office-building-timed.spec.ts.

import { expect, test, type Page } from "@playwright/test";
import type { HierarchyTree } from "../src/modules/hierarchy/models/hierarchy";
import { CEO_PIN_MIN_HEIGHT } from "../src/shell/layout-mode";
import type { NeedsYouKind } from "../src/modules/needs-you/models/needs-you";
import {
  agentId,
  agentName,
  allDesks,
  CEO_ID,
  company,
  deskOf,
  EYE_SHAPES,
  floorOf,
  STATUS_WORDS,
  openFlatWindow,
} from "./support/building-fixtures";
import { openView } from "./support/navigation";
import {
  agent,
  expectNoViolations,
  item,
  officeScene,
  organizationTree,
  projectSwitcher,
  SECOND_MS,
} from "./support/window-fixtures";
import { chooseOption } from "./support/choice-field";

const SAMPLES = 10;
const NEEDS_YOU_SAMPLES = 20;
const DESKTOP = { width: 1280, height: 720 };
const PHONE = { width: 360, height: 800 };
/** How long the layout may take to settle after a resize before a measure fails. */
const LAYOUT_SETTLE_TIMEOUT_MS = 5_000;

const TEAM_NAMES = ["docs", "mobile", "billing"];
const MOBILE_LEAD = agentId(5);
const TEMP_ID = "agent-temp";
const FIRST_LOOSE = agentId(16);
const SECOND_LOOSE = agentId(17);

/** A CEO, 3 teams with 4 to 6 agents each, 2 agents without a role, and a temp of the mobile lead. */
function sampleOffice() {
  const office = company({
    teamSizes: [4, 5, 6],
    looseAgents: 2,
    teamNames: TEAM_NAMES,
  });
  const temp = agent(TEMP_ID, "Tempo", "working", {
    temp: { objective: "Check the docs", creator: MOBILE_LEAD },
  });
  return { agents: [...office.agents, temp], hierarchy: office.hierarchy };
}

const floorLabels = (page: Page): Promise<string[]> =>
  officeScene(page)
    .locator("[data-floor]")
    .evaluateAll((floors) =>
      floors.map((floor) => floor.getAttribute("aria-label") ?? ""),
    );

const deskIdsIn = (floor: ReturnType<typeof floorOf>): Promise<string[]> =>
  floor
    .locator("button[data-agent-id]")
    .evaluateAll((desks) =>
      desks.map((desk) => desk.getAttribute("data-agent-id") ?? ""),
    );

/** The names of the agents in the order of the Organization view. */
async function agentsViewOrder(page: Page): Promise<string[]> {
  await openView(page, "Organization");
  const labels = await organizationTree(page)
    .locator("[data-agent-id]")
    .evaluateAll((rows) =>
      rows.map((row) => row.getAttribute("data-agent-id") ?? ""),
    );
  await openView(page, "Office");
  return labels;
}

test("SC-001: the building shows the floors, the lead offices, the members, and the temp in 10 of 10 samples, and a fourth team leaves the numbers", async ({
  page,
}) => {
  const { agents, hierarchy } = sampleOffice();
  await openFlatWindow(page, { agents, projects: [], hierarchy });
  const viewOrder = await agentsViewOrder(page);

  for (let sample = 0; sample < SAMPLES; sample += 1) {
    await page.reload();
    await expect(allDesks(page)).toHaveCount(agents.length);
    expect(await floorLabels(page)).toEqual([
      "Floor 4 · CEO office",
      "Floor 3 · billing",
      "Floor 2 · mobile",
      "Floor 1 · docs",
      "Floor 0 · No team",
    ]);
    expect(await deskIdsIn(floorOf(page, "0 · No team"))).toEqual([
      FIRST_LOOSE,
      SECOND_LOOSE,
    ]);

    for (const { label, lead, members } of [
      { label: "3 · billing", lead: 10, members: [11, 12, 13, 14, 15] },
      { label: "2 · mobile", lead: 5, members: [6, 7, 8, 9] },
      { label: "1 · docs", lead: 1, members: [2, 3, 4] },
    ]) {
      const floor = floorOf(page, label);
      const office = floor
        .getByText("Lead office", { exact: true })
        .locator("..");
      expect(await deskIdsIn(office)).toEqual([agentId(lead)]);
      const shown = (await deskIdsIn(floor)).filter(
        (id) => id !== agentId(lead) && id !== TEMP_ID,
      );
      const expected = viewOrder.filter((id) =>
        members.map(agentId).includes(id),
      );
      expect(shown).toEqual(expected);
    }

    const mobile = floorOf(page, "2 · mobile");
    await expect(mobile.locator(`[data-agent-id="${TEMP_ID}"]`)).toContainText(
      "temp",
    );
  }

  // A fourth team takes the lead and a member of the agents without a role.
  const withFourthTeam: HierarchyTree = {
    ...hierarchy,
    teams: [
      ...hierarchy.teams,
      {
        id: "team-4",
        name: "support",
        project_id: null,
        created_at: 4,
        lead: { id: FIRST_LOOSE, role: "lead" },
        members: [{ id: SECOND_LOOSE, role: "member" }],
      },
    ],
  };
  await page.evaluate((tree) => {
    window.__mockCore.setHierarchy(tree);
    window.__mockCore.pushEvent({
      type: "hierarchy.changed",
      cause: "team.created",
    });
  }, withFourthTeam);
  await expect
    .poll(() => floorLabels(page))
    .toEqual([
      "Floor 5 · CEO office",
      "Floor 4 · support",
      "Floor 3 · billing",
      "Floor 2 · mobile",
      "Floor 1 · docs",
    ]);
});

test("SC-002: the plate of each of the 8 statuses shows the full word, with the characters hidden too, and the eyes follow the table", async ({
  page,
}) => {
  const statuses = Object.keys(STATUS_WORDS);
  const agents = statuses.map((status, index) =>
    agent(agentId(index), agentName(index), status),
  );
  await openFlatWindow(page, { agents, projects: [] });
  await expect(allDesks(page)).toHaveCount(statuses.length);

  await page.addStyleTag({ content: ".character { display: none; }" });

  for (const [index, status] of statuses.entries()) {
    const desk = deskOf(page, agentId(index));
    await expect(desk.locator("[data-plate-status]")).toHaveText(
      STATUS_WORDS[status],
    );
  }
  await expect(officeScene(page).locator("[data-plate-status]")).toHaveText(
    Object.values(STATUS_WORDS),
  );

  await page.addStyleTag({ content: ".character { display: block; }" });
  for (const [index, status] of statuses.entries()) {
    const character = deskOf(page, agentId(index)).locator(".character");
    await expect(character.locator("[data-shape]")).toHaveAttribute(
      "data-shape",
      EYE_SHAPES[status],
    );
    await expect(character.locator(".sleep-sign")).toHaveCount(
      status === "asleep" ? 1 : 0,
    );
  }
  await expect(
    deskOf(page, agentId(statuses.indexOf("exited"))).locator(".character"),
  ).toHaveAttribute("data-laptop", "closed");
  await expect(
    deskOf(page, agentId(statuses.indexOf("stopped"))).locator(".character"),
  ).toHaveAttribute("data-faded", "true");
  await expectNoViolations(page);
});

/** Five agents with items on three floors: the CEO floor, and two team floors. */
const NEEDS_YOU_KINDS: Array<[string, NeedsYouKind]> = [
  [agentId(0), "waiting_for_input"],
  [agentId(1), "bell"],
  [agentId(2), "failed"],
  [agentId(4), "permission_asked"],
  [agentId(5), "exited"],
];

test("SC-003: 5 desks on 3 floors show the signs, the text, and the counts of the Floors list in 20 of 20 samples", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3, 3], looseAgents: 0 });
  await openFlatWindow(page, {
    agents,
    projects: [],
    hierarchy,
    needsYou: NEEDS_YOU_KINDS.map(([id, kind]) =>
      item(id, kind, 5 * SECOND_MS),
    ),
  });
  const needsYouIds = NEEDS_YOU_KINDS.map(([id]) => id);

  for (let sample = 0; sample < NEEDS_YOU_SAMPLES; sample += 1) {
    await page.reload();
    await expect(allDesks(page)).toHaveCount(agents.length);
    await expect(officeScene(page).locator("[data-sign='bell']")).toHaveCount(
      5,
    );
    await expect(officeScene(page).locator("[data-sign='ring']")).toHaveCount(
      5,
    );

    for (const id of needsYouIds) {
      const desk = deskOf(page, id);
      await expect(desk.locator("[data-sign='bell']")).toHaveCount(1);
      await expect(desk.locator("[data-sign='ring']")).toHaveCount(1);
      await expect(desk).toHaveAccessibleName(
        /needs you, .+, waiting \d+ (s|min)/,
      );
      await desk.focus();
      await expect(
        officeScene(page).locator("[data-focus-card]"),
      ).toContainText(/needs you, .+, waiting \d+ (s|min)/);
    }
    await expect(deskOf(page, agentId(3)).locator("[data-sign]")).toHaveCount(
      0,
    );

    const rows = page
      .getByRole("navigation", { name: "Navigation" })
      .getByRole("region", { name: "Floors" })
      .getByRole("button");
    await expect(rows).toHaveText([
      /^3 · CEO office\s*1/,
      /^2 · Team 2\s*2/,
      /^1 · Team 1\s*2/,
    ]);
  }
});

const CLI_COMMANDS = [
  "claude",
  "codex",
  "gemini",
  "opencode",
  "pi",
  "unlisted-cli",
];

test("SC-007: 6 commands show 6 character kinds with no request for art, and the plate does not change", async ({
  page,
}) => {
  const imageRequests: string[] = [];
  page.on("request", (request) => {
    if (request.resourceType() === "image") imageRequests.push(request.url());
  });
  await page.route(/\.(svg|png|jpe?g|webp|gif)(\?|$)/, (route) =>
    route.abort(),
  );
  const agents = CLI_COMMANDS.map((command, index) =>
    agent(agentId(index), agentName(index), "working", { command }),
  );
  await openFlatWindow(page, { agents, projects: [] });
  await expect(allDesks(page)).toHaveCount(CLI_COMMANDS.length);

  const art = await officeScene(page)
    .locator(".character > svg:first-child")
    .evaluateAll((svgs) => svgs.map((svg) => svg.outerHTML));
  expect(art).toHaveLength(CLI_COMMANDS.length);
  expect(new Set(art).size).toBe(CLI_COMMANDS.length);
  await expect(
    officeScene(page).locator(".character[aria-hidden='true']"),
  ).toHaveCount(CLI_COMMANDS.length);
  await expect(officeScene(page).locator("[data-plate-status]")).toHaveText(
    CLI_COMMANDS.map(() => "working"),
  );
  expect(imageRequests).toEqual([]);
});

test.describe("SC-008: the CEO floor, the project choice, and the sizes", () => {
  const PROJECTS = [
    { id: "project-alpha", name: "Alpha", folder: "/work/alpha" },
    { id: "project-beta", name: "Beta", folder: "/work/beta" },
  ];

  /** A CEO floor with a temp does not pin, so the pin tests leave it out. */
  function crowdedOffice({ hasCeoTemp = true } = {}) {
    const office = company({ teamSizes: [8, 8, 8], looseAgents: 2 });
    const agents = office.agents.map((entry) =>
      entry.id === CEO_ID ? { ...entry, project_id: PROJECTS[0].id } : entry,
    );
    const temp = agent(TEMP_ID, "Tempo", "working", {
      temp: { objective: "Help the CEO", creator: CEO_ID },
      project_id: PROJECTS[0].id,
    });
    return {
      agents: hasCeoTemp ? [...agents, temp] : agents,
      hierarchy: office.hierarchy,
    };
  }

  async function ceoFloorOffset(page: Page): Promise<number> {
    return page.evaluate(() => {
      const area = document.querySelector("[data-scroll-area]")!;
      area.scrollTop = area.scrollHeight;
      const ceo = document.querySelector("[data-floor='ceo']")!;
      // The CEO floor pins under the sticky card header (mockup).
      const header = document.querySelector(
        "[data-building-view] h1",
      )!.parentElement!;
      return (
        ceo.getBoundingClientRect().top - header.getBoundingClientRect().bottom
      );
    });
  }

  test("the temp stands on the CEO floor outside the CEO's office, and the choice that hides the CEO says so, in 10 of 10 samples", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice();
    await openFlatWindow(page, { agents, projects: PROJECTS, hierarchy });

    for (let sample = 0; sample < SAMPLES; sample += 1) {
      await page.reload();
      const ceoFloor = floorOf(page, "4 · CEO office");
      const ceoOffice = ceoFloor
        .getByText("CEO office", { exact: true })
        .locator("..");
      await expect(
        ceoFloor.locator(`[data-agent-id="${TEMP_ID}"]`),
      ).toBeVisible();
      await expect(
        ceoOffice.locator(`[data-agent-id="${TEMP_ID}"]`),
      ).toHaveCount(0);
      await expect(
        ceoOffice.locator(`[data-agent-id="${CEO_ID}"]`),
      ).toHaveCount(1);

      await chooseOption(projectSwitcher(page), { label: "Beta" });
      await expect(ceoFloor).toContainText(
        "The CEO is outside the project choice or the search.",
      );
      await expect(
        officeScene(page).getByText("The office has no CEO."),
      ).toHaveCount(0);
    }
  });

  test("the CEO floor stays in view at the pin height and scrolls with the floors 1 px under it", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice({ hasCeoTemp: false });
    await page.setViewportSize(DESKTOP);
    await openFlatWindow(page, { agents, projects: PROJECTS, hierarchy });
    const chrome =
      DESKTOP.height -
      (await page
        .locator("[data-scroll-area]")
        .evaluate((area) => area.clientHeight));

    for (let sample = 0; sample < SAMPLES; sample += 1) {
      await page.setViewportSize({
        width: DESKTOP.width,
        height: CEO_PIN_MIN_HEIGHT + chrome,
      });
      await expect.poll(() => ceoFloorOffset(page)).toBeCloseTo(0, 0);

      await page.setViewportSize({
        width: DESKTOP.width,
        height: CEO_PIN_MIN_HEIGHT - 1 + chrome,
      });
      await expect.poll(() => ceoFloorOffset(page)).toBeLessThan(-1);
    }
  });

  test("a CEO floor with a temp scrolls with the floors at the pin height", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice();
    await page.setViewportSize(DESKTOP);
    await openFlatWindow(page, { agents, projects: PROJECTS, hierarchy });
    const chrome =
      DESKTOP.height -
      (await page
        .locator("[data-scroll-area]")
        .evaluate((area) => area.clientHeight));

    await page.setViewportSize({
      width: DESKTOP.width,
      height: CEO_PIN_MIN_HEIGHT + chrome,
    });
    await expect(page.locator("[data-pinned-label]")).toHaveCount(0);
    await expect.poll(() => ceoFloorOffset(page)).toBeLessThan(-1);
  });

  test("the pinned label does not touch a plant, and the CEO floor is compact and centred, at each width", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice({ hasCeoTemp: false });
    await openFlatWindow(page, { agents, projects: PROJECTS, hierarchy });

    for (const width of [DESKTOP.width, 900, 700]) {
      await page.setViewportSize({
        width,
        height: CEO_PIN_MIN_HEIGHT + 400,
      });
      // A resize reaches the pin state and the floor width through an
      // observer, a frame after the viewport changes. The measure is read
      // again until the layout it measures has settled.
      await expect(async () => {
        const ceoFloor = page.locator("[data-floor='ceo']");
        const label = await ceoFloor
          .locator("[data-pinned-label]")
          .boundingBox();
        const plants = await ceoFloor.locator("[data-plant]").all();
        expect(plants).toHaveLength(2);
        for (const plant of plants) {
          const plantBox = (await plant.boundingBox())!;
          const isApartHorizontally =
            label!.x + label!.width <= plantBox.x ||
            plantBox.x + plantBox.width <= label!.x;
          const isApartVertically =
            label!.y + label!.height <= plantBox.y ||
            plantBox.y + plantBox.height <= label!.y;
          expect(isApartHorizontally || isApartVertically).toBe(true);
        }

        // The CEO floor holds its office and no empty member grid: it is no
        // wider than 3 member columns and its centre is the card's centre.
        const floor = (await ceoFloor
          .locator(":scope > div")
          .last()
          .boundingBox())!;
        const card = (await ceoFloor.boundingBox())!;
        expect(floor.width).toBeLessThanOrEqual(3 * 141);
        expect(
          Math.abs(floor.x + floor.width / 2 - (card.x + card.width / 2)),
        ).toBeLessThanOrEqual(1);
      }).toPass({ timeout: LAYOUT_SETTLE_TIMEOUT_MS });
    }
  });

  test("at 360 px the lead office stands above the member rows on each team floor", async ({
    page,
  }) => {
    const { agents, hierarchy } = crowdedOffice();
    await page.setViewportSize(PHONE);
    await openFlatWindow(page, { agents, projects: PROJECTS, hierarchy });

    for (let sample = 0; sample < SAMPLES; sample += 1) {
      await page.reload();
      for (const label of ["1 · Team 1", "2 · Team 2", "3 · Team 3"]) {
        const floor = floorOf(page, label);
        const office = await floor
          .getByText("Lead office", { exact: true })
          .locator("..")
          .boundingBox();
        const firstMember = await floor
          .locator("ul button")
          .first()
          .boundingBox();
        expect(office!.y + office!.height).toBeLessThanOrEqual(firstMember!.y);
      }
    }
  });
});

test("a team of its lead and a temp still says that it has no members", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [1], looseAgents: 0 });
  const temp = agent(TEMP_ID, "Tempo", "working", {
    temp: { objective: "Check the docs", creator: agentId(1) },
  });
  await openFlatWindow(page, {
    agents: [...agents, temp],
    projects: [],
    hierarchy,
  });

  const teamFloor = floorOf(page, "1 · Team 1");
  await expect(teamFloor.locator(`[data-agent-id="${TEMP_ID}"]`)).toBeVisible();
  await expect(teamFloor).toContainText("This team has no members.");
});
