// SPDX-License-Identifier: AGPL-3.0-or-later

import { newestFirst, type MemoryItem } from "./memory-item";

/** The filters above the list (0101/FR-001). */
export type MemoryFilter = "all" | "waiting" | "needs_look";

/** What the person looks for in a list. */
export interface MemoryLook {
  query: string;
  filter: MemoryFilter;
  /** Also archived and rejected entries. */
  showsPutAway: boolean;
}

interface Searched {
  title: string;
  text: string;
}

const wordsOf = (query: string): string[] =>
  query
    .toLowerCase()
    .split(/\s+/)
    .filter((word) => word !== "");

/**
 * The match rule of 0100/FR-003, which the office applies for its agents: each
 * word is in the title or in the text, ignoring case, also inside a word.
 */
export function matchesQuery(query: string, entry: Searched): boolean {
  const title = entry.title.toLowerCase();
  const text = entry.text.toLowerCase();
  return wordsOf(query).every(
    (word) => title.includes(word) || text.includes(word),
  );
}

/** True when the title alone holds every word; these entries come first. */
export function isInTitle(query: string, entry: Searched): boolean {
  const title = entry.title.toLowerCase();
  return wordsOf(query).every((word) => title.includes(word));
}

/** An archived or rejected item, which shows only when the person asks. */
export function isPutAway(item: MemoryItem): boolean {
  return item.state === "archived" || item.state === "rejected";
}

function passesFilter(item: MemoryItem, filter: MemoryFilter): boolean {
  return filter === "all" || item.marks.includes(filter);
}

/** The items that the person sees, best match first, then newest first. */
export function itemsFor(
  items: readonly MemoryItem[],
  look: MemoryLook,
): MemoryItem[] {
  const shown = newestFirst(
    items.filter(
      (item) =>
        (look.showsPutAway || !isPutAway(item)) &&
        passesFilter(item, look.filter) &&
        matchesQuery(look.query, item),
    ),
  );
  return [
    ...shown.filter((item) => isInTitle(look.query, item)),
    ...shown.filter((item) => !isInTitle(look.query, item)),
  ];
}

/** How many archived and rejected items match while they do not show. */
export function hiddenMatches(
  items: readonly MemoryItem[],
  look: MemoryLook,
): number {
  if (look.showsPutAway) return 0;
  return itemsFor(items.filter(isPutAway), { ...look, showsPutAway: true })
    .length;
}
