// SPDX-License-Identifier: AGPL-3.0-or-later

// Writing in place on the card page: nothing typed is lost, and nothing of
// another is overwritten (0104).

import { expect, test, type Page } from "@playwright/test";
import {
  cardIdOf,
  cardPage,
  descriptionOf,
  keptCards,
  leaveQuestion,
  openBoard,
  sentFields,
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

// SC-007: the three ways out of a conflict.
const conflictOn = async (page: Page) => {
  await openBoard(page, [CARD]);
  const cardId = await cardIdOf(page, CARD.title);
  await titleButton(page, CARD.title).click();
  const card = cardPage(page);
  await startDescription(card);
  await page.keyboard.press("End");
  await page.keyboard.type(" Mine.");
  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", {
        note: "Agent text.",
      }),
    cardId,
  );
  await descriptionOf(card)
    .getByRole("button", { name: "Save", exact: true })
    .click();
  await expect(card.getByText("The description now:")).toBeVisible();
  expect((await keptCards(page))[0].note).toBe("Agent text.");
  return card;
};

test("Save mine over it keeps the person's description (SC-007)", async ({
  page,
}) => {
  const card = await conflictOn(page);

  await card.getByRole("button", { name: "Save mine over it" }).click();

  await expect
    .poll(async () => (await keptCards(page))[0].note)
    .toBe("Old text. Mine.");
});

test("Take theirs shows the agent's text and sends nothing (SC-007)", async ({
  page,
}) => {
  const card = await conflictOn(page);
  const sent = (await sentFields(page, "board.update")).length;

  await card.getByRole("button", { name: "Take theirs" }).click();

  await expect(card.getByRole("textbox", { name: "Description" })).toHaveText(
    "Agent text.",
  );
  expect(await sentFields(page, "board.update")).toHaveLength(sent);
});

test("Copy mine puts the typed text on the clipboard and keeps the choice (SC-007)", async ({
  page,
}) => {
  const card = await conflictOn(page);

  await card.getByRole("button", { name: "Copy mine" }).click();

  await expect
    .poll(() => page.evaluate(() => window.__mockCore.readClipboard()))
    .toBe("Old text. Mine.");
  await expect(card.getByRole("button", { name: "Take theirs" })).toBeVisible();
});

test("a save with no answer keeps the card, the text, and asks before another card (SC-006)", async ({
  page,
}) => {
  await openBoard(page, [CARD, { title: "Other", status: "todo" }]);
  await titleButton(page, CARD.title).click();
  const card = cardPage(page);
  await startDescription(card);
  await page.keyboard.press("End");
  await page.keyboard.type(" Mine.");
  await page.evaluate(() => window.__mockCore.board.hangNext());

  await titleButton(page, "Other").click();

  await expect(leaveQuestion(page)).toBeVisible();
  await page.getByRole("button", { name: "Keep writing" }).click();
  await expect(cardPage(page, CARD.title)).toBeVisible();
  await expect(card.getByRole("textbox", { name: "Description" })).toHaveText(
    "Old text. Mine.",
  );
  await expect(card.getByRole("button", { name: "Try again" })).toBeVisible();
});
