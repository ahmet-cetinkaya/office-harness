// SPDX-License-Identifier: AGPL-3.0-or-later

// Writing in place on the card page: nothing typed is lost, and nothing of
// another is overwritten (0104).

import { expect, test } from "@playwright/test";
import {
  cardIdOf,
  cardPage,
  descriptionOf,
  keptCards,
  openBoard,
  startDescription,
  titleButton,
} from "./support/board-page";
import { openView } from "./support/navigation";

const CARD = { title: "Fix it", status: "todo" as const, note: "Old text." };

test("typing undone after an agent's change never overwrites the agent's text (0029/FR-005)", async ({
  page,
}) => {
  await openBoard(page, [CARD]);
  const cardId = await cardIdOf(page, CARD.title);
  await titleButton(page, CARD.title).click();
  const card = cardPage(page);
  await startDescription(card);
  const editor = card.getByRole("textbox", { name: "Description" });
  await page.keyboard.press("End");
  await page.keyboard.type("x");

  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", {
        note: "Agent text.",
      }),
    cardId,
  );
  await expect(card.getByText("Changed by Lead")).toBeVisible();
  await page.keyboard.press("Backspace");
  await expect(editor).toHaveText("Agent text.");

  await page.keyboard.press("End");
  await page.keyboard.type(" Mine.");
  await descriptionOf(card)
    .getByRole("button", { name: "Save", exact: true })
    .click();
  await expect
    .poll(async () => (await keptCards(page))[0].note)
    .toBe("Agent text. Mine.");
});

test("a comment whose answer comes after a view change shows once and leaves no draft", async ({
  page,
}) => {
  await openBoard(page, [CARD]);
  await titleButton(page, CARD.title).click();
  const card = cardPage(page);
  const box = card.getByRole("textbox", { name: "Add a comment" });
  await box.click();
  await page.keyboard.type("Posted once.");
  await page.evaluate(() => window.__mockCore.board.delayNext(1500));
  await card.getByRole("button", { name: "Comment", exact: true }).click();

  await openView(page, "Organization");
  await openView(page, "Tasks");

  await expect(card.locator("[data-part='comment']")).toHaveCount(1);
  await expect(box).toHaveText("");
  await card.getByRole("button", { name: "Close" }).click();
  await expect(cardPage(page)).toHaveCount(0);
});

test("a comment edit whose answer comes after a view change ends with the new text", async ({
  page,
}) => {
  await openBoard(page, [{ ...CARD, comments: [{ text: "First words." }] }]);
  await titleButton(page, CARD.title).click();
  const card = cardPage(page);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  const box = card.getByRole("textbox", { name: "Edit the comment" });
  await expect(box).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.type(" More.");
  await page.evaluate(() => window.__mockCore.board.delayNext(1500));
  await card.getByRole("button", { name: "Save", exact: true }).click();

  await openView(page, "Organization");
  await openView(page, "Tasks");

  await expect(card.locator("[data-part='comment-text']")).toHaveText(
    "First words. More.",
  );
  await expect(box).toHaveCount(0);
});
