// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  ACCENT_INK,
  accentStyleSheet,
  DEFAULT_PALETTE,
  ICON_PALETTES,
  paletteById,
} from "./icon-palettes";

const PALETTE_COUNT = 14;

const tokensCss = readFileSync(
  join(import.meta.dir, "../../../styles/tokens.css"),
  "utf8",
);
const TOKEN_ENTRY = /--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi;

function tokensIn(block: RegExp): Map<string, string> {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return new Map([...body.matchAll(TOKEN_ENTRY)].map((e) => [e[1], e[2]]));
}

const THEMES = {
  dark: tokensIn(/:root\s*\{([^}]*)\}/),
  light: tokensIn(/:root\[data-theme="light"\]\s*\{([^}]*)\}/),
} as const;

describe("icon palettes", () => {
  test("hold the 14 palettes of the table in order, Teal and navy first", () => {
    expect(ICON_PALETTES.map((palette) => palette.id)).toEqual([
      "teal-navy",
      "amber-indigo",
      "mint-charcoal",
      "electric-blue",
      "grey",
      "gold-black",
      "catppuccin-mocha",
      "dracula",
      "github-dark",
      "monokai",
      "nord",
      "one-dark",
      "solarized-dark",
      "tokyo-night",
    ]);
    expect(ICON_PALETTES).toHaveLength(PALETTE_COUNT);
    expect(DEFAULT_PALETTE.id).toBe("teal-navy");
  });

  test("find a palette by id and nothing for an unknown id", () => {
    expect(paletteById("nord")?.name).toBe("Nord");
    expect(paletteById("light-tile")).toBeUndefined();
  });

  test("the tokens hold the default palette's accent", () => {
    expect(THEMES.dark.get("pri")).toBe(DEFAULT_PALETTE.accent.dark);
    expect(THEMES.light.get("pri")).toBe(DEFAULT_PALETTE.accent.light);
    expect(THEMES.dark.get("pri-ink")).toBe(ACCENT_INK.dark);
    expect(THEMES.light.get("pri-ink")).toBe(ACCENT_INK.light);
  });

  test("the attention amber stays as it was (0071/FR-007, PB-1)", () => {
    expect(THEMES.dark.get("acc")).toBe("#f2b441");
    expect(THEMES.light.get("acc")).toBe("#8a5300");
    expect(accentStyleSheet()).not.toContain("--acc");
  });

  test("the style sheet has one rule per palette and theme", () => {
    const rules = accentStyleSheet().split("\n");
    expect(rules).toHaveLength(PALETTE_COUNT * 2);
    expect(rules).toContain(
      ':root[data-icon-color="nord"][data-theme="light"] { --pri: #2e6574; --pri-ink: #ffffff; }',
    );
  });
});
