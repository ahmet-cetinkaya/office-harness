// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  DEFAULT_PALETTE,
  paletteById,
  type IconPalette,
} from "./icon-palettes";

/** Where the webview keeps the choice: per OS user, not office data (0071/A6). */
export const ICON_COLOR_KEY = "office-harness.icon-color";

type ChoiceStorage = Pick<Storage, "getItem" | "setItem">;

/**
 * The saved palette, or the default for a missing, empty, unreadable, or
 * wrong-kind value and for an id that is not listed (0071/FR-005).
 */
export function readSavedChoice(storage: ChoiceStorage | null): IconPalette {
  let text: string | null;
  try {
    text = storage?.getItem(ICON_COLOR_KEY) ?? null;
  } catch {
    return DEFAULT_PALETTE;
  }
  if (!text) return DEFAULT_PALETTE;
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return DEFAULT_PALETTE;
  }
  const id =
    typeof value === "object" && value !== null
      ? (value as { palette?: unknown }).palette
      : undefined;
  return (typeof id === "string" && paletteById(id)) || DEFAULT_PALETTE;
}

/** Saves the choice; false when the storage refuses it (0071/FR-009). */
export function saveChoice(
  storage: ChoiceStorage | null,
  palette: IconPalette,
): boolean {
  if (storage === null) return false;
  try {
    storage.setItem(ICON_COLOR_KEY, JSON.stringify({ palette: palette.id }));
    return true;
  } catch {
    return false;
  }
}
