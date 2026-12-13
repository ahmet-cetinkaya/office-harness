// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { DECOR_COLORS } from "./art/decor-colors";
import { sceneColorsOf, TONE_TOKENS } from "./scene-colors";

const TOKENS_FILE = join(import.meta.dir, "../../../styles/tokens.css");
const THEMES_IN_TOKENS_FILE = 2;

describe("sceneColorsOf", () => {
  const style = { getPropertyValue: (token: string) => ` value of ${token} ` };

  test("reads the color of a part from its theme token", () => {
    expect(sceneColorsOf(style).floor).toBe("value of --iso-floor");
    expect(sceneColorsOf(style).desk).toBe("value of --desk-t");
  });

  test("keeps the fixed color of the decoration", () => {
    expect(sceneColorsOf(style)["book-red"]).toBe(DECOR_COLORS["book-red"]);
  });

  test("every token has a value in the dark and in the light theme", () => {
    const tokens = readFileSync(TOKENS_FILE, "utf8");
    const names = new Set(Object.values(TONE_TOKENS));
    for (const token of names) {
      const definitions = tokens.match(new RegExp(`^\\s*${token}:`, "gm"));
      expect(definitions?.length).toBe(THEMES_IN_TOKENS_FILE);
    }
  });
});
