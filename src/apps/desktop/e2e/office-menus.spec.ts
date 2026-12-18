// SPDX-License-Identifier: AGPL-3.0-or-later

// 0075: the agent menu of the Office view. A secondary click or the Menu key
// on a desk opens the menu of the Organization row, runs the same actions,
// and keeps the focus where the Organization view puts it.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  agentId,
  agentName,
  company,
  deskOf,
  openUnavailableWindow,
  pushStatus,
} from "./support/building-fixtures";
import { chooseOption } from "./support/choice-field";
import { holdSceneCheck, preparingText } from "./support/isometric-fixtures";
import { storedOfficeView } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  agent,
  agentHeading,
  agentRegion,
  agentTreeRow,
  expectNoViolations,
  officeScene,
  openWindow,
  projectSwitcher,
} from "./support/window-fixtures";

const AGENTS_IN_COUNT = 10;
const FLOOR_MENU_RUNS = 5;
const MENU_KEYS = ["ContextMenu", "Shift+F10"];
const ANCHOR_GAP_PX = 24;
const FLOOR_EDGE_INSET_PX = 24;
const ALPHA = { id: "p-alpha", name: "Alpha", folder: "/work/alpha" };
const STATUS_REFRESH_RUNS = 5;
const MENU_BUDGET_MS = 2_000;
const SMALL_VIEWPORT = { width: 360, height: 360 };
const PREPARING_HOLD_MS = 5_000;
const PAGE_EDGE_INSET_PX = 2;
const TAKEN_NAME_REASON = "another agent already has this name";
const HOLD_REFUSAL = {
  code: "refused",
  message: "refused: the hold covers this agent",
};

/** A CEO, a team of 3 and a team of 3, and three agents with no role: 10 agents. */
const TEN = () => company({ teamSizes: [3, 3], looseAgents: 3 });
/** A CEO, a lead with one member below, and two loose agents. */
const SMALL = () => company({ teamSizes: [2], looseAgents: 2 });

const menuOf = (page: Page, id: string): Locator =>
  page.getByRole("menu", { name: `Actions for agent ${nameOfId(id)}` });
const nameOfId = (id: string): string => agentName(Number(id.split("-")[1]));

const labelsOf = async (menu: Locator): Promise<string[]> =>
  (await menu.getByRole("menuitem").allInnerTexts()).map((text) => text.trim());

async function sentRequests(
  page: Page,
  kinds: string[],
): Promise<{ kind: unknown; fields: unknown }[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) =>
        call.command === "send_request" &&
        kinds.includes(String(call.args.kind)),
    )
    .map((call) => ({ kind: call.args.kind, fields: call.args.fields }));
}

/** Reads the menu of each agent's Organization row, then returns to the Office view. */
async function organizationMenus(
  page: Page,
  ids: string[],
): Promise<Record<string, string[]>> {
  await openView(page, "Organization");
  const menus: Record<string, string[]> = {};
  for (const id of ids) {
    const row = agentTreeRow(page, nameOfId(id));
    await row.focus();
    await page.keyboard.press("Shift+F10");
    const menu = menuOf(page, id);
    await expect(menu).toBeVisible();
    menus[id] = await labelsOf(menu);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  await openView(page, "Office");
  await expect(deskOf(page, ids[0])).toBeVisible();
  return menus;
}

/** Records, in the page, whether the app stopped the default menu of each event. */
async function recordContextMenus(page: Page): Promise<void> {
  await page.evaluate(() => {
    const seen: boolean[] = [];
    (window as unknown as { __contextMenus: boolean[] }).__contextMenus = seen;
    window.addEventListener("contextmenu", (event) =>
      seen.push(event.defaultPrevented),
    );
  });
}

const contextMenusSeen = (page: Page): Promise<boolean[]> =>
  page.evaluate(
    () => (window as unknown as { __contextMenus: boolean[] }).__contextMenus,
  );

/** The page behind an open menu takes no pointer events, so the click goes to the point. */
async function clickAt(
  page: Page,
  target: Locator,
  button: "left" | "right" = "left",
): Promise<void> {
  const box = (await target.boundingBox())!;
  await page.mouse.click(box.x + box.width / 2, box.y + box.height / 2, {
    button,
  });
}

async function openMenuOnDesk(page: Page, id: string): Promise<Locator> {
  await deskOf(page, id).click({ button: "right" });
  const menu = menuOf(page, id);
  await expect(menu).toBeVisible();
  return menu;
}

test("SC-001: 10 of 10 secondary clicks open the app's menu with the actions of the Organization row, and none shows the default menu", async ({
  page,
}) => {
  const { agents, hierarchy } = TEN();
  await openWindow(page, { agents, projects: [], hierarchy });
  const ids = agents.map((known) => known.id);
  expect(ids).toHaveLength(AGENTS_IN_COUNT);
  await pushStatus(page, agentId(2), "stopped");
  await pushStatus(page, agentId(4), "asleep");
  await pushStatus(page, agentId(5), "waiting_for_input");
  await expect(deskOf(page, agentId(2))).toHaveAccessibleName(/stopped/);
  const expected = await organizationMenus(page, ids);
  await recordContextMenus(page);

  for (const id of ids) {
    const menu = await openMenuOnDesk(page, id);
    expect(await labelsOf(menu), `the menu of ${id}`).toEqual(expected[id]);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  expect(await contextMenusSeen(page)).toEqual(ids.map(() => true));
});

test("a secondary click at the mascot and on the plate opens the menu of the desk", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [8], looseAgents: 0 });
  await openWindow(page, { agents, projects: [], hierarchy });
  const desk = deskOf(page, agentId(3));
  await expect(desk).toBeVisible();
  const box = (await desk.boundingBox())!;
  const mascot = { x: box.width / 2, y: 6 };

  await desk.click({ button: "right", position: mascot });
  await expect(menuOf(page, agentId(3))).toBeVisible();
  await page.keyboard.press("Escape");

  await desk.locator("[data-plate-name]").click({ button: "right" });
  await expect(menuOf(page, agentId(3))).toBeVisible();
  await page.keyboard.press("Escape");
});

test("a secondary click where two desks overlap opens the menu of the desk that a left click opens", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [8], looseAgents: 0 });
  await openWindow(page, { agents, projects: [], hierarchy });
  await expect(deskOf(page, agentId(3))).toBeVisible();

  // A point that lies in the buttons of two desks: the desk on top gets both clicks.
  const overlap = await page.evaluate(() => {
    const desks = [
      ...document.querySelectorAll<HTMLElement>("button[data-agent-id]"),
    ];
    for (const [index, first] of desks.entries()) {
      for (const second of desks.slice(index + 1)) {
        const a = first.getBoundingClientRect();
        const b = second.getBoundingClientRect();
        const left = Math.max(a.left, b.left);
        const right = Math.min(a.right, b.right);
        const top = Math.max(a.top, b.top);
        const bottom = Math.min(a.bottom, b.bottom);
        if (right - left < 2 || bottom - top < 2) continue;
        const x = (left + right) / 2;
        const y = (top + bottom) / 2;
        const onTop = document
          .elementFromPoint(x, y)
          ?.closest<HTMLElement>("button[data-agent-id]");
        if (onTop) return { x, y, id: onTop.dataset.agentId as string };
      }
    }
    return null;
  });
  test.skip(
    overlap === null,
    "the fixtures place no two desk buttons so that they overlap",
  );
  if (overlap === null) return;
  await page.mouse.click(overlap.x, overlap.y, { button: "right" });
  await expect(menuOf(page, overlap.id)).toBeVisible();
  await page.keyboard.press("Escape");
  await page.mouse.click(overlap.x, overlap.y);
  await expect(agentHeading(page)).toHaveText(new RegExp(nameOfId(overlap.id)));
});

test("the Menu key and Shift+F10 open the menu at the focused desk with the first item focused", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  for (const key of ["ContextMenu", "Shift+F10"]) {
    await deskOf(page, agentId(1)).focus();
    await page.keyboard.press(key);
    const menu = menuOf(page, agentId(1));
    await expect(menu).toBeVisible();
    await expect(menu.getByRole("menuitem").first()).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem").nth(1)).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(deskOf(page, agentId(1))).toBeFocused();
  }
});

test("SC-002: Start and then Stop send the requests that the Organization row sends, and the stop question shows for an agent with agents below it", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  agents[1].status = "stopped";
  await openWindow(page, { agents, projects: [], hierarchy });
  const startStop = ["agent.start", "agent.stop"];

  const menu = await openMenuOnDesk(page, agentId(1));
  await menu.getByRole("menuitem", { name: "Start", exact: true }).click();
  await expect(deskOf(page, agentId(1))).toHaveAccessibleName(
    /starting|working/,
  );
  await expect(deskOf(page, agentId(1))).toBeFocused();
  const second = await openMenuOnDesk(page, agentId(1));
  await second.getByRole("menuitem", { name: "Stop", exact: true }).click();
  const question = page.getByRole("dialog", { name: /^Stop/ });
  await expect(question).toBeVisible();
  await expect(question).toContainText("1 agent below");
  await question.getByRole("button", { name: /^Stop/ }).first().click();
  await expect(question).toHaveCount(0);
  await expect(deskOf(page, agentId(1))).toHaveAccessibleName(/stopped/);
  const fromOffice = await sentRequests(page, startStop);
  expect(fromOffice.map((request) => request.kind)).toEqual(startStop);

  await openView(page, "Organization");
  const row = agentTreeRow(page, nameOfId(agentId(1)));
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Start", exact: true }).click();
  await expect(agentTreeRow(page, nameOfId(agentId(1)))).toHaveAccessibleName(
    /starting|working/,
  );
  await row.focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Stop", exact: true }).click();
  const rowQuestion = page.getByRole("dialog", { name: /^Stop/ });
  await rowQuestion.getByRole("button", { name: /^Stop/ }).first().click();
  await expect(rowQuestion).toHaveCount(0);

  const all = await sentRequests(page, startStop);
  expect(all.slice(fromOffice.length)).toEqual(fromOffice);
});

async function renameFromOffice(
  page: Page,
  id: string,
  newName: string,
): Promise<Locator> {
  const menu = await openMenuOnDesk(page, id);
  await menu.getByRole("menuitem", { name: "Rename", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Rename agent" });
  const field = dialog.getByRole("textbox", {
    name: `New name for agent ${nameOfId(id)}`,
  });
  await expect(field).toBeFocused();
  await field.fill(newName);
  await page.keyboard.press("Enter");
  return dialog;
}

async function renameFromRow(
  page: Page,
  id: string,
  newName: string,
): Promise<void> {
  await agentTreeRow(page, nameOfId(id)).focus();
  await page.keyboard.press("F2");
  const field = page.getByRole("textbox", {
    name: `New name for agent ${nameOfId(id)}`,
  });
  await field.fill(newName);
  await page.keyboard.press("Enter");
}

test("FR-002: Rename from the Office menu and from the Organization row send the same agent.update fields and show the same refusal", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const taken = nameOfId(agentId(3)).toLowerCase();

  const dialog = await renameFromOffice(page, agentId(1), taken);
  const officeReason = (await dialog.getByRole("alert").innerText()).trim();
  expect(officeReason).toBe(TAKEN_NAME_REASON);
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(deskOf(page, agentId(1))).toBeFocused();

  await openView(page, "Organization");
  await renameFromRow(page, agentId(1), taken);
  const field = page.getByRole("textbox", {
    name: `New name for agent ${nameOfId(agentId(1))}`,
  });
  await expect(field).toHaveAccessibleDescription(officeReason);
  await page.keyboard.press("Escape");
  await openView(page, "Office");

  const saved = await renameFromOffice(page, agentId(1), "Renamed Office");
  await expect(saved).toHaveCount(0);
  await openView(page, "Organization");
  await renameFromRow(page, agentId(2), "Renamed Row");
  const updates = await sentRequests(page, ["agent.update"]);
  const named = updates.filter((update) =>
    ["Renamed Office", "Renamed Row"].includes(
      String((update.fields as { name: string }).name),
    ),
  );
  expect(named).toEqual([
    {
      kind: "agent.update",
      fields: {
        agent_id: agentId(1),
        name: "Renamed Office",
        expected_name: nameOfId(agentId(1)),
      },
    },
    {
      kind: "agent.update",
      fields: {
        agent_id: agentId(2),
        name: "Renamed Row",
        expected_name: nameOfId(agentId(2)),
      },
    },
  ]);
});

test("FR-002: a hold refusal of a rename shows the same text in the Office dialog and in the Organization row", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, {
    agents,
    projects: [],
    hierarchy,
    refusals: { "agent.update": HOLD_REFUSAL },
  });

  const dialog = await renameFromOffice(page, agentId(1), "Held");
  const officeText = (await dialog.getByRole("alert").innerText()).trim();
  expect(officeText).toContain("the hold covers this agent");
  await page.keyboard.press("Escape");

  await openView(page, "Organization");
  await renameFromRow(page, agentId(1), "Held");
  const field = page.getByRole("textbox", {
    name: `New name for agent ${nameOfId(agentId(1))}`,
  });
  await expect(field).toHaveAccessibleDescription(officeText);
});

test("SC-004: Escape returns focus to the desk and a click elsewhere leaves focus where the click put it", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  await openMenuOnDesk(page, agentId(1));
  await page.keyboard.press("Escape");
  await expect(deskOf(page, agentId(1))).toBeFocused();

  await openMenuOnDesk(page, agentId(1));
  await clickAt(page, page.getByRole("heading", { name: "Office building" }));
  await expect(menuOf(page, agentId(1))).toHaveCount(0);
  await expect(deskOf(page, agentId(1))).not.toBeFocused();
});

test("SC-004: Open, Rename, Archive, and Start put focus where FR-004 says", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [1], looseAgents: 3 });
  agents[2].status = "stopped";
  await openWindow(page, { agents, projects: [], hierarchy });

  const menu = await openMenuOnDesk(page, agentId(1));
  await menu.getByRole("menuitem", { name: "Open", exact: true }).click();
  await expect(agentHeading(page)).toHaveText(new RegExp(nameOfId(agentId(1))));
  await expect
    .poll(() =>
      agentRegion(page).evaluate((region) =>
        region.contains(document.activeElement),
      ),
    )
    .toBe(true);

  await deskOf(page, agentId(1)).focus();
  await page.keyboard.press("Shift+F10");
  await page.getByRole("menuitem", { name: "Rename", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Rename agent" });
  await expect(dialog.getByRole("textbox")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(deskOf(page, agentId(1))).toBeFocused();

  const start = await openMenuOnDesk(page, agentId(2));
  await start.getByRole("menuitem", { name: "Start", exact: true }).click();
  await expect(deskOf(page, agentId(2))).toHaveAccessibleName(
    /starting|working/,
  );
  await expect(deskOf(page, agentId(2))).toBeFocused();

  const archive = await openMenuOnDesk(page, agentId(3));
  await archive.getByRole("menuitem", { name: "Archive", exact: true }).click();
  const question = page.getByRole("dialog", { name: /^Archive/ });
  await question.getByRole("button", { name: "Archive", exact: true }).click();
  await expect(deskOf(page, agentId(3))).toHaveCount(0);
  await expect(deskOf(page, agentId(4))).toBeFocused();
});

test("a secondary click on desk B while the menu of desk A is open closes A and opens B", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  await openMenuOnDesk(page, agentId(1));
  await clickAt(page, deskOf(page, agentId(2)), "right");

  await expect(menuOf(page, agentId(2))).toBeVisible();
  await expect(menuOf(page, agentId(1))).toHaveCount(0);
  await expect(page.getByRole("menu")).toHaveCount(1);
});

test("SC-006: a status change while the menu is open shows the new actions within 2 seconds, 5 of 5", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [], looseAgents: 5 });
  await openWindow(page, { agents, projects: [], hierarchy });

  for (let run = 1; run <= STATUS_REFRESH_RUNS; run += 1) {
    const menu = await openMenuOnDesk(page, agentId(run));
    await expect(
      menu.getByRole("menuitem", { name: "Stop", exact: true }),
    ).toBeVisible();
    await pushStatus(page, agentId(run), "stopped");
    await expect(
      menu.getByRole("menuitem", { name: "Start", exact: true }),
    ).toBeVisible({ timeout: MENU_BUDGET_MS });
    await expect(
      menu.getByRole("menuitem", { name: "Stop", exact: true }),
    ).toHaveCount(0);
    await page.keyboard.press("Escape");
  }
  expect(await sentRequests(page, ["agent.stop", "agent.start"])).toEqual([]);
});

test("SC-006: an agent that leaves while its menu is open closes the menu, says that it is gone, and runs nothing", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  const menu = await openMenuOnDesk(page, agentId(3));
  await page.evaluate(
    (id) =>
      window.__mockCore.pushEvent({ type: "agent.deleted", agent_id: id }),
    agentId(3),
  );

  await expect(menu).toHaveCount(0, { timeout: MENU_BUDGET_MS });
  await expect(
    officeScene(page)
      .getByRole("status")
      .filter({ hasText: "The agent is gone" }),
  ).toBeVisible();
  expect(
    await sentRequests(page, ["agent.stop", "agent.start", "agent.update"]),
  ).toEqual([]);
});

test("at 360 by 360 pixels the menu stays reachable", async ({ page }) => {
  await page.setViewportSize(SMALL_VIEWPORT);
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  const menu = await openMenuOnDesk(page, agentId(1));
  const last = menu.getByRole("menuitem").last();
  await last.scrollIntoViewIfNeeded();
  await expect(last).toBeInViewport();
  const box = (await menu.boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(SMALL_VIEWPORT.width);
});

test("SC-005: the page with the agent menu open has no serious accessibility violation", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  const menu = await openMenuOnDesk(page, agentId(1));
  await expect(menu.getByRole("menuitem").first()).toBeVisible();
  await expectNoViolations(page);
});

const floorMenuOf = (page: Page): Locator =>
  page.getByRole("menu", { name: /^Actions for floor/ });
const floorGroup = (page: Page, floorId: string): Locator =>
  officeScene(page).locator(`[role="group"][data-floor="${floorId}"]`);

/** A secondary click at the right edge of a floor, where no desk stands. */
async function openFloorMenuByClick(
  page: Page,
  floorId: string,
): Promise<Locator> {
  const floor = floorGroup(page, floorId);
  const box = (await floor.boundingBox())!;
  await floor.click({
    button: "right",
    position: {
      x: box.width - FLOOR_EDGE_INSET_PX,
      y: box.height / 2,
    },
  });
  const menu = floorMenuOf(page);
  await expect(menu).toBeVisible();
  return menu;
}

/** The office with every agent in the project Alpha, and the choice on Alpha. */
async function openAlphaOffice(page: Page): Promise<void> {
  const { agents, hierarchy } = company({ teamSizes: [2, 2], looseAgents: 1 });
  await openWindow(page, {
    agents: agents.map((known) => ({ ...known, project_id: ALPHA.id })),
    projects: [ALPHA],
    hierarchy,
  });
  await chooseOption(projectSwitcher(page), ALPHA.id);
}

test("SC-007: the scene has no New agent button with agents, and no floor is a tab stop", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await expect(deskOf(page, agentId(1))).toBeVisible();
  await expect(
    officeScene(page).getByRole("button", { name: "New agent" }),
  ).toHaveCount(0);
  await expect(
    officeScene(page).locator('[data-floor][tabindex="0"]'),
  ).toHaveCount(0);
});

test("SC-007: the empty office has no New agent button, and its CEO floor is the one tab stop", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  await expect(floorGroup(page, "ceo")).toBeVisible();
  await expect(
    officeScene(page).getByRole("button", { name: "New agent" }),
  ).toHaveCount(0);
  await expect(floorGroup(page, "ceo")).toHaveAttribute("tabindex", "0");
});

test("SC-003: 5 of 5 secondary clicks on a team floor give New member and From template with the team as place", async ({
  page,
}) => {
  const { agents, hierarchy } = company({ teamSizes: [3, 3], looseAgents: 1 });
  await openWindow(page, { agents, projects: [], hierarchy });
  await recordContextMenus(page);

  for (let run = 0; run < FLOOR_MENU_RUNS; run += 1) {
    const menu = await openFloorMenuByClick(page, "team-1");
    expect(await labelsOf(menu)).toEqual(["New member", "From template"]);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  expect(await contextMenusSeen(page)).toEqual(
    Array.from({ length: FLOOR_MENU_RUNS }, () => true),
  );

  const menu = await openFloorMenuByClick(page, "team-2");
  await menu.getByRole("menuitem", { name: "New member", exact: true }).click();
  await expect(
    page.getByRole("dialog", { name: "New member of team Team 2" }),
  ).toBeVisible();
  await page.keyboard.press("Escape");

  const again = await openFloorMenuByClick(page, "team-1");
  await again
    .getByRole("menuitem", { name: "From template", exact: true })
    .click();
  // The team is the place of the request (floor-actions.spec.ts); the dialog
  // shows its team field only for a template of a team.
  await expect(
    page.getByRole("dialog", { name: "Create from template" }),
  ).toBeVisible();
});

test("SC-003: 5 of 5 secondary clicks on the No team floor give New agent and From template for its project, and New agent only without one", async ({
  page,
}) => {
  await openAlphaOffice(page);

  for (let run = 0; run < FLOOR_MENU_RUNS; run += 1) {
    const menu = await openFloorMenuByClick(page, "no-team");
    expect(await labelsOf(menu)).toEqual(["New agent", "From template"]);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  const menu = await openFloorMenuByClick(page, "no-team");
  await menu.getByRole("menuitem", { name: "New agent", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "New agent" });
  await expect(dialog.getByLabel("Project", { exact: true })).toContainText(
    ALPHA.name,
  );
  await page.keyboard.press("Escape");

  await chooseOption(projectSwitcher(page), { label: "All projects" });
  const unfiltered = await openFloorMenuByClick(page, "no-team");
  expect(await labelsOf(unfiltered)).toEqual(["New agent"]);
});

test("SC-008: 4 of 4 floors of an office with a CEO, 2 teams, and No team offer their add actions with the right place", async ({
  page,
}) => {
  await openAlphaOffice(page);
  const expected: [string, string[]][] = [
    ["ceo", ["New team", "New agent"]],
    ["team-1", ["New member", "From template"]],
    ["team-2", ["New member", "From template"]],
    ["no-team", ["New agent", "From template"]],
  ];

  for (const [floorId, labels] of expected) {
    const menu = await openFloorMenuByClick(page, floorId);
    expect(await labelsOf(menu), `the menu of ${floorId}`).toEqual(labels);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }

  for (const floorId of ["ceo", "no-team"]) {
    const menu = await openFloorMenuByClick(page, floorId);
    await menu
      .getByRole("menuitem", { name: "New agent", exact: true })
      .click();
    const dialog = page.getByRole("dialog", { name: "New agent" });
    await expect(dialog.getByLabel("Project", { exact: true })).toContainText(
      ALPHA.name,
    );
    await page.keyboard.press("Escape");
  }
  for (const [floorId, team] of [
    ["team-1", "Team 1"],
    ["team-2", "Team 2"],
  ]) {
    const menu = await openFloorMenuByClick(page, floorId);
    await menu
      .getByRole("menuitem", { name: "New member", exact: true })
      .click();
    await expect(
      page.getByRole("dialog", { name: `New member of team ${team}` }),
    ).toBeVisible();
    await page.keyboard.press("Escape");
  }
});

test("the empty CEO floor offers New agent, From template, and Create CEO by 5 of 5 secondary clicks, and picking New agent opens the form", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  const emptyOffice = ["New team", "New agent", "From template", "Create CEO"];

  for (let run = 0; run < FLOOR_MENU_RUNS; run += 1) {
    const menu = await openFloorMenuByClick(page, "ceo");
    expect(await labelsOf(menu)).toEqual(emptyOffice);
    await menu
      .getByRole("menuitem", { name: "New agent", exact: true })
      .click();
    await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(floorGroup(page, "ceo")).toBeFocused();
  }
});

test("the Menu key and Shift+F10 on the empty CEO floor open its menu, and Escape returns focus to the floor", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  const floor = floorGroup(page, "ceo");

  for (const key of ["ContextMenu", "Shift+F10"]) {
    await floor.focus();
    await page.keyboard.press(key);
    const menu = floorMenuOf(page);
    await expect(menu).toBeVisible();
    expect(await labelsOf(menu)).toEqual([
      "New team",
      "New agent",
      "From template",
      "Create CEO",
    ]);
    await expect(menu.getByRole("menuitem").first()).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
    await expect(floor).toBeFocused();
  }
});

const floorEntry = (page: Page, floorId: string): Locator =>
  page.locator(`[data-floor-row="${floorId}"]`);

/** The gap in pixels between two boxes, zero where they touch or overlap. */
function gapBetween(
  first: { x: number; y: number; width: number; height: number },
  second: { x: number; y: number; width: number; height: number },
): { horizontal: number; vertical: number } {
  return {
    horizontal: Math.max(
      0,
      first.x - (second.x + second.width),
      second.x - (first.x + first.width),
    ),
    vertical: Math.max(
      0,
      first.y - (second.y + second.height),
      second.y - (first.y + first.height),
    ),
  };
}

async function expectMenuAtEntry(
  page: Page,
  menu: Locator,
  entry: Locator,
): Promise<void> {
  const menuBox = (await menu.boundingBox())!;
  const entryBox = (await entry.boundingBox())!;
  const viewport = page.viewportSize()!;
  expect(menuBox.x).toBeGreaterThanOrEqual(0);
  expect(menuBox.y).toBeGreaterThanOrEqual(0);
  expect(menuBox.x + menuBox.width).toBeLessThanOrEqual(viewport.width);
  expect(menuBox.y + menuBox.height).toBeLessThanOrEqual(viewport.height);
  const gap = gapBetween(menuBox, entryBox);
  expect(gap.horizontal).toBeLessThanOrEqual(ANCHOR_GAP_PX);
  expect(gap.vertical).toBeLessThanOrEqual(ANCHOR_GAP_PX);
}

test("the Menu key and Shift+F10 on each Floors list entry open the menu of that floor like a secondary click, at the entry, and Escape returns focus to the entry", async ({
  page,
}) => {
  await openAlphaOffice(page);
  const expected: [string, string[]][] = [
    ["ceo", ["New team", "New agent"]],
    ["team-1", ["New member", "From template"]],
    ["team-2", ["New member", "From template"]],
    ["no-team", ["New agent", "From template"]],
  ];

  for (const [floorId, labels] of expected) {
    const byPointer = await openFloorMenuByClick(page, floorId);
    expect(await labelsOf(byPointer)).toEqual(labels);
    await page.keyboard.press("Escape");
    const entry = floorEntry(page, floorId);
    for (const key of MENU_KEYS) {
      await entry.focus();
      await page.keyboard.press(key);
      const menu = floorMenuOf(page);
      await expect(menu).toBeVisible();
      expect(await labelsOf(menu), `${key} on ${floorId}`).toEqual(labels);
      await expectMenuAtEntry(page, menu, entry);
      await page.keyboard.press("Escape");
      await expect(menu).toHaveCount(0);
      await expect(entry).toBeFocused();
    }
  }
});

test("a secondary click on a Floors list entry gives no default menu and no app menu", async ({
  page,
}) => {
  await openAlphaOffice(page);

  await expectNoMenuOnSecondaryClick(page, floorEntry(page, "team-1"));
});

test("the Menu key and Shift+F10 on a Floors list entry open no menu while the scene is Preparing, and focus stays on the entry", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await holdSceneCheck(page, PREPARING_HOLD_MS, "check-passed");
  await openWindow(page, {
    agents,
    projects: [],
    hierarchy,
    lastView: storedOfficeView(null),
  });
  await expect(preparingText(page)).toBeVisible();

  await expectNoMenuFromEntryKeys(page);
});

test("the Menu key and Shift+F10 on a Floors list entry open no menu while the scene is Unavailable, and focus stays on the entry", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openUnavailableWindow(page, { agents, projects: [], hierarchy });
  await expect(page.locator("[data-scene-error]")).toBeVisible();

  await expectNoMenuFromEntryKeys(page);
});

async function expectNoMenuFromEntryKeys(page: Page): Promise<void> {
  const entry = floorEntry(page, "ceo");
  for (const key of MENU_KEYS) {
    await entry.focus();
    await page.keyboard.press(key);
    await expect(floorMenuOf(page)).toHaveCount(0);
    await expect(entry).toBeFocused();
  }
}

test("picking New agent or New member from a Floors list entry opens the form", async ({
  page,
}) => {
  await openAlphaOffice(page);

  for (const [floorId, item, dialogName] of [
    ["ceo", "New agent", "New agent"],
    ["team-1", "New member", "New member of team Team 1"],
  ]) {
    await floorEntry(page, floorId).focus();
    await page.keyboard.press("Shift+F10");
    await floorMenuOf(page)
      .getByRole("menuitem", { name: item, exact: true })
      .click();
    await expect(page.getByRole("dialog", { name: dialogName })).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toHaveCount(0);
  }
});

test("the Menu key and Shift+F10 on the Floors list entry of the empty office open the menu of the CEO floor, and Escape returns focus to the entry", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  const entry = floorEntry(page, "ceo");

  for (const key of MENU_KEYS) {
    await entry.focus();
    await page.keyboard.press(key);
    const menu = floorMenuOf(page);
    await expect(menu).toBeVisible();
    expect(await labelsOf(menu)).toEqual([
      "New team",
      "New agent",
      "From template",
      "Create CEO",
    ]);
    await expectMenuAtEntry(page, menu, entry);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
    await expect(entry).toBeFocused();
  }

  await entry.focus();
  await page.keyboard.press("ContextMenu");
  await floorMenuOf(page)
    .getByRole("menuitem", { name: "New agent", exact: true })
    .click();
  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
});

test("the page with a floor menu open from the Floors list has no serious accessibility violation", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  await floorEntry(page, "no-team").focus();
  await page.keyboard.press("ContextMenu");
  await expect(floorMenuOf(page).getByRole("menuitem").first()).toBeVisible();
  await expectNoViolations(page);
});

test("with the scene unavailable and no agent, the New agent button shows below the error", async ({
  page,
}) => {
  await openUnavailableWindow(page, { agents: [] });
  const error = page.locator("[data-scene-error]");
  const text = error.getByRole("paragraph");

  await expect(text).toBeVisible();
  const button = error.getByRole("button", { name: "New agent" });
  await expect(button).toBeVisible();
  expect((await text.boundingBox())!.y).toBeLessThan(
    (await button.boundingBox())!.y,
  );
});

test("a secondary click on a floor while a desk menu is open closes it and opens the floor menu, and back", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  await openMenuOnDesk(page, agentId(1));
  const floor = floorGroup(page, "no-team");
  const box = (await floor.boundingBox())!;
  await page.mouse.click(
    box.x + box.width - FLOOR_EDGE_INSET_PX,
    box.y + box.height / 2,
    { button: "right" },
  );
  await expect(floorMenuOf(page)).toBeVisible();
  await expect(menuOf(page, agentId(1))).toHaveCount(0);
  await expect(page.getByRole("menu")).toHaveCount(1);

  await clickAt(page, deskOf(page, agentId(1)), "right");
  await expect(menuOf(page, agentId(1))).toBeVisible();
  await expect(page.getByRole("menu")).toHaveCount(1);
});

test("a first agent that arrives while the floor menu is open leaves a menu that still works", async ({
  page,
}) => {
  await openWindow(page, { agents: [] });
  const menu = await openFloorMenuByClick(page, "ceo");

  await page.evaluate(
    (added) =>
      window.__mockCore.pushEvent({ type: "agent.changed", agent: added }),
    agent(agentId(1), agentName(1)),
  );

  await expect(deskOf(page, agentId(1))).toBeVisible();
  await expect(menu.getByRole("menuitem", { name: "New agent" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await expect
    .poll(() => page.evaluate(() => document.activeElement === document.body))
    .toBe(false);
});

test("SC-005: the page with the floor menu open has no serious accessibility violation", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  const menu = await openFloorMenuByClick(page, "no-team");
  await expect(menu.getByRole("menuitem").first()).toBeVisible();
  await expectNoViolations(page);
});

test("every secondary click on a floor, with or without a menu to open, is stopped from showing the default menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await recordContextMenus(page);

  for (const floorId of ["ceo", "team-1", "no-team"]) {
    const menu = await openFloorMenuByClick(page, floorId);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
  }
  expect(await contextMenusSeen(page)).toEqual([true, true, true]);
});

const noAppMenu = (page: Page): Locator => page.getByRole("menu");

/** A secondary click on a place, which must give no default menu and no app menu. */
async function expectNoMenuOnSecondaryClick(
  page: Page,
  place: Locator,
): Promise<void> {
  await recordContextMenus(page);
  await place.click({ button: "right" });
  expect(await contextMenusSeen(page)).toEqual([true]);
  await expect(noAppMenu(page)).toHaveCount(0);
}

test("FR-005: a secondary click on the header and on the Floors list gives no default menu and no app menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });

  await expectNoMenuOnSecondaryClick(
    page,
    page.getByRole("heading", { name: "Office building" }),
  );
  await expectNoMenuOnSecondaryClick(
    page,
    page.getByRole("region", { name: "Floors" }),
  );
});

test("FR-005: a secondary click outside every floor gives no default menu and no app menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const view = page.locator("[data-building-view]");
  const box = (await view.boundingBox())!;

  await recordContextMenus(page);
  await page.mouse.click(
    box.x + PAGE_EDGE_INSET_PX,
    box.y + box.height - PAGE_EDGE_INSET_PX,
    { button: "right" },
  );
  expect(await contextMenusSeen(page)).toEqual([true]);
  await expect(noAppMenu(page)).toHaveCount(0);
});

test("FR-005: a secondary click between two floors gives no default menu and no app menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const upper = (await floorGroup(page, "ceo").boundingBox())!;
  const lower = (await floorGroup(page, "team-1").boundingBox())!;
  const gapTop = upper.y + upper.height;
  test.skip(
    lower.y <= gapTop,
    "the floors touch or overlap in this layout, so no space lies between them",
  );

  await recordContextMenus(page);
  await page.mouse.click(upper.x + upper.width / 2, (gapTop + lower.y) / 2, {
    button: "right",
  });
  expect(await contextMenusSeen(page)).toEqual([true]);
  await expect(noAppMenu(page)).toHaveCount(0);
});

test("FR-005: a secondary click on the Preparing text gives no default menu and no app menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await holdSceneCheck(page, PREPARING_HOLD_MS, "check-passed");
  await openWindow(page, {
    agents,
    projects: [],
    hierarchy,
    lastView: storedOfficeView(null),
  });
  const text = preparingText(page).getByText("Preparing the 3D office.");
  await expect(text).toBeVisible();

  await expectNoMenuOnSecondaryClick(page, text);
});

test("FR-005: a secondary click on the error text gives no default menu and no app menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openUnavailableWindow(page, { agents, projects: [], hierarchy });
  const text = page.locator("[data-scene-error]").getByRole("paragraph");
  await expect(text).toBeVisible();

  await expectNoMenuOnSecondaryClick(page, text);
});

test("FR-005: a text field and selected text keep the default menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const heading = page.getByRole("heading", { name: "Office building" });

  await recordContextMenus(page);
  await page.getByRole("searchbox").click({ button: "right" });
  await heading.evaluate((element) =>
    window.getSelection()!.selectAllChildren(element),
  );
  await heading.click({ button: "right" });

  expect(await contextMenusSeen(page)).toEqual([false, false]);
});

/** The point of the view's bottom left corner, outside every floor. */
async function cornerOutsideFloors(
  page: Page,
): Promise<{ x: number; y: number }> {
  const box = (await page.locator("[data-building-view]").boundingBox())!;
  return {
    x: box.x + PAGE_EDGE_INSET_PX,
    y: box.y + box.height - PAGE_EDGE_INSET_PX,
  };
}

test("FR-005: with the heading selected, a secondary click outside every floor still gives no default menu, and one on the selected text keeps it", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const heading = page.getByRole("heading", { name: "Office building" });
  await heading.evaluate((element) =>
    window.getSelection()!.selectAllChildren(element),
  );
  const corner = await cornerOutsideFloors(page);

  await recordContextMenus(page);
  await page.mouse.click(corner.x, corner.y, { button: "right" });
  await expect(noAppMenu(page)).toHaveCount(0);
  expect(await contextMenusSeen(page)).toEqual([true]);

  await heading.evaluate((element) =>
    window.getSelection()!.selectAllChildren(element),
  );
  await heading.click({ button: "right" });
  expect(await contextMenusSeen(page)).toEqual([true, false]);
});

test("FR-005: a secondary click in a dialog and in the agent region keeps the default menu", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await recordContextMenus(page);

  await agentRegion(page).click({ button: "right", position: { x: 2, y: 2 } });
  const menu = await openMenuOnDesk(page, agentId(1));
  await menu.getByRole("menuitem", { name: "Rename", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Rename agent" });
  await dialog
    .getByText("Rename agent", { exact: true })
    .first()
    .click({ button: "right" });

  // The desk's own secondary click is the second entry, and the app stops it.
  expect(await contextMenusSeen(page)).toEqual([false, true, false]);
});

test("a key-opened menu keeps its place when the engine sends a secondary click at the origin", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(1)).focus();
  await page.keyboard.press("ContextMenu");
  const menu = menuOf(page, agentId(1));
  await expect(menu).toBeVisible();
  const before = await menu.boundingBox();

  await deskOf(page, agentId(1)).evaluate((desk) =>
    desk.dispatchEvent(
      new MouseEvent("contextmenu", {
        bubbles: true,
        cancelable: true,
        clientX: 0,
        clientY: 0,
      }),
    ),
  );

  await expect(menu).toBeVisible();
  expect(await menu.boundingBox()).toEqual(before);
});

test("a secondary click on the header while a menu is open leaves that menu open and opens no other", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await openMenuOnDesk(page, agentId(1));

  await clickAt(
    page,
    page.getByRole("heading", { name: "Office building" }),
    "right",
  );

  await expect(menuOf(page, agentId(1))).toBeVisible();
  await expect(page.getByRole("menu")).toHaveCount(1);
});

test("FR-004: the Menu key, ArrowDown, and Enter run Rename and put focus in its field", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(1)).focus();
  await page.keyboard.press("ContextMenu");
  const menu = menuOf(page, agentId(1));
  const labels = await labelsOf(menu);
  const renameIndex = labels.indexOf("Rename");
  expect(renameIndex).toBeGreaterThan(-1);

  for (let step = 0; step < renameIndex; step += 1) {
    await page.keyboard.press("ArrowDown");
  }
  await expect(menu.getByRole("menuitem", { name: "Rename" })).toBeFocused();
  await page.keyboard.press("Enter");

  const dialog = page.getByRole("dialog", { name: "Rename agent" });
  await expect(dialog.getByRole("textbox")).toBeFocused();
});

test("an open menu keeps focus in the menu when a status change removes the focused item", async ({
  page,
}) => {
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await deskOf(page, agentId(1)).focus();
  await page.keyboard.press("ContextMenu");
  const menu = menuOf(page, agentId(1));
  const labels = await labelsOf(menu);
  const stopIndex = labels.indexOf("Stop");
  expect(stopIndex).toBeGreaterThan(-1);
  for (let step = 0; step < stopIndex; step += 1) {
    await page.keyboard.press("ArrowDown");
  }
  await expect(menu.getByRole("menuitem", { name: "Stop" })).toBeFocused();

  await pushStatus(page, agentId(1), "stopped");

  await expect(menu.getByRole("menuitem", { name: "Stop" })).toHaveCount(0);
  await expect(menu.getByRole("menuitem").first()).toBeFocused();
});

// The icon layout hides the Floors list, so the keyboard has no other way to
// a floor menu: the desk menu carries the entries of its floor, and a floor
// with no desk is a tab stop.
const ICON_LAYOUT = { width: 1100, height: 800 };
const WIDE_LAYOUT = { width: 1400, height: 800 };
const TAB_LIMIT = 60;
const FLOOR_ENTRIES_OF_DESK: [string, string[]][] = [
  [agentId(0), ["New team", "New agent"]],
  [agentId(1), ["New member", "From template"]],
  [agentId(3), ["New agent"]],
];

async function openIconLayoutOffice(page: Page): Promise<void> {
  await page.setViewportSize(ICON_LAYOUT);
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  await expect(deskOf(page, agentId(1))).toBeVisible();
}

/** An office whose CEO floor has no desk: the one floor with no desk. */
async function openOfficeWithoutCeoDesk(
  page: Page,
  viewport: { width: number; height: number },
): Promise<void> {
  await page.setViewportSize(viewport);
  const { agents, hierarchy } = SMALL();
  await openWindow(page, {
    agents: agents.filter((known) => known.id !== agentId(0)),
    projects: [],
    hierarchy: { ...hierarchy, ceo: null },
  });
  await expect(deskOf(page, agentId(1))).toBeVisible();
}

async function pressTabUntilFocused(
  page: Page,
  target: Locator,
): Promise<void> {
  await page.locator("body").press("Tab");
  for (let step = 0; step < TAB_LIMIT; step += 1) {
    if (await target.evaluate((element) => element === document.activeElement))
      return;
    await page.keyboard.press("Tab");
  }
  await expect(target).toBeFocused();
}

test("icon layout: the desk menu lists its entries and then, set apart, the entries of its floor, by a secondary click and by the Menu key", async ({
  page,
}) => {
  await openIconLayoutOffice(page);
  await expect(floorEntry(page, "ceo")).toHaveCount(0);

  for (const [id, floorLabels] of FLOOR_ENTRIES_OF_DESK) {
    const deskLabels = await organizationMenus(page, [id]);
    // A desk menu that offers an entry of its floor already shows it once.
    const expected = [
      ...deskLabels[id],
      ...floorLabels.filter((label) => !deskLabels[id].includes(label)),
    ];
    const byClick = await openMenuOnDesk(page, id);
    expect(await labelsOf(byClick)).toEqual(expected);
    await expect(byClick.getByRole("separator")).not.toHaveCount(0);
    await page.keyboard.press("Escape");
    await expect(byClick).toHaveCount(0);

    for (const key of MENU_KEYS) {
      await deskOf(page, id).focus();
      await page.keyboard.press(key);
      const byKey = menuOf(page, id);
      await expect(byKey).toBeVisible();
      expect(await labelsOf(byKey)).toEqual(expected);
      await page.keyboard.press("Escape");
      await expect(byKey).toHaveCount(0);
      await expect(deskOf(page, id)).toBeFocused();
    }
  }
});

test("icon layout: picking New member from a desk menu opens the form of its team and Escape returns focus to the floor", async ({
  page,
}) => {
  await openIconLayoutOffice(page);
  const menu = await openMenuOnDesk(page, agentId(1));
  await menu.getByRole("menuitem", { name: "New member", exact: true }).click();
  await expect(
    page.getByRole("dialog", { name: "New member of team Team 1" }),
  ).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(floorGroup(page, "team-1")).toBeFocused();

  const ceoMenu = await openMenuOnDesk(page, agentId(0));
  await ceoMenu
    .getByRole("menuitem", { name: "New agent", exact: true })
    .click();
  await expect(page.getByRole("dialog", { name: "New agent" })).toBeVisible();
});

test("wide layout: the desk menu has no floor entries", async ({ page }) => {
  await page.setViewportSize(WIDE_LAYOUT);
  const { agents, hierarchy } = SMALL();
  await openWindow(page, { agents, projects: [], hierarchy });
  const menu = await openMenuOnDesk(page, agentId(1));
  const labels = await labelsOf(menu);
  expect(labels).not.toContain("New member");
  expect(labels).not.toContain("From template");
  await expect(floorEntry(page, "team-1")).toBeVisible();
});

test("icon layout: a floor with no desk is one tab stop, and the Menu key and Shift+F10 open its floor menu", async ({
  page,
}) => {
  await openOfficeWithoutCeoDesk(page, ICON_LAYOUT);
  const floor = floorGroup(page, "ceo");
  await expect(floor).toHaveAttribute("tabindex", "0");
  await expect(floor).toHaveAttribute("role", "group");
  await expect(
    officeScene(page).locator('[data-floor][tabindex="0"]'),
  ).toHaveCount(1);
  await pressTabUntilFocused(page, floor);

  const pointerMenu = await openFloorMenuByClick(page, "ceo");
  const entries = await labelsOf(pointerMenu);
  await page.keyboard.press("Escape");

  for (const key of MENU_KEYS) {
    await floor.focus();
    await page.keyboard.press(key);
    const menu = floorMenuOf(page);
    await expect(menu).toBeVisible();
    expect(await labelsOf(menu)).toEqual(entries);
    await page.keyboard.press("Escape");
    await expect(menu).toHaveCount(0);
    await expect(floor).toBeFocused();
  }
});

test("wide layout: a floor with no desk is not a tab stop", async ({
  page,
}) => {
  await openOfficeWithoutCeoDesk(page, WIDE_LAYOUT);
  await expect(floorGroup(page, "ceo")).toHaveAttribute("tabindex", "-1");
});

test("icon layout: the page with a desk menu that carries floor entries has no serious accessibility violation", async ({
  page,
}) => {
  await openIconLayoutOffice(page);
  const menu = await openMenuOnDesk(page, agentId(1));
  await expect(
    menu.getByRole("menuitem", { name: "New member", exact: true }),
  ).toBeVisible();
  await expectNoViolations(page);
});
