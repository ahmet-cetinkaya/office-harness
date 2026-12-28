// SPDX-License-Identifier: AGPL-3.0-or-later

// 0115: the cork board on the back wall of a team floor shows the tasks of the
// team. The scene draws the notes; these tests read what the page says of them.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { deskOf } from "./support/building-fixtures";
import { chooseOption } from "./support/choice-field";
import { openFilesAction } from "./support/navigation";
import {
  openOfficeWindow,
  recordLiveTexts,
  timesSaid,
} from "./support/isometric-fixtures";
import {
  agent,
  expectNoViolations,
  officeScene,
  projectSwitcher,
  SECOND_MS,
} from "./support/window-fixtures";

const TEAMS = ["web", "pay"];
const AGENTS = [
  agent("ceo", "Ada"),
  ...TEAMS.flatMap((id) => [
    // The leads work in the project, so their floors show under its choice.
    agent(`lead-${id}`, `Lead ${id}`, "working", {
      project_id: "project-shop",
    }),
    agent(`member-${id}`, `Member ${id}`),
  ]),
];
const HIERARCHY = {
  ceo: { id: "ceo", role: "ceo" as const },
  teams: TEAMS.map((id, index) => ({
    id,
    name: id,
    project_id: null,
    created_at: index + 1,
    lead: { id: `lead-${id}`, role: "lead" as const },
    members: [{ id: `member-${id}`, role: "member" as const }],
  })),
  unassigned: [],
};
const SHOP = { id: "project-shop", name: "Shop", folder: "/work/shop" };
/** More than the grid of the Done column holds (FR-003); the numbers count all. */
const DONE_COUNT = 20;
const NO_TASKS_TEXT = "Tasks: 0 to do, 0 doing, 0 blocked, 0 done";

const floorOf = (page: Page, teamId: string): Locator =>
  officeScene(page).locator(`[data-floor="${teamId}"]`);
const tasksTextOf = (page: Page, teamId: string): Locator =>
  floorOf(page, teamId).locator("[data-floor-tasks]");
const corkBoardOf = (page: Page, teamId: string): Locator =>
  floorOf(page, teamId).locator("[data-cork-board]");

async function openWithTasks(page: Page): Promise<void> {
  await openOfficeWindow(page, "scene", {
    agents: AGENTS,
    projects: [SHOP],
    hierarchy: HIERARCHY,
    board: [
      { title: "Plan", status: "todo", assigneeId: "lead-web" },
      { title: "Build", status: "todo", assigneeId: "member-web" },
      { title: "Test", status: "blocked", assigneeId: "member-web" },
      ...Array.from({ length: DONE_COUNT }, (_, index) => ({
        title: `Old ${index}`,
        status: "done" as const,
        assigneeId: "lead-web",
      })),
      { title: "Nobody", status: "todo" },
      { title: "Lead of all", status: "doing", assigneeId: "ceo" },
    ],
  });
}

test("each team floor says the number of its tasks in each column, and no other floor does", async ({
  page,
}) => {
  await openWithTasks(page);

  const text = `Tasks: 2 to do, 0 doing, 1 blocked, ${DONE_COUNT} done`;
  await expect(tasksTextOf(page, "web")).toHaveText(text);
  await expect(corkBoardOf(page, "web")).toHaveAttribute("title", text);
  await expect(tasksTextOf(page, "pay")).toHaveText(NO_TASKS_TEXT);
  await expect(tasksTextOf(page, "ceo")).toHaveCount(0);
  await expect(corkBoardOf(page, "ceo")).toHaveCount(0);
  await expectNoViolations(page);
});

test("a task that another window moves to another agent changes both floors, and no live region says it", async ({
  page,
}) => {
  await openWithTasks(page);
  await expect(tasksTextOf(page, "web")).toContainText("1 blocked");
  await recordLiveTexts(page);

  await page.evaluate(() => {
    const { board } = window.__mockCore;
    const card = board.cards().find(({ title }) => title === "Test")!;
    board.changeAsAgent(card.id, "Ada", { assigneeId: "member-pay" });
  });

  await expect(tasksTextOf(page, "web")).toContainText("0 blocked");
  await expect(tasksTextOf(page, "pay")).toContainText("1 blocked");
  await page.waitForTimeout(SECOND_MS);
  expect(await timesSaid(page, "Tasks:")).toBe(0);
});

test("a press on a cork board shows the Tasks view with focus at its heading, and the board is only for the pointer", async ({
  page,
}) => {
  await openWithTasks(page);
  // The caption holds its facts, so assistive technology reads them once.
  await expect(corkBoardOf(page, "web")).toHaveAttribute("aria-hidden", "true");
  await expect(corkBoardOf(page, "web")).not.toHaveAttribute("tabindex");
  await expect(
    officeScene(page).locator("button[tabindex='0'], [role][tabindex='0']"),
  ).toHaveCount(1);

  await corkBoardOf(page, "web").click();

  await expect(page.getByRole("heading", { name: "Tasks" })).toBeFocused();
});

test("a secondary click on a cork board opens the menu of the floor, as on the wall", async ({
  page,
}) => {
  await openWithTasks(page);

  await corkBoardOf(page, "web").click({ button: "right" });

  await expect(page.getByRole("menu")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Tasks" })).toHaveCount(0);
});

test("a press shows the tasks of the team also when the chosen project has none of them", async ({
  page,
}) => {
  await openWithTasks(page);
  const choice = projectSwitcher(page);
  await chooseOption(choice, SHOP.id);

  await corkBoardOf(page, "web").click();

  await expect(choice).toHaveText("All projects");
  const reason = page.locator("[data-choice-change]");
  await expect(reason).toHaveText(
    "Now showing all projects, because Shop has no tasks of the team web.",
  );
  await expect(
    page.getByRole("button", { name: "Plan", exact: true }),
  ).toBeVisible();

  await chooseOption(choice, SHOP.id);
  await expect(reason).toHaveCount(0);
});

test("the reason for the changed choice is gone after a file tab stood over the Tasks view", async ({
  page,
}) => {
  await openWithTasks(page);
  await deskOf(page, "lead-web").click();
  await chooseOption(projectSwitcher(page), SHOP.id);
  await corkBoardOf(page, "web").click();
  const reason = page.locator("[data-choice-change]");
  await expect(reason).toBeVisible();

  await openFilesAction(page);
  await expect(page.getByRole("heading", { name: "Tasks" })).toHaveCount(0);
  await page
    .getByRole("list", { name: "Open views" })
    .getByRole("button", { name: "Tasks", exact: true })
    .click();

  await expect(page.getByRole("heading", { name: "Tasks" })).toBeVisible();
  await expect(reason).toHaveCount(0);
});
