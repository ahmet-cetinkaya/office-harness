// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "../../shared/contrast";

const TEXT_MINIMUM = 4.5;
const PART_MINIMUM = 3;
const MEASURE_TOLERANCE = 0.01;
const DESIGN_PAIR_COUNT = 34;
const ANSI_COLOUR_COUNT = 16;

const tokensCss = readFileSync(
  join(import.meta.dir, "../../styles/tokens.css"),
  "utf8",
);

// Read as text: the module's public face also exports a Svelte view, and
// shell code may not deep-import the module.
const terminalThemeSource = readFileSync(
  join(import.meta.dir, "../../modules/terminal/models/terminal-theme.ts"),
  "utf8",
);

const TOKEN_ENTRY = /--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi;
const DARK_BLOCK = /:root\s*\{([^}]*)\}/;
const LIGHT_BLOCK = /:root\[data-theme="light"\]\s*\{([^}]*)\}/;

function tokensIn(block: RegExp): Map<string, string> {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return new Map([...body.matchAll(TOKEN_ENTRY)].map((e) => [e[1], e[2]]));
}

interface Pair {
  name: string;
  front: string;
  back: string;
  minimum: number;
  /** The ratio that the design shows for this pair. */
  designRatio?: number;
}

const text = (
  name: string,
  front: string,
  back: string,
  designRatio?: number,
): Pair => ({ name, front, back, minimum: TEXT_MINIMUM, designRatio });

const part = (
  name: string,
  front: string,
  back: string,
  designRatio?: number,
): Pair => ({ name, front, back, minimum: PART_MINIMUM, designRatio });

// The 34 pairs of the design's contrast table, then the colours that the
// design does not have. The design ratios are the dark theme's; the primary
// ones are those of the default icon palette's accent, which replaced the
// design's blue (0071/FR-007).
const PAIRS: Pair[] = [
  text("main text on ground", "fg", "bg", 14.76),
  text("muted text on ground", "mut", "bg", 6.55),
  text("muted text on sidebar", "mut", "s1", 6.19),
  text("main text on selected row", "fg", "s2", 12.13),
  text("muted text on selected row", "mut", "s2", 5.38),
  text("main text on card", "fg", "card", 14.23),
  text("muted text on card", "mut", "card", 6.31),
  text("accent count on sidebar", "acc", "s1", 9.43),
  text("accent count on status bar", "acc", "tb", 9.98),
  text("accent status on plate", "acc", "plate", 7.78),
  text("plate name on plate", "fg", "plate", 11.5),
  text("muted status on plate", "mut", "plate", 5.1),
  text("selected plate on primary", "pri-ink", "pri", 6.89),
  text("primary button on primary", "pri-ink", "pri", 6.89),
  text("floor label on slab", "mut", "slab", 6.86),
  text("floor need-you count on slab", "fg", "slab"),
  text("lead office on carpet", "mut", "carpet", 5.52),
  text("sleep z on floor", "mut", "floor", 5.86),
  text("sign on sign ground", "fg", "plate", 11.5),
  text("terminal text on terminal", "term-fg", "term", 17.16),
  text("terminal dim on terminal", "term-dim", "term", 7.44),
  text("accent status on selected row", "acc", "s2", 8.2),
  text("field text on input", "fg", "input", 14.76),
  part("control border on ground", "line", "bg", 3.46),
  part("control border on card", "line", "card", 3.33),
  part("control border on sidebar", "line", "s1", 3.27),
  part("switch on primary", "pri-ink", "pri", 6.89),
  part("switch knob off on card", "mut", "card", 6.31),
  part("needs you line on card", "acc", "card", 9.62),
  part("accent ring on floor", "acc", "floor", 8.93),
  part("primary selection on floor", "pri", "floor", 5.77),
  part("focus ring on floor", "foc", "floor", 13.21),
  part("focus ring on card", "foc", "card", 14.23),
  part("focus ring on sidebar", "foc", "s1", 13.94),
  part("focus ring on selected row", "foc", "s2", 12.13),
  // The ring of the bad button: the outside ring touches the surface and the
  // inside ring (the bad ink) touches the red fill.
  part("focus ring on ground", "foc", "bg"),
  part("bad button inside ring on red fill", "bad-ink", "bad"),
  text("primary text on selected row", "pri", "s2"),
  text("error text on error surface", "bad", "bad-bg"),
  text("error button text on error button", "bad-ink", "bad"),
  text("added line text on added surface", "ok", "ok-bg"),
];

const PALETTE_ENTRY = /(\w+):\s*"(#[0-9a-f]{6})"/gi;

function paletteIn(themeName: string): Record<string, string> {
  const block = new RegExp(`${themeName}:\\s*\\{([^}]*)\\}`).exec(
    terminalThemeSource,
  );
  const body = block?.[1] ?? "";
  return Object.fromEntries(
    [...body.matchAll(PALETTE_ENTRY)].map((entry) => [entry[1], entry[2]]),
  );
}

const TERMINAL_THEMES: Record<string, Record<string, string>> = {
  dark: paletteIn("dark"),
  light: paletteIn("light"),
};

const THEMES = {
  dark: tokensIn(DARK_BLOCK),
  light: tokensIn(LIGHT_BLOCK),
};

describe("theme source", () => {
  test("the light tokens apply only under data-theme, and the dark ones are the default", () => {
    expect(tokensCss).not.toContain("prefers-color-scheme");
    expect(THEMES.light.size).toBeGreaterThan(0);
    expect(tokensCss.match(/--bg:/g)).toHaveLength(2);
  });
});

for (const [themeName, tokens] of Object.entries(THEMES)) {
  describe(`${themeName} theme contrast`, () => {
    const colour = (token: string): string => {
      const value = tokens.get(token);
      if (!value) throw new Error(`tokens.css has no --${token}`);
      return value;
    };

    test("holds the 34 pairs of the design", () => {
      expect(PAIRS.filter((pair) => pair.designRatio)).toHaveLength(
        DESIGN_PAIR_COUNT,
      );
    });

    test("defines every token that the dark theme defines", () => {
      expect([...tokens.keys()].sort()).toEqual([...THEMES.dark.keys()].sort());
    });

    for (const pair of PAIRS) {
      test(`${pair.name} reaches ${pair.minimum}:1`, () => {
        const ratio = contrastRatio(colour(pair.front), colour(pair.back));
        expect(ratio).toBeGreaterThanOrEqual(pair.minimum);
        if (themeName === "dark" && pair.designRatio) {
          expect(Math.abs(ratio - pair.designRatio)).toBeLessThan(
            MEASURE_TOLERANCE + 0.005,
          );
        }
      });
    }

    test("the terminal tokens are the terminal palette", () => {
      const palette = TERMINAL_THEMES[themeName];
      expect(colour("term")).toBe(palette.background);
      expect(colour("term-fg")).toBe(palette.foreground);
    });
  });
}

const ANSI_NAMES = [
  "black",
  "red",
  "green",
  "yellow",
  "blue",
  "magenta",
  "cyan",
  "white",
  "brightBlack",
  "brightRed",
  "brightGreen",
  "brightYellow",
  "brightBlue",
  "brightMagenta",
  "brightCyan",
  "brightWhite",
] as const;

for (const [themeName, palette] of Object.entries(TERMINAL_THEMES)) {
  describe(`${themeName} terminal palette`, () => {
    const surfaces = {
      background: palette.background,
      selection: palette.selectionBackground,
    };

    test("holds the 16 ANSI colours", () => {
      expect(ANSI_NAMES).toHaveLength(ANSI_COLOUR_COUNT);
    });

    for (const [surfaceName, surface] of Object.entries(surfaces)) {
      for (const ansi of ANSI_NAMES) {
        test(`${ansi} on the ${surfaceName} reaches ${TEXT_MINIMUM}:1`, () => {
          expect(contrastRatio(palette[ansi], surface)).toBeGreaterThanOrEqual(
            TEXT_MINIMUM,
          );
        });
      }
      test(`foreground on the ${surfaceName} reaches ${TEXT_MINIMUM}:1`, () => {
        expect(
          contrastRatio(palette.foreground, surface),
        ).toBeGreaterThanOrEqual(TEXT_MINIMUM);
      });
    }
  });
}
