// SPDX-License-Identifier: AGPL-3.0-or-later

import type { OrganizationRow } from "./organization-tree";

type FocusRow = Pick<OrganizationRow, "key" | "name">;

/**
 * The row that typed text moves focus to (FR-008): the next shown row whose
 * name starts with the text, ignoring case, wrapping round. One character
 * starts after the focused row so that repeated presses step through the
 * rows; longer text may stay on the focused row while it still matches.
 */
export function typeaheadKey(
  rows: readonly FocusRow[],
  focusedKey: string | null,
  typed: string,
): string | null {
  const prefix = typed.toLowerCase();
  if (prefix === "" || rows.length === 0) return null;
  const focusedIndex = rows.findIndex((row) => row.key === focusedKey);
  const firstStep = prefix.length > 1 && focusedIndex !== -1 ? 0 : 1;
  for (let step = firstStep; step < rows.length + firstStep; step += 1) {
    const row = rows[(focusedIndex + step + rows.length) % rows.length];
    if (row.name.toLowerCase().startsWith(prefix)) return row.key;
  }
  return null;
}

/**
 * Where focus goes after the rows change (FR-008): the focused row while it
 * is still shown, also at a new place; else the next shown row, else the
 * previous one (a shown parent row is always before its rows, so this also
 * covers "else the parent row"); null means the heading of the
 * Organization view.
 */
export function nextFocusKey(
  before: readonly FocusRow[],
  after: readonly FocusRow[],
  focusedKey: string,
): string | null {
  const shownKeys = new Set(after.map((row) => row.key));
  if (shownKeys.has(focusedKey)) return focusedKey;
  const index = before.findIndex((row) => row.key === focusedKey);
  if (index === -1) return after[0]?.key ?? null;
  const next = before.slice(index + 1).find((row) => shownKeys.has(row.key));
  if (next !== undefined) return next.key;
  const previous = before
    .slice(0, index)
    .reverse()
    .find((row) => shownKeys.has(row.key));
  return previous?.key ?? null;
}
