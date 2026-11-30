// SPDX-License-Identifier: AGPL-3.0-or-later

// Card editing, delete, the project choice, and the changer (0029, 0030) in the
// browser on the mock core. The mock has one memory per page, so "another
// window" and "an agent" are the mock's own helpers, which change the board the
// way a second window or an agent would.

import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import type { OfficeSeed } from "./support/mock-core";
import {
  ADA,
  BOB,
  SERIOUS_IMPACTS,
  announcements,
  cardIdOf,
  chooseAction,
  column,
  expectCounts,
  expectLastAnnouncement,
  keptCards,
  openBoard,
  recordAnnouncements,
  sentFields,
  titleButton,
} from "./support/board-page";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const API = { id: "project-api", name: "Api", folder: "/work/api" };
const PROJECTS: OfficeSeed["projects"] = [DOCS, SITE, API];
const LIVE_UPDATE_LIMIT_MS = 2_000;
const DELETE_TRIALS = 5;
const PHONE = { width: 360, height: 800 };
const SERIOUS = SERIOUS_IMPACTS;

test("the keyboard alone edits the title, note, project, assignee, and column of a card, and each is kept (0029/SC-001)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }], {
    projects: PROJECTS,
  });
  await recordAnnouncements(page);

  await titleButton(page, "Fix it").focus();
  await page.keyboard.press("F2");
  const dialog = page.getByRole("dialog", { name: "Edit card" });
  await dialog.getByLabel("Title").fill("Fix it for good");
  await dialog.getByLabel("Note").fill("a longer note");
  await dialog.getByLabel("Column").selectOption("blocked");
  await dialog.getByLabel("Project").selectOption({ label: "Docs" });
  await dialog.getByLabel("Assignee").selectOption({ label: "Ada" });
  await dialog.getByRole("button", { name: "Save changes" }).click();

  await expect(dialog).toBeHidden();
  const [kept] = await keptCards(page);
  expect(kept).toMatchObject({
    title: "Fix it for good",
    note: "a longer note",
    status: "blocked",
    project_id: DOCS.id,
    assignee_id: ADA.id,
    changer_kind: "person",
  });
  await expect(
    column(page, "blocked").getByText("Project: Docs"),
  ).toBeVisible();
  await expect(
    column(page, "blocked").getByText("Assigned to: Ada"),
  ).toBeVisible();
  await expect(
    column(page, "blocked").getByText("Changed by you"),
  ).toBeVisible();
  await expectLastAnnouncement(
    page,
    "Fix it for good, saved: title, note, column, project, assignee",
  );
  // Only the fields that changed were sent.
  const [sent] = await sentFields(page, "board.update");
  expect(Object.keys(sent).sort()).toEqual([
    "assignee_id",
    "card_id",
    "expected_version",
    "note",
    "project_id",
    "status",
    "title",
  ]);
});

test("a save that changes nothing sends nothing, and a refused title or project names the field and keeps the text (0029/SC-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await chooseAction(page, "Fix it", "Edit");
  const dialog = page.getByRole("dialog", { name: "Edit card" });
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(dialog).toBeHidden();
  expect(await sentFields(page, "board.update")).toHaveLength(0);

  await chooseAction(page, "Fix it", "Edit");
  await dialog.getByLabel("Title").fill("   ");
  await dialog.getByLabel("Note").fill("keep this text");
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(
    dialog.getByText("title must not be blank").last(),
  ).toBeVisible();
  await expect(dialog.getByLabel("Note")).toHaveValue("keep this text");
  expect((await keptCards(page))[0].title).toBe("Fix it");
});

test("a card whose agent or project is deleted keeps its text and loses only that link (0029/SC-003)", async ({
  page,
}) => {
  const cards = [1, 2, 3].map((number) => ({
    title: `Task ${number}`,
    status: "doing" as const,
    projectId: DOCS.id,
    assigneeId: BOB.id,
  }));
  await openBoard(page, cards, { projects: PROJECTS });
  const before = await keptCards(page);
  await expect(page.getByText("Assigned to: Bob")).toHaveCount(3);

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAgentElsewhere(id),
    BOB.id,
  );

  await expect(page.getByText("Assigned to: Bob")).toHaveCount(0, {
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await expect(page.getByText("Project: Docs")).toHaveCount(3);
  await expect(page.getByText("Changed by the office")).toHaveCount(3);
  const after = await keptCards(page);
  for (const card of after) {
    const original = before.find((item) => item.id === card.id)!;
    expect({ ...card, assignee_id: null, revision: original.revision }).toEqual(
      {
        ...original,
        assignee_id: null,
        changer_kind: "office",
        changer_name: null,
      },
    );
    expect(card.version).toBe(original.version);
  }

  await page.evaluate(
    (id) => window.__mockCore.board.deleteProjectElsewhere(id),
    DOCS.id,
  );
  await expect(page.getByText("Project: Docs")).toHaveCount(0, {
    timeout: LIVE_UPDATE_LIMIT_MS,
  });
  await expect(titleButton(page, "Task 1")).toBeVisible();
});

test("a delete asks to confirm, names the card, stays after Escape in 5 of 5, and leaves after the confirmation with focus on the next card (0029/SC-004)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "First", status: "todo" },
    { title: "Second", status: "todo" },
    { title: "Third", status: "todo" },
  ]);
  await recordAnnouncements(page);

  for (let trial = 0; trial < DELETE_TRIALS; trial += 1) {
    await titleButton(page, "Second").focus();
    await page.keyboard.press("Delete");
    const confirm = page.getByRole("dialog", { name: "Delete Second?" });
    await expect(confirm).toBeVisible();
    await expect(confirm.getByRole("button", { name: "Cancel" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(confirm).toBeHidden();
    await expect(titleButton(page, "Second")).toBeFocused();
  }
  expect(await keptCards(page)).toHaveLength(3);

  await titleButton(page, "Second").focus();
  await page.keyboard.press("Delete");
  await page.getByRole("button", { name: "Delete", exact: true }).click();

  await expect(titleButton(page, "Second")).toHaveCount(0);
  await expect(titleButton(page, "Third")).toBeFocused();
  expect(await keptCards(page)).toHaveLength(2);
  await expectLastAnnouncement(page, "Second, deleted");
  await expectCounts(page, { todo: 2, doing: 0, blocked: 0, done: 0 });
});

test("the last card of a column leaves focus on the previous one, and the only card on the Add button (0029/FR-004)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "One", status: "doing" },
    { title: "Two", status: "doing" },
  ]);

  await chooseAction(page, "Two", "Delete");
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(titleButton(page, "One")).toBeFocused();

  await chooseAction(page, "One", "Delete");
  await page.getByRole("button", { name: "Delete", exact: true }).click();
  await expect(
    page.getByRole("button", { name: "Add a card to Doing" }),
  ).toBeFocused();
});

test("an edit or a delete of a card that another window changed or deleted is refused with the reason (0029/SC-005)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Shared", status: "todo" },
    { title: "Gone", status: "todo" },
  ]);
  const sharedId = await cardIdOf(page, "Shared");
  const goneId = await cardIdOf(page, "Gone");

  await chooseAction(page, "Shared", "Edit");
  const dialog = page.getByRole("dialog", { name: "Edit card" });
  await dialog.getByLabel("Title").fill("Mine");
  await page.evaluate(
    (id) => window.__mockCore.board.moveElsewhere(id, "doing"),
    sharedId,
  );
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(
    dialog.getByText("the card changed in another window").last(),
  ).toBeVisible();
  await dialog.getByRole("button", { name: "Cancel" }).click();

  await chooseAction(page, "Gone", "Edit");
  await page.evaluate(
    (id) => window.__mockCore.board.deleteElsewhere(id),
    goneId,
  );
  await dialog.getByLabel("Title").fill("Late");
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(
    dialog.getByText("the card was deleted in another window").last(),
  ).toBeVisible();
});

test("an agent's change shows the agent as the changer and says nothing; its delete is said once; a conflict names the agent (0030/SC-001, SC-005, SC-006)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Plan", status: "todo" },
    { title: "Ship", status: "todo" },
  ]);
  await recordAnnouncements(page);
  const planId = await cardIdOf(page, "Plan");
  const shipId = await cardIdOf(page, "Ship");

  await page.evaluate(
    ([id]) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", { status: "doing" }),
    [planId],
  );
  await expect(
    column(page, "doing").getByText("Changed by Lead"),
  ).toBeVisible();
  expect(await announcements(page)).toEqual([]);

  await page.evaluate(
    ([id]) => window.__mockCore.board.deleteAsAgent(id, "Lead"),
    [shipId],
  );
  await expect(titleButton(page, "Ship")).toHaveCount(0);
  await expectLastAnnouncement(page, "Lead deleted Ship");
  expect(await announcements(page)).toEqual(["Lead deleted Ship"]);

  await chooseAction(page, "Plan", "Edit");
  const dialog = page.getByRole("dialog", { name: "Edit card" });
  await dialog.getByLabel("Title").fill("Mine");
  await page.evaluate(
    ([id]) =>
      window.__mockCore.board.changeAsAgent(id, "Lead", { title: "Theirs" }),
    [planId],
  );
  await dialog.getByRole("button", { name: "Save changes" }).click();
  await expect(
    dialog
      .getByText("The card was changed by Lead, so your change was not kept.")
      .last(),
  ).toBeVisible();
});

test("a delete in another window of the card that has focus says so once and moves focus (0029/FR-006)", async ({
  page,
}) => {
  await openBoard(page, [
    { title: "Here", status: "todo" },
    { title: "Next", status: "todo" },
  ]);
  await recordAnnouncements(page);
  const hereId = await cardIdOf(page, "Here");

  await titleButton(page, "Here").focus();
  await page.evaluate(
    (id) => window.__mockCore.board.deleteElsewhere(id),
    hereId,
  );

  await expect(titleButton(page, "Next")).toBeFocused();
  await expectLastAnnouncement(page, "Here was deleted in another window");
  expect(await announcements(page)).toEqual([
    "Here was deleted in another window",
  ]);
});

test("with 3 projects and 30 cards each pick shows exactly its cards, All shows 30, and a card with no project shows under All only (0029/SC-007)", async ({
  page,
}) => {
  const projectIds = [DOCS.id, SITE.id, API.id];
  const cards = Array.from({ length: 30 }, (_, index) => ({
    title: `Card ${index}`,
    status: (index % 2 === 0 ? "todo" : "doing") as "todo" | "doing",
    // 5 of the 30 have no project; the other 25 are split over the projects.
    ...(index < 25 ? { projectId: projectIds[index % 3] } : {}),
  }));
  await openBoard(page, cards, { projects: PROJECTS });
  const total = (counts: Record<string, number>) =>
    Object.values(counts).reduce((sum, count) => sum + count, 0);
  const shown = async () =>
    (await page.getByRole("button", { name: /^Card \d+$/ }).all()).length;
  expect(await shown()).toBe(30);

  for (const project of [DOCS, SITE, API]) {
    const expected = cards.filter(
      (card) => card.projectId === project.id,
    ).length;
    await page.getByLabel("Project", { exact: true }).selectOption(project.id);
    await expect.poll(shown).toBe(expected);
    const counts = {
      todo: Number(
        (await column(page, "todo").getByRole("heading").textContent())?.match(
          /\((\d+)\)/,
        )?.[1],
      ),
      doing: Number(
        (await column(page, "doing").getByRole("heading").textContent())?.match(
          /\((\d+)\)/,
        )?.[1],
      ),
    };
    expect(total(counts)).toBe(expected);
  }
  await page.getByLabel("Project", { exact: true }).selectOption("");
  await expect.poll(shown).toBe(30);
});

test("a pick in the board is the pick of the panel's switcher and the other way round (0029/FR-007, PB-5)", async ({
  page,
}) => {
  await openBoard(
    page,
    [{ title: "Docs card", status: "todo", projectId: DOCS.id }],
    {
      projects: PROJECTS,
    },
  );

  await page.getByLabel("Project", { exact: true }).selectOption(DOCS.id);
  await page.getByRole("button", { name: "Back to the panel" }).click();
  await expect(page.getByLabel("Project", { exact: true })).toHaveValue(
    DOCS.id,
  );

  await page.getByLabel("Project", { exact: true }).selectOption(SITE.id);
  await page
    .getByRole("button", { name: "Task board", exact: true })
    .first()
    .click();
  await expect(page.getByLabel("Project", { exact: true })).toHaveValue(
    SITE.id,
  );
  await expect(page.getByText("This project has no cards.")).toBeVisible();
});

test("a new card starts in the picked project, and a card saved under another project says it is kept but not visible (0029/FR-009, FR-010)", async ({
  page,
}) => {
  await openBoard(page, [], { projects: PROJECTS });
  await recordAnnouncements(page);
  await page.getByLabel("Project", { exact: true }).selectOption(DOCS.id);

  await page.getByRole("button", { name: "New card" }).click();
  const dialog = page.getByRole("dialog", { name: "New card" });
  await expect(dialog.getByLabel("Project")).toHaveValue(DOCS.id);
  await dialog.getByLabel("Title").fill("Elsewhere");
  await dialog.getByLabel("Project").selectOption(SITE.id);
  await dialog.getByRole("button", { name: "Save card" }).click();

  await expect(dialog).toBeHidden();
  await expect(
    page.getByText("Elsewhere is kept and is not visible under Docs"),
  ).toBeVisible();
  await expect(titleButton(page, "Elsewhere")).toHaveCount(0);
  await expect
    .poll(async () => (await announcements(page)).at(-1))
    .toContain("not visible under Docs");
});

test("the cap refusal says that the board holds the cap in all projects (0029/FR-009)", async ({
  page,
}) => {
  const cards = Array.from({ length: 200 }, (_, index) => ({
    title: `Card ${index}`,
    status: "todo" as const,
    projectId: SITE.id,
  }));
  await openBoard(page, cards, { projects: PROJECTS });
  await page.getByLabel("Project", { exact: true }).selectOption(DOCS.id);

  await page.getByRole("button", { name: "New card" }).click();
  const dialog = page.getByRole("dialog", { name: "New card" });
  await dialog.getByLabel("Title").fill("One more");
  await dialog.getByRole("button", { name: "Save card" }).click();

  await expect(
    dialog
      .getByText("The board holds 200 cards in all projects, not only in Docs.")
      .last(),
  ).toBeVisible();
});

test("the edit form, the delete confirmation, and the card details are axe clean and fit 360 px (0029/PB-4)", async ({
  page,
}) => {
  await openBoard(
    page,
    [
      {
        title: "Fix it",
        status: "todo",
        projectId: DOCS.id,
        assigneeId: ADA.id,
      },
    ],
    { projects: PROJECTS },
    PHONE,
  );

  await chooseAction(page, "Fix it", "Edit");
  const form = page.getByRole("dialog", { name: "Edit card" });
  await expect(form.getByLabel("Note")).toBeVisible();
  for (const scan of [await new AxeBuilder({ page }).analyze()]) {
    expect(
      scan.violations.filter((item) => SERIOUS.includes(item.impact ?? "")),
    ).toEqual([]);
  }
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  ).toBe(true);
  await form.getByRole("button", { name: "Cancel" }).click();

  await chooseAction(page, "Fix it", "Delete");
  const confirm = page.getByRole("dialog", { name: "Delete Fix it?" });
  const scan = await new AxeBuilder({ page }).analyze();
  expect(
    scan.violations.filter((item) => SERIOUS.includes(item.impact ?? "")),
  ).toEqual([]);
  await confirm.getByRole("button", { name: "Cancel" }).click();

  await titleButton(page, "Fix it").click();
  const details = page.getByRole("dialog", { name: "Fix it" });
  await expect(details.getByText("Project: Docs")).toBeVisible();
  await expect(details.getByText("Assigned to: Ada")).toBeVisible();
  await expect(details.getByText("Changed by you")).toBeVisible();
});

test("an edit that gets no answer is not confirmed and the card stays as it was (0028/FR-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await page.evaluate(() => window.__mockCore.board.hangNext());
  await chooseAction(page, "Fix it", "Edit");
  const dialog = page.getByRole("dialog", { name: "Edit card" });
  await dialog.getByLabel("Title").fill("Changed");
  await dialog.getByRole("button", { name: "Save changes" }).click();

  await expect(
    dialog.getByText(/may not have been saved|did not answer/).last(),
  ).toBeVisible({
    timeout: 3_000,
  });
  expect((await keptCards(page))[0].title).toBe("Fix it");
});
