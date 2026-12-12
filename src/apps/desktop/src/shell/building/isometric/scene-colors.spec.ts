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

  test("reads the top and the front color of a part from its theme tokens", () => {
    expect(sceneColorsOf(style).floor).toEqual({
      top: "value of --iso-floor",
      front: "value of --iso-slab",
    });
    expect(sceneColorsOf(style).desk).toEqual({
      top: "value of --desk-t",
      front: "value of --desk-f",
    });
  });

  test("keeps the fixed color of the decoration on both faces", () => {
    expect(sceneColorsOf(style)["book-red"]).toEqual({
      top: DECOR_COLORS["book-red"],
      front: DECOR_COLORS["book-red"],
    });
  });

  test("every token has a value in the dark and in the light theme", () => {
    const tokens = readFileSync(TOKENS_FILE, "utf8");
    const names = new Set(
      Object.values(TONE_TOKENS).flatMap(({ top, front }) => [top, front]),
    );
    for (const token of names) {
      const definitions = tokens.match(new RegExp(`^\\s*${token}:`, "gm"));
      expect(definitions?.length).toBe(THEMES_IN_TOKENS_FILE);
    }
  });
});
