// SPDX-License-Identifier: AGPL-3.0-or-later

// The order and the folding of the parts of the card page (0104).

import { expect, test, type Page } from "@playwright/test";
import {
  cardIdOf,
  cardPage,
  openBoard,
  titleButton,
} from "./support/board-page";
import { openView } from "./support/navigation";

const TITLE = "Fix it";
const comments = (count: number) =>
  Array.from({ length: count }, (_, index) => ({ text: `Note ${index + 1}` }));
const LONG_NOTE = Array.from({ length: 60 }, () => "A line of text.").join(
  "\n\n",
);

async function openCard(page: Page, card: Record<string, unknown>) {
  await openBoard(page, [{ title: TITLE, status: "todo", ...card }]);
  await titleButton(page, TITLE).click();
  return cardPage(page);
}

const textsOf = (card: ReturnType<typeof cardPage>) =>
  card.locator("[data-part='comment-text']");

test("8 comments and 14 entries show 3 and 5, and one action shows the rest of each (SC-004)", async ({
  page,
}) => {
  const card = await openCard(page, {
    comments: comments(8),
    activity: Array.from({ length: 14 }, () => ({ kind: "body" })),
  });
  const entries = card.locator("[data-part='activity'] li");

  await expect(textsOf(card)).toHaveText(["Note 6", "Note 7", "Note 8"]);
  await expect(entries).toHaveCount(5);

  const cardId = await cardIdOf(page, TITLE);
  await page.evaluate(
    (id) => window.__mockCore.board.commentAsAgent(id, "Ada", "New one"),
    cardId,
  );
  await expect(textsOf(card)).toHaveText([
    "Note 6",
    "Note 7",
    "Note 8",
    "New one",
  ]);

  await card.getByRole("button", { name: "Show 5 earlier comments" }).click();
  await expect(textsOf(card)).toHaveCount(9);
  await card.getByRole("button", { name: "Show more" }).click();
  await expect(entries).toHaveCount(14);
  await card.getByRole("button", { name: "Show less" }).click();
  await expect(entries).toHaveCount(5);
});

test("at 1440 by 900 the title, the properties, and 3 comments need no scroll (SC-004)", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await openCard(page, { comments: comments(3), note: LONG_NOTE });

  await expect(card.getByRole("heading", { level: 2 })).toBeInViewport();
  await expect(card.getByText("Created", { exact: true })).toBeInViewport();
  await expect(textsOf(card).last()).toBeInViewport({ ratio: 1 });
});

test("an earlier comment with an unsaved change still shows when the page is drawn again", async ({
  page,
}) => {
  const card = await openCard(page, {
    comments: [{ text: "Oldest" }, ...comments(4)],
  });
  await card.getByRole("button", { name: "Show 2 earlier comments" }).click();
  await card
    .getByRole("button", { name: "Edit comment by You" })
    .first()
    .click();
  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.type(" changed");

  await openView(page, "Organization");
  await openView(page, "Tasks");

  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toContainText("changed");
  await expect(
    card.getByRole("button", { name: "Show 1 earlier comment" }),
  ).toBeVisible();
});

test.describe("without hover", () => {
  test.use({ hasTouch: true, isMobile: true });

  test("the actions of a comment show without a pointer over it", async ({
    page,
  }) => {
    const card = await openCard(page, { comments: comments(1) });

    await expect(card.locator("[data-part='comment-actions']")).toHaveCSS(
      "opacity",
      "1",
    );
    await card.getByRole("button", { name: "Delete comment by You" }).tap();
    await expect(textsOf(card)).toHaveCount(0);
  });
});
