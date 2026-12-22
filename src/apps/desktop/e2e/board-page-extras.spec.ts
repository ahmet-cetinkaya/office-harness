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
