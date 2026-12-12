// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { sceneColorsOf, TONE_TOKENS } from "./scene-colors";

const TOKENS_FILE = join(import.meta.dir, "../../../styles/tokens.css");
const THEMES_IN_TOKENS_FILE = 2;

describe("sceneColorsOf", () => {
  test("reads each room color from its theme token", () => {
    const style = {
      getPropertyValue: (token: string) => ` value of ${token} `,
    };
    expect(sceneColorsOf(style)).toEqual({
      floor: "value of --floor",
      wall: "value of --wall",
      pane: "value of --pane",
      carpet: "value of --carpet",
      partition: "value of --pane-line",
      desk: "value of --desk-t",
      shadow: "value of --slab",
    });
  });

  test("every token has a value in the dark and in the light theme", () => {
    const tokens = readFileSync(TOKENS_FILE, "utf8");
    for (const token of Object.values(TONE_TOKENS)) {
      const definitions = tokens.match(new RegExp(`^\\s*${token}:`, "gm"));
      expect(definitions?.length).toBe(THEMES_IN_TOKENS_FILE);
    }
  });
});
