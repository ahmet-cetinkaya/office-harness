// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  readSavedThemeChoice,
  saveThemeChoice,
  shownTheme,
  THEME_CHOICE_KEY,
  THEME_CHOICES,
} from "./theme-choice";

function storageWith(text: string | null) {
  const saved = new Map<string, string>();
  if (text !== null) saved.set(THEME_CHOICE_KEY, text);
  return {
    saved,
    getItem: (key: string) => saved.get(key) ?? null,
    setItem: (key: string, value: string) => void saved.set(key, value),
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

describe("theme choice", () => {
  test("offers Match system, Light, and Dark in that order (0083/FR-005)", () => {
    expect(THEME_CHOICES.map((choice) => choice.label)).toEqual([
      "Match system",
      "Light",
      "Dark",
    ]);
  });

  test("reads a saved choice", () => {
    expect(readSavedThemeChoice(storageWith('{"theme":"light"}'))).toBe(
      "light",
    );
    expect(readSavedThemeChoice(storageWith('{"theme":"dark"}'))).toBe("dark");
  });

  test("gives Match system for a missing, empty, unreadable, or unknown value", () => {
    for (const text of [null, "", "{not json", "42", '{"theme":"sepia"}']) {
      expect(readSavedThemeChoice(storageWith(text))).toBe("system");
    }
    expect(readSavedThemeChoice(throwing)).toBe("system");
    expect(readSavedThemeChoice(null)).toBe("system");
  });

  test("saves a choice and says when the storage refuses it (0083/FR-006)", () => {
    const storage = storageWith(null);
    expect(saveThemeChoice(storage, "dark")).toBe(true);
    expect(storage.saved.get(THEME_CHOICE_KEY)).toBe('{"theme":"dark"}');
    expect(saveThemeChoice(throwing, "dark")).toBe(false);
    expect(saveThemeChoice(null, "dark")).toBe(false);
  });

  test("shows the system theme only under Match system (0033/FR-007 as 0083 modified it)", () => {
    expect(shownTheme("system", "light")).toBe("light");
    expect(shownTheme("system", "dark")).toBe("dark");
    expect(shownTheme("light", "dark")).toBe("light");
    expect(shownTheme("dark", "light")).toBe("dark");
  });
});
