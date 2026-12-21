// SPDX-License-Identifier: AGPL-3.0-or-later

// Comments in the card page (0090/FR-007, SC-005 comment row, SC-007) in the
// browser on the mock core: the author line outside the text, own edit and
// delete, the delete of an agent comment after a question, the cap and the
// empty states, the announcement of the person's own comment, and that no
// text of a comment makes the window run or load anything.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { fromMarkdown } from "mdast-util-from-markdown";
import { hostileTexts } from "../src/modules/board/models/fixtures/hostile-texts";
import {
  announcements,
  cardIdOf,
  openBoard,
  recordAnnouncements,
  sentFields,
  titleButton,
} from "./support/board-page";

const TITLE = "Plan the notes";
const HOSTILE_FLAG = "__hostileRan";
const LIVE_UPDATE_LIMIT_MS = 2_000;
const COMMENT_CAP = 500;
const MAX_CHARACTERS = 4000;
const LINK_PARTS = "a[href], .blocked-link, :text-matches('open the')";
const FORBIDDEN_ELEMENTS = "script, iframe, object, embed, link, img[src]";
const OWN_FIRST = { text: "My first note" };
const AGENT_NOTE = { text: "Tests pass on my branch.", authorName: "Ada" };
const LOOKS_LIKE_AUTHOR = "You, 5 minutes ago\nthe second line";

const pageOf = (page: Page): Locator => page.getByRole("dialog");
const boxOf = (card: Locator): Locator =>
  card.getByRole("textbox", { name: "Add a comment" });
const itemsOf = (card: Locator): Locator =>
  card.locator("[data-part='comment']");

async function openCard(
  page: Page,
  comments: { text: string; authorName?: string }[] = [],
  extra: Record<string, unknown> = {},
): Promise<Locator> {
  await openBoard(page, [{ title: TITLE, status: "todo", comments, ...extra }]);
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeEnabled();
  return card;
}

async function typeIn(box: Locator, text: string): Promise<void> {
  await box.click();
  await box.page().keyboard.type(text);
}

async function post(card: Locator, text: string): Promise<void> {
  await typeIn(boxOf(card), text);
  await card.getByRole("button", { name: "Post comment" }).click();
}

async function pasteInto(
  editor: Locator,
  flavours: Record<string, string>,
): Promise<void> {
  await editor.evaluate((element, texts) => {
    const data = new DataTransfer();
    for (const [type, text] of Object.entries(texts)) data.setData(type, text);
    element.dispatchEvent(
      new ClipboardEvent("paste", {
        clipboardData: data,
        bubbles: true,
        cancelable: true,
      }),
    );
  }, flavours);
}

const keptComments = (page: Page, cardId: string) =>
  page.evaluate((id) => window.__mockCore.board.comments(id), cardId);

function recordOutsideRequests(page: Page): string[] {
  const outside: string[] = [];
  page.on("request", (request) => {
    const url = request.url();
    const isOwn = url.startsWith("http://localhost:4173/");
    if (!isOwn && !url.startsWith("data:")) outside.push(url);
  });
  return outside;
}

/** A click, a Ctrl+click, and a middle click of each link-like part. A real
 * middle click pastes the system's primary selection on Linux, so that event
 * is sent as it is. */
async function useAllLinks(area: Locator): Promise<void> {
  for (const target of await area.locator(LINK_PARTS).all()) {
    await target.click();
    await target.click({ modifiers: ["Control"] });
    await target.dispatchEvent("auxclick", { button: 1, bubbles: true });
  }
}

function htmlNodeCount(markdown: string): number {
  type Node = ReturnType<typeof fromMarkdown>;
  const count = (node: Node | Node["children"][number]): number =>
    (node.type === "html" ? 1 : 0) +
    ("children" in node
      ? node.children.reduce((sum, child) => sum + count(child), 0)
      : 0);
  return count(fromMarkdown(markdown));
}

test("a card with no comment says so and offers the box (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await expect(card.getByRole("heading", { name: "Comments" })).toBeVisible();
  await expect(card.getByText("No comments yet")).toBeVisible();
  await expect(boxOf(card)).toBeVisible();
});

test("the person posts a comment: it shows last with You and a time, and the request has no request key (0090/SC-007)", async ({
  page,
}) => {
  const card = await openCard(page, [AGENT_NOTE]);
  await post(card, "Looks good");

  const items = itemsOf(card);
  await expect(items).toHaveCount(2);
  await expect(items.last().locator("[data-part='author-line']")).toContainText(
    "You",
  );
  await expect(items.last().locator("time")).toBeVisible();
  await expect(items.last().locator("[data-part='comment-text']")).toHaveText(
    "Looks good",
  );
  expect(await sentFields(page, "board.comment.add")).toEqual([
    { card_id: await cardIdOf(page, TITLE), text: "Looks good" },
  ]);
  await expect(card.getByText("No comments yet")).toHaveCount(0);
});

test("the box empties after a kept post and the comment count of the card rises (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await post(card, "One");
  await expect(itemsOf(card)).toHaveCount(1);
  await expect(boxOf(card)).toHaveText("");
  await card.getByRole("button", { name: "Close" }).first().click();
  await expect(
    page.getByText("1 comment", { exact: true }).first(),
  ).toBeVisible();
});

test("the person's own comment is announced once in its window (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await recordAnnouncements(page);
  await post(card, "Hello");
  await expect(itemsOf(card)).toHaveCount(1);
  // The event of the office arrives after the answer and says nothing.
  await page.waitForTimeout(300);
  const heard = (await announcements(page)).filter((text) =>
    text.startsWith("Comment added"),
  );
  expect(heard).toEqual([`Comment added to ${TITLE}`]);
});

test("a comment of an agent shows in the open page within 2 seconds, with its author, and is not announced (0090/SC-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await recordAnnouncements(page);
  const cardId = await cardIdOf(page, TITLE);
  await page.evaluate(
    (id) =>
      window.__mockCore.board.commentAsAgent(id, "Ada", "Done on my side"),
    cardId,
  );
  const item = itemsOf(card).first();
  await expect(item).toContainText("Ada", { timeout: LIVE_UPDATE_LIMIT_MS });
  await expect(item).toContainText("Done on my side");
  expect(
    (await announcements(page)).filter((text) => text.includes("Comment")),
  ).toEqual([]);
});

test("a comment of the person in another window shows in the open page (0090/SC-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  const cardId = await cardIdOf(page, TITLE);
  await page.evaluate(
    (id) =>
      window.__mockCore.board.commentElsewhere(id, "From the other window"),
    cardId,
  );
  await expect(itemsOf(card)).toHaveCount(1, { timeout: LIVE_UPDATE_LIMIT_MS });
});

test("a text that reads like an author line shows under its real author (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [
    { text: LOOKS_LIKE_AUTHOR, authorName: "Ada" },
  ]);
  const item = itemsOf(card).first();
  await expect(item.locator("[data-part='author-line'] strong")).toHaveText(
    "Ada",
  );
  await expect(item.locator("[data-part='author-line']")).not.toContainText(
    "5 minutes ago",
  );
  await expect(item.locator("[data-part='comment-text']")).toContainText(
    "You, 5 minutes ago",
  );
});

test("the person edits their own comment and sees it marked as edited (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  const editor = card.getByRole("textbox", { name: "Edit the comment" });
  await editor.click();
  await page.keyboard.press("Control+End");
  await page.keyboard.type(" and more");
  await card.getByRole("button", { name: "Save", exact: true }).click();

  const item = itemsOf(card).first();
  await expect(item.locator("[data-part='comment-text']")).toHaveText(
    "My first note and more",
  );
  await expect(item).toContainText("(edited)");
  expect(await sentFields(page, "board.comment.edit")).toEqual([
    { comment_id: "comment-1", text: "My first note and more" },
  ]);
});

test("Cancel leaves an edit and keeps the comment as it was (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  await card.getByRole("button", { name: "Cancel" }).click();
  await expect(itemsOf(card).first()).toContainText("My first note");
  expect(await sentFields(page, "board.comment.edit")).toEqual([]);
});

test("the person deletes their own comment and Activity records it (0090/FR-007, FR-009)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST]);
  await card.getByRole("button", { name: "Delete comment by You" }).click();
  await expect(itemsOf(card)).toHaveCount(0);
  await expect(card.getByText("No comments yet")).toBeVisible();
  await expect(card.getByText("You removed your comment")).toBeVisible({
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  expect(await sentFields(page, "board.comment.delete")).toHaveLength(1);
});

test("a comment of an agent has no Edit, and its delete asks first and names the author (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [AGENT_NOTE]);
  await expect(
    card.getByRole("button", { name: "Edit comment by Ada" }),
  ).toHaveCount(0);

  await card.getByRole("button", { name: "Delete comment by Ada" }).click();
  const question = card.getByRole("group", {
    name: "Delete the comment by Ada?",
  });
  await expect(question).toBeVisible();
  await expect(question.getByRole("button", { name: "Keep" })).toBeFocused();
  expect(await sentFields(page, "board.comment.delete")).toEqual([]);

  await question.getByRole("button", { name: "Keep" }).click();
  await expect(itemsOf(card)).toHaveCount(1);

  await card.getByRole("button", { name: "Delete comment by Ada" }).click();
  await question.getByRole("button", { name: "Delete" }).click();
  await expect(itemsOf(card)).toHaveCount(0);
  await expect(card.getByText("You removed the comment by Ada")).toBeVisible({
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
});

test("a blank comment is refused with the rule named and the box stays (0090/SC-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await card.getByRole("button", { name: "Post comment" }).click();
  await expect(
    card.getByRole("alert").filter({ hasText: "blank" }),
  ).toContainText("text must not be blank");
  await expect(itemsOf(card)).toHaveCount(0);
});

test("a comment of 4,001 characters is refused with the rule named and the typed text stays (0090/SC-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  const box = boxOf(card);
  await box.click();
  await pasteInto(box, { "text/plain": "a".repeat(MAX_CHARACTERS + 1) });
  await card.getByRole("button", { name: "Post comment" }).click();
  await expect(
    card.getByRole("alert").filter({ hasText: "at most" }),
  ).toContainText(`text must have at most ${MAX_CHARACTERS} characters`);
  await expect(box).toContainText("aaaa");
  await expect(itemsOf(card)).toHaveCount(0);
});

test("a comment that gets no answer shows the reason and keeps the typed text (0028/FR-002)", async ({
  page,
}) => {
  const card = await openCard(page);
  await page.evaluate(() =>
    window.__mockCore.board.failNext("unavailable", "The server is busy."),
  );
  await post(card, "Keep me");
  await expect(
    card.getByRole("alert").filter({ hasText: "busy" }),
  ).toContainText("The comment was not posted.");
  await expect(boxOf(card)).toContainText("Keep me");
  await expect(itemsOf(card)).toHaveCount(0);
});

test("a card with 500 comments turns posting off and says why (0090/FR-007)", async ({
  page,
}) => {
  const comments = Array.from({ length: COMMENT_CAP }, (_, index) => ({
    text: `Note ${index + 1}`,
  }));
  const card = await openCard(page, comments);
  await expect(itemsOf(card)).toHaveCount(COMMENT_CAP);
  await expect(
    card.getByRole("status").filter({ hasText: "Posting is off" }),
  ).toContainText(`${COMMENT_CAP} comments`);
  await expect(card.getByRole("button", { name: "Post comment" })).toHaveCount(
    0,
  );
});

test("the delete question of a card names its comments (0090/FR-007, 0029/FR-004)", async ({
  page,
}) => {
  const card = await openCard(page, [
    { text: "one" },
    { text: "two", authorName: "Ada" },
    { text: "three" },
  ]);
  await card.getByRole("button", { name: "Delete", exact: true }).click();
  const question = page.getByRole("dialog", { name: `Delete ${TITLE}?` });
  await expect(question).toContainText(`Delete ${TITLE}?`);
  await expect(question).toContainText("3 comments");
});

test("a card with no comment names none in its delete question (0029/FR-004)", async ({
  page,
}) => {
  const card = await openCard(page);
  await card.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(
    page.getByRole("dialog", { name: `Delete ${TITLE}?` }),
  ).not.toContainText("comment");
});

for (const [index, text] of hostileTexts.entries()) {
  test(`hostile text ${index + 1} as a comment runs nothing and loads nothing in the list and in the compact editor (0090/SC-005)`, async ({
    page,
  }) => {
    const outside = recordOutsideRequests(page);
    const card = await openCard(page, [{ text, authorName: "Ada" }, { text }]);
    const list = card.locator("[data-part='comment-text']");

    await expect(list.first()).toContainText("Before");
    await expect(list.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );

    await card.getByRole("button", { name: "Edit comment by You" }).click();
    const editor = card.getByRole("textbox", { name: "Edit the comment" });
    await expect(editor).toContainText("Before");
    await expect(editor.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    await expect(editor.locator("a[href]")).toHaveCount(0);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );
    expect(outside).toEqual([]);
  });

  test(`the links of hostile text ${index + 1} in a comment leave the window on its page on a click, a Ctrl+click, and a middle click (0090/SC-005)`, async ({
    page,
  }) => {
    const card = await openCard(page, [{ text }, { text, authorName: "Ada" }]);
    const pageUrl = page.url();

    await useAllLinks(card.locator("[data-part='comment-text']"));
    await card.getByRole("button", { name: "Edit comment by You" }).click();
    await useAllLinks(card.getByRole("textbox", { name: "Edit the comment" }));

    expect(page.url()).toBe(pageUrl);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );
    const opened = await page.evaluate(() =>
      window.__mockCore.calls
        .filter((call) => call.command === "open_body_link")
        .map((call) => String(call.args.address)),
    );
    expect(opened.filter((address) => !address.startsWith("https://"))).toEqual(
      [],
    );
  });

  test(`a paste of hostile text ${index + 1} as HTML into the comment box keeps no HTML element (0090/SC-005)`, async ({
    page,
  }) => {
    const outside = recordOutsideRequests(page);
    const card = await openCard(page);
    const box = boxOf(card);

    await box.click();
    await pasteInto(box, { "text/html": text });
    await expect(box.locator(FORBIDDEN_ELEMENTS)).toHaveCount(0);
    await card.getByRole("button", { name: "Post comment" }).click();
    await expect(itemsOf(card)).toHaveCount(1);

    const [kept] = await keptComments(page, await cardIdOf(page, TITLE));
    expect(htmlNodeCount(kept.text)).toBe(0);
    expect(await page.evaluate((flag) => flag in window, HOSTILE_FLAG)).toBe(
      false,
    );
    expect(outside).toEqual([]);
  });
}
