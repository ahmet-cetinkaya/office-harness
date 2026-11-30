// SPDX-License-Identifier: AGPL-3.0-or-later

// What the board e2e specs share: opening the office on the mock core with a
// board, finding a column or a card, and reading what the live region said.

import { expect, type Locator, type Page } from "@playwright/test";
import {
  installMockCore,
  type BoardCardSeed,
  type OfficeSeed,
} from "./mock-core";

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
  await page.getByRole("button", { name: "Task board", exact: true }).click();
  await expect(page.getByRole("heading", { name: "Board" })).toBeVisible();
}

export const column = (page: Page, status: Status): Locator =>
  page.getByRole("region", { name: new RegExp(`^${COLUMN_LABELS[status]}`) });

export const titleButton = (page: Page, title: string): Locator =>
  page.getByRole("button", { name: title, exact: true });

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
