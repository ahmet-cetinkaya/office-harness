// SPDX-License-Identifier: AGPL-3.0-or-later

// The task page as a panel at the right of the board (0104).

import { expect, test, type Locator } from "@playwright/test";
import {
  ADA,
  announcements,
  cardIdOf,
  cardPage,
  descriptionOf,
  expectNoSeriousViolations,
  leaveQuestion,
  openBoard,
  recordAnnouncements,
  renameCard,
  startDescription,
  titleButton,
  titleOf,
} from "./support/board-page";
import { openView } from "./support/navigation";
import { item, JUMP_KEY } from "./support/window-fixtures";

const CARD = { title: "Fix it", status: "todo" as const };
const HEIGHT = 800;
const PANEL_WIDTHS = [
  [900, 440],
  [959, 441],
  [960, 442],
  [1299, 598],
  [1300, 598],
  [1920, 620],
];
const FULL_PAGE_WIDTHS = [899, 760, 360];

const widthOf = async (box: Promise<{ width: number } | null>) =>
  Math.round((await box)?.width ?? 0);

for (const [windowWidth, panelWidth] of PANEL_WIDTHS) {
  test(`at ${windowWidth} px the page is a ${panelWidth} px panel beside the board (SC-001)`, async ({
    page,
  }) => {
    await openBoard(page, [CARD], {}, { width: windowWidth, height: HEIGHT });
    await titleButton(page, CARD.title).click();

    await expect(cardPage(page, CARD.title)).toBeVisible();
    const panel = await widthOf(
      page.locator("[data-region='card']").boundingBox(),
    );
    expect(Math.abs(panel - panelWidth)).toBeLessThanOrEqual(1);
    const board = await widthOf(
      page.locator("[data-region='middle']").boundingBox(),
    );
    expect(board).toBeGreaterThanOrEqual(359);
    await expect(page.locator("[data-region='agent']")).toBeHidden();
    expect(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= window.innerWidth,
      ),
    ).toBe(true);
  });
}

for (const windowWidth of FULL_PAGE_WIDTHS) {
  test(`at ${windowWidth} px the page fills the window (SC-001)`, async ({
    page,
  }) => {
    await openBoard(page, [CARD], {}, { width: windowWidth, height: HEIGHT });
    await titleButton(page, CARD.title).click();

    await expect(cardPage(page, CARD.title)).toBeVisible();
    await expect(page.locator("[data-region='middle']")).toBeHidden();
    const panel = await widthOf(
      page.locator("[data-region='card']").boundingBox(),
    );
    expect(panel).toBe(windowWidth);
  });
}

test("closing the panel brings the agent region back (FR-001)", async ({
  page,
}) => {
  await openBoard(page, [CARD], {}, { width: 1440, height: HEIGHT });
  const agentRegion = page.locator("[data-region='agent']");
  const before = await widthOf(agentRegion.boundingBox());
  await titleButton(page, CARD.title).click();
  await expect(agentRegion).toBeHidden();

  await page.keyboard.press("Escape");

  await expect(cardPage(page)).toBeHidden();
  await expect(agentRegion).toBeVisible();
  expect(await widthOf(agentRegion.boundingBox())).toBe(before);
});

test("10 rounds of open and close keep the agent, its tab, and a typed setting (SC-002)", async ({
  page,
}) => {
  await openBoard(page, [CARD], {}, { width: 1440, height: HEIGHT });
  await openView(page, "Organization");
  await page.getByRole("treeitem", { name: /^Ada/ }).click();
  const agentRegion = page.locator("[data-region='agent']");
  await agentRegion.getByRole("tab", { name: "Settings" }).click();
  await agentRegion.getByText("Edit additions").click();
  await agentRegion.getByLabel("Flags").fill("--verbose");
  await openView(page, "Tasks");
  const before = await widthOf(agentRegion.boundingBox());

  for (let round = 0; round < 10; round += 1) {
    await titleButton(page, CARD.title).click();
    await expect(cardPage(page, CARD.title)).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(cardPage(page)).toBeHidden();
  }

  await expect(
    agentRegion.getByRole("tab", { name: "Settings" }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(agentRegion.getByLabel("Flags")).toHaveValue("--verbose");
  expect(await widthOf(agentRegion.boundingBox())).toBe(before);
});

const THREE = [
  { title: "First", status: "todo" as const, note: "Old text." },
  { title: "Second", status: "todo" as const },
  { title: "Third", status: "doing" as const },
];
const dropOn = (target: Locator, name: string) =>
  target.evaluate((element, fileName) => {
    const data = new DataTransfer();
    data.items.add(new File(["x"], fileName, { type: "text/plain" }));
    for (const type of ["dragenter", "dragover", "drop"]) {
      element.dispatchEvent(
        new DragEvent(type, {
          dataTransfer: data,
          bubbles: true,
          cancelable: true,
        }),
      );
    }
  }, name);

test("the open card is marked on the board, and arrow keys keep it (FR-004)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await titleButton(page, "First").click();
  await expect(titleButton(page, "First")).toHaveAttribute(
    "aria-current",
    "true",
  );

  await titleButton(page, "First").focus();
  await page.keyboard.press("ArrowDown");

  await expect(titleButton(page, "Second")).toBeFocused();
  await expect(cardPage(page, "First")).toBeVisible();
  await expect(titleButton(page, "Second")).not.toHaveAttribute("aria-current");
});

test("F6 and Shift+F6 go between the board and the title of the panel (US4/S2)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await titleButton(page, "First").click();
  const title = titleOf(cardPage(page));
  await expect(title).toBeFocused();

  await page.keyboard.press("Shift+F6");
  await expect(
    page.locator("[data-region='middle']").locator(":focus"),
  ).toHaveCount(1);
  await page.keyboard.press("F6");

  await expect(title).toBeFocused();
});

test("a file dropped on the panel is attached, one dropped beside it is not (SC-013)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await titleButton(page, "First").click();
  const card = cardPage(page);
  const items = card.locator("[data-part='attachment']");
  await expect(card.getByRole("button", { name: "Attach" })).toBeVisible();

  await dropOn(card, "one.txt");
  await dropOn(descriptionOf(card), "two.txt");
  await expect(items).toHaveCount(2);
  await dropOn(page.locator("[data-region='middle']"), "three.txt");
  await dropOn(page.locator("[data-region='navigation']"), "four.txt");

  await expect(items).toHaveCount(2);
  expect(page.url()).toContain("localhost");
});

test("a card dropped on the description adds no character (SC-013)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await titleButton(page, "First").click();
  const card = cardPage(page);
  await startDescription(card);
  const editor = card.getByRole("textbox", { name: "Description" });

  // A press on a card takes the focus and closes the editor, so the drop of
  // a card onto the open editor is sent to it as the browser would.
  await editor.evaluate((element) => {
    const data = new DataTransfer();
    data.setData("text/plain", "card-2");
    data.setData("application/x-board-card", "card-2");
    for (const type of ["dragenter", "dragover", "drop"]) {
      element.dispatchEvent(
        new DragEvent(type, {
          dataTransfer: data,
          bubbles: true,
          cancelable: true,
        }),
      );
    }
  });
  await expect(editor).toHaveText("Old text.");
  await titleButton(page, "Second").dragTo(descriptionOf(card));

  await expect(descriptionOf(card)).toContainText("Old text.");
  await expect(descriptionOf(card)).not.toContainText("card-");
  await expect(cardPage(page, "First")).toBeVisible();
});

test("after an agent deletes the card, the page names it and the copy is the unsaved text (SC-012)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  const cardId = await cardIdOf(page, "First");
  await titleButton(page, "First").click();
  const card = cardPage(page);
  await card.getByRole("textbox", { name: "Add a comment" }).click();
  await page.keyboard.type("Not posted yet.");

  await page.evaluate(
    (id) => window.__mockCore.board.deleteAsAgent(id, "Lead"),
    cardId,
  );

  await expect(card.getByText("Lead deleted it.")).toBeVisible();
  await card.getByRole("button", { name: "Copy text" }).click();
  await expect(card.getByText("The text is on the clipboard.")).toBeVisible();
  expect(await page.evaluate(() => window.__mockCore.readClipboard())).toBe(
    "Not posted yet.",
  );
});

test("one save in the panel and one move on the board are each announced once (SC-011)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await recordAnnouncements(page);
  await titleButton(page, "First").click();
  await renameCard(cardPage(page), "Renamed");
  await expect.poll(() => announcements(page)).toHaveLength(1);

  await titleButton(page, "Second").focus();
  await page.keyboard.press("Alt+ArrowRight");

  await expect.poll(() => announcements(page)).toHaveLength(2);
});

for (const theme of ["light", "dark"] as const) {
  for (const width of [1440, 760]) {
    test(`the page at ${width} px has no serious accessibility violation in the ${theme} theme (SC-011)`, async ({
      page,
    }) => {
      await openBoard(page, THREE, {}, { width, height: HEIGHT });
      await page.evaluate(
        (next) => window.__mockCore.pushThemeChanged(next),
        theme,
      );
      await titleButton(page, "First").click();
      await expect(descriptionOf(cardPage(page))).toBeVisible();

      await expectNoSeriousViolations(page);
    });
  }
}

test("Alt+PageDown acts from the panel, not from the board (0090/FR-016)", async ({
  page,
}) => {
  await openBoard(page, THREE);
  await titleButton(page, "First").click();
  await titleButton(page, "First").focus();
  await page.keyboard.press("Alt+PageDown");
  await expect(cardPage(page, "First")).toBeVisible();

  await titleOf(cardPage(page)).focus();
  await page.keyboard.press("Alt+PageDown");

  await expect(cardPage(page, "Second")).toBeVisible();
});

test("the same card and typed text stay when the window crosses 900 px (FR-002)", async ({
  page,
}) => {
  await openBoard(page, THREE, {}, { width: 1440, height: HEIGHT });
  await titleButton(page, "First").click();
  const card = cardPage(page);
  await startDescription(card);
  await page.keyboard.press("End");
  await page.keyboard.type(" Typed.");
  const editor = card.getByRole("textbox", { name: "Description" });

  await page.setViewportSize({ width: 800, height: HEIGHT });
  await expect(page.locator("[data-region='middle']")).toBeHidden();
  await expect(editor).toContainText("Typed.");
  await page.setViewportSize({ width: 1440, height: HEIGHT });

  await expect(page.locator("[data-region='middle']")).toBeVisible();
  await expect(cardPage(page, "First")).toBeVisible();
  await expect(editor).toContainText("Typed.");
});

const ADA_WAITS = { needsYou: [item(ADA.id, "bell", 5_000)] };

test("opening an agent closes the panel and shows the agent (US1/S6)", async ({
  page,
}) => {
  await openBoard(page, THREE, ADA_WAITS);
  await titleButton(page, "First").click();
  await expect(cardPage(page, "First")).toBeVisible();

  await page.keyboard.press(JUMP_KEY);

  await expect(cardPage(page)).toBeHidden();
  const agentRegion = page.locator("[data-region='agent']");
  await expect(agentRegion).toBeVisible();
  await expect(agentRegion.locator(":focus")).toHaveCount(1);
});

test("an agent does not open over text that is not saved (SC-006)", async ({
  page,
}) => {
  await openBoard(page, THREE, ADA_WAITS);
  await titleButton(page, "First").click();
  const card = cardPage(page);
  await startDescription(card);
  await page.keyboard.type("Mine.");
  await page.evaluate(() => window.__mockCore.board.hangNext());

  await page.keyboard.press(JUMP_KEY);
  await expect(leaveQuestion(page)).toBeVisible();
  await page.getByRole("button", { name: "Keep writing" }).click();

  await expect(cardPage(page, "First")).toBeVisible();
  await expect(page.locator("[data-region='agent']")).toBeHidden();
  await expect(
    card.getByRole("textbox", { name: "Description" }),
  ).toContainText("Mine.");
});

test("the focus ring of the title is not cut at the top of the panel", async ({
  page,
}) => {
  await openBoard(page, [CARD], {}, { width: 1440, height: HEIGHT });
  await titleButton(page, CARD.title).press("Enter");
  const title = titleOf(cardPage(page, CARD.title));
  await title.focus();
  await expect(title).toHaveCSS("outline-style", "solid");

  const room = await title.evaluate((element) => {
    const area = element.closest("[data-part='page-scroll']") as HTMLElement;
    const { outlineWidth, outlineOffset } = getComputedStyle(element);
    const ringTop =
      element.getBoundingClientRect().top -
      parseFloat(outlineWidth) -
      parseFloat(outlineOffset);
    return ringTop - area.getBoundingClientRect().top;
  });
  expect(room).toBeGreaterThanOrEqual(0);
});
