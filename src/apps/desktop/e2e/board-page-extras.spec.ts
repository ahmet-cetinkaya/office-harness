// SPDX-License-Identifier: AGPL-3.0-or-later

// The page extras (0090/FR-013 to FR-016, SC-011, SC-014) in the browser on
// the mock core, with the keyboard alone: the arrow keys on the board, the
// next and the previous card in the page, and the fields that change in their
// place.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  ADA,
  BOB,
  cardIdOf,
  chooseAction,
  expectNoSeriousViolations,
  keptCards,
  openBoard,
  sentFields,
  titleButton,
  type Status,
} from "./support/board-page";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const COLUMNS: Status[] = ["todo", "doing", "blocked"];
const CARDS_PER_COLUMN = 5;
const BOARD = COLUMNS.flatMap((status) =>
  Array.from({ length: CARDS_PER_COLUMN }, (_, index) => ({
    title: `${status} ${index + 1}`,
    status,
  })),
);
const TITLE = "Plan the notes";
const UPDATE = "board.update";
const SLOW_ANSWER_MS = 500;

const pageOf = (page: Page): Locator => page.getByRole("dialog");

async function openCard(page: Page, title: string): Promise<Locator> {
  await titleButton(page, title).focus();
  await page.keyboard.press("Enter");
  const card = pageOf(page);
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeEnabled();
  return card;
}

async function choose(field: Locator, option: string): Promise<void> {
  const page = field.page();
  await field.focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("option", { name: option })).toBeVisible();
  await page.keyboard.type(option);
  await page.keyboard.press("Enter");
}

const rowField = (card: Locator, index: number): Locator =>
  card.locator("dd").nth(index).locator("button");

test("the arrow keys, Home, and End walk a board of 3 columns with 5 cards each (0090/SC-014)", async ({
  page,
}) => {
  await openBoard(page, BOARD);
  await titleButton(page, "todo 2").focus();

  for (const [key, focused] of [
    ["ArrowDown", "todo 3"],
    ["ArrowUp", "todo 2"],
    ["ArrowRight", "doing 2"],
    ["End", "doing 5"],
    ["ArrowRight", "blocked 5"],
    ["Home", "blocked 1"],
    ["ArrowLeft", "doing 1"],
    ["ArrowUp", "doing 1"],
  ] as const) {
    await page.keyboard.press(key);
    await expect(titleButton(page, focused), key).toBeFocused();
  }
  // The keys that move a card stay as they were (0090/PB-6).
  await page.keyboard.press("Alt+ArrowLeft");
  await expect
    .poll(
      async () =>
        (await keptCards(page)).find((card) => card.title === "doing 1")
          ?.status,
    )
    .toBe("todo");
  await expect(titleButton(page, "doing 1")).toBeFocused();
});

test("walking to a card below the window scrolls the board, not the whole window (0090/FR-016)", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 480 });
  await openBoard(page, BOARD);
  await titleButton(page, "todo 1").focus();

  await page.keyboard.press("End");

  await expect(titleButton(page, "todo 5")).toBeInViewport({ ratio: 1 });
  // Focus scrolls every box that can scroll, and the shell must not be one.
  const shellOffset = await page.locator("main").evaluate((main) => {
    const shell = main.closest(".h-dvh");
    if (shell === null) return null;
    shell.scrollTop = shell.scrollHeight;
    return shell.scrollTop;
  });
  expect(shellOffset).toBe(0);
});

test("Alt+PageDown and Alt+PageUp show the next and the previous card, and closing focuses it (0090/SC-014)", async ({
  page,
}) => {
  await openBoard(page, BOARD);
  await openCard(page, "doing 1");
  const shows = (title: string) =>
    expect(
      page.getByRole("dialog", { name: title, exact: true }),
    ).toBeVisible();

  await page.keyboard.press("Alt+PageUp");
  await shows("doing 1");
  await page.keyboard.press("Alt+PageDown");
  await shows("doing 2");
  await page.keyboard.press("Alt+PageDown");
  await shows("doing 3");
  await page.keyboard.press("Alt+PageUp");
  await shows("doing 2");
  await page.keyboard.press("Escape");

  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "doing 2")).toBeFocused();
});

test("the page asks before the next card drops a typed title (0090/FR-016)", async ({
  page,
}) => {
  await openBoard(page, BOARD);
  const card = await openCard(page, "doing 1");
  await card.getByRole("button", { name: "Change title" }).press("Enter");
  await page.keyboard.type("typed");

  await page.keyboard.press("Alt+PageDown");
  await expect(card.getByText("Discard your changes?")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(card.getByLabel("Title")).toHaveValue("typed");
  await expect(card.getByLabel("Title")).toBeFocused();

  await page.keyboard.press("Alt+PageDown");
  await card.getByRole("button", { name: "Discard" }).press("Enter");
  await expect(
    page.getByRole("dialog", { name: "doing 2", exact: true }),
  ).toBeVisible();
  expect(await sentFields(page, UPDATE)).toHaveLength(0);
});

test("Status, Assignee, and Project change in their rows, each as one change (0090/SC-011)", async ({
  page,
}) => {
  await openBoard(
    page,
    [{ title: TITLE, status: "todo", assigneeId: ADA.id }],
    { projects: [DOCS] },
  );
  const card = await openCard(page, TITLE);

  await choose(rowField(card, 0), "Blocked");
  await expect(rowField(card, 0)).toHaveText("Blocked");
  await choose(rowField(card, 1), "Bob");
  await expect(rowField(card, 1)).toHaveText("Bob");
  await choose(rowField(card, 2), "Docs");
  await expect(rowField(card, 2)).toHaveText("Docs");

  await expect.poll(() => sentFields(page, UPDATE)).toHaveLength(3);
  const sent = await sentFields(page, UPDATE);
  expect(sent[0]).toMatchObject({ status: "blocked" });
  expect(sent[1]).toMatchObject({ assignee_id: BOB.id });
  expect(sent[2]).toMatchObject({ project_id: DOCS.id });
  for (const fields of sent) expect(fields).not.toHaveProperty("note");
  expect(sent[1]).not.toHaveProperty("status");
});

test("Escape on the list of a row keeps the value and the page open (0090/FR-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);

  await rowField(card, 0).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("option", { name: "Done" })).toBeVisible();
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");

  await expect(page.getByRole("option")).toHaveCount(0);
  await expect(card).toBeVisible();
  await expect(rowField(card, 0)).toHaveText("To do");
  await expect(rowField(card, 0)).toBeFocused();
  expect(await sentFields(page, UPDATE)).toHaveLength(0);
});

test("a row goes back to the kept value when the change is refused (0090/FR-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  await page.evaluate(() =>
    window.__mockCore.board.failNext("internal", "the disk is busy"),
  );

  await choose(rowField(card, 0), "Done");

  await expect(card.getByText("The card was not saved.")).toBeVisible();
  await expect(rowField(card, 0)).toHaveText("To do");
});

test("the title changes in its place: Enter keeps it and Escape restores it (0090/FR-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const cardId = await cardIdOf(page, TITLE);
  const card = await openCard(page, TITLE);
  const change = card.getByRole("button", { name: "Change title" });

  await change.press("Enter");
  await expect(card.getByLabel("Title")).toBeFocused();
  await page.keyboard.type("Not kept");
  await page.keyboard.press("Escape");
  await expect(change).toBeFocused();
  await expect(
    page.getByRole("dialog", { name: TITLE, exact: true }),
  ).toBeVisible();
  expect(await sentFields(page, UPDATE)).toHaveLength(0);

  await change.press("Enter");
  await page.keyboard.type("Kept title");
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("dialog", { name: "Kept title", exact: true }),
  ).toBeVisible();
  await expect(change).toBeFocused();
  const kept = (await keptCards(page)).find((row) => row.id === cardId);
  expect(kept?.title).toBe("Kept title");

  await change.press("Enter");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Enter");
  await expect(
    card.getByRole("listitem").filter({ hasText: "title must not be blank" }),
  ).toBeVisible();
  await expect(card.getByLabel("Title")).toBeFocused();
});

const editorOf = (card: Locator): Locator =>
  card.getByRole("textbox", { name: "Description" });
const commentBoxOf = (card: Locator): Locator =>
  card.getByRole("textbox", { name: "Add a comment" });
const questionOf = (card: Locator): Locator =>
  card.getByText("Discard your changes?");

async function typeTitle(card: Locator, text: string): Promise<void> {
  await card.getByRole("button", { name: "Change title" }).press("Enter");
  await expect(card.getByLabel("Title")).toBeFocused();
  await card.page().keyboard.type(text);
}

async function typeComment(card: Locator, text: string): Promise<void> {
  await card.getByRole("textbox", { name: "Add a comment" }).focus();
  await card.page().keyboard.type(text);
}

for (const [what, type] of [
  ["title", typeTitle],
  ["comment", typeComment],
] as const) {
  test(`Delete in the page asks before a typed ${what} is lost (0090/FR-003)`, async ({
    page,
  }) => {
    await openBoard(page, [{ title: TITLE, status: "todo" }]);
    const card = await openCard(page, TITLE);
    await type(card, "typed text");
    const remove = card.getByRole("button", { name: "Delete", exact: true });

    await remove.press("Enter");
    await expect(questionOf(card)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(questionOf(card)).toHaveCount(0);
    if (what === "title") {
      await expect(card.getByLabel("Title")).toHaveValue("typed text");
    } else await expect(commentBoxOf(card)).toHaveText("typed text");

    await remove.press("Enter");
    await card.getByRole("button", { name: "Discard" }).press("Enter");
    await expect(
      page.getByRole("dialog", { name: `Delete ${TITLE}?` }),
    ).toBeVisible();
    expect(await keptCards(page)).toHaveLength(1);
  });
}

test("a card deleted elsewhere keeps the typed title and comment for Copy text, and asks before it closes (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: TITLE, status: "todo", note: "The body." },
    { title: "Next", status: "todo" },
  ]);
  const cardId = await cardIdOf(page, TITLE);
  const card = await openCard(page, TITLE);
  await typeComment(card, "typed comment");
  await typeTitle(card, "typed title");
  await page.evaluate(
    (id) => window.__mockCore.board.deleteElsewhere(id),
    cardId,
  );
  await expect(card.getByText("This task was deleted.")).toBeVisible();

  await page.keyboard.press("Escape");
  await expect(questionOf(card)).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(questionOf(card)).toHaveCount(0);
  const copy = card.getByRole("button", { name: "Copy text" });
  await expect(copy).toBeFocused();
  await card.getByRole("button", { name: "Close" }).first().click();
  await expect(questionOf(card)).toBeVisible();
  await card.getByRole("button", { name: "Keep the text" }).click();

  await copy.press("Enter");
  await expect(card.getByText("The text is on the clipboard.")).toBeVisible();
  expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
    "typed title\n\nThe body.\n\ntyped comment",
  );
  await page.keyboard.press("Escape");
  await expect(pageOf(page)).toHaveCount(0);
});

test("Escape pressed many times never closes the page over typed text (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  await typeComment(card, "typed comment");
  await card.getByRole("heading", { level: 2 }).focus();

  // The browser may close a dialog by itself on a repeated Escape.
  for (let round = 0; round < 3; round += 1) {
    await page.keyboard.press("Escape");
    await expect(questionOf(card)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(questionOf(card)).toHaveCount(0);
    await expect(commentBoxOf(card)).toHaveText("typed comment");
  }

  // Escape on an open list closes the list only.
  await rowField(card, 0).focus();
  await page.keyboard.press("Enter");
  await expect(page.getByRole("option", { name: "Done" })).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByRole("option")).toHaveCount(0);
  await expect(questionOf(card)).toHaveCount(0);
});

test("a card deleted elsewhere under an open question closes on Discard (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, BOARD);
  const cardId = await cardIdOf(page, "doing 1");
  const card = await openCard(page, "doing 1");
  await typeTitle(card, "typed title");
  await page.keyboard.press("Alt+PageDown");
  await expect(questionOf(card)).toBeVisible();
  await page.evaluate(
    (id) => window.__mockCore.board.deleteElsewhere(id),
    cardId,
  );
  await expect(card.getByText("This task was deleted.")).toBeVisible();

  await card.getByRole("button", { name: "Discard" }).press("Enter");

  await expect(pageOf(page)).toHaveCount(0);
});

test("a status changed in its row while the title is open does not refuse the title (0090/FR-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  await typeTitle(card, "Typed title");
  await choose(rowField(card, 0), "Blocked");
  await expect(rowField(card, 0)).toHaveText("Blocked");
  await expect.poll(() => sentFields(page, UPDATE)).toHaveLength(1);

  await card.getByLabel("Title").press("Enter");

  await expect
    .poll(async () => (await keptCards(page))[0])
    .toMatchObject({ title: "Typed title", status: "blocked" });
  await expect(card.getByText("The card was not saved.")).toHaveCount(0);
});

test("a change of another window still refuses the open title after an own change (0090/FR-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const cardId = await cardIdOf(page, TITLE);
  const card = await openCard(page, TITLE);
  await typeTitle(card, "Typed title");
  await page.evaluate(
    (id) => window.__mockCore.board.moveElsewhere(id, "doing"),
    cardId,
  );
  await expect(rowField(card, 0)).toHaveText("Doing");
  await choose(rowField(card, 0), "Blocked");
  await expect(rowField(card, 0)).toHaveText("Blocked");

  await card.getByLabel("Title").press("Enter");

  await expect(card.getByText("The card was not saved.")).toBeVisible();
  await expect(card.getByLabel("Title")).toHaveValue("Typed title");
});

test("a title typed while the Edit action waits for the card is kept (0090/FR-013)", async ({
  page,
}) => {
  const SLOW_READ_MS = 1_500;
  await openBoard(page, [{ title: TITLE, status: "todo", note: "The body." }]);
  await page.evaluate(
    (ms) => window.__mockCore.board.delayGetNext(ms),
    SLOW_READ_MS,
  );
  await chooseAction(page, TITLE, "Edit");
  const card = pageOf(page);
  await typeTitle(card, "typed title");
  await expect(card.getByText("Loading the task")).toBeVisible();

  await expect(card.getByText("The body.")).toBeVisible();
  await expect(card.getByLabel("Title")).toHaveValue("typed title");
});

test("at the end of the column the page keys ask nothing (0090/FR-016)", async ({
  page,
}) => {
  await openBoard(page, BOARD);
  const card = await openCard(page, "doing 5");
  await typeTitle(card, "typed title");

  await page.keyboard.press("Alt+PageDown");
  await expect(questionOf(card)).toHaveCount(0);
  await expect(card.getByLabel("Title")).toBeFocused();

  await page.keyboard.press("Alt+PageUp");
  await expect(questionOf(card)).toBeVisible();
});

test("Edit on a second comment keeps the text typed in the first (0090/FR-007)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  for (const text of ["first", "second"]) {
    await typeComment(card, text);
    await card.getByRole("button", { name: "Post comment" }).press("Enter");
    await expect(
      card.locator("[data-part=comment]").filter({ hasText: text }),
    ).toBeVisible();
  }
  const edits = card.getByRole("button", { name: "Edit comment by You" });
  const boxes = card.getByRole("textbox", { name: "Edit the comment" });
  await edits.first().press("Enter");
  await expect(boxes.first()).toBeFocused();
  await page.keyboard.type("typed ");

  await edits.first().press("Enter");

  await expect(boxes).toHaveCount(2);
  await expect(card.getByText(/typed/)).toHaveCount(1);
});

/** Opens a card, posts one comment, and runs `whileSending` before the wait
 * for the fresh box that comes after the post. */
async function postThenMoveOn(
  page: Page,
  whileSending: (edit: Locator) => Promise<void>,
): Promise<Locator> {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  await typeComment(card, "first");
  await page.evaluate(
    (ms) => window.__mockCore.board.delayAnswerNext(ms),
    SLOW_ANSWER_MS,
  );
  await card.getByRole("button", { name: "Post comment" }).press("Enter");
  await whileSending(card.getByRole("button", { name: "Edit comment by You" }));
  const newBox = card.getByRole("textbox", { name: "Add a comment" });
  await expect(newBox).toHaveText("");
  await expect(newBox).toBeEditable();
  return card;
}

test("the fresh comment box after a slow post does not take the focus from Edit (0090/FR-007)", async ({
  page,
}) => {
  const card = await postThenMoveOn(page, (edit) => edit.focus());

  await page.keyboard.press("Enter");

  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
});

test("the comment box that is made while the person moves to Edit does not take the focus (0090/FR-007)", async ({
  page,
}) => {
  const card = await postThenMoveOn(page, (edit) =>
    // The page itself moves the focus as soon as the old box is gone, because
    // the fresh one is ready before a key of the test could arrive.
    edit.evaluate((button) => {
      const box = document.querySelector("[aria-labelledby][contenteditable]");
      new MutationObserver((_, observer) => {
        if (box?.isConnected) return;
        observer.disconnect();
        button.focus();
      }).observe(document.body, { childList: true, subtree: true });
    }),
  );

  await page.keyboard.press("Enter");

  await expect(
    card.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
});

const commentOf = (card: Locator, text: string): Locator =>
  card.locator("[data-part=comment]").filter({ hasText: text });

test("a slow save of a comment does not take the focus from Edit on another comment (0090/FR-007)", async ({
  page,
}) => {
  await openBoard(page, [
    {
      title: TITLE,
      status: "todo",
      comments: [{ text: "first" }, { text: "second" }],
    },
  ]);
  const card = await openCard(page, TITLE);
  const editBox = (comment: Locator): Locator =>
    comment.getByRole("textbox", { name: "Edit the comment" });
  const first = commentOf(card, "first");
  const second = commentOf(card, "second");
  await first.getByRole("button", { name: "Edit" }).press("Enter");
  await expect(editBox(first)).toBeFocused();
  await page.keyboard.type("typed ");
  await page.evaluate(
    (ms) => window.__mockCore.board.delayAnswerNext(ms),
    SLOW_ANSWER_MS,
  );
  await first.getByRole("button", { name: "Save" }).press("Enter");
  await second.getByRole("button", { name: "Edit" }).focus();
  await expect(editBox(first)).toHaveCount(0);

  await page.keyboard.press("Enter");

  await expect(editBox(second)).toBeFocused();
});

test("a person who comes back to the comment during a slow save keeps a focus in the list (0090/FR-007)", async ({
  page,
}) => {
  await openBoard(page, [
    {
      title: TITLE,
      status: "todo",
      comments: [{ text: "first" }, { text: "second" }],
    },
  ]);
  const card = await openCard(page, TITLE);
  const first = commentOf(card, "first");
  const edit = first.getByRole("button", { name: "Edit" });
  await edit.press("Enter");
  await expect(
    first.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
  await page.keyboard.type("typed ");
  await page.evaluate(
    (ms) => window.__mockCore.board.delayAnswerNext(ms),
    SLOW_ANSWER_MS,
  );
  await first.getByRole("button", { name: "Save" }).press("Enter");
  await commentOf(card, "second").getByRole("button", { name: "Edit" }).focus();
  await first.getByRole("button", { name: "Cancel" }).focus();

  await expect(edit).toBeFocused();
});

test("a slow delete of a comment does not take the focus from Edit on another comment (0090/FR-007)", async ({
  page,
}) => {
  await openBoard(page, [
    {
      title: TITLE,
      status: "todo",
      comments: [{ text: "first" }, { text: "second" }, { text: "third" }],
    },
  ]);
  const card = await openCard(page, TITLE);
  const third = commentOf(card, "third");
  await page.evaluate(
    (ms) => window.__mockCore.board.delayNext(ms),
    SLOW_ANSWER_MS,
  );
  await commentOf(card, "first")
    .getByRole("button", { name: "Delete" })
    .press("Enter");
  await third.getByRole("button", { name: "Edit" }).focus();
  await expect(commentOf(card, "first")).toHaveCount(0);

  await page.keyboard.press("Enter");

  await expect(
    third.getByRole("textbox", { name: "Edit the comment" }),
  ).toBeFocused();
});

const spokenChoice = (card: Locator): Locator =>
  card.locator("[data-part=active-choice]");

async function openEditor(page: Page, note = ""): Promise<Locator> {
  await openBoard(page, [{ title: TITLE, status: "todo", note }]);
  const card = await openCard(page, TITLE);
  await card.getByRole("button", { name: "Edit", exact: true }).press("Enter");
  await expect(card.getByRole("button", { name: "Bold" })).toBeEnabled();
  await editorOf(card).focus();
  return card;
}

async function saveAndRead(page: Page, card: Locator): Promise<string> {
  await card.getByRole("button", { name: "Save", exact: true }).press("Enter");
  await expect(
    card.getByRole("button", { name: "Edit", exact: true }),
  ).toBeVisible();
  return (await keptCards(page))[0].note;
}

test("the toolbar makes a word bold with the keyboard alone, and Ctrl+B does the same (0090/SC-011)", async ({
  page,
}) => {
  const card = await openEditor(page);
  const toolbar = card.getByRole("toolbar", { name: "Formatting" });
  const bold = toolbar.getByRole("button", { name: "Bold" });

  await page.keyboard.type("word");
  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Shift+Tab");
  await expect(bold).toBeFocused();
  await expect(bold).toHaveAttribute("aria-keyshortcuts", "Control+B");
  await page.keyboard.press("Enter");
  await expect(editorOf(card)).toBeFocused();
  await expect(bold).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("End");
  await page.keyboard.press("Control+B");
  await page.keyboard.type(" plain ");
  await page.keyboard.press("Control+B");
  await page.keyboard.type("key");

  expect(await saveAndRead(page, card)).toBe("**word** plain **key**");
});

test("the toolbar is one Tab stop that the arrow keys, Home, and End walk (0090/FR-014)", async ({
  page,
}) => {
  const card = await openEditor(page);
  const button = (name: string) =>
    card.getByRole("toolbar").getByRole("button", { name, exact: true });

  await page.keyboard.press("Shift+Tab");
  for (const [key, name] of [
    ["ArrowRight", "Italic"],
    ["End", "Code block"],
    ["ArrowRight", "Bold"],
    ["ArrowLeft", "Code block"],
    ["Home", "Bold"],
  ]) {
    await page.keyboard.press(key);
    await expect(button(name), key).toBeFocused();
  }
  await page.keyboard.press("Tab");
  await expect(editorOf(card)).toBeFocused();
});

test("each block action of the toolbar writes its markdown, and a second use takes it back (0090/FR-014)", async ({
  page,
}) => {
  const card = await openEditor(page, "line");
  const toolbar = card.getByRole("toolbar");

  for (const [name, markdown] of [
    ["H1 heading", "# line"],
    ["H2 heading", "## line"],
    ["H3 heading", "### line"],
    ["Bullet list", /^[*-] line$/],
    ["Numbered list", "1. line"],
    ["Task list", /^[*-] \[ \] line$/],
    ["Quote", "> line"],
    ["Code block", "```\nline\n```"],
  ] as const) {
    const action = toolbar.getByRole("button", { name, exact: true });
    await editorOf(card).getByText("line").click();
    await action.press("Enter");
    await expect(action, name).toHaveAttribute("aria-pressed", "true");
    const kept = await saveAndRead(page, card);
    if (typeof markdown === "string") expect(kept, name).toBe(markdown);
    else expect(kept, name).toMatch(markdown);

    await card.getByRole("button", { name: "Edit", exact: true }).click();
    await expect(action).toBeEnabled();
    await editorOf(card).getByText("line").click();
    await expect(action, name).toHaveAttribute("aria-pressed", "true");
    await action.press("Enter");
    await expect(action, name).toHaveAttribute("aria-pressed", "false");
    expect(await saveAndRead(page, card), name).toBe("line");
    await card.getByRole("button", { name: "Edit", exact: true }).click();
    await expect(action).toBeEnabled();
  }
});

test("a list changes its kind from the toolbar (0090/FR-014)", async ({
  page,
}) => {
  const card = await openEditor(page, "- line");
  const action = (name: string) =>
    card.getByRole("toolbar").getByRole("button", { name, exact: true });

  await editorOf(card).getByText("line").click();
  await action("Numbered list").press("Enter");
  await expect(action("Numbered list")).toHaveAttribute("aria-pressed", "true");
  await action("Task list").press("Enter");
  await expect(action("Task list")).toHaveAttribute("aria-pressed", "true");

  expect(await saveAndRead(page, card)).toMatch(/^[*-] \[ \] line$/);
});

test("Ctrl+K asks for an address, refuses one that is not web or mail, and makes and removes a link (0090/FR-014)", async ({
  page,
}) => {
  const card = await openEditor(page);
  const address = card.getByLabel("Link address");

  await page.keyboard.type("docs");
  await page.keyboard.press("Shift+Home");
  await page.keyboard.press("Control+K");
  await expect(address).toBeFocused();
  await page.keyboard.type("javascript:alert(1)");
  await page.keyboard.press("Enter");
  await expect(card.getByText("Only a web address")).toBeVisible();
  await address.fill("https://example.invalid/a");
  await page.keyboard.press("Enter");
  await expect(editorOf(card)).toBeFocused();
  expect(await saveAndRead(page, card)).toBe(
    "[docs](https://example.invalid/a)",
  );

  await card.getByRole("button", { name: "Edit", exact: true }).press("Enter");
  const link = card.getByRole("toolbar").getByRole("button", { name: "Link" });
  await expect(link).toBeEnabled();
  await editorOf(card).focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await expect(link).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Control+K");
  expect(await saveAndRead(page, card)).toBe("docs");
});

test("/ opens the block list, speaks the active choice, and makes a task list (0090/SC-011, 0090/SC-014)", async ({
  page,
}) => {
  const card = await openEditor(page);

  await page.keyboard.type("/");
  const list = card.getByRole("listbox", { name: "Blocks" });
  await expect(list).toBeVisible();
  await expect(list.getByRole("option", { selected: true })).toHaveText("Text");
  await expect(spokenChoice(card)).toHaveText("Text");
  // The dialog must not cut the list.
  await expect(list.getByRole("option", { selected: true })).toBeInViewport({
    ratio: 1,
  });
  await page.keyboard.press("ArrowDown");
  await expect(spokenChoice(card)).toHaveText("Heading 1");
  await page.keyboard.type("task");
  await expect(spokenChoice(card)).toHaveText("Task List");
  await page.keyboard.press("Enter");
  await expect(list).toBeHidden();
  await expect(spokenChoice(card)).toHaveText("");
  await page.keyboard.type("buy milk");

  expect(await saveAndRead(page, card)).toBe("- [ ] buy milk");
});

test("Escape closes the block list, keeps the / and keeps the page open (0090/FR-014)", async ({
  page,
}) => {
  const card = await openEditor(page);

  await page.keyboard.type("/");
  const list = card.getByRole("listbox", { name: "Blocks" });
  await expect(list).toBeVisible();
  await page.keyboard.press("Escape");

  await expect(list).toBeHidden();
  await expect(card).toBeVisible();
  expect(await saveAndRead(page, card)).toBe("/");
});

test("@ offers the agents by the typed letters, and the posted comment keeps the mention (0090/SC-011)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const cardId = await cardIdOf(page, TITLE);
  const card = await openCard(page, TITLE);
  const agents = card.getByRole("listbox", { name: "Agents" });

  await expect(
    card.getByRole("button", { name: "Bold" }).first(),
  ).toBeEnabled();
  await commentBoxOf(card).focus();
  await page.keyboard.type("ask @");
  await expect(agents.getByRole("option")).toHaveText(["Ada", "Bob"]);
  await expect(spokenChoice(card)).toHaveText("Ada");
  await page.keyboard.press("ArrowDown");
  await expect(spokenChoice(card)).toHaveText("Bob");
  await expect(commentBoxOf(card)).toHaveAttribute(
    "aria-activedescendant",
    /-agents-1$/,
  );
  await page.keyboard.press("Enter");
  await expect(agents).toHaveCount(0);
  await page.keyboard.type("and @ad");
  await expect(agents.getByRole("option")).toHaveText(["Ada"]);
  await page.keyboard.press("Tab");
  await expect(commentBoxOf(card).locator(".mention")).toHaveText([
    "@Bob",
    "@Ada",
  ]);
  await page.keyboard.type("now");
  await card.getByRole("button", { name: "Post comment" }).press("Enter");

  const comment = card.locator("[data-part=comment]");
  await expect(comment.locator("[data-part=mention]")).toHaveText([
    "@Bob",
    "@Ada",
  ]);
  const [kept] = await page.evaluate(
    (id) => window.__mockCore.board.comments(id),
    cardId,
  );
  expect(kept.text).toBe(
    `ask [@Bob](mention:${BOB.id}) and [@Ada](mention:${ADA.id}) now`,
  );
  expect(kept.mention_ids).toEqual([BOB.id, ADA.id]);
});

test("Escape closes the list of agents and keeps the typed text and the page (0090/FR-015)", async ({
  page,
}) => {
  await openBoard(page, [{ title: TITLE, status: "todo" }]);
  const card = await openCard(page, TITLE);
  const agents = card.getByRole("listbox", { name: "Agents" });

  await expect(
    card.getByRole("button", { name: "Bold" }).first(),
  ).toBeEnabled();
  await commentBoxOf(card).focus();
  await page.keyboard.type("me@host @a");
  await expect(agents).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(agents).toHaveCount(0);
  await page.keyboard.type("d");
  await expect(agents).toHaveCount(0);
  await expect(card).toBeVisible();
  await expect(commentBoxOf(card)).toHaveText("me@host @ad");
});

test("a mention shows the name that the agent has now, and a deleted agent keeps its name with a note (0090/FR-015)", async ({
  page,
}) => {
  const text = `[@Old name](mention:${ADA.id}) [@Gone](mention:agent-gone)`;
  await openBoard(page, [
    { title: TITLE, status: "todo", comments: [{ text }] },
  ]);
  const card = await openCard(page, TITLE);

  await expect(card.locator("[data-part=mention]")).toHaveText([
    "@Ada",
    "@Gone (deleted)",
  ]);
});

test("the page with its toolbar, its lists, and a mention has no serious accessibility violation (0090/SC-014)", async ({
  page,
}) => {
  await openBoard(page, [
    {
      title: TITLE,
      status: "todo",
      comments: [{ text: `[@Ada](mention:${ADA.id})` }],
    },
  ]);
  const card = await openCard(page, TITLE);
  await expect(
    card.getByRole("button", { name: "Bold" }).first(),
  ).toBeEnabled();
  await commentBoxOf(card).focus();
  await page.keyboard.type("@");
  await expect(card.getByRole("listbox", { name: "Agents" })).toBeVisible();
  await expectNoSeriousViolations(page);
});
