// SPDX-License-Identifier: AGPL-3.0-or-later

// What the board e2e specs share: opening the office on the mock core with a
// board, finding a column or a card, and reading what the live region said.

import AxeBuilder from "@axe-core/playwright";
import { expect, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type BoardCardSeed,
  type OfficeSeed,
} from "./mock-core";
import { openView } from "./navigation";

export type Status = BoardCardSeed["status"];

export const COLUMN_LABELS: Record<Status, string> = {
  todo: "To do",
  doing: "Doing",
  blocked: "Blocked",
  done: "Done",
};

export const SERIOUS_IMPACTS = ["serious", "critical"];

export const ADA = {
  id: "agent-ada",
  name: "Ada",
  command: "claude",
  working_folder: "/work/ada",
  project_id: null,
  machine_id: "machine",
  status: "working" as const,
  created_at: 1_700_000_000_000,
  last_line: null,
};

export const BOB = { ...ADA, id: "agent-bob", name: "Bob" };

export async function openBoard(
  page: Page,
  cards: BoardCardSeed[] = [],
  office: OfficeSeed = {},
  viewport?: { width: number; height: number },
): Promise<void> {
  await installMockCore(page, {
    initialState: { status: "connected" },
    office: { agents: [ADA, BOB], ...office, board: cards },
  });
  if (viewport !== undefined) await page.setViewportSize(viewport);
  await page.goto("/");
  await openView(page, "Tasks");
  await expect(
    page.getByRole("heading", { name: "Tasks", level: 1 }),
  ).toBeVisible();
}

export const column = (page: Page, status: Status): Locator =>
  page.getByRole("region", { name: new RegExp(`^${COLUMN_LABELS[status]}`) });

export const titleButton = (page: Page, title: string): Locator =>
  page
    .locator("[data-board-columns]")
    .getByRole("button", { name: title, exact: true });

export async function expectCounts(
  page: Page,
  counts: Record<Status, number>,
): Promise<void> {
  for (const status of Object.keys(counts) as Status[]) {
    await expect(
      page.getByRole("heading", {
        name: `${COLUMN_LABELS[status]} (${counts[status]})`,
      }),
    ).toBeVisible();
  }
}

/** Records the text of the board's live region, one entry per new text. */
export async function recordAnnouncements(page: Page): Promise<void> {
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

export const announcements = (page: Page): Promise<string[]> =>
  page.evaluate(
    () => (window as unknown as { __announced: string[] }).__announced,
  );

export async function expectLastAnnouncement(
  page: Page,
  text: string,
): Promise<void> {
  await expect.poll(async () => (await announcements(page)).at(-1)).toBe(text);
}

/** The requests of one kind that the page sent, in order. */
export async function sentFields(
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

export const keptCards = (page: Page) =>
  page.evaluate(() => window.__mockCore.board.cards());

export const cardIdOf = async (page: Page, title: string): Promise<string> => {
  const found = (await keptCards(page)).find((card) => card.title === title);
  if (found === undefined) throw new Error(`no card titled ${title}`);
  return found.id;
};

/** Opens the Actions list of a card and chooses one of its entries. */
export async function chooseAction(
  page: Page,
  title: string,
  action: string,
): Promise<void> {
  await page.getByRole("button", { name: `Actions for ${title}` }).click();
  await page.getByRole("button", { name: action, exact: true }).click();
}

export const PHONE = { width: 360, height: 800 };
/** A 1280 by 720 window at 200% zoom. */
export const ZOOMED = { width: 640, height: 360 };

/** Nothing of the page, the columns, or the dialog is wider than its box. */
export async function expectNoSidewaysScroll(
  page: Page,
  dialog?: Locator,
): Promise<void> {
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

/** The card of a title: the list item that holds its title button. */
export const cardOf = (page: Page, title: string): Locator =>
  titleButton(page, title).locator("xpath=ancestor::li[1]");

/** 0090/FR-002: text needs 4.5:1 and the focus ring and the edge 3:1. */
export const TEXT_CONTRAST = 4.5;
export const EDGE_CONTRAST = 3;

export interface ContrastMeasure {
  name: string;
  ratio: number;
  minimum: number;
}

/** The 8 measures of 0090/SC-002 for a card that shows all its parts: the
 * ratio of each text color to the card, and of the focus ring and the card
 * edge to the column behind them. The card takes focus to show its ring. */
export async function measureCardContrast(
  card: Locator,
  title: Locator,
): Promise<ContrastMeasure[]> {
  await title.focus();
  return card.evaluate(
    (element, limits) => {
      const channels = (color: string) =>
        (color.match(/[\d.]+/g) ?? []).slice(0, 3).map(Number);
      const luminance = (color: string) => {
        const [red, green, blue] = channels(color).map((value) => {
          const unit = value / 255;
          return unit <= 0.03928
            ? unit / 12.92
            : ((unit + 0.055) / 1.055) ** 2.4;
        });
        return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
      };
      const ratio = (first: string, second: string) => {
        const [light, dark] = [luminance(first), luminance(second)].sort(
          (a, b) => b - a,
        );
        return (light + 0.05) / (dark + 0.05);
      };
      const style = (target: Element) => getComputedStyle(target);
      const cardBackground = style(element).backgroundColor;
      const columnBackground = style(
        element.closest("section")!,
      ).backgroundColor;
      const textMeasure = (name: string, target: Element | null) => ({
        name,
        ratio: ratio(style(target!).color, cardBackground),
        minimum: limits.text,
      });
      const part = (name: string) =>
        element.querySelector(`[data-part=${name}]`);
      return [
        textMeasure("title", element.querySelector("[data-card-title]")),
        textMeasure("excerpt", part("excerpt")),
        textMeasure("assignee", part("assignee")),
        textMeasure("project", part("project")),
        textMeasure("count", part("count")),
        textMeasure("last change", part("changed")),
        {
          name: "focus ring",
          ratio: ratio(style(element).outlineColor, columnBackground),
          minimum: limits.edge,
        },
        {
          name: "card edge",
          ratio: ratio(style(element).borderTopColor, columnBackground),
          minimum: limits.edge,
        },
      ];
    },
    { text: TEXT_CONTRAST, edge: EDGE_CONTRAST },
  );
}

/** Axe's color-contrast rule alone: the violations it finds on the page. */
export async function colorContrastViolations(page: Page): Promise<string[]> {
  const report = await new AxeBuilder({ page })
    .withRules(["color-contrast"])
    .analyze();
  return report.violations.map((violation) => violation.id);
}

export async function expectNoSeriousViolations(page: Page): Promise<void> {
  const report = await new AxeBuilder({ page }).analyze();
  expect(
    report.violations.filter((violation) =>
      SERIOUS_IMPACTS.includes(violation.impact ?? ""),
    ),
  ).toEqual([]);
}

/** A second window on the same board: its own page and its own mock memory,
 * which the test feeds with what the first window kept. */
export async function openSecondWindow(
  page: Page,
  cards: BoardCardSeed[],
  office: OfficeSeed = {},
): Promise<Page> {
  const second = await page.context().newPage();
  await openBoard(second, cards, office);
  return second;
}

/** Hands the card as the first window kept it to the second window. */
export async function sendCardToSecondWindow(
  first: Page,
  second: Page,
  title: string,
): Promise<void> {
  const row = (await keptCards(first)).find((card) => card.title === title);
  if (row === undefined) throw new Error(`no card titled ${title}`);
  await second.evaluate((kept) => window.__mockCore.board.receive(kept), row);
}

/** The card page: the panel beside the board, or the full page. */
export const cardPage = (page: Page, title?: string): Locator => {
  const region = page.locator("[data-region='card']");
  return title === undefined
    ? region.locator("> section")
    : region.getByRole("region", { name: title, exact: true });
};

/** The description of the card page, where a click or focus starts writing. */
export const descriptionOf = (card: Locator): Locator =>
  card.locator("[data-part=description]");

/** The title of the card page: a button that starts the change of it. */
export const titleOf = (card: Locator): Locator =>
  card.getByRole("heading", { level: 2 }).getByRole("button");

/** The page has read the card: its description shows. */
export async function expectCardRead(card: Locator): Promise<void> {
  await expect(descriptionOf(card)).toBeVisible();
}

/** Starts writing in the description and waits for the editor. */
export async function startDescription(card: Locator): Promise<void> {
  const editor = card.getByRole("textbox", { name: "Description" });
  // Focus on the group of an open editor would take the caret out of it.
  if (await editor.isVisible()) await editor.focus();
  else await descriptionOf(card).focus();
  await expect(editor).toBeFocused();
}

/** Saves the description when it is changed, then leaves it, so that it shows
 * as text again. */
export async function keepDescription(card: Locator): Promise<void> {
  const save = descriptionOf(card).getByRole("button", {
    name: "Save",
    exact: true,
  });
  if ((await save.count()) > 0) await save.press("Enter");
  await expect(save).toHaveCount(0);
  await titleOf(card).focus();
  await expect(card.getByRole("textbox", { name: "Description" })).toHaveCount(
    0,
  );
}

/** Types a title in its place and presses Enter. */
export async function enterTitle(card: Locator, title: string): Promise<void> {
  await titleOf(card).press("Enter");
  const field = card.getByRole("textbox", { name: "Title" });
  await field.fill(title);
  await field.press("Enter");
}

/** Changes the title and waits until the office kept it. */
export async function renameCard(card: Locator, title: string): Promise<void> {
  await enterTitle(card, title);
  await expect(card.getByRole("textbox", { name: "Title" })).toHaveCount(0);
}

/** Picks Delete in the menu of the card page. */
export async function deleteFromPage(card: Locator): Promise<void> {
  await card.getByRole("button", { name: "Task actions" }).click();
  await card.page().getByRole("menuitem", { name: "Delete" }).click();
}

/** The question about text that is not saved. */
export const leaveQuestion = (page: Page): Locator =>
  page.getByRole("dialog", { name: /^Unsaved text in / });
