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
import { PREVIEW_URL } from "./support/preview-address";
import { agent } from "./support/window-fixtures";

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
    const isOwn = url.startsWith(`${PREVIEW_URL}/`);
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

const deleteElsewhere = (page: Page, commentId: string): Promise<void> =>
  page.evaluate(
    (id) => window.__mockCore.board.deleteCommentElsewhere(id),
    commentId,
  );

test("a comment that another window deletes during an edit keeps the typed text, which can be posted (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST, AGENT_NOTE]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  await typeIn(
    card.getByRole("textbox", { name: "Edit the comment" }),
    "typed: ",
  );

  await deleteElsewhere(page, "comment-1");

  const kept = itemsOf(card).first();
  await expect(kept).toContainText("This comment was deleted.");
  await expect(
    kept.getByRole("textbox", { name: "Edit the comment" }),
  ).toContainText("typed: ");
  await card.getByRole("button", { name: "Close" }).first().click();
  await expect(card.getByText(DISCARD_QUESTION)).toBeVisible();
  await card.getByRole("button", { name: "Keep editing" }).click();

  await kept.getByRole("button", { name: "Post as a new comment" }).click();

  await expect(itemsOf(card)).toHaveCount(2);
  await expect(itemsOf(card).last()).toContainText("typed: ");
  await expect(card.getByText("This comment was deleted.")).toHaveCount(0);
  await expect(boxOf(card)).toBeFocused();
  expect(await sentFields(page, "board.comment.edit")).toHaveLength(0);
});

test("a comment that another window deletes during an edit with nothing typed leaves the page (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST, AGENT_NOTE]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();

  await deleteElsewhere(page, "comment-1");

  await expect(itemsOf(card)).toHaveCount(1);
  await expect(card.getByText("This comment was deleted.")).toHaveCount(0);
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

test("a post with the keyboard keeps the focus in the comment box (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await typeIn(boxOf(card), "Keyboard note");
  await page.keyboard.press("Tab");
  await expect(
    card.getByRole("button", { name: "Post comment" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(itemsOf(card)).toHaveCount(1);
  await expect(boxOf(card)).toBeFocused();
});

test("a post with the mouse keeps the focus in the comment box (0090/FR-007)", async ({
  page,
}) => {
  const card = await openCard(page);
  await post(card, "Mouse note");
  await expect(itemsOf(card)).toHaveCount(1);
  await expect(boxOf(card)).toBeFocused();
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
  await expect(
    card.getByRole("button", { name: "Post comment" }),
  ).toBeDisabled();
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

const DISCARD_QUESTION = "Discard your changes?";
const DELAY_MS = 600;
const ARCHIVED_ARLO = {
  ...agent("agent-arlo", "Arlo", "stopped", { command: "codex" }),
  archive: {
    at: Date.UTC(2026, 11, 12),
    by: "user",
    set_id: "set-arlo",
    last_place: {
      role: null,
      parent_id: null,
      parent_name: null,
      team_id: null,
      team_name: null,
      project_id: null,
    },
  },
};

test("a typed comment is not lost on Escape, Close, or Edit without the discard question (review 1)", async ({
  page,
}) => {
  const card = await openCard(page);
  await typeIn(boxOf(card), "Half written");

  // The editor keeps the Escape key for itself, so the key is pressed with
  // the focus on the title.
  await card.getByRole("heading", { level: 2 }).focus();
  await page.keyboard.press("Escape");
  await expect(card.getByText(DISCARD_QUESTION)).toBeVisible();
  await card.getByRole("button", { name: "Keep editing" }).click();
  await expect(card.getByText(DISCARD_QUESTION)).toHaveCount(0);
  await expect(boxOf(card)).toContainText("Half written");

  await card.getByRole("button", { name: "Edit", exact: true }).click();
  await expect(card.getByText(DISCARD_QUESTION)).toBeVisible();
  await card.getByRole("button", { name: "Keep editing" }).click();

  await card.getByRole("button", { name: "Close" }).first().click();
  await expect(card.getByText(DISCARD_QUESTION)).toBeVisible();
  await card.getByRole("button", { name: "Discard" }).click();
  await expect(pageOf(page)).toHaveCount(0);
});

test("the discard question after Edit opens the editor, and an empty or untouched box asks nothing (review 1)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
  await page.keyboard.type(" more");
  await card.getByRole("button", { name: "Close" }).first().click();
  await expect(card.getByText(DISCARD_QUESTION)).toBeVisible();
  await card.getByRole("button", { name: "Discard" }).click();
  await expect(pageOf(page)).toHaveCount(0);

  await titleButton(page, TITLE).click();
  const reopened = pageOf(page);
  await expect(itemsOf(reopened)).toHaveCount(1);
  await reopened.getByRole("button", { name: "Edit", exact: true }).click();
  await expect(reopened.getByRole("textbox", { name: "Title" })).toBeVisible();
});

test("a page read that is slower than a comment event keeps the comment (review 2)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const cardId = await cardIdOf(page, TITLE);
  await page.evaluate(
    (ms) => window.__mockCore.board.delayGetNext(ms),
    DELAY_MS,
  );
  await titleButton(page, TITLE).click();
  const card = pageOf(page);
  await page.evaluate(
    (id) => window.__mockCore.board.commentAsAgent(id, "Ada", "Arrived early"),
    cardId,
  );
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeEnabled();
  await expect(itemsOf(card)).toHaveCount(1);
  await expect(itemsOf(card).first()).toContainText("Arrived early");
});

test("focus moves to a sensible control after each comment action (review 3)", async ({
  page,
}) => {
  const card = await openCard(page, [
    { text: "first" },
    { text: "second", authorName: "Ada" },
    { text: "third" },
  ]);
  const edit = card.getByRole("button", { name: "Edit comment by You" });

  await edit.first().click();
  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
  await card.getByRole("button", { name: "Cancel" }).click();
  await expect(edit.first()).toBeFocused();

  await edit.first().click();
  await page.keyboard.type("!");
  await card.getByRole("button", { name: "Save", exact: true }).click();
  await expect(edit.first()).toBeFocused();

  await card.getByRole("button", { name: "Delete comment by Ada" }).click();
  await card.getByRole("button", { name: "Keep" }).click();
  await expect(
    card.getByRole("button", { name: "Delete comment by Ada" }),
  ).toBeFocused();

  await card.getByRole("button", { name: "Delete comment by Ada" }).click();
  await card.getByRole("group").getByRole("button", { name: "Delete" }).click();
  await expect(itemsOf(card)).toHaveCount(2);
  await expect(edit.last()).toBeFocused();

  await card
    .getByRole("button", { name: "Delete comment by You" })
    .last()
    .click();
  await expect(edit.first()).toBeFocused();
  await card.getByRole("button", { name: "Delete comment by You" }).click();
  await expect(boxOf(card)).toBeFocused();
});

test("a live comment that reaches the cap keeps the typed draft and turns only Post off (review 4)", async ({
  page,
}) => {
  const comments = Array.from({ length: COMMENT_CAP - 1 }, () => ({
    text: "n",
  }));
  const card = await openCard(page, comments);
  await typeIn(boxOf(card), "Still here");
  await page.evaluate(
    (id) => window.__mockCore.board.commentElsewhere(id, "the last one"),
    await cardIdOf(page, TITLE),
  );
  await expect(itemsOf(card)).toHaveCount(COMMENT_CAP);
  await expect(boxOf(card)).toContainText("Still here");
  await expect(
    card.getByRole("button", { name: "Post comment" }),
  ).toBeDisabled();
  await expect(card.getByText("Posting is off")).toBeVisible();
});

test("the editor is read-only while a post is sent, so typed text is not dropped (review 5)", async ({
  page,
}) => {
  const card = await openCard(page);
  await page.evaluate(() => window.__mockCore.board.delayNext(800));
  await post(card, "Sent text");
  await expect(boxOf(card)).toHaveAttribute("contenteditable", "false");
  await expect(itemsOf(card)).toHaveCount(1);
  await expect(boxOf(card)).toHaveAttribute("contenteditable", "true");
  await expect(boxOf(card)).toHaveText("");
});

test("saving an unchanged edit sends nothing and does not mark the comment edited (review 6)", async ({
  page,
}) => {
  const card = await openCard(page, [OWN_FIRST]);
  await card.getByRole("button", { name: "Edit comment by You" }).click();
  await card.getByRole("button", { name: "Save", exact: true }).click();
  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toHaveCount(0);
  await expect(itemsOf(card).first()).not.toContainText("(edited)");
  expect(await sentFields(page, "board.comment.edit")).toEqual([]);
});

test("Activity names an archived assignee as the Assignee row does (review 8)", async ({
  page,
}) => {
  await openBoard(
    page,
    [
      {
        title: TITLE,
        status: "todo",
        assigneeId: "agent-arlo",
        activity: [{ kind: "assignee", newValue: "agent-arlo" }],
      },
    ],
    { archivedAgents: [ARCHIVED_ARLO] },
  );
  await titleButton(page, TITLE).click();
  await expect(
    pageOf(page).getByText("from No assignee to Arlo (archived)"),
  ).toBeVisible();
});
