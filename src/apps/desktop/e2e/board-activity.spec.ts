// SPDX-License-Identifier: AGPL-3.0-or-later

// Activity in the card page (0090/FR-009, SC-008): the entries of the card
// newest first with what changed, who did it, and when; the body entry holds
// no text; the first entry of an older card; the trimmed note; and the entries
// that arrive while the page is open.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  ADA,
  cardIdOf,
  openBoard,
  titleButton,
  cardPage,
} from "./support/board-page";

const TITLE = "Release notes";
const BODY_TEXT = "Secret draft words";
const LIVE_UPDATE_LIMIT_MS = 2_000;
const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const TRIMMED_TEXT = "Older entries were removed; the last 500 are shown.";

const pageOf = (page: Page): Locator => cardPage(page);
const entriesOf = (card: Locator): Locator =>
  card.locator("[data-part='activity'] li");

async function openCard(
  page: Page,
  seed: Record<string, unknown> = {},
): Promise<Locator> {
  await openBoard(page, [{ title: TITLE, status: "todo", ...seed }], {
    projects: [DOCS],
  });
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeEnabled();
  return card;
}

test("a card of the office shows its made entry with the actor and a time (0090/FR-009)", async ({
  page,
}) => {
  const card = await openCard(page, {
    activity: [{ kind: "created" }],
  });
  await expect(card.getByRole("heading", { name: "Activity" })).toBeVisible();
  await expect(entriesOf(card)).toHaveText([/You made the card/]);
  await expect(entriesOf(card).first().locator("time")).toBeVisible();
});

test("Activity holds the 5 entries of the card newest first, and the body entry holds no text (0090/SC-008)", async ({
  page,
}) => {
  await openBoard(page, [], { projects: [DOCS] });
  const cardId = await page.evaluate(
    (title) => window.__mockCore.board.addElsewhere(title, "todo"),
    TITLE,
  );
  await page.evaluate(
    ({ id, agentId }) => {
      window.__mockCore.board.changeAsAgent(id, "Ada", { status: "doing" });
      window.__mockCore.board.changeAsAgent(id, "Ada", { assigneeId: agentId });
    },
    { id: cardId, agentId: ADA.id },
  );
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeEnabled();

  await card.getByRole("button", { name: "Edit", exact: true }).click();
  const editor = card.getByRole("textbox", { name: "Description" });
  await editor.click();
  await page.keyboard.type(BODY_TEXT);
  await card.getByRole("button", { name: "Save", exact: true }).click();
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeVisible();

  await card.getByLabel("Add a comment").click();
  await page.keyboard.type("Remove me");
  await card.getByRole("button", { name: "Post comment" }).click();
  await card.getByRole("button", { name: "Delete comment by You" }).click();

  await expect(entriesOf(card)).toHaveCount(5, {
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await expect(entriesOf(card)).toHaveText([
    /You removed your comment/,
    /You changed the description/,
    /Ada changed the assignee from No assignee to Ada/,
    /Ada moved the card from To do to Doing/,
    /You made the card/,
  ]);
  await expect(card.locator("[data-part='activity']")).not.toContainText(
    BODY_TEXT,
  );
  expect(await cardIdOf(page, TITLE)).toBe(cardId);
});

test("an entry that another window or an agent makes shows in the open page (0090/FR-009)", async ({
  page,
}) => {
  const card = await openCard(page, { activity: [{ kind: "created" }] });
  const cardId = await cardIdOf(page, TITLE);
  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Ada", {
        projectId: "project-docs",
      }),
    cardId,
  );
  await expect(entriesOf(card).first()).toContainText(
    "Ada changed the project from No project to Docs",
    { timeout: LIVE_UPDATE_LIMIT_MS },
  );
  await expect(entriesOf(card)).toHaveCount(2);
});

test("a card made before the change starts with the not kept entry at the end (0090/SC-008)", async ({
  page,
}) => {
  const card = await openCard(page, {
    activity: [{ kind: "history_not_kept" }, { kind: "body" }],
  });
  await expect(entriesOf(card)).toHaveText([
    /You changed the description/,
    /Earlier history was not kept/,
  ]);
});

test("a card that lost its oldest entries says so at the end of Activity (0090 Deviation 3)", async ({
  page,
}) => {
  const card = await openCard(page, {
    activity: [{ kind: "body" }],
    isActivityTrimmed: true,
  });
  await expect(card.locator("[data-part='activity'] + p")).toHaveText(
    TRIMMED_TEXT,
  );
});

test("a card with no trimmed entries shows no trimmed note", async ({
  page,
}) => {
  const card = await openCard(page, { activity: [{ kind: "created" }] });
  await expect(card.getByText(TRIMMED_TEXT)).toHaveCount(0);
});
