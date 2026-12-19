// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { DEFAULT_PALETTE, paletteById } from "./icon-palettes";
import { ICON_COLOR_KEY, readSavedChoice, saveChoice } from "./saved-choice";

function storageWith(text: string | null) {
  const items = new Map<string, string>();
  if (text !== null) items.set(ICON_COLOR_KEY, text);
  return {
    getItem: (key: string) => items.get(key) ?? null,
    setItem: (key: string, value: string) => void items.set(key, value),
  };
}

const throwing = {
  getItem: (): string | null => {
    throw new Error("blocked");
  },
  setItem: (): void => {
    throw new Error("blocked");
  },
};

describe("saved icon color choice", () => {
  test("reads a saved palette", () => {
    expect(readSavedChoice(storageWith('{"palette":"nord"}')).id).toBe("nord");
  });

  // The four bad kinds of 0071/FR-005 (SC-006).
  test.each([
    ["missing", storageWith(null)],
    ["empty", storageWith("")],
    ["unreadable: not JSON", storageWith("{nord")],
    ["unreadable: the storage throws", throwing],
    ["wrong kind: a number", storageWith("7")],
    ["wrong kind: a non-string id", storageWith('{"palette":3}')],
    ["unknown id", storageWith('{"palette":"light-tile"}')],
  ])("gives Teal and navy for a %s value", (_kind, storage) => {
    expect(readSavedChoice(storage)).toBe(DEFAULT_PALETTE);
  });

  test("gives Teal and navy without a storage", () => {
    expect(readSavedChoice(null)).toBe(DEFAULT_PALETTE);
  });

  test("saves a pick over a bad value", () => {
    const storage = storageWith("{nord");
    const dracula = paletteById("dracula");
    if (!dracula) throw new Error("no Dracula palette");
    expect(saveChoice(storage, dracula)).toBe(true);
    expect(readSavedChoice(storage)).toBe(dracula);
  });

  test("reports a refused save", () => {
    expect(saveChoice(throwing, DEFAULT_PALETTE)).toBe(false);
    expect(saveChoice(null, DEFAULT_PALETTE)).toBe(false);
  });
});
