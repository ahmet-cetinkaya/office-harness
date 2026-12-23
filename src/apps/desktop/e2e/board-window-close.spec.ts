// SPDX-License-Identifier: AGPL-3.0-or-later

// A close of the app window while the card page holds typed text (0104/FR-010).

import { expect, test, type Page } from "@playwright/test";
import {
  cardPage,
  keptCards,
  leaveQuestion,
  openBoard,
  startDescription,
  titleButton,
  titleOf,
} from "./support/board-page";
import { openView } from "./support/navigation";

const CARD = { title: "Fix it", status: "todo" as const, note: "Old text." };
const PARTS = ["title", "description", "new comment", "comment edit"] as const;

const shell = (page: Page) =>
  page.evaluate(() => window.__mockCore.appWindow.state());
const requestClose = (page: Page) =>
  page.evaluate(() => window.__mockCore.appWindow.requestClose());

async function openCard(page: Page) {
  await openBoard(page, [{ ...CARD, comments: [{ text: "First words." }] }]);
  await titleButton(page, CARD.title).click();
  return cardPage(page);
}

async function type(page: Page, part: (typeof PARTS)[number]): Promise<void> {
  const card = cardPage(page);
  if (part === "title") await titleOf(card).press("Enter");
  else if (part === "description") await startDescription(card);
  else if (part === "new comment") {
    await card.getByRole("textbox", { name: "Add a comment" }).click();
  } else {
    await card.getByRole("button", { name: "Edit comment by You" }).click();
    await expect(
      card.getByRole("textbox", { name: "Edit the comment" }),
    ).toBeFocused();
  }
  await page.keyboard.press("End");
  await page.keyboard.type(" typed");
}

for (const part of PARTS) {
  test(`a close with an unsaved ${part} asks first (SC-008)`, async ({
    page,
  }) => {
    await openCard(page);
    await type(page, part);
    await expect
      .poll(async () => (await shell(page)).hasUnsavedText)
      .toBe(true);

    await requestClose(page);

    await expect(leaveQuestion(page)).toBeVisible();
    expect(await shell(page)).toMatchObject({ confirmations: 1, closes: 0 });
    await page.getByRole("button", { name: "Discard" }).click();
    await expect.poll(async () => (await shell(page)).closes).toBe(1);
    expect((await keptCards(page))[0]).toMatchObject({
      title: CARD.title,
      note: CARD.note,
    });
  });
}

test("Keep writing goes back to the typed title and saves nothing", async ({
  page,
}) => {
  const card = await openCard(page);
  await type(page, "title");

  await requestClose(page);
  await page.getByRole("button", { name: "Keep writing" }).click();

  const field = card.getByRole("textbox", { name: "Title" });
  await expect(field).toBeFocused();
  await expect(field).toHaveValue(`${CARD.title} typed`);
  expect((await keptCards(page))[0].title).toBe(CARD.title);
});

test("a close with nothing unsaved asks nothing", async ({ page }) => {
  await openCard(page);

  await requestClose(page);

  await expect(leaveQuestion(page)).toHaveCount(0);
  expect(await shell(page)).toMatchObject({ confirmations: 0, closes: 1 });
});

test("Save and close keeps the description and then closes", async ({
  page,
}) => {
  await openCard(page);
  await type(page, "description");

  await requestClose(page);
  expect((await keptCards(page))[0].note).toBe("Old text.");
  await page.getByRole("button", { name: "Save and close" }).click();

  await expect.poll(async () => (await shell(page)).closes).toBe(1);
  expect((await keptCards(page))[0].note).toBe("Old text. typed");
});

test("from another view the question shows, and Keep writing goes back to the text", async ({
  page,
}) => {
  const card = await openCard(page);
  await type(page, "new comment");
  await openView(page, "Organization");

  await requestClose(page);
  await expect(leaveQuestion(page)).toContainText(CARD.title);
  await page.getByRole("button", { name: "Keep writing" }).click();

  await expect(
    card.getByRole("textbox", { name: "Add a comment" }),
  ).toBeFocused();
  expect((await shell(page)).closes).toBe(0);
});

test("with the connection lost the question shows, and a save with no answer keeps it usable", async ({
  page,
}) => {
  await openCard(page);
  await type(page, "description");
  await page.evaluate(() => window.__mockCore.board.hangNext());
  await page.evaluate(() =>
    window.__mockCore.push({ status: "not_reachable" }),
  );

  await requestClose(page);
  await expect(leaveQuestion(page)).toBeVisible();
  await page.getByRole("button", { name: "Save and close" }).click();

  // The answer does not come: the question returns and the window stays.
  await expect(leaveQuestion(page)).toBeVisible({ timeout: 5_000 });
  await expect(
    page.getByRole("button", { name: "Keep writing" }),
  ).toBeEnabled();
  expect((await shell(page)).closes).toBe(0);
});
