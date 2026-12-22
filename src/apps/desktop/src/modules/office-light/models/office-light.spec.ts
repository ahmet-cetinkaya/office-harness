// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  OFFICE_LIGHT_CHOICES,
  OFFICE_LIGHT_KEY,
  readSavedOfficeLight,
  saveOfficeLight,
} from "./office-light";

function storageWith(text: string | null) {
  const saved = new Map<string, string>();
  if (text !== null) saved.set(OFFICE_LIGHT_KEY, text);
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

describe("office light", () => {
  test("offers the three choices in the order of the card (0092/FR-007)", () => {
    expect(OFFICE_LIGHT_CHOICES.map((choice) => choice.label)).toEqual([
      "Follow the time of day",
      "Always day",
      "Always night",
    ]);
  });

  test("reads a saved choice", () => {
    expect(readSavedOfficeLight(storageWith('{"officeLight":"day"}'))).toBe(
      "day",
    );
    expect(readSavedOfficeLight(storageWith('{"officeLight":"night"}'))).toBe(
      "night",
    );
    expect(readSavedOfficeLight(storageWith('{"officeLight":"follow"}'))).toBe(
      "follow",
    );
  });

  test("gives Follow for a missing, empty, unparsable, non-object, or unknown value (0092/FR-008)", () => {
    for (const text of [
      null,
      "",
      "{not json",
      "42",
      "null",
      '"night"',
      '{"officeLight":"dusk"}',
      '{"theme":"night"}',
    ]) {
      expect(readSavedOfficeLight(storageWith(text))).toBe("follow");
    }
    expect(readSavedOfficeLight(throwing)).toBe("follow");
    expect(readSavedOfficeLight(null)).toBe("follow");
  });

  test("saves a choice and says when the storage refuses it (0092/FR-008)", () => {
    const storage = storageWith(null);
    expect(saveOfficeLight(storage, "night")).toBe(true);
    expect(storage.saved.get(OFFICE_LIGHT_KEY)).toBe('{"officeLight":"night"}');
    expect(saveOfficeLight(throwing, "night")).toBe(false);
    expect(saveOfficeLight(null, "night")).toBe(false);
  });

  test("keeps its entry apart from the theme choice (0092/PB-6)", () => {
    expect(OFFICE_LIGHT_KEY).not.toBe("office-harness.theme");
  });
});
