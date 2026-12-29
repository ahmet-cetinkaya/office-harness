// SPDX-License-Identifier: AGPL-3.0-or-later

// Board e2e on the mock core: one test per row of the plan's T9 list. The mock
// has one memory per page, so "another window" is the mock's own helpers
// (`moveElsewhere`, `addElsewhere`, `conflictNext`), which change the board
// the way a second window would.

import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type BoardCardSeed,
  type OfficeSeed,
} from "./support/mock-core";
import {
  cardOf,
  colorContrastViolations,
  measureCardContrast,
  cardPage,
} from "./support/board-page";
import { openView } from "./support/navigation";
import { chooseOption } from "./support/choice-field";

type Status = BoardCardSeed["status"];

const SERIOUS_IMPACTS = ["serious", "critical"];
const COLUMN_LABELS: Record<Status, string> = {
  todo: "To do",
  doing: "Doing",
  blocked: "Blocked",
  done: "Done",
};
const CARD_CAP = 200;
const TITLE_MAX = 200;
const NOTE_MAX = 8192;
/** 0028/SC-001: a change that gets no answer returns within 2 seconds. */
const NOT_CONFIRMED_LIMIT_MS = 2_000;
/** Scheduling slack on top of a limit, so a slow runner is not a failure. */
const MARGIN_MS = 500;
/** 0027/SC-004: 200 cards load within 3 seconds; a change shows within 2. */
const LOAD_LIMIT_MS = 3_000;
const LIVE_UPDATE_LIMIT_MS = 2_000;
/** A read slow enough that a move can be made before it lands. */
const SLOW_READ_MS = 800;
/** Tall enough for five cards in one column without scrolling. */
const TALL = { width: 1280, height: 1400 };
/** Tall enough for ten cards with all their parts in one column, so that a drag never scrolls the page. */
const TEN_CARDS_TALL = { width: 1280, height: 2400 };
const PHONE = { width: 360, height: 800 };
/** A 1280 by 720 window at 200% zoom. */
const ZOOMED = { width: 640, height: 360 };
/** 0027/FR-002: an empty board says that it has no cards. */
const EMPTY_BOARD_TEXT = "The board has no cards yet.";
const NO_ANSWER_REASON =
  "The background server is not reachable: it did not answer in time.";

const AGENT_SEED: OfficeSeed["agents"] = [
  {
    id: "agent-ada",
    name: "Ada",
    command: "claude",
    working_folder: "/work/ada",
    project_id: null,
    machine_id: "machine",
    status: "working",
    created_at: 1_700_000_000_000,
    last_line: null,
  },
];

function card(
  title: string,
  status: Status = "todo",
  note = "",
): BoardCardSeed {
  return { title, status, note };
}

async function startOffice(
  page: Page,
  office: OfficeSeed = {},
  viewport?: { width: number; height: number },
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENT_SEED, ...office },
  });
  if (viewport !== undefined) await page.setViewportSize(viewport);
  await page.goto("/");
}

async function openBoard(
  page: Page,
  cards: BoardCardSeed[] = [],
  office: OfficeSeed = {},
  viewport?: { width: number; height: number },
): Promise<void> {
  await startOffice(page, { ...office, board: cards }, viewport);
  await openView(page, "Tasks");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();
}

const column = (page: Page, status: Status): Locator =>
  page.getByRole("region", { name: new RegExp(`^${COLUMN_LABELS[status]}`) });

const titleButton = (page: Page, title: string): Locator =>
  page.getByRole("button", { name: title, exact: true });

const columnHeading = (status: Status, count: number): string =>
  `${COLUMN_LABELS[status]} (${count})`;

async function expectCounts(page: Page, counts: Record<Status, number>) {
  for (const status of Object.keys(counts) as Status[]) {
    await expect(
      page.getByRole("heading", {
        name: columnHeading(status, counts[status]),
      }),
    ).toBeVisible();
  }
}

/** Records the text of the board's live region, one entry per new text. */
async function recordAnnouncements(page: Page): Promise<void> {
  await page.evaluate(() => {
    const log: string[] = [];
    (window as unknown as { __announced: string[] }).__announced = log;
    new MutationObserver(() => {
      const region = document.querySelector(
        "p.sr-only[aria-live='polite'][role='status']",
      );
      const text = region?.textContent?.trim() ?? "";
      if (text !== "" && log.at(-1) !== text) log.push(text);
    }).observe(document.body, {
      childList: true,
      subtree: true,
      characterData: true,
    });
  });
}

const announcements = (page: Page): Promise<string[]> =>
  page.evaluate(
    () => (window as unknown as { __announced: string[] }).__announced,
  );

interface ReturnTimes {
  leftAt: number;
  returnedAt: number;
}

/**
 * Records, in the page's own clock, when a card leaves a column and when it
 * comes back. Timing in the page keeps the runner's click and polling delays
 * out of a limit that is about the window.
 */
async function recordReturn(page: Page, from: Locator, title: string) {
  const region = await from.elementHandle();
  if (region === null) throw new Error("The column has no element.");
  await page.evaluate(
    ([region, title]) => {
      const times: ReturnTimes = { leftAt: NaN, returnedAt: NaN };
      (window as unknown as { __returnTimes: ReturnTimes }).__returnTimes =
        times;
      new MutationObserver(() => {
        const isThere = [...region.querySelectorAll("button")].some(
          (button) => button.textContent?.trim() === title,
        );
        if (!isThere && Number.isNaN(times.leftAt)) {
          times.leftAt = performance.now();
        } else if (
          isThere &&
          !Number.isNaN(times.leftAt) &&
          Number.isNaN(times.returnedAt)
        ) {
          times.returnedAt = performance.now();
        }
      }).observe(document.body, {
        childList: true,
        subtree: true,
        characterData: true,
      });
    },
    [region, title] as const,
  );
}

const returnTimes = (page: Page): Promise<ReturnTimes> =>
  page.evaluate(
    () => (window as unknown as { __returnTimes: ReturnTimes }).__returnTimes,
  );

async function expectLastAnnouncement(page: Page, text: string) {
  await expect.poll(async () => (await announcements(page)).at(-1)).toBe(text);
}

/** The requests of one kind that the page sent, in order. */
async function sentFields(
  page: Page,
  kind: string,
): Promise<Record<string, unknown>[]> {
  const calls = await page.evaluate(() => window.__mockCore.calls);
  return calls
    .filter(
      (call) => call.command === "send_request" && call.args.kind === kind,
    )
    .map((call) => call.args.fields as Record<string, unknown>);
}

/** The visible text of a refused save; the live region speaks it, not this. */
const cardError = (form: Locator): Locator =>
  form.getByText("The card was not saved.").locator("xpath=..");

/** The visible notice of a change that the office did not keep. */
const keptNotice = (page: Page): Locator =>
  page.getByText("The board did not keep a change.").locator("xpath=..");

/** The live elements (any live role or aria-live) that hold the text. */
const liveElementsWith = (page: Page, text: string): Locator =>
  page
    .locator("[role='alert'], [role='status'], [aria-live]")
    .filter({ hasText: text });

interface AccessibilityNode {
  nodeId: string;
  ignored?: boolean;
  role?: { value: string };
  name?: { value?: string };
  childIds?: string[];
  properties?: { name: string }[];
}

/**
 * The text of each live region that a screen reader can reach. A node that the
 * page hides (an inert page behind a modal dialog) is not in this tree, which
 * the DOM check cannot see.
 */
async function liveRegionsInTree(page: Page): Promise<string[]> {
  const session = await page.context().newCDPSession(page);
  const { nodes } = (await session.send("Accessibility.getFullAXTree")) as {
    nodes: AccessibilityNode[];
  };
  await session.detach();
  const byId = new Map(nodes.map((node) => [node.nodeId, node]));
  const textOf = (node: AccessibilityNode): string =>
    (node.role?.value === "StaticText" ? (node.name?.value ?? "") : "") +
    (node.childIds ?? []).map((id) => textOf(byId.get(id)!)).join("");
  return nodes
    .filter(
      (node) =>
        node.ignored !== true &&
        node.role?.value === "status" &&
        (node.properties ?? []).some((property) => property.name === "live"),
    )
    .map((node) => textOf(node));
}

async function expectOneLiveRegionInTree(page: Page, text: string) {
  await expect
    .poll(async () => (await liveRegionsInTree(page)).filter(Boolean))
    .toEqual([expect.stringContaining(text)]);
}

const keptCards = (page: Page) =>
  page.evaluate(() => window.__mockCore.board.cards());

/** Moves a card with its Actions list, to the column named by `status`. */
async function moveWithActions(page: Page, title: string, status: Status) {
  await page.getByRole("button", { name: `Actions for ${title}` }).click();
  const label = COLUMN_LABELS[status];
  await page
    .getByRole("button", {
      name: new RegExp(
        `^Move to (?:(?:previous|next) column \\()?${label}\\)?$`,
      ),
    })
    .click();
}

async function saveCard(page: Page, title: string, note = "") {
  await page.getByRole("button", { name: "New card" }).click();
  const dialog = page.getByRole("dialog", { name: "New card" });
  await dialog.getByLabel("Title").fill(title);
  await dialog.getByLabel("Note").fill(note);
  await dialog.getByRole("button", { name: "Save card" }).click();
}

function longTitle(index: number): string {
  return `Card ${index} `.padEnd(TITLE_MAX, "t");
}

test("the Tasks view opens the board with four empty columns and no count while it loads (0027/SC-001)", async ({
  page,
}) => {
  await startOffice(page, { board: [], boardListDelayMs: 1_000 });
  await openView(page, "Tasks");

  await expect(page.getByText("Loading the board.")).toBeVisible();
  for (const label of Object.values(COLUMN_LABELS)) {
    await expect(
      page.getByRole("heading", { name: label, exact: true }),
    ).toBeVisible();
  }
  await expect(page.getByText("No cards.")).toHaveCount(0);
  await expect(page.getByText(EMPTY_BOARD_TEXT)).toHaveCount(0);

  await expectCounts(page, { todo: 0, doing: 0, blocked: 0, done: 0 });
  await expect(page.getByText("No cards.")).toHaveCount(4);
  await expect(page.getByText(EMPTY_BOARD_TEXT)).toBeVisible();

  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("First card");
  await form.getByRole("button", { name: "Save card" }).click();
  await expect(column(page, "todo")).toContainText("First card");
  await expect(page.getByText(EMPTY_BOARD_TEXT)).toHaveCount(0);

  await openView(page, "Organization");
  await expect(
    page.getByRole("heading", { name: "Organization", level: 1 }),
  ).toBeVisible();
  await openView(page, "Office");
  await openView(page, "Tasks");
  await expectCounts(page, { todo: 1, doing: 0, blocked: 0, done: 0 });
});

test("a card made from a column starts in that column, and the header New card starts in To do (0027/FR-006)", async ({
  page,
}) => {
  await openBoard(page);
  const form = page.getByRole("dialog", { name: "New card" });

  await page.getByRole("button", { name: "Add a card to Blocked" }).click();
  await expect(form.getByLabel("Column")).toHaveAttribute(
    "data-value",
    "blocked",
  );
  await form.getByLabel("Title").fill("Waiting on review");
  await form.getByRole("button", { name: "Save card" }).click();
  await expect(column(page, "blocked")).toContainText("Waiting on review");
  expect((await keptCards(page))[0].status).toBe("blocked");

  await page.getByRole("button", { name: "New card", exact: true }).click();
  await expect(form.getByLabel("Column")).toHaveAttribute("data-value", "todo");
});

test("the keyboard alone makes a card, opens and closes its details, and moves it through every column (0027/SC-002)", async ({
  page,
}) => {
  await openBoard(page);
  await page.getByRole("button", { name: "New card" }).focus();
  await page.keyboard.press("Enter");

  const form = page.getByRole("dialog", { name: "New card" });
  await expect(form.getByLabel("Title")).toBeFocused();
  await page.keyboard.type("Write the guide");
  await page.keyboard.press("Tab");
  await page.keyboard.type("Cover the first run.");
  // Column, Project, Assignee, then Save card.
  for (let stop = 0; stop < 4; stop += 1) await page.keyboard.press("Tab");
  await page.keyboard.press("Enter");

  await expect(form).toHaveCount(0);
  await expect(page.getByRole("button", { name: "New card" })).toBeFocused();
  const cardTitle = titleButton(page, "Write the guide");
  await expect(column(page, "todo")).toContainText("Write the guide");

  // The board scrolls at this width, so its area is a stop before the cards.
  await page.keyboard.press("Tab");
  await expect(
    page.getByRole("region", { name: "Board columns" }),
  ).toBeFocused();
  await page.keyboard.press("Tab");
  await expect(cardTitle).toBeFocused();
  await page.keyboard.press("Enter");
  const details = cardPage(page, "Write the guide");
  await expect(details.getByText("Cover the first run.")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(details).toHaveCount(0);
  await expect(cardTitle).toBeFocused();

  for (const status of ["doing", "blocked", "done"] as const) {
    await page.keyboard.press("Alt+ArrowRight");
    await expect(column(page, status)).toContainText("Write the guide");
    await expect(cardTitle).toBeFocused();
  }
  await recordAnnouncements(page);
  await page.keyboard.press("Alt+ArrowRight");
  await expectLastAnnouncement(
    page,
    "Write the guide is already in the last column",
  );
  expect(await sentFields(page, "board.move")).toHaveLength(3);
});

test("a pointer drop moves five cards, and a drop on the card's own column says that it is already there, with focus on the moved card (0027/SC-002, FR-007)", async ({
  page,
}) => {
  const titles = ["One", "Two", "Three", "Four", "Five"];
  // The whole board fits the window, so the drag never scrolls the page and
  // the card under the pointer stays the card that was grabbed.
  await openBoard(
    page,
    titles.map((title) => card(title)),
    {},
    TALL,
  );

  for (const title of titles) {
    await titleButton(page, title)
      .locator("xpath=ancestor::li[1]")
      .dragTo(column(page, "doing"));
    await expect(column(page, "doing")).toContainText(title);
    await expect(titleButton(page, title)).toBeFocused();
  }
  await expectCounts(page, { todo: 0, doing: 5, blocked: 0, done: 0 });
  expect(await sentFields(page, "board.move")).toHaveLength(5);

  await recordAnnouncements(page);
  await titleButton(page, "One")
    .locator("xpath=ancestor::li[1]")
    .dragTo(column(page, "doing"));
  await expectLastAnnouncement(page, "One is already in Doing");
  const visibleText = page
    .locator("p:not([aria-live])")
    .getByText("One is already in Doing");
  await expect(visibleText).toBeVisible();
  expect(await sentFields(page, "board.move")).toHaveLength(5);
  const kept = await keptCards(page);
  expect(kept.every((row) => row.status === "doing")).toBe(true);

  // The next change clears the visible text.
  await titleButton(page, "Two")
    .locator("xpath=ancestor::li[1]")
    .dragTo(column(page, "todo"));
  await expect(visibleText).toHaveCount(0);
});

test("the live region says each of 10 moves and 3 refusals of this window and nothing for another window (0027/SC-003, 0028/SC-004)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await recordAnnouncements(page);

  const route: Status[] = [
    "doing",
    "blocked",
    "done",
    "blocked",
    "doing",
    "todo",
    "done",
    "todo",
    "blocked",
    "doing",
  ];
  for (const status of route) {
    await moveWithActions(page, "Write", status);
    await expectLastAnnouncement(
      page,
      `Write, moved to ${COLUMN_LABELS[status]}, 1 of 1`,
    );
  }

  await page.evaluate(() =>
    window.__mockCore.board.failNext("refused", "the office is busy"),
  );
  await moveWithActions(page, "Write", "done");
  await expectLastAnnouncement(page, "Write was not moved, the office is busy");

  await page.evaluate(() => window.__mockCore.board.conflictNext());
  await moveWithActions(page, "Write", "blocked");
  await expectLastAnnouncement(
    page,
    "Write was not moved, the card changed in another window",
  );

  await page.evaluate(() =>
    window.__mockCore.board.failNext("internal", "the disk is full"),
  );
  await moveWithActions(page, "Write", "done");
  await expectLastAnnouncement(page, "Write was not moved, the disk is full");
  expect(await announcements(page)).toHaveLength(13);

  await page.evaluate(() => {
    window.__mockCore.board.moveElsewhere("card-1", "done");
    window.__mockCore.board.addElsewhere("Added elsewhere", "todo");
  });
  await expect(column(page, "done")).toContainText("Write");
  await expect(column(page, "todo")).toContainText("Added elsewhere");
  await page.waitForTimeout(300);
  expect(await announcements(page)).toHaveLength(13);
});

test("200 cards with full titles and notes load within 3 seconds and 20 moves of another window show within 2 (0027/SC-004)", async ({
  page,
}) => {
  const statuses: Status[] = ["todo", "doing", "blocked", "done"];
  const cards = Array.from({ length: CARD_CAP }, (_, index) =>
    card(
      longTitle(index),
      statuses[index % statuses.length],
      `Note ${index} `.padEnd(NOTE_MAX, "n"),
    ),
  );
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: AGENT_SEED, board: cards },
  });
  const started = Date.now();
  await page.goto("/");
  await openView(page, "Tasks");
  await expectCounts(page, { todo: 50, doing: 50, blocked: 50, done: 50 });
  expect(Date.now() - started).toBeLessThan(LOAD_LIMIT_MS);

  const noteText = await openNoteOf(page, longTitle(0));
  expect([...noteText]).toHaveLength(NOTE_MAX);
  await page.keyboard.press("Escape");

  await page.evaluate(() => {
    for (let index = 0; index < 20; index += 1) {
      window.__mockCore.board.moveElsewhere(`card-${index * 4 + 1}`, "done");
    }
  });
  await expect(
    page.getByRole("heading", { name: columnHeading("done", 70) }),
  ).toBeVisible({ timeout: LIVE_UPDATE_LIMIT_MS });
  await expectCounts(page, { todo: 30, doing: 50, blocked: 50, done: 70 });
});

async function openNoteOf(page: Page, title: string): Promise<string> {
  await titleButton(page, title).click();
  const details = cardPage(page, title);
  const note = details.locator("[data-part=body]");
  await expect(note).toBeVisible();
  return ((await note.textContent()) ?? "").trim();
}

test("refused titles and notes keep the typed text, 200 and 8192 characters are kept, and markup and bidi text stay inert (0027/SC-006)", async ({
  page,
}) => {
  await openBoard(page);
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  const title = form.getByLabel("Title");
  const note = form.getByLabel("Note");
  const save = form.getByRole("button", { name: "Save card" });

  const refusals: [string, string, string][] = [
    ["   ", "", "title must not be blank"],
    [
      "t".repeat(TITLE_MAX + 1),
      "",
      `title must have at most ${TITLE_MAX} characters`,
    ],
    ["a\u0007b", "", "title must not have control characters"],
    [
      "a\u200Bb",
      "",
      "title must not have invisible or direction-changing characters",
    ],
    [
      "a\u202Eb",
      "",
      "title must not have invisible or direction-changing characters",
    ],
    [
      "Fine",
      "n".repeat(NOTE_MAX + 1),
      `note must have at most ${NOTE_MAX} characters`,
    ],
    ["Fine", "a\u0001b", "note must not have control characters"],
  ];
  for (const [badTitle, badNote, reason] of refusals) {
    await title.fill(badTitle);
    await note.fill(badNote);
    await save.click();
    await expect(cardError(form)).toContainText(reason);
    await expect(title).toHaveValue(badTitle);
    await expect(note).toHaveValue(badNote);
  }
  expect(await keptCards(page)).toHaveLength(0);

  await title.fill("t".repeat(TITLE_MAX));
  await note.fill("n".repeat(NOTE_MAX));
  await save.click();
  await expect(form).toHaveCount(0);
  expect(await keptCards(page)).toHaveLength(1);

  const markup = `<img src=x onerror="window.__pwned=1"><b>bold</b>`;
  const markupNote = `<script>window.__pwned=1</script>\u05E9\u05DC\u05D5\u05DD abc`;
  await saveCard(page, markup, markupNote);
  const markupButton = titleButton(page, markup);
  await expect(markupButton).toBeVisible();
  await expect(markupButton).toHaveAttribute("dir", "auto");
  await expect(page.locator("main img, main b")).toHaveCount(0);
  expect(await openNoteOf(page, markup)).toBe(markupNote);
  await expect(page.locator("main script")).toHaveCount(0);
  expect(
    await page.evaluate(() => (window as { __pwned?: number }).__pwned),
  ).toBeUndefined();
});

test("a 201st card is refused with the cap message and the text stays in the form (0027/SC-007)", async ({
  page,
}) => {
  const cards = Array.from({ length: CARD_CAP }, (_, index) =>
    card(`Card ${index}`),
  );
  await openBoard(page, cards);
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("One more");
  await form.getByRole("button", { name: "Save card" }).click();

  await expect(cardError(form)).toContainText(
    "the board already has 200 cards, the card cap",
  );
  await expect(form.getByLabel("Title")).toHaveValue("One more");
  expect(await keptCards(page)).toHaveLength(CARD_CAP);
});

test("5 moves while the office does not answer return within 2 seconds with the reason, and the notice survives a lost connection (0028/SC-001)", async ({
  page,
}) => {
  const titles = ["One", "Two", "Three", "Four", "Five"];
  await openBoard(
    page,
    titles.map((title) => card(title)),
  );
  await recordAnnouncements(page);
  await page.evaluate(() => {
    for (let count = 0; count < 5; count += 1) {
      window.__mockCore.board.hangNext();
    }
  });

  const started = Date.now();
  for (const title of titles) await moveWithActions(page, title, "doing");
  await expectCounts(page, { todo: 5, doing: 0, blocked: 0, done: 0 });
  expect(Date.now() - started).toBeLessThan(
    NOT_CONFIRMED_LIMIT_MS + MARGIN_MS + 1_000,
  );
  const notice = keptNotice(page);
  await expect(notice).toContainText("Not confirmed");
  await expect(notice).toContainText(NO_ANSWER_REASON);
  expect((await announcements(page)).at(-1)).toContain("Not confirmed");

  await page.evaluate(() =>
    window.__mockCore.push({ status: "not_reachable" }),
  );
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toHaveCount(0);
  await page.evaluate(() => window.__mockCore.push({ status: "connected" }));
  await expect(notice).toContainText(NO_ANSWER_REASON);
  await expectCounts(page, { todo: 5, doing: 0, blocked: 0, done: 0 });
});

test("a move shows at once and a lost answer returns it to its old place within 2 seconds (0028/SC-001)", async ({
  page,
}) => {
  await openBoard(page, [card("First"), card("Second")]);
  await page.evaluate(() => window.__mockCore.board.hangNext());
  await recordReturn(page, column(page, "todo"), "Second");

  await moveWithActions(page, "Second", "doing");
  await expect(column(page, "doing")).toContainText("Second");
  await expect(column(page, "todo")).not.toContainText("Second", {
    timeout: 500,
  });
  await expect(column(page, "todo")).toContainText("Second", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });
  const { leftAt, returnedAt } = await returnTimes(page);
  expect(returnedAt - leftAt).toBeLessThan(NOT_CONFIRMED_LIMIT_MS);
  const todoTitles = await column(page, "todo")
    .getByRole("button", { name: /^(First|Second)$/ })
    .allTextContents();
  expect(todoTitles).toEqual(["First", "Second"]);
});

test("a refused move, a not confirmed move and a refused new card are each spoken by one live element (0028/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);

  await page.evaluate(() =>
    window.__mockCore.board.failNext("refused", "the office is busy"),
  );
  await moveWithActions(page, "Write", "doing");
  const refused = "Write was not moved, the office is busy";
  await expect(liveElementsWith(page, refused)).toHaveCount(1);
  await expect(keptNotice(page)).toContainText(refused);
  await page.getByRole("button", { name: "Dismiss" }).click();

  await page.evaluate(() => window.__mockCore.board.hangNext());
  await moveWithActions(page, "Write", "doing");
  await expect(keptNotice(page)).toContainText("Not confirmed", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });
  await expect(liveElementsWith(page, "Not confirmed")).toHaveCount(1);

  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("   ");
  await form.getByRole("button", { name: "Save card" }).click();
  await expect(cardError(form)).toContainText("title must not be blank");
  await expect(liveElementsWith(page, "title must not be blank")).toHaveCount(
    1,
  );
});

test("a refused, a not confirmed and a kept new card are each spoken by one live region that a screen reader reaches (0028/FR-006, SC-004, 0027/FR-010)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  const title = form.getByLabel("Title");
  const save = form.getByRole("button", { name: "Save card" });

  await title.fill("   ");
  await save.click();
  await expect(cardError(form)).toContainText("title must not be blank");
  await expectOneLiveRegionInTree(
    page,
    "was not added, title must not be blank",
  );
  expect((await liveRegionsInTree(page))[0]).not.toMatch(/^\s/);

  await page.evaluate(() => window.__mockCore.board.hangNext());
  await title.fill("Slow");
  await save.click();
  await expectOneLiveRegionInTree(page, "Not confirmed: Slow may not have");

  await title.fill("Fast");
  await save.click();
  await expect(form).toBeHidden();
  await expectOneLiveRegionInTree(page, "Fast, added to To do");
});

test("a result that arrives while the details dialog is open is spoken by the one live region in it (0028/FR-006, SC-004)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() => window.__mockCore.board.hangNext());
  await moveWithActions(page, "Write", "doing");
  await titleButton(page, "Write").click();
  await expect(cardPage(page, "Write")).toBeVisible();
  await expectOneLiveRegionInTree(page, "Not confirmed: Write may not have");
});

test("a dialog that opens after a result starts with an empty live region (0028/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() =>
    window.__mockCore.board.failNext("refused", "the office is busy"),
  );
  await moveWithActions(page, "Write", "doing");
  await expectOneLiveRegionInTree(page, "Write was not moved");

  await page.getByRole("button", { name: "New card" }).click();
  await expect(page.getByRole("dialog", { name: "New card" })).toBeVisible();
  await expect.poll(() => liveRegionsInTree(page)).toEqual([""]);
});

/** The panel's own region (always empty here) and the app's board region. */
const PANEL_REGION_AND_BOARD_REGION = ["", ""];

test("a result that arrives after the board view closed is spoken by one live region that was in the tree empty before (0028/FR-006, 0027/FR-010)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() => window.__mockCore.board.hangNext());
  await moveWithActions(page, "Write", "doing");
  await openView(page, "Organization");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toHaveCount(0);

  await expect
    .poll(() => liveRegionsInTree(page))
    .toEqual(PANEL_REGION_AND_BOARD_REGION);
  await expectOneLiveRegionInTree(page, "Not confirmed: Write may not have");
  expect(await liveRegionsInTree(page)).toHaveLength(
    PANEL_REGION_AND_BOARD_REGION.length,
  );
});

test("a result spoken by the board is not spoken again when the board view closes (0028/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() =>
    window.__mockCore.board.failNext("refused", "the office is busy"),
  );
  await moveWithActions(page, "Write", "doing");
  await expectOneLiveRegionInTree(page, "Write was not moved");

  await openView(page, "Organization");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toHaveCount(0);
  await expect(keptNotice(page)).toBeVisible();
  await expect
    .poll(() => liveRegionsInTree(page))
    .toEqual(PANEL_REGION_AND_BOARD_REGION);
  await page.waitForTimeout(MARGIN_MS);
  expect(await liveRegionsInTree(page)).toEqual(PANEL_REGION_AND_BOARD_REGION);
});

test("a new card that gets no answer after the board view closed is spoken by one live region that was in the tree empty before (0028/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() => window.__mockCore.board.hangNext());
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("Slow");
  await form.getByRole("button", { name: "Save card" }).click();

  await page.evaluate(() =>
    window.__mockCore.push({ status: "not_reachable" }),
  );
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toHaveCount(0);
  await expect
    .poll(async () => (await liveRegionsInTree(page)).filter(Boolean))
    .toEqual([]);
  await expect
    .poll(async () =>
      (await liveRegionsInTree(page)).filter((text) =>
        text.includes("Not confirmed: Slow may not have"),
      ),
    )
    .toHaveLength(1);
});

test("a refusal with the same text as the one before is spoken again (0028/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  const spoken = page.locator("p.sr-only[aria-live='polite'][role='status']");
  const refusalText = "Write was not moved, the office is busy";
  const refuse = () =>
    page.evaluate(() =>
      window.__mockCore.board.failNext("refused", "the office is busy"),
    );

  await refuse();
  await moveWithActions(page, "Write", "doing");
  await expect(spoken).toHaveText(refusalText);
  // A screen reader reports a new node, so the node is replaced, not kept.
  const firstNode = await spoken.locator("span").elementHandle();

  await refuse();
  await moveWithActions(page, "Write", "doing");
  await expect
    .poll(() => firstNode?.evaluate((node) => node.isConnected))
    .toBe(false);
  await expect(spoken).toHaveText(refusalText);
});

test("a move refused because the connection is lost says that the background server is not reachable (0028/SC-001)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() =>
    window.__mockCore.board.failNext(
      "not_connected",
      "The office server is not connected.",
    ),
  );
  await moveWithActions(page, "Write", "doing");
  await expect(keptNotice(page)).toContainText(
    "The background server is not reachable.",
  );
  await expect(keptNotice(page)).not.toContainText("not connected");
});

test("two windows moving one card keep one move and refuse the other with a reason (0028/SC-002)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await recordAnnouncements(page);

  await page.evaluate(() => window.__mockCore.board.conflictNext());
  await moveWithActions(page, "Write", "doing");
  await expectLastAnnouncement(
    page,
    "Write was not moved, the card changed in another window",
  );
  const kept = await keptCards(page);
  expect(kept[0].status).toBe("blocked");
  await expect(column(page, "blocked")).toContainText("Write");
  await expect(column(page, "doing")).not.toContainText("Write");

  await page.evaluate(() =>
    window.__mockCore.board.moveElsewhere("card-1", "done"),
  );
  await expect(column(page, "done")).toContainText("Write");
  await moveWithActions(page, "Write", "todo");
  await expectLastAnnouncement(page, "Write, moved to To do, 1 of 1");
  expect((await keptCards(page))[0].status).toBe("todo");
});

test("two quick moves of one card in one window cause no conflict (0028/FR-001)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() => window.__mockCore.board.delayNext(600));

  await moveWithActions(page, "Write", "doing");
  await moveWithActions(page, "Write", "blocked");

  await expect(column(page, "blocked")).toContainText("Write");
  await expect.poll(async () => (await keptCards(page))[0].version).toBe(3);
  expect((await keptCards(page))[0].status).toBe("blocked");
  const moves = await sentFields(page, "board.move");
  expect(moves.map((fields) => fields.expected_version)).toEqual([1, 2]);
  await expect(keptNotice(page)).toHaveCount(0);
});

test("a move of a card made after a not confirmed move waits for the read and causes no conflict (0028/FR-001)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")], { boardListDelayMs: SLOW_READ_MS });
  await expect(titleButton(page, "Write")).toBeVisible();
  await page.evaluate(() => window.__mockCore.board.loseAnswerAndEventNext());
  await moveWithActions(page, "Write", "doing");
  await expect(keptNotice(page)).toContainText("Not confirmed", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });

  // The office kept the first move; the window learns it only when the read
  // lands, since the lost connection also lost the event.
  await moveWithActions(page, "Write", "blocked");

  await expect(column(page, "blocked")).toContainText("Write");
  await expect.poll(async () => (await keptCards(page))[0].version).toBe(3);
  const moves = await sentFields(page, "board.move");
  expect(moves.map((fields) => fields.expected_version)).toEqual([1, 2]);
  await expect(page.getByText(/changed in another window/)).toHaveCount(0);
});

test("a move made while the read after a not confirmed move gets no answer reverts with the notice within 2 seconds (0028/FR-002)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await page.evaluate(() => {
    window.__mockCore.board.loseAnswerAndEventNext();
    window.__mockCore.board.hangListNext();
  });
  await moveWithActions(page, "Write", "doing");
  await expect(keptNotice(page)).toContainText("Not confirmed", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });

  const started = Date.now();
  await moveWithActions(page, "Write", "blocked");
  await expect(column(page, "blocked")).toContainText("Write");
  await expect(column(page, "todo")).toContainText("Write", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });
  expect(Date.now() - started).toBeLessThan(NOT_CONFIRMED_LIMIT_MS);
  await expect(keptNotice(page)).toContainText(NO_ANSWER_REASON);
  expect((await sentFields(page, "board.move")).length).toBe(1);
});

test("Alt+Left and Alt+Right make the 10 moves of one card and keep focus on it (0027/SC-003)", async ({
  page,
}) => {
  await openBoard(page, [card("Write")]);
  await recordAnnouncements(page);
  const url = page.url();
  await titleButton(page, "Write").focus();

  const route: [string, Status][] = [
    ["Alt+ArrowRight", "doing"],
    ["Alt+ArrowRight", "blocked"],
    ["Alt+ArrowRight", "done"],
    ["Alt+ArrowLeft", "blocked"],
    ["Alt+ArrowLeft", "doing"],
    ["Alt+ArrowRight", "blocked"],
    ["Alt+ArrowRight", "done"],
    ["Alt+ArrowLeft", "blocked"],
    ["Alt+ArrowLeft", "doing"],
    ["Alt+ArrowLeft", "todo"],
  ];
  for (const [key, status] of route) {
    await page.keyboard.press(key);
    await expectLastAnnouncement(
      page,
      `Write, moved to ${COLUMN_LABELS[status]}, 1 of 1`,
    );
    await expect(column(page, status)).toContainText("Write");
    await expect(titleButton(page, "Write")).toBeFocused();
  }
  expect(page.url()).toBe(url);

  await page.keyboard.press("Alt+ArrowLeft");
  await expectLastAnnouncement(page, "Write is already in the first column");
  expect(await sentFields(page, "board.move")).toHaveLength(route.length);
});

test("a repeated save after a lost answer keeps one card (0028/SC-003)", async ({
  page,
}) => {
  await openBoard(page);
  await page.evaluate(() => window.__mockCore.board.loseAnswerNext());
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("Ship it");
  await form.getByLabel("Note").fill("Before Friday.");
  await form.getByRole("button", { name: "Save card" }).click();

  await expect(cardError(form)).toContainText("The card was not saved.", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });
  await expect(cardError(form)).toContainText("Save again to check");
  await expect(form.getByLabel("Title")).toHaveValue("Ship it");
  await expect(form.getByLabel("Note")).toHaveValue("Before Friday.");

  await form.getByRole("button", { name: "Save card" }).click();
  await expect(form).toHaveCount(0);
  await expect(titleButton(page, "Ship it")).toHaveCount(1);
  expect(await keptCards(page)).toHaveLength(1);
  const creates = await sentFields(page, "board.create");
  expect(creates).toHaveLength(2);
  expect(creates[0].request_key).toBe(creates[1].request_key);
});

test("a save after a lost answer with another column is a new card, with a new key (0028/FR-005)", async ({
  page,
}) => {
  await openBoard(page);
  await page.evaluate(() => window.__mockCore.board.loseAnswerNext());
  await page.getByRole("button", { name: "New card" }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill("Ship it");
  await form.getByRole("button", { name: "Save card" }).click();
  await expect(cardError(form)).toContainText("The card was not saved.", {
    timeout: NOT_CONFIRMED_LIMIT_MS + MARGIN_MS,
  });

  await chooseOption(form.getByLabel("Column"), "doing");
  await form.getByRole("button", { name: "Save card" }).click();

  await expect(form).toHaveCount(0);
  const creates = await sentFields(page, "board.create");
  expect(creates).toHaveLength(2);
  expect(creates[0].request_key).not.toBe(creates[1].request_key);
});

/** The page, every column, and `dialog` when one is given, do not scroll sideways. */
async function expectNoSidewaysScroll(page: Page, dialog?: Locator) {
  const overflow = await page.evaluate(() => ({
    page: document.documentElement.scrollWidth - window.innerWidth,
    columns: [...document.querySelectorAll("main section section")].map(
      (element) => element.scrollWidth - element.clientWidth,
    ),
  }));
  expect(overflow.page).toBeLessThanOrEqual(0);
  expect(Math.max(...overflow.columns)).toBeLessThanOrEqual(0);
  if (dialog === undefined) return;
  const dialogOverflow = await dialog.evaluate(
    (element) => element.scrollWidth - element.clientWidth,
  );
  expect(dialogOverflow).toBeLessThanOrEqual(0);
}

async function expectNoSeriousViolations(page: Page) {
  const report = await new AxeBuilder({ page }).analyze();
  expect(
    report.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
}

test("the board is axe clean and has no sideways scroll at 360 px and at 200% zoom (0027/SC-008, FR-004)", async ({
  page,
}) => {
  const unbroken = "W".repeat(TITLE_MAX);
  const cards = [
    card("Plain card", "todo"),
    card(unbroken, "doing", "A note"),
    card(longTitle(1), "blocked"),
    card("\u05E9\u05DC\u05D5\u05DD abc", "done"),
  ];
  await openBoard(page, cards);
  await expectNoSeriousViolations(page);
  await page.getByRole("button", { name: "Actions for Plain card" }).click();
  await expectNoSeriousViolations(page);
  await titleButton(page, "Plain card").click();
  await expectNoSeriousViolations(page);
  await page.keyboard.press("Escape");

  for (const viewport of [PHONE, ZOOMED]) {
    await page.setViewportSize(viewport);
    await expect(titleButton(page, unbroken)).toBeVisible();
    await expectNoSidewaysScroll(page);
  }

  await page.setViewportSize(PHONE);
  await page.getByRole("button", { name: "New card", exact: true }).click();
  const form = page.getByRole("dialog", { name: "New card" });
  await form.getByLabel("Title").fill(unbroken);
  await form.getByLabel("Note").fill("n".repeat(NOTE_MAX));
  await expectNoSidewaysScroll(page, form);
  await page.keyboard.press("Escape");

  await titleButton(page, unbroken).click();
  const details = cardPage(page, unbroken);
  await expect(details).toBeVisible();
  await expectNoSidewaysScroll(page, details);
});

test("making and moving 10 cards sends no terminal input, no task change and nothing to Needs you or notifications (0027/SC-008, PB-1)", async ({
  page,
}) => {
  await openBoard(page);
  const callsBefore = await page.evaluate(() => window.__mockCore.calls.length);

  for (let index = 1; index <= 10; index += 1) {
    await saveCard(page, `Card ${index}`);
    await expect(titleButton(page, `Card ${index}`)).toBeVisible();
    await moveWithActions(page, `Card ${index}`, "doing");
    await expect(column(page, "doing")).toContainText(`Card ${index}`);
  }
  await expectCounts(page, { todo: 0, doing: 10, blocked: 0, done: 0 });

  const calls = await page.evaluate(
    (skip) => window.__mockCore.calls.slice(skip),
    callsBefore,
  );
  const requestKinds = calls.map((call) =>
    call.command === "send_request" ? String(call.args.kind) : call.command,
  );
  expect(requestKinds.length).toBeGreaterThanOrEqual(20);
  expect(requestKinds.filter((kind) => !kind.startsWith("board."))).toEqual([]);
});

const DOCS_PROJECT = {
  id: "project-docs",
  name: "Docs",
  folder: "/work/docs",
};
const HOUR_MS = 3_600_000;
const CARDS_PER_CHECK = 10;
/** The parts of a card that a click can land on, besides its empty space. */
const CLICK_PARTS = ["title", "excerpt", "assignee", "count"] as const;
const OPEN_WINDOW_LIMIT_MS = 2_000;

function richCard(index: number, status: Status = "todo"): BoardCardSeed {
  return {
    title: `Card ${index}`,
    status,
    note: `Write the **guide** for card ${index}.`,
    assigneeId: "agent-ada",
    commentCount: 2,
    attachmentCount: 1,
    changedAt: Date.now() - 3 * HOUR_MS,
  };
}

function richCards(): BoardCardSeed[] {
  return Array.from({ length: CARDS_PER_CHECK }, (_, index) =>
    richCard(index + 1),
  );
}

/** Opens the board with 10 rich cards once every card shows its assignee, so
 * that no card grows after the test has measured where to press. */
async function openRichBoard(page: Page): Promise<void> {
  await openBoard(page, richCards(), { agents: AGENT_SEED }, TEN_CARDS_TALL);
  await expect(page.locator("[data-part=assignee]")).toHaveCount(
    CARDS_PER_CHECK,
  );
}

function partOf(page: Page, title: string, part: string): Locator {
  if (part === "title") return titleButton(page, title);
  return cardOf(page, title).locator(`[data-part=${part}]`).first();
}

async function clickPartOf(page: Page, title: string, part: string) {
  if (part !== "space") return partOf(page, title, part).click();
  const box = await cardOf(page, title).boundingBox();
  if (box === null) throw new Error(`no box for ${title}`);
  const bottomPadding = 4;
  await cardOf(page, title).click({
    position: { x: box.width / 2, y: box.height - bottomPadding },
  });
}

/** A press and a release in place on the target, as the browser sends them
 * after a selection: the real press would collapse the selection first. */
async function pressAndReleaseOn(target: Locator) {
  const box = await target.boundingBox();
  if (box === null) throw new Error("the target has no box");
  const point = { clientX: box.x + 2, clientY: box.y + 2 };
  await target.dispatchEvent("pointerdown", point);
  await target.dispatchEvent("click", { ...point, detail: 1 });
}

const selectTextOf = (target: Locator) =>
  target.evaluate((element) => {
    const range = document.createRange();
    range.selectNodeContents(element);
    const selection = window.getSelection();
    selection?.removeAllRanges();
    selection?.addRange(range);
  });

test("a click on 5 parts of each of 10 cards opens the page 50 of 50 times, and a click on Actions opens it 0 of 10 times (0090/SC-001)", async ({
  page,
}) => {
  // Slow on a loaded machine: 50 opened pages.
  test.slow();
  await openRichBoard(page);
  const dialog = cardPage(page);
  let opened = 0;

  for (let index = 1; index <= CARDS_PER_CHECK; index += 1) {
    for (const part of [...CLICK_PARTS, "space"]) {
      await clickPartOf(page, `Card ${index}`, part);
      await expect(dialog).toBeVisible({ timeout: OPEN_WINDOW_LIMIT_MS });
      opened += 1;
      await page.keyboard.press("Escape");
      await expect(dialog).toHaveCount(0);
    }
  }
  expect(opened).toBe(CARDS_PER_CHECK * 5);

  for (let index = 1; index <= CARDS_PER_CHECK; index += 1) {
    await page
      .getByRole("button", { name: `Actions for Card ${index}`, exact: true })
      .click();
    await expect(dialog).toHaveCount(0);
    await expect(
      page.getByRole("button", { name: `Open`, exact: true }),
    ).toBeVisible();
    await page
      .getByRole("button", { name: `Actions for Card ${index}`, exact: true })
      .click();
  }
});

test("10 drags to another column move 10 cards and open 0 pages (0090/SC-001)", async ({
  page,
}) => {
  await openRichBoard(page);
  const dialog = cardPage(page);

  for (let index = 1; index <= CARDS_PER_CHECK; index += 1) {
    await cardOf(page, `Card ${index}`).dragTo(column(page, "doing"));
    await expect(column(page, "doing")).toContainText(`Card ${index}`);
    await expect(dialog).toHaveCount(0);
  }
  expect(await sentFields(page, "board.move")).toHaveLength(CARDS_PER_CHECK);
});

test("10 selections inside cards open 0 pages (0090/SC-001)", async ({
  page,
}) => {
  await openRichBoard(page);
  const dialog = cardPage(page);

  for (let index = 1; index <= CARDS_PER_CHECK; index += 1) {
    const excerpt = partOf(page, `Card ${index}`, "excerpt");
    await selectTextOf(excerpt);
    await pressAndReleaseOn(excerpt);
    await expect(dialog).toHaveCount(0);
  }

  // The same press and release with nothing selected opens the page.
  const excerpt = partOf(page, "Card 1", "excerpt");
  await page.evaluate(() => window.getSelection()?.removeAllRanges());
  await pressAndReleaseOn(excerpt);
  await expect(dialog).toBeVisible();
});

test("a move of more than 4 pixels between press and release opens nothing (0090/D8)", async ({
  page,
}) => {
  await openBoard(page, [richCard(1)], { agents: AGENT_SEED });
  const excerpt = partOf(page, "Card 1", "excerpt");
  const box = await excerpt.boundingBox();
  if (box === null) throw new Error("the excerpt has no box");
  await excerpt.dispatchEvent("pointerdown", {
    clientX: box.x + 2,
    clientY: box.y + 2,
  });
  await excerpt.dispatchEvent("click", {
    clientX: box.x + 2 + 5,
    clientY: box.y + 2,
    detail: 1,
  });
  await expect(cardPage(page)).toHaveCount(0);
});

test("a card with all 6 parts shows them, a title-only card shows its title and last change, and both meet the contrast in the Light and the Dark theme (0090/SC-002)", async ({
  page,
}) => {
  await openBoard(
    page,
    [
      { ...richCard(1), projectId: DOCS_PROJECT.id },
      { title: "Only a title", status: "doing", changedAt: Date.now() },
    ],
    { agents: AGENT_SEED, projects: [DOCS_PROJECT] },
  );
  const full = cardOf(page, "Card 1");
  await expect(full.locator("[data-part=excerpt]")).toHaveText(
    "Write the guide for card 1.",
  );
  await expect(full.locator("[data-part=assignee]")).toContainText("Ada");
  await expect(full.locator("[data-part=project]")).toHaveText("Docs");
  await expect(full.locator("[data-part=count]")).toHaveText([
    "2 comments",
    "1 attachment",
  ]);
  await expect(full.locator("[data-part=changed] time")).toHaveText(
    "3 hours ago",
  );
  await expect(full.locator("[data-part=changed] time")).toHaveAttribute(
    "title",
    /\d/,
  );
  await expect(titleButton(page, "Card 1")).toHaveAccessibleDescription(
    /Changed by you, .*\d/,
  );

  const bare = cardOf(page, "Only a title");
  await expect(bare.locator("[data-part=excerpt]")).toHaveCount(0);
  await expect(bare.locator("[data-part=count]")).toHaveCount(0);
  await expect(bare.locator("[data-part=meta]")).toHaveCount(0);
  await expect(bare.locator("[data-part=changed]")).toContainText("by you");

  for (const colorScheme of ["light", "dark"] as const) {
    await page.emulateMedia({ colorScheme });
    const measures = await measureCardContrast(
      full,
      titleButton(page, "Card 1"),
    );
    expect(measures).toHaveLength(8);
    for (const measure of measures) {
      expect(
        measure.ratio,
        `${colorScheme} ${measure.name}`,
      ).toBeGreaterThanOrEqual(measure.minimum);
    }
    expect(await colorContrastViolations(page)).toEqual([]);
  }
});

test("cards with long titles and bodies show no sideways scroll at 360 px and at 200% zoom (0090/SC-002)", async ({
  page,
}) => {
  const longWord = "W".repeat(TITLE_MAX);
  const cards = [
    { ...richCard(1), title: longWord, note: longWord.repeat(8) },
    { ...richCard(2), note: "long words ".repeat(400) },
  ];
  await openBoard(page, cards, { agents: AGENT_SEED });
  for (const viewport of [PHONE, ZOOMED]) {
    await page.setViewportSize(viewport);
    await expect(titleButton(page, longWord)).toBeVisible();
    await expectNoSidewaysScroll(page);
  }
});
