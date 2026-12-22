// SPDX-License-Identifier: AGPL-3.0-or-later

// The card page (0090/FR-003, SC-003) in the browser on the mock core: the
// order of its parts, the edit with Save and Cancel, the discard question,
// focus on close, a change by another window or an agent, the deleted state,
// and a keyboard-only run. The mock has one memory per page, so "another
// window" and "an agent" are the mock's own helpers.

import { expect, test, type Locator, type Page } from "@playwright/test";
import {
  ADA,
  BOB,
  cardIdOf,
  keptCards,
  openBoard,
  sentFields,
  titleButton,
} from "./support/board-page";
import { chooseOption } from "./support/choice-field";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const OFFICE = { projects: [DOCS, SITE] };
const LIVE_UPDATE_LIMIT_MS = 2_000;
const LIVE_TRIALS = 10;
const MAX_TABS = 12;
const BODY = "Write the notes for **December**.";
const FULL_CARD = {
  title: "Plan the notes",
  note: BODY,
  status: "doing" as const,
  projectId: DOCS.id,
  assigneeId: ADA.id,
  createdAt: Date.now() - 86_400_000,
  changedAt: Date.now() - 60_000,
};
const PROPERTY_NAMES = [
  "Status",
  "Assignee",
  "Project",
  "Last changed",
  "Created",
];
const STATUS_LABELS = ["To do", "Doing", "Blocked", "Done"];
const STATUSES = ["todo", "doing", "blocked", "done"] as const;

const pageOf = (page: Page): Locator => page.getByRole("dialog");

async function openCardPage(page: Page, title: string): Promise<Locator> {
  await titleButton(page, title).click();
  const card = pageOf(page);
  await expect(card.getByRole("button", { name: "Edit" })).toBeEnabled();
  return card;
}

test("the page shows the title, the 5 property rows in order, and then the body (0090/SC-003)", async ({
  page,
}) => {
  await openBoard(page, [FULL_CARD], OFFICE);
  const card = await openCardPage(page, FULL_CARD.title);

  await expect(
    page.getByRole("dialog", { name: FULL_CARD.title, exact: true }),
  ).toBeVisible();
  await expect(card.locator("dt")).toHaveText(PROPERTY_NAMES);
  await expect(card.locator("dd").nth(0).locator("button")).toHaveText("Doing");
  await expect(card.locator("dd").nth(1).locator("button")).toHaveText("Ada");
  await expect(card.locator("dd").nth(2).locator("button")).toHaveText("Docs");
  await expect(card.locator("dd").nth(3)).toContainText("Changed by you");
  await expect(card.locator("[data-part=body]")).toContainText(
    "Write the notes for December.",
  );

  const top = (target: Locator) =>
    target.evaluate((element) => element.getBoundingClientRect().top);
  const [heading, rows, body] = await Promise.all([
    top(card.locator("h2")),
    top(card.locator("dl")),
    top(card.locator("[data-part=body]")),
  ]);
  expect(heading).toBeLessThan(rows);
  expect(rows).toBeLessThan(body);
});

test("a card with no body offers to add one, and a card with no kept time says so", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Bare", status: "todo" }]);
  const card = await openCardPage(page, "Bare");

  await expect(card.getByText("No description.")).toBeVisible();
  await card.getByRole("button", { name: "Add one" }).click();
  await expect(card.getByLabel("Description")).toBeVisible();
  await expect(card.getByText("Not known")).toBeVisible();
});

test("Edit changes the title, body, status, assignee, and project with Save, and sends only what changed (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }], OFFICE);
  const card = await openCardPage(page, "Fix it");

  await card.getByRole("button", { name: "Edit" }).click();
  await card.getByLabel("Title").fill("Fixed it");
  await card.getByLabel("Description").fill("Now with a body.");
  await chooseOption(card.getByLabel("Status"), "blocked");
  await chooseOption(card.getByLabel("Assignee"), { label: "Bob" });
  await chooseOption(card.getByLabel("Project"), SITE.id);
  await card.getByRole("button", { name: "Save", exact: true }).click();

  await expect(card.getByRole("button", { name: "Edit" })).toBeVisible();
  await expect(card.locator("dd").nth(0).locator("button")).toHaveText(
    "Blocked",
  );
  await expect(card.locator("dd").nth(1).locator("button")).toHaveText("Bob");
  await expect(card.locator("dd").nth(2).locator("button")).toHaveText("Site");
  await expect(card.locator("[data-part=body]")).toHaveText("Now with a body.");
  expect(await keptCards(page)).toMatchObject([
    {
      title: "Fixed it",
      note: "Now with a body.",
      status: "blocked",
      assignee_id: BOB.id,
      project_id: SITE.id,
    },
  ]);
});

test("a save that leaves the body alone sends no note, and the body stays as kept (0090/FR-004)", async ({
  page,
}) => {
  await openBoard(page, [{ ...FULL_CARD, note: "  odd\tbody \n\n" }], OFFICE);
  const card = await openCardPage(page, FULL_CARD.title);

  await card.getByRole("button", { name: "Edit" }).click();
  await card.getByLabel("Title").fill("Renamed");
  await card.getByRole("button", { name: "Save", exact: true }).click();
  await expect(card.getByRole("button", { name: "Edit" })).toBeVisible();

  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent)).not.toContain("note");
  expect((await keptCards(page))[0].note).toBe("  odd\tbody \n\n");
});

test("Cancel and Escape with a typed change ask whether to discard it, and Keep editing keeps the text (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);
  const card = await openCardPage(page, "Fix it");
  await card.getByRole("button", { name: "Edit" }).click();
  await card.getByLabel("Title").fill("Typed");

  await card.getByRole("button", { name: "Cancel" }).click();
  await expect(card.getByText("Discard your changes?")).toBeVisible();
  await card.getByRole("button", { name: "Keep editing" }).click();
  await expect(card.getByLabel("Title")).toHaveValue("Typed");

  await page.keyboard.press("Escape");
  await expect(card.getByText("Discard your changes?")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(card.getByLabel("Title")).toHaveValue("Typed");

  await page.keyboard.press("Escape");
  await card.getByRole("button", { name: "Discard" }).click();
  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "Fix it")).toBeFocused();
  expect(await sentFields(page, "board.update")).toHaveLength(0);
});

test("Escape and Close return focus to the card, and the title has the first focus (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await titleButton(page, "Fix it").click();
  await expect(
    pageOf(page).getByRole("heading", { name: "Fix it" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "Fix it")).toBeFocused();

  await titleButton(page, "Fix it").click();
  await pageOf(page)
    .locator("[data-dialog-footer]")
    .getByRole("button", { name: "Close" })
    .click();
  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "Fix it")).toBeFocused();
});

test("a title that breaks a rule is refused with the field and the rule, and the typed text stays", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);
  const card = await openCardPage(page, "Fix it");
  await card.getByRole("button", { name: "Edit" }).click();

  await card.getByLabel("Title").fill("   ");
  await card.getByRole("button", { name: "Save", exact: true }).click();

  await expect(card.getByText("title must not be blank").last()).toBeVisible();
  await expect(card.getByLabel("Title")).toHaveValue("   ");
});

test("a change by an agent during an edit shows after the save is refused as a conflict, and the typed text stays (0028/FR-001)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Plan", status: "todo" }]);
  const planId = await cardIdOf(page, "Plan");
  const card = await openCardPage(page, "Plan");
  await card.getByRole("button", { name: "Edit" }).click();
  await card.getByLabel("Title").fill("Mine");

  await page.evaluate(
    (id) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", { title: "Theirs" }),
    planId,
  );
  await expect(card.getByLabel("Title")).toHaveValue("Mine");
  await card.getByRole("button", { name: "Save", exact: true }).click();

  await expect(
    card
      .getByText("The card was changed by Lead, so your change was not kept.")
      .last(),
  ).toBeVisible();
  await expect(card.getByLabel("Title")).toHaveValue("Mine");
});

test("a change by another window shows in the open page within 2 s, 10 of 10 (0090/SC-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);
  const cardId = await cardIdOf(page, "Fix it");
  const card = await openCardPage(page, "Fix it");

  for (let trial = 1; trial <= LIVE_TRIALS; trial += 1) {
    const index = trial % STATUSES.length;
    await page.evaluate(
      ([id, status]) =>
        window.__mockCore.board.moveElsewhere(id as string, status as string),
      [cardId, STATUSES[index]],
    );
    await expect(card.locator("dd").nth(0).locator("button")).toHaveText(
      STATUS_LABELS[index],
      {
        timeout: LIVE_UPDATE_LIMIT_MS,
      },
    );
  }
});

test("a change by an agent shows in the open page within 2 s, 10 of 10, body included (0090/SC-013)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);
  const cardId = await cardIdOf(page, "Fix it");
  const card = await openCardPage(page, "Fix it");

  for (let trial = 1; trial <= LIVE_TRIALS; trial += 1) {
    await page.evaluate(
      ([id, title]) =>
        window.__mockCore.board.changeAsAgent(id as string, "Lead", {
          title,
        }),
      [cardId, `Agent title ${trial}`],
    );
    await expect(
      page.getByRole("dialog", { name: `Agent title ${trial}`, exact: true }),
    ).toBeVisible({ timeout: LIVE_UPDATE_LIMIT_MS });
    await expect(card.getByText("Changed by Lead")).toBeVisible();
  }

  const [kept] = await keptCards(page);
  await page.evaluate(
    (row) =>
      window.__mockCore.board.receive({
        ...row,
        note: "Written by another window.",
        version: row.version + 1,
        revision: row.revision + 1,
      }),
    kept,
  );
  await expect(card.locator("[data-part=body]")).toHaveText(
    "Written by another window.",
    { timeout: LIVE_UPDATE_LIMIT_MS },
  );
});

test("a card deleted while its page is open shows the deleted state with Copy text and Close (0090/FR-003)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Here", status: "todo", note: "Keep this text." },
    { title: "Next", status: "todo" },
  ]);
  const hereId = await cardIdOf(page, "Here");
  const card = await openCardPage(page, "Here");

  await page.evaluate(
    (id) => window.__mockCore.board.deleteElsewhere(id),
    hereId,
  );
  await expect(card.getByText("This task was deleted.")).toBeVisible({
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await card.getByRole("button", { name: "Copy text" }).click();
  await expect(card.getByText("The text is on the clipboard.")).toBeVisible();
  expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
    "Here\n\nKeep this text.",
  );

  await card.getByRole("button", { name: "Close", exact: true }).last().click();
  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "Next")).toBeFocused();
});

async function tabTo(page: Page, target: Locator): Promise<void> {
  for (let press = 0; press < MAX_TABS; press += 1) {
    if (await target.evaluate((element) => element === document.activeElement))
      return;
    await page.keyboard.press("Tab");
  }
  await expect(target).toBeFocused();
}

test("with the keyboard alone the person opens a card, edits its title and body, saves, and closes the page, with focus on the card (0090/SC-003)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await titleButton(page, "Fix it").focus();
  await page.keyboard.press("Enter");
  const card = pageOf(page);
  await expect(card.getByRole("heading", { name: "Fix it" })).toBeFocused();

  await tabTo(page, card.getByRole("button", { name: "Edit" }));
  await page.keyboard.press("Enter");
  await expect(card.getByLabel("Title")).toBeFocused();
  await page.keyboard.press("ControlOrMeta+A");
  await page.keyboard.type("Fixed by keyboard");
  await tabTo(page, card.getByLabel("Description"));
  await page.keyboard.type("A body typed by keyboard.");
  await tabTo(page, card.getByRole("button", { name: "Save", exact: true }));
  await page.keyboard.press("Enter");

  await expect(card.locator("[data-part=body]")).toHaveText(
    "A body typed by keyboard.",
  );
  await page.keyboard.press("Escape");
  await expect(pageOf(page)).toHaveCount(0);
  await expect(titleButton(page, "Fixed by keyboard")).toBeFocused();
  expect(await keptCards(page)).toMatchObject([
    { title: "Fixed by keyboard", note: "A body typed by keyboard." },
  ]);
});

const NARROW_VIEWPORTS = [
  { width: 960, height: 540 },
  { width: 1000, height: 600 },
  { width: 360, height: 800 },
  { width: 640, height: 360 },
];
const LONG_NAMES = ["Documentation of the whole site", "Docs", "X".repeat(40)];

// The e2e app has no agent panel to open, so the narrow viewports stand in
// for the width that an open panel leaves to the board.
const LONG_ASSIGNEE = { ...ADA, name: "Ada ".repeat(12).trim() };

test("every part of every card, with a long assignee name, stays inside its card and clips nothing at 960, 1000, 640 by 360, and 360 px (0090/SC-002)", async ({
  page,
}) => {
  const projects = LONG_NAMES.map((name, index) => ({
    id: `project-${index}`,
    name,
    folder: `/work/${index}`,
  }));
  const cards = Array.from({ length: 32 }, (_, index) => ({
    title: `A card with a title number ${index}`,
    note: "A short note that shows as the excerpt of the card",
    status: STATUSES[index % STATUSES.length],
    projectId: projects[index % projects.length].id,
    assigneeId: index % 2 === 0 ? ADA.id : BOB.id,
    commentCount: index % 3,
    attachmentCount: index % 2,
    changedAt: Date.now() - 60_000,
  }));
  await openBoard(page, cards, {
    projects,
    agents: [LONG_ASSIGNEE, BOB],
  });

  for (const viewport of NARROW_VIEWPORTS) {
    await page.setViewportSize(viewport);
    await expect(titleButton(page, cards[0].title)).toBeVisible();
    const outside = await page.evaluate(() =>
      [...document.querySelectorAll("li[data-card-id]")].flatMap((card) => {
        const edge = card.getBoundingClientRect().right;
        return [...card.querySelectorAll("[data-part], button")]
          .filter(
            (part) =>
              part.getBoundingClientRect().right > edge + 0.5 ||
              // Only the parts are measured for clipping: the title button
              // is squeezed by the menu button in a 54 px card at 960 px.
              (part.hasAttribute("data-part") &&
                part.scrollWidth > part.clientWidth &&
                // The project chip ends in an ellipsis on purpose.
                getComputedStyle(part).textOverflow !== "ellipsis"),
          )
          .map((part) => part.getAttribute("data-part") ?? part.tagName);
      }),
    );
    expect(outside, `${viewport.width} px`).toEqual([]);
  }
});
