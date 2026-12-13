// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Locator, Page } from "@playwright/test";
import { statusBar } from "./window-fixtures";

export const statusFilterGroup = (page: Page): Locator =>
  page.getByRole("group", { name: "Status filter" });

export interface FilterCounts {
  all: number;
  running: number;
  needsYou: number;
}

/** The numbers that the three filter buttons show as text. */
export async function filterCounts(page: Page): Promise<FilterCounts> {
  const texts = await statusFilterGroup(page)
    .getByRole("button")
    .allInnerTexts();
  const [all, running, needsYou] = texts.map((text) =>
    Number(text.match(/(\d+)\s*$/)?.[1] ?? Number.NaN),
  );
  return { all, running, needsYou };
}

export async function statusBarAgentCount(page: Page): Promise<number> {
  const text = (await statusBar(page).innerText()).replaceAll("\n", " ");
  return Number(text.match(/(\d+) agents?/)?.[1] ?? Number.NaN);
}
