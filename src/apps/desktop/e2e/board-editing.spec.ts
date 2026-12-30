// SPDX-License-Identifier: AGPL-3.0-or-later

// Card editing, delete, the project choice, and the changer (0029, 0030) in the
// browser on the mock core. The mock has one memory per page, so "another
// window" and "an agent" are the mock's own helpers, which change the board the
// way a second window or an agent would.

import { expect, test, type Locator, type Page } from "@playwright/test";
import { installMockCore, type OfficeSeed } from "./support/mock-core";
import { openView } from "./support/navigation";
import {
  ADA,
  BOB,
  PHONE,
  ZOOMED,
  announcements,
  cardIdOf,
  chooseAction,
  column,
  expectCounts,
  expectLastAnnouncement,
  expectNoSeriousViolations,
  expectNoSidewaysScroll,
  keptCards,
  openBoard,
  openSecondWindow,
  recordAnnouncements,
  sendCardToSecondWindow,
  sentFields,
  titleButton,
  cardPage,
  startDescription,
  keepDescription,
  titleOf,
  renameCard,
  enterTitle,
  deleteFromPage,
} from "./support/board-page";
import { chooseOption } from "./support/choice-field";

const DOCS = { id: "project-docs", name: "Docs", folder: "/work/docs" };
const SITE = { id: "project-site", name: "Site", folder: "/work/site" };
const API = { id: "project-api", name: "Api", folder: "/work/api" };
const PROJECTS: OfficeSeed["projects"] = [DOCS, SITE, API];
const LIVE_UPDATE_LIMIT_MS = 2_000;
const LIVE_REGION_LIMIT_MS = 1_000;
const DELETE_TRIALS = 5;
const TITLE_MAX = 200;
const NOTE_MAX = 8192;
const CARDS_PER_PROJECT = 10;
const CARDS_WITHOUT_PROJECT = 5;
const HIDDEN_TRIALS = 5;

test("the keyboard alone edits the title, note, project, assignee, and column of a card, each step is kept, shows in a second window within 2 s, and ends with focus on the card (0029/SC-001)", async ({
  page,
}) => {
  const seed = [{ title: "Fix it", status: "todo" as const }];
  await openBoard(page, seed, { projects: PROJECTS });
  const second = await openSecondWindow(page, seed, { projects: PROJECTS });
  await recordAnnouncements(page);
  const inSecondWindow = { timeout: LIVE_UPDATE_LIMIT_MS };

  // One edit: F2 on the focused card and the change, kept in place; the
  // second window gets the card as the first one kept it.
  async function editByKeyboard(
    title: string,
    change: (dialog: Locator) => Promise<unknown>,
    kept: Record<string, unknown>,
  ): Promise<void> {
    await expect(titleButton(page, title)).toBeFocused();
    await page.keyboard.press("F2");
    const dialog = cardPage(page);
    await expect(
      dialog.getByRole("textbox", { name: "Description" }),
    ).toBeFocused();
    await change(dialog);
    await expect
      .poll(async () => (await keptCards(page))[0])
      .toMatchObject(kept);
    await titleOf(dialog).focus();
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
  }

  await titleButton(page, "Fix it").focus();
  await editByKeyboard(
    "Fix it",
    (dialog) => renameCard(dialog, "Fix it for good"),
    { title: "Fix it for good" },
  );

  await sendCardToSecondWindow(page, second, "Fix it for good");
  await expect(titleButton(second, "Fix it for good")).toBeVisible(
    inSecondWindow,
  );

  await editByKeyboard(
    "Fix it for good",
    async (dialog) => {
      const field = dialog.getByRole("textbox", { name: "Description" });
      await field.fill("a longer note");
      await field.press("ControlOrMeta+Enter");
    },
    { note: "a longer note" },
  );
  await sendCardToSecondWindow(page, second, "Fix it for good");
  await titleButton(second, "Fix it for good").click();
  await expect(
    second
      .getByRole("region", { name: "Fix it for good" })
      .getByText("a longer note"),
  ).toBeVisible(inSecondWindow);
  await second.keyboard.press("Escape");

  await editByKeyboard(
    "Fix it for good",
    (dialog) => chooseOption(dialog.getByLabel("Project"), { label: "Docs" }),
    { project_id: DOCS.id },
  );
  await sendCardToSecondWindow(page, second, "Fix it for good");
  await expect(second.getByText("Project: Docs")).toBeVisible(inSecondWindow);

  await editByKeyboard(
    "Fix it for good",
    (dialog) => chooseOption(dialog.getByLabel("Assignee"), { label: "Ada" }),
    { assignee_id: ADA.id },
  );
  await sendCardToSecondWindow(page, second, "Fix it for good");
  await expect(second.getByText("Assigned to: Ada")).toBeVisible(
    inSecondWindow,
  );

  await editByKeyboard(
    "Fix it for good",
    (dialog) => chooseOption(dialog.getByLabel("Status"), "blocked"),
    { status: "blocked" },
  );
  await sendCardToSecondWindow(page, second, "Fix it for good");
  await expect(
    column(second, "blocked").getByRole("button", {
      name: "Fix it for good",
      exact: true,
    }),
  ).toBeVisible(inSecondWindow);

  // The card is drawn again in the Blocked column, and focus is on it there.
  await expect(
    column(page, "blocked").getByRole("button", {
      name: "Fix it for good",
      exact: true,
    }),
  ).toBeFocused();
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
    column(page, "blocked").getByText("Changed by you"),
  ).toBeVisible();
  await expectLastAnnouncement(page, "Fix it for good, saved: column");
  // Each step sent only the field that changed.
  const sent = await sentFields(page, "board.update");
  expect(sent.map((fields) => Object.keys(fields).sort())).toEqual(
    ["title", "note", "project_id", "assignee_id", "status"].map((field) =>
      ["card_id", "expected_version", field].sort(),
    ),
  );
});

test("a title or a note that breaks a rule is refused 5 of 5 with the field and the rule, the text is kept, and the card is unchanged; a save that changes nothing sends nothing (0029/SC-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await chooseAction(page, "Fix it", "Edit");
  const dialog = cardPage(page);
  await keepDescription(dialog);
  expect(await sentFields(page, "board.update")).toHaveLength(0);

  const refusals = [
    { field: "Title", text: "   ", message: "title must not be blank" },
    {
      field: "Title",
      text: "t".repeat(TITLE_MAX + 1),
      message: `title must have at most ${TITLE_MAX} characters`,
    },
    {
      field: "Title",
      text: "a\u0007b",
      message: "title must not have control characters",
    },
    {
      field: "Description",
      text: "n".repeat(NOTE_MAX + 1),
      message: `description must have at most ${NOTE_MAX} characters`,
    },
    {
      field: "Description",
      text: "a\u0007b",
      // The editor shows a sign before the control character and keeps it.
      shown: "a\u2407\u0007b",
      message: "description must not have control characters",
    },
  ];
  for (const refusal of refusals) {
    const isTitle = refusal.field === "Title";
    if (isTitle) await titleOf(dialog).press("Enter");
    else await startDescription(dialog);
    const field = dialog.getByRole("textbox", { name: refusal.field });
    await field.fill(refusal.text);
    if (isTitle) await field.press("Enter");
    else {
      await dialog.getByRole("button", { name: "Save", exact: true }).click();
    }
    await expect(dialog.getByText(refusal.message).last()).toBeVisible();
    // The title is an input; the description is the markdown editor (0090/FR-004).
    if (isTitle) {
      await expect(field).toHaveValue(refusal.text);
      await field.press("Escape");
    } else {
      await expect(field).toHaveText(refusal.shown ?? refusal.text);
      await dialog.getByRole("button", { name: "Undo changes" }).click();
      await expect(field).toBeFocused();
    }
  }
  expect(await sentFields(page, "board.update")).toHaveLength(refusals.length);
  expect(await keptCards(page)).toMatchObject([{ title: "Fix it", note: "" }]);
});

test("a deleted assignee, a deleted project, and a temp that ends each clear 3 cards within 2 s and change nothing else (0029/SC-003)", async ({
  page,
}) => {
  const SCOUT = {
    ...BOB,
    id: "agent-scout",
    name: "Scout",
    temp: { objective: "Check the notes", creator: "user" as const },
  };
  // Each group has one link that goes away and one that stays.
  const groups = {
    assignee: { assigneeId: BOB.id, projectId: SITE.id },
    temp: { assigneeId: SCOUT.id, projectId: SITE.id },
    project: { assigneeId: ADA.id, projectId: DOCS.id },
  };
  const seeded = Object.entries(groups).flatMap(([group, links]) =>
    [1, 2, 3].map((number) => ({
      title: `${group} ${number}`,
      status: "doing" as const,
      ...links,
    })),
  );
  await openBoard(page, seeded, {
    projects: PROJECTS,
    agents: [ADA, BOB, SCOUT],
  });
  const before = await keptCards(page);

  async function expectCleared(
    group: string,
    field: "assignee_id" | "project_id",
  ): Promise<void> {
    await expect
      .poll(
        async () =>
          (await keptCards(page))
            .filter((card) => card.title.startsWith(group))
            .every((card) => card[field] === null),
        { timeout: LIVE_UPDATE_LIMIT_MS },
      )
      .toBe(true);
    for (const card of await keptCards(page)) {
      const original = before.find((item) => item.id === card.id)!;
      if (!card.title.startsWith(group)) continue;
      // The office clears the link: the version stays, the revision rises.
      expect(card).toEqual({
        ...original,
        [field]: null,
        changer_kind: "office",
        changer_name: null,
        revision: original.revision + 1,
      });
    }
  }

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAgentElsewhere(id),
    BOB.id,
  );
  await expectCleared("assignee", "assignee_id");
  await expect(page.getByText("Changed by the office")).toHaveCount(3);

  await page.evaluate(
    (id) => window.__mockCore.board.endTempElsewhere(id),
    SCOUT.id,
  );
  await expectCleared("temp", "assignee_id");

  await page.evaluate(
    (id) => window.__mockCore.board.deleteProjectElsewhere(id),
    DOCS.id,
  );
  await expectCleared("project", "project_id");
  await expect(page.getByText("Project: Docs")).toHaveCount(0);
  await expect(page.getByText("Changed by the office")).toHaveCount(9);
  await expect(titleButton(page, "assignee 1")).toBeVisible();
});

test("10 edits of a card that another window changed or deleted are refused 10 of 10 with the reason (0029/SC-005)", async ({
  page,
}) => {
  const cards = Array.from({ length: 10 }, (_, index) => ({
    title: `Card ${index}`,
    status: "todo" as const,
  }));
  await openBoard(page, cards);

  for (const [index, seed] of cards.entries()) {
    const cardId = await cardIdOf(page, seed.title);
    await chooseAction(page, seed.title, "Edit");
    const dialog = cardPage(page);
    await titleOf(dialog).press("Enter");
    const field = dialog.getByRole("textbox", { name: "Title" });
    await field.fill(`Mine ${index}`);
    const isStale = index % 2 === 0;
    // A delete whose event was lost is the one that the save can still meet.
    await page.evaluate(
      ([id, stale]) =>
        stale
          ? window.__mockCore.board.moveElsewhere(id as string, "doing")
          : window.__mockCore.board.deleteUnseen(id as string),
      [cardId, isStale],
    );
    await field.press("Enter");
    await expect(
      dialog
        .getByText(
          isStale
            ? "the card changed in another window"
            : "the card was deleted in another window",
        )
        .last(),
    ).toBeVisible();
    await field.press("Escape");
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
  }
  expect(await sentFields(page, "board.update")).toHaveLength(10);
});

test("10 edits and 10 deletes each reach the live region with the title and the change within 1 s, and 10 assignments send nothing to a terminal (0029/SC-006)", async ({
  page,
}) => {
  // Slow on a loaded machine: 30 changes, each heard before the next.
  test.slow();
  const cards = Array.from({ length: 10 }, (_, index) => ({
    title: `Card ${index}`,
    status: "todo" as const,
  }));
  await openBoard(page, cards);
  await recordAnnouncements(page);
  const callsBefore = await page.evaluate(() => window.__mockCore.calls.length);

  for (const [index, seed] of cards.entries()) {
    await titleButton(page, seed.title).focus();
    await page.keyboard.press("F2");
    const dialog = cardPage(page);
    const lastSaid = () =>
      expect.poll(async () => (await announcements(page)).at(-1), {
        timeout: LIVE_REGION_LIMIT_MS,
      });
    await renameCard(dialog, `Edited ${index}`);
    await lastSaid().toBe(`Edited ${index}, saved: title`);
    await chooseOption(dialog.getByLabel("Assignee"), {
      label: index % 2 === 0 ? "Ada" : "Bob",
    });
    await lastSaid().toBe(`Edited ${index}, saved: assignee`);
    await titleOf(dialog).focus();
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    // Focus comes back a moment later, and would take it from the next card.
    await expect(titleButton(page, `Edited ${index}`)).toBeFocused();
  }
  for (let index = 0; index < cards.length; index += 1) {
    await titleButton(page, `Edited ${index}`).focus();
    await page.keyboard.press("Delete");
    await page.getByRole("button", { name: "Delete", exact: true }).click();
    await expect
      .poll(async () => (await announcements(page)).at(-1), {
        timeout: LIVE_REGION_LIMIT_MS,
      })
      .toBe(`Edited ${index}, deleted`);
  }

  const calls = await page.evaluate(
    (skip) => window.__mockCore.calls.slice(skip),
    callsBefore,
  );
  const kinds = calls.map((call) =>
    call.command === "send_request" ? String(call.args.kind) : call.command,
  );
  // The running icon that the app sets once at launch (0071) can land late.
  expect(
    kinds.filter(
      (kind) =>
        !kind.startsWith("board.") &&
        kind !== "set_app_icon" &&
        // Typed text is reported to the shell (0104/FR-010).
        kind !== "set_unsaved_text",
    ),
  ).toEqual([]);
  expect(await keptCards(page)).toHaveLength(0);
});

test("with 3 projects, 10 cards in each and 5 with no project, each pick shows exactly its cards, the counts add up, All shows every card, and 5 of 5 cards saved under another project say they are kept (0029/SC-007)", async ({
  page,
}) => {
  const projectIds = [DOCS.id, SITE.id, API.id];
  const STATUSES = ["todo", "doing", "blocked", "done"] as const;
  const withProject = projectIds.flatMap((projectId, projectIndex) =>
    Array.from({ length: CARDS_PER_PROJECT }, (_, index) => ({
      title: `${projectId} ${index}`,
      status: STATUSES[(index + projectIndex) % STATUSES.length],
      projectId,
    })),
  );
  const withoutProject = Array.from(
    { length: CARDS_WITHOUT_PROJECT },
    (_, index) => ({
      title: `none ${index}`,
      status: STATUSES[index % STATUSES.length],
    }),
  );
  const cards = [...withProject, ...withoutProject];
  await openBoard(page, cards, { projects: PROJECTS });
  await recordAnnouncements(page);
  const shown = async () =>
    (await page.getByRole("button", { name: /^(project-\w+|none) \d+$/ }).all())
      .length;
  const columnCountsSum = async () => {
    let sum = 0;
    for (const status of STATUSES) {
      const heading = await column(page, status).getByRole("heading").first();
      sum += Number((await heading.textContent())?.match(/\((\d+)\)/)?.[1]);
    }
    return sum;
  };
  const picker = page.getByLabel("Project", { exact: true });
  await expect.poll(shown).toBe(cards.length);

  for (const projectId of projectIds) {
    await chooseOption(picker, projectId);
    await expect.poll(shown).toBe(CARDS_PER_PROJECT);
    expect(await columnCountsSum()).toBe(CARDS_PER_PROJECT);
    await expect(page.getByRole("button", { name: /^none \d+$/ })).toHaveCount(
      0,
    );
  }
  await chooseOption(picker, "");
  await expect.poll(shown).toBe(cards.length);
  expect(await columnCountsSum()).toBe(cards.length);

  await chooseOption(picker, DOCS.id);
  for (let trial = 1; trial <= HIDDEN_TRIALS; trial += 1) {
    await page.getByRole("button", { name: "New card" }).click();
    const dialog = page.getByRole("dialog", { name: "New card" });
    await dialog.getByLabel("Title").fill(`Elsewhere ${trial}`);
    await chooseOption(dialog.getByLabel("Project"), SITE.id);
    await dialog.getByRole("button", { name: "Save card" }).click();
    await expect(dialog).toBeHidden();
    await expect(
      // Exact: the live region speaks the same words inside a longer text.
      page.getByText(
        `Elsewhere ${trial} is kept and is not visible under Docs`,
        { exact: true },
      ),
    ).toBeVisible();
    await expect(titleButton(page, `Elsewhere ${trial}`)).toHaveCount(0);
  }
  expect(await shown()).toBe(CARDS_PER_PROJECT);
});

test("a project that is deleted while its choice is on the way is refused with the field (0029/FR-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }], {
    projects: PROJECTS,
  });

  await titleButton(page, "Fix it").click();
  const dialog = cardPage(page);
  await page.evaluate(() => window.__mockCore.board.delayNext(1_000));
  await chooseOption(dialog.getByLabel("Project"), SITE.id);
  await page.evaluate(
    (id) => window.__mockCore.board.deleteProjectElsewhere(id),
    SITE.id,
  );

  await expect(
    dialog.getByText("project does not exist in the office").first(),
  ).toBeVisible();
  await expect(dialog.getByLabel("Project")).toHaveAttribute(
    "aria-invalid",
    "true",
  );
  await expect(dialog.getByLabel("Project")).toHaveAttribute(
    "aria-describedby",
    /error-project_id/,
  );
  await expect(dialog.getByLabel("Assignee")).not.toHaveAttribute(
    "aria-invalid",
  );
  expect((await keptCards(page))[0].project_id).toBeNull();
});

test("an assignee that is deleted while its choice is on the way is refused with the field, linked to the assignee choice", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await titleButton(page, "Fix it").click();
  const dialog = cardPage(page);
  await page.evaluate(() => window.__mockCore.board.delayNext(1_000));
  await chooseOption(dialog.getByLabel("Assignee"), BOB.id);
  await page.evaluate(
    (id) => window.__mockCore.board.deleteAgentElsewhere(id),
    BOB.id,
  );

  const assignee = dialog.getByLabel("Assignee");
  await expect(assignee).toHaveAttribute("aria-invalid", "true");
  await expect(assignee).toHaveAttribute(
    "aria-describedby",
    /error-assignee_id/,
  );
  await expect(dialog.getByLabel("Project")).not.toHaveAttribute(
    "aria-invalid",
  );
});

test("a delete whose answer is lost says that it is not confirmed, and the card stays (0028/FR-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await page.evaluate(() => window.__mockCore.board.hangNext());
  await chooseAction(page, "Fix it", "Delete");
  await page.getByRole("button", { name: "Delete", exact: true }).click();

  await expect(
    page.getByText(/Fix it may not have been deleted/).first(),
  ).toBeVisible({ timeout: 3_000 });
  expect(await keptCards(page)).toHaveLength(1);
  await expect(titleButton(page, "Fix it")).toBeVisible();
});

test("two quick presses of Delete open one confirmation (0029/FR-004)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await titleButton(page, "Fix it").focus();
  await page.keyboard.press("Delete");
  await page.keyboard.press("Delete");

  await expect(page.getByRole("dialog")).toHaveCount(1);
  await expect(
    page.getByRole("dialog", { name: "Delete Fix it?" }),
  ).toBeVisible();
  expect(await keptCards(page)).toHaveLength(1);
});

test("a pick made in the scene is the board's pick (0029/FR-007)", async ({
  page,
}) => {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: {
      agents: [ADA, BOB],
      projects: PROJECTS,
      board: [
        { title: "Docs card", status: "todo", projectId: DOCS.id },
        { title: "Site card", status: "todo", projectId: SITE.id },
      ],
    },
  });
  await page.goto("/");
  await openView(page, "Organization");
  await openView(page, "Office");

  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);
  await openView(page, "Tasks");

  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();
  await expect(page.getByLabel("Project", { exact: true })).toHaveAttribute(
    "data-value",
    DOCS.id,
  );
  await expect(titleButton(page, "Docs card")).toBeVisible();
  await expect(titleButton(page, "Site card")).toHaveCount(0);
});

/** A confirmation closes by itself when its card is deleted; a card page
 * shows the deleted state with Copy text and Close, and stays until closed. */
async function closeAfterDelete(
  page: Page,
  isConfirmation: boolean,
): Promise<void> {
  const dialog = cardPage(page);
  if (!isConfirmation) {
    await expect(dialog.getByText("This task was deleted.")).toBeVisible();
    await dialog.getByRole("button", { name: "Close", exact: true }).click();
  }
  await expect(dialog).toHaveCount(0);
}

test.describe("focus", () => {
  const THREE = [
    { title: "First", status: "todo" as const, projectId: DOCS.id },
    { title: "Second", status: "todo" as const, projectId: DOCS.id },
    { title: "Third", status: "todo" as const, projectId: DOCS.id },
  ];

  test("an edit that takes a card out of the picked project puts focus on the next card, else the previous one, else the Add button (0029/FR-004)", async ({
    page,
  }) => {
    await openBoard(page, THREE, { projects: PROJECTS });
    await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);

    for (const [title, focused] of [
      ["Second", titleButton(page, "Third")],
      ["Third", titleButton(page, "First")],
      ["First", page.getByRole("button", { name: "Add a card to To do" })],
    ] as const) {
      await titleButton(page, title).focus();
      await page.keyboard.press("F2");
      const dialog = cardPage(page);
      await chooseOption(dialog.getByLabel("Project"), SITE.id);
      await keepDescription(dialog);
      await page.keyboard.press("Escape");
      await expect(titleButton(page, title)).toHaveCount(0);
      await expect(focused).toBeFocused();
    }
  });

  test("a cancelled delete from the page keeps the page and its text, and a confirmed one closes it (0029/FR-004)", async ({
    page,
  }) => {
    await openBoard(page, [{ title: "Fix it", status: "todo" }]);

    await titleButton(page, "Fix it").click();
    const details = cardPage(page, "Fix it");
    const box = details.getByRole("textbox", { name: "Add a comment" });
    await box.focus();
    await page.keyboard.type("typed");

    for (const close of ["Escape", "Cancel"]) {
      await deleteFromPage(details);
      await expect(page.getByRole("dialog")).toContainText(
        "The text that you have not saved goes too.",
      );
      if (close === "Escape") await page.keyboard.press("Escape");
      else await page.getByRole("button", { name: "Cancel" }).click();
      await expect(page.getByRole("dialog")).toHaveCount(0);
      await expect(details).toBeVisible();
      await expect(box).toHaveText("typed");
    }

    await deleteFromPage(details);
    await page.getByRole("button", { name: "Delete", exact: true }).click();
    await expect(cardPage(page)).toHaveCount(0);
    await expect(
      page.getByRole("button", { name: "Add a card to To do" }),
    ).toBeFocused();
  });

  test("a title changed in the page keeps the focus rule of its card (0029/FR-004)", async ({
    page,
  }) => {
    await openBoard(page, [{ title: "Fix it", status: "todo" }]);

    await titleButton(page, "Fix it").click();
    await renameCard(cardPage(page), "Fixed");
    await page.keyboard.press("Escape");
    await expect(titleButton(page, "Fixed")).toBeFocused();
  });

  for (const open of ["details", "edit", "delete"] as const) {
    test(`a delete in another window of the card whose ${open} is open shows the deleted state or closes the confirmation, moves focus to the next card when it closes, and says so once (0029/FR-006)`, async ({
      page,
    }) => {
      await openBoard(page, [
        { title: "Here", status: "todo" },
        { title: "Next", status: "todo" },
      ]);
      await recordAnnouncements(page);
      const hereId = await cardIdOf(page, "Here");

      if (open === "details") await titleButton(page, "Here").click();
      else
        await chooseAction(page, "Here", open === "edit" ? "Edit" : "Delete");
      const shown =
        open === "delete" ? page.getByRole("dialog") : cardPage(page);
      await expect(shown).toBeVisible();
      await page.evaluate(
        (id) => window.__mockCore.board.deleteElsewhere(id),
        hereId,
      );

      await closeAfterDelete(page, open === "delete");
      await expect(titleButton(page, "Next")).toBeFocused();
      await expectLastAnnouncement(page, "Here was deleted in another window");
      expect(await announcements(page)).toEqual([
        "Here was deleted in another window",
      ]);
    });
  }

  test("an agent's delete of the card whose details are open closes them, moves focus to the next card, and says so once (0030/FR-006)", async ({
    page,
  }) => {
    await openBoard(page, [
      { title: "Here", status: "todo" },
      { title: "Next", status: "todo" },
    ]);
    await recordAnnouncements(page);
    const hereId = await cardIdOf(page, "Here");

    await titleButton(page, "Here").click();
    await expect(cardPage(page)).toBeVisible();
    await page.evaluate(
      (id) => window.__mockCore.board.deleteAsAgent(id, "Lead"),
      hereId,
    );

    await closeAfterDelete(page, false);
    await expect(titleButton(page, "Next")).toBeFocused();
    await expectLastAnnouncement(page, "Lead deleted Here");
    expect(await announcements(page)).toEqual(["Lead deleted Here"]);
  });

  test("an agent's delete of another card is spoken from the open delete confirmation (0030/FR-006)", async ({
    page,
  }) => {
    await openBoard(page, [
      { title: "Mine", status: "todo" },
      { title: "Theirs", status: "todo" },
    ]);
    await recordAnnouncements(page);
    const theirsId = await cardIdOf(page, "Theirs");

    await chooseAction(page, "Mine", "Delete");
    const confirm = page.getByRole("dialog", { name: "Delete Mine?" });
    await page.evaluate(
      (id) => window.__mockCore.board.deleteAsAgent(id, "Lead"),
      theirsId,
    );

    await expect(confirm.getByRole("status")).toHaveText("Lead deleted Theirs");
    expect(await announcements(page)).toEqual(["Lead deleted Theirs"]);
    await expect(confirm).toBeVisible();
  });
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

  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);
  await openView(page, "Organization");
  await expect(page.getByLabel("Project", { exact: true })).toHaveAttribute(
    "data-value",
    DOCS.id,
  );

  await chooseOption(page.getByLabel("Project", { exact: true }), SITE.id);
  await openView(page, "Tasks");
  await expect(page.getByLabel("Project", { exact: true })).toHaveAttribute(
    "data-value",
    SITE.id,
  );
  await expect(page.getByText("This project has no cards.")).toBeVisible();
});

test("a new card starts in the picked project, and a card saved under another project says it is kept but not visible (0029/FR-009, FR-010)", async ({
  page,
}) => {
  await openBoard(page, [], { projects: PROJECTS });
  await recordAnnouncements(page);
  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);

  await page.getByRole("button", { name: "New card" }).click();
  const dialog = page.getByRole("dialog", { name: "New card" });
  await expect(dialog.getByLabel("Project")).toHaveAttribute(
    "data-value",
    DOCS.id,
  );
  await dialog.getByLabel("Title").fill("Elsewhere");
  await chooseOption(dialog.getByLabel("Project"), SITE.id);
  await dialog.getByRole("button", { name: "Save card" }).click();

  await expect(dialog).toBeHidden();
  await expect(
    // Exact: the live region speaks the same words inside a longer text.
    page.getByText("Elsewhere is kept and is not visible under Docs", {
      exact: true,
    }),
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
  await chooseOption(page.getByLabel("Project", { exact: true }), DOCS.id);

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

test("the edit form, the delete confirmation, and the card details are axe clean and fit 360 px and 200% zoom (0029/PB-4)", async ({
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
  );

  for (const viewport of [PHONE, ZOOMED]) {
    await page.setViewportSize(viewport);

    await chooseAction(page, "Fix it", "Edit");
    const form = cardPage(page);
    await expect(
      form.getByRole("textbox", { name: "Description" }),
    ).toBeVisible();
    await expectNoSeriousViolations(page);
    await expectNoSidewaysScroll(page, form);
    await form.getByRole("button", { name: "Close", exact: true }).click();

    await chooseAction(page, "Fix it", "Delete");
    const confirm = page.getByRole("dialog", { name: "Delete Fix it?" });
    await expect(confirm).toBeVisible();
    await expectNoSeriousViolations(page);
    await expectNoSidewaysScroll(page, confirm);
    await confirm.getByRole("button", { name: "Cancel" }).click();

    await titleButton(page, "Fix it").click();
    const details = cardPage(page, "Fix it");
    await expect(details.getByText("Docs", { exact: true })).toBeVisible();
    await expect(details.getByText("Ada", { exact: true })).toBeVisible();
    await expect(details.getByText("Changed by you")).toBeVisible();
    await expectNoSeriousViolations(page);
    await expectNoSidewaysScroll(page, details);
    await details.getByRole("button", { name: "Close", exact: true }).click();
  }
});

test("an edit that gets no answer is not confirmed and the card stays as it was (0028/FR-002)", async ({
  page,
}) => {
  await openBoard(page, [{ title: "Fix it", status: "todo" }]);

  await page.evaluate(() => window.__mockCore.board.hangNext());
  await chooseAction(page, "Fix it", "Edit");
  const dialog = cardPage(page);
  await enterTitle(dialog, "Changed");

  await expect(
    dialog.getByText(/may not have been saved|did not answer/).last(),
  ).toBeVisible({
    timeout: 3_000,
  });
  expect((await keptCards(page))[0].title).toBe("Fix it");
});
