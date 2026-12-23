// SPDX-License-Identifier: AGPL-3.0-or-later

// What a board agent does to the board (0030) as the window shows it, on the
// mock core. The mock's own helpers change the board the way an agent would.

import { agentTreeRow } from "./support/window-fixtures";
import { expect, test, type Page } from "@playwright/test";
import {
  ADA,
  BOB,
  announcements,
  cardIdOf,
  chooseAction,
  column,
  expectLastAnnouncement,
  openBoard,
  recordAnnouncements,
  titleButton,
  cardPage,
  titleOf,
} from "./support/board-page";
import { openAgentTab, openView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const API = { id: "project-api", name: "Api", folder: "/work/api" };
const PROJECTS = [DOCS, SITE, API];
const LIVE_UPDATE_LIMIT_MS = 2_000;
const AGENT_CARDS = 5;

test("an agent's create, edit, move, and delete show with the agent as the changer, are silent except the delete, and send nothing to a terminal (0030/SC-001, SC-006)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Plan", status: "todo" },
    { title: "Ship", status: "todo" },
  ]);
  await recordAnnouncements(page);
  const callsBefore = await page.evaluate(() => window.__mockCore.calls.length);
  const planId = await cardIdOf(page, "Plan");
  const shipId = await cardIdOf(page, "Ship");
  const within = { timeout: LIVE_UPDATE_LIMIT_MS };

  await page.evaluate(() =>
    window.__mockCore.board.createAsAgent("Ada", "Drafted", "todo"),
  );
  await expect(
    column(page, "todo").getByRole("listitem").filter({ hasText: "Drafted" }),
  ).toContainText("Changed by Ada", within);

  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Ada", { title: "Plan 2" }),
    planId,
  );
  await expect(titleButton(page, "Plan 2")).toBeVisible(within);

  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Ada", { status: "doing" }),
    planId,
  );
  await expect(
    column(page, "doing").getByRole("button", { name: "Plan 2", exact: true }),
  ).toBeVisible(within);

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAsAgent(id, "Ada"),
    shipId,
  );
  await expect(titleButton(page, "Ship")).toHaveCount(0, within);
  await expectLastAnnouncement(page, "Ada deleted Ship");

  expect(await announcements(page)).toEqual(["Ada deleted Ship"]);
  const calls = await page.evaluate(
    (skip) => window.__mockCore.calls.slice(skip),
    callsBefore,
  );
  const kinds = calls.map((call) =>
    call.command === "send_request" ? String(call.args.kind) : call.command,
  );
  // The running icon that the app sets once at launch (0071) can land late.
  expect(
    kinds.filter(
      (kind) => !kind.startsWith("board.") && kind !== "set_app_icon",
    ),
  ).toEqual([]);
});

test("a card shows who changed it last, and 5 of 5 cards of an agent keep its name after the agent is deleted (0030/SC-005)", async ({
  page,
}) => {
  const agentCards = Array.from({ length: AGENT_CARDS }, (_, index) => ({
    title: `Agent card ${index}`,
    status: "todo" as const,
  }));
  await openBoard(page, [
    { title: "Mine", status: "todo" },
    { title: "Linked", status: "todo", assigneeId: BOB.id },
    ...agentCards,
  ]);
  for (const card of agentCards) {
    const cardId = await cardIdOf(page, card.title);
    await page.evaluate(
      (id) =>
        window.__mockCore.board.changeAsAgent(id, "Bob", { status: "doing" }),
      cardId,
    );
  }
  await expect(page.getByText("Changed by Bob")).toHaveCount(AGENT_CARDS);
  await expect(page.getByText("Changed by you")).toHaveCount(2);

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAgentElsewhere(id),
    BOB.id,
  );

  await expect(page.getByText("Changed by the office")).toHaveCount(1, {
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await expect(page.getByText("Changed by Bob")).toHaveCount(AGENT_CARDS);
  await expect(page.getByText("Changed by you")).toHaveCount(1);
});

test("a save over an agent's change is refused with the text that names the agent (0030/FR-004)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Plan", status: "todo" }]);
  const planId = await cardIdOf(page, "Plan");

  await chooseAction(page, "Plan", "Edit");
  const dialog = cardPage(page);
  await titleOf(dialog).press("Enter");
  await dialog.getByRole("textbox", { name: "Title" }).fill("Mine");
  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", { title: "Theirs" }),
    planId,
  );
  await dialog.getByRole("textbox", { name: "Title" }).press("Enter");

  await expect(
    dialog
      .getByText("The card was changed by Lead, so your change was not kept.")
      .last(),
  ).toBeVisible();
});

test("an agent's change that takes a card out of the picked project is not announced, and its text stays after the office updates (0029/FR-010)", async ({
  page,
}) => {
  await openBoard(
    page,
    [{ title: "Plan", status: "todo", projectId: DOCS.id }],
    { projects: PROJECTS },
  );
  await recordAnnouncements(page);
  const planId = await cardIdOf(page, "Plan");
  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);

  await page.evaluate(
    ([id, projectId]) =>
      window.__mockCore.board.changeAsAgent(id, "Ada", { projectId }),
    [planId, SITE.id],
  );

  const hidden = page.getByText("Plan is kept and is not visible under Docs");
  await expect(hidden).toBeVisible({ timeout: LIVE_UPDATE_LIMIT_MS });
  await expect(titleButton(page, "Plan")).toHaveCount(0);
  expect(await announcements(page)).toEqual([]);

  await page.evaluate(
    (id) => window.__mockCore.board.deleteProjectElsewhere(id),
    API.id,
  );
  await expect(page.getByLabel("Project", { exact: true })).not.toContainText(
    "Api",
  );
  await expect(hidden).toBeVisible();
  expect(await announcements(page)).toEqual([]);
});

test("an agent's delete is announced in a window that shows another view (0030/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Ship", status: "todo" }]);
  const shipId = await cardIdOf(page, "Ship");
  await openView(page, "Organization");

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAsAgent(id, "Ada"),
    shipId,
  );

  await expect(
    page.locator("[aria-live='polite']", { hasText: "Ada deleted Ship" }),
  ).toHaveCount(1, { timeout: LIVE_UPDATE_LIMIT_MS });
});

test("a board card that an agent deleted shows in the details of that agent as a delete with the title (0001/FR-011)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Ship", status: "todo" }]);
  const shipId = await cardIdOf(page, "Ship");

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAsAgent(id, "Ada"),
    shipId,
  );
  await openView(page, "Organization");
  await agentTreeRow(page, ADA.name).click();
  await openAgentTab(page, "Details");

  const record = page.getByRole("region", { name: "Action record" });
  await expect(record).toContainText("Deleted a board card");
  await expect(record).toContainText("Detail: Ship");
});

async function recordSpokenDeletes(page: Page): Promise<void> {
  await page.evaluate(() => {
    const spoken: string[] = [];
    (window as unknown as { __spoken: string[] }).__spoken = spoken;
    new MutationObserver((records) => {
      for (const added of records.flatMap((record) => [...record.addedNodes])) {
        const text = added.textContent?.trim() ?? "";
        if (added.nodeName === "SPAN" && text.endsWith("deleted Ship"))
          spoken.push(text);
      }
    }).observe(document.body, { childList: true, subtree: true });
  });
}

const spokenDeletes = (page: Page): Promise<number> =>
  page.evaluate(
    () => (window as unknown as { __spoken: string[] }).__spoken.length,
  );

test("the same delete text twice in a row is announced twice in a window that shows another view", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Keep", status: "todo" }]);
  await openView(page, "Organization");
  await recordSpokenDeletes(page);

  for (let round = 0; round < 2; round += 1) {
    await page.evaluate(() => {
      const id = window.__mockCore.board.createAsAgent("Ada", "Ship", "todo");
      window.__mockCore.board.deleteAsAgent(id, "Ada");
    });
    await expect
      .poll(() => spokenDeletes(page), { timeout: LIVE_UPDATE_LIMIT_MS })
      .toBe(round + 1);
  }
});

test("an agent's delete right after the window mounted is announced, and nothing is spoken before it", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Ship", status: "todo" }]);
  const shipId = await cardIdOf(page, "Ship");
  await openView(page, "Organization");
  await recordSpokenDeletes(page);
  expect(await spokenDeletes(page)).toBe(0);

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAsAgent(id, "Ada"),
    shipId,
  );

  await expect
    .poll(() => spokenDeletes(page), { timeout: LIVE_UPDATE_LIMIT_MS })
    .toBe(1);
});
