// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "../../../shared/contrast";
import { DEFAULT_PALETTE, ICON_PALETTES, paletteById } from "./icon-palettes";
import {
  FIXED_TOKENS,
  paletteScheme,
  paletteStyleSheet,
  TINTED_TOKENS,
  type PaletteScheme,
  type Theme,
  type TintedToken,
} from "./palette-scheme";
import { THEME_COLORS } from "./theme-colors";

const TEXT_MINIMUM = 4.5;
const PART_MINIMUM = 3;
const HUE_TOLERANCE_DEGREES = 10;
const PALETTE_COUNT = 14;
const THEME_NAMES: readonly Theme[] = ["dark", "light"];
const NORD = ICON_PALETTES[10];

const tokensCss = readFileSync(
  join(import.meta.dir, "../../../styles/tokens.css"),
  "utf8",
);
const TOKEN_ENTRY = /--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi;

function tokensIn(block: RegExp): Map<string, string> {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return new Map([...body.matchAll(TOKEN_ENTRY)].map((e) => [e[1], e[2]]));
}

const THEMES: Record<Theme, Map<string, string>> = {
  dark: tokensIn(/:root\s*\{([^}]*)\}/),
  light: tokensIn(/:root\[data-theme="light"\]\s*\{([^}]*)\}/),
};

// The window surfaces that text, marks, and accents show on.
const TEXT_SURFACES = ["bg", "s1", "s2", "card", "tb", "input"] as const;
// Surfaces of the office scene that keep their colors and carry an accent.
const SCENE_SURFACES = ["floor", "plate"];
// Surfaces of the office scene that carry window text.
const SCENE_TEXT_SURFACES = ["floor", "plate", "slab", "carpet"];
const EDITOR_THEME_IDS = [
  "catppuccin-mocha",
  "dracula",
  "github-dark",
  "monokai",
  "nord",
  "one-dark",
  "solarized-dark",
  "tokyo-night",
];
// HSL hues that read as green.
const GREEN_HUE = { from: 90, to: 150 };
// A selected row or choice chip is the accent at 15 percent under main text.
const TINT_OPACITY = 0.15;
const TINTED_ROW_SURFACES = ["bg", "s1"] as const;
const HOVER_OPACITY = 0.85;
// The ground of a project group is main text at this part over a surface.
const GROUP_OPACITY = mainTextOpacityOf("group");
const GROUP_BACKS = ["bg", "s1", "card"] as const;
// A hovered row of a group in the menu lays this part of main text over it.
const GROUP_ROW_OPACITY = mainTextOpacityOf("group-row");
const GROUP_ROW_MINIMUM = 1.1;
// A selected row (s2) stands apart from the ground, sidebar, and cards under it.
const SELECTION_MINIMUM = 1.12;
const SELECTION_BACKS = ["bg", "s1", "card"] as const;
// GitHub Primer 11.10 dark default that the contrast fit keeps as published:
// canvas default, inset, and muted; control active; border default; fg default.
const PRIMER_DARK = {
  bg: "#0d1117",
  s1: "#010409",
  s2: "#2a313c",
  card: "#151b23",
  tb: "#010409",
  input: "#0d1117",
  hair: "#3d444d",
  scroll: "#3d444d",
  fg: "#f0f6fc",
};

/** The opacity of main text in a see-through token of styles/tokens.css. */
function mainTextOpacityOf(token: string): number {
  const percent = new RegExp(
    `--${token}: color-mix\\(in srgb, var\\(--fg\\) (\\d+)%, transparent\\);`,
  ).exec(tokensCss)?.[1];
  return Number(percent) / 100;
}

/** The color of a token in a palette's scheme, or the fixed token value. */
function colorOf(scheme: PaletteScheme, theme: Theme, token: string): string {
  const value =
    scheme[token as keyof PaletteScheme] ?? THEMES[theme].get(token);
  if (!value) throw new Error(`no color for --${token}`);
  return value;
}

/** `front` at `opacity` over `back`, as the browser paints it. */
function blend(front: string, back: string, opacity: number): string {
  const channels = (hex: string) =>
    [16, 8, 0].map((shift) => (parseInt(hex.slice(1), 16) >> shift) & 0xff);
  const [frontChannels, backChannels] = [channels(front), channels(back)];
  return (
    "#" +
    frontChannels
      .map((channel, index) =>
        Math.round(channel * opacity + backChannels[index] * (1 - opacity))
          .toString(16)
          .padStart(2, "0"),
      )
      .join("")
  );
}

function hueOf(hex: string): number {
  const value = parseInt(hex.slice(1), 16);
  const [red, green, blue] = [16, 8, 0].map(
    (shift) => ((value >> shift) & 0xff) / 255,
  );
  const max = Math.max(red, green, blue);
  const delta = max - Math.min(red, green, blue);
  if (delta === 0) return 0;
  const sector =
    max === red
      ? ((green - blue) / delta) % 6
      : max === green
        ? (blue - red) / delta + 2
        : (red - green) / delta + 4;
  return (sector * 60 + 360) % 360;
}

function hueDistance(first: number, second: number): number {
  const distance = Math.abs(first - second) % 360;
  return Math.min(distance, 360 - distance);
}

describe("palette schemes", () => {
  test("the default palette's scheme is the tokens of styles/tokens.css", () => {
    for (const theme of THEME_NAMES) {
      const scheme = paletteScheme(DEFAULT_PALETTE, theme);
      for (const [token, color] of Object.entries(scheme)) {
        expect(`--${token}: ${color}`).toBe(
          `--${token}: ${THEMES[theme].get(token)}`,
        );
      }
    }
  });

  test("an editor theme shows its published colors, or their hue where the contrast fit moved one (0083/FR-001, FR-002, FR-004)", () => {
    for (const [paletteId, pair] of Object.entries(THEME_COLORS)) {
      const palette = paletteById(paletteId);
      if (palette === undefined) throw new Error(`no palette ${paletteId}`);
      for (const theme of THEME_NAMES) {
        const published = pair[theme];
        if (published === undefined) continue;
        const scheme = paletteScheme(palette, theme);
        const offHue = Object.entries(published).filter(
          ([token, color]) =>
            scheme[token as TintedToken] !== color &&
            hueDistance(hueOf(scheme[token as TintedToken]), hueOf(color)) >
              HUE_TOLERANCE_DEGREES,
        );
        expect(`${paletteId} ${theme}: ${offHue.join(" ")}`).toBe(
          `${paletteId} ${theme}: `,
        );
      }
    }
  });

  test("every editor theme has its published dark colors (0083/SC-001)", () => {
    expect(Object.keys(THEME_COLORS).sort()).toEqual(
      EDITOR_THEME_IDS.slice().sort(),
    );
  });

  test("Dark (GitHub style) shows no green in either theme (0083/SC-001)", () => {
    const github = paletteById("github-dark");
    if (github === undefined) throw new Error("no GitHub palette");
    for (const theme of THEME_NAMES) {
      const scheme = paletteScheme(github, theme);
      const green = Object.entries(scheme).filter(([, color]) => {
        const hue = hueOf(color);
        return hue >= GREEN_HUE.from && hue <= GREEN_HUE.to;
      });
      expect(`${theme}: ${green.join(" ")}`).toBe(`${theme}: `);
    }
  });

  test("Dark (GitHub style) keeps GitHub Primer's dark colors (0083/SC-001)", () => {
    const github = paletteById("github-dark");
    if (github === undefined) throw new Error("no GitHub palette");
    const scheme = paletteScheme(github, "dark");
    const shown = Object.fromEntries(
      Object.keys(PRIMER_DARK).map((token) => [
        token,
        scheme[token as TintedToken],
      ]),
    );
    expect(shown).toEqual(PRIMER_DARK);
  });

  test("Tokyo Night light keeps its selected row and its sidebar apart (0083/FR-004)", () => {
    const tokyoNight = paletteById("tokyo-night");
    if (tokyoNight === undefined) throw new Error("no Tokyo Night palette");
    const scheme = paletteScheme(tokyoNight, "light");
    expect(contrastRatio(scheme.s2, scheme.s1)).toBeGreaterThanOrEqual(
      SELECTION_MINIMUM,
    );
    expect(contrastRatio(scheme.s1, scheme.bg)).toBeGreaterThanOrEqual(
      SELECTION_MINIMUM,
    );
  });

  test("an editor theme with no light variant tints the light grays in the hue of its dark ground (0083/FR-002)", () => {
    for (const [paletteId, pair] of Object.entries(THEME_COLORS)) {
      if (pair.light !== undefined) continue;
      const palette = paletteById(paletteId);
      if (palette === undefined) throw new Error(`no palette ${paletteId}`);
      const scheme = paletteScheme(palette, "light");
      expect(
        hueDistance(hueOf(scheme.line), hueOf(pair.dark.bg)),
      ).toBeLessThanOrEqual(HUE_TOLERANCE_DEGREES);
    }
  });

  test("a palette named for two colors takes the hue of its tile (0083/FR-003)", () => {
    for (const id of ["amber-indigo", "mint-charcoal", "electric-blue"]) {
      const palette = paletteById(id);
      if (palette === undefined) throw new Error(`no palette ${id}`);
      for (const theme of THEME_NAMES) {
        expect(
          hueDistance(
            hueOf(paletteScheme(palette, theme).line),
            hueOf(palette.tile),
          ),
        ).toBeLessThanOrEqual(HUE_TOLERANCE_DEGREES);
      }
    }
    // A gray or black tile has no hue, so the window keeps the neutral grays.
    for (const id of ["grey", "gold-black"]) {
      const palette = paletteById(id);
      if (palette === undefined) throw new Error(`no palette ${id}`);
      for (const theme of THEME_NAMES) {
        const scheme = paletteScheme(palette, theme);
        const neutral = paletteScheme(DEFAULT_PALETTE, theme);
        for (const token of TINTED_TOKENS) {
          expect(`${id} ${theme} ${token}: ${scheme[token]}`).toBe(
            `${id} ${theme} ${token}: ${neutral[token]}`,
          );
        }
      }
    }
  });

  test("the fixed tokens of the contrast fit are those of styles/tokens.css", () => {
    for (const theme of THEME_NAMES) {
      for (const [token, color] of Object.entries(FIXED_TOKENS[theme])) {
        expect(`--${token}: ${color}`).toBe(
          `--${token}: ${THEMES[theme].get(token)}`,
        );
      }
    }
  });

  test("the attention amber, the status colors, and the scene stay as they are (0071/PB-1, PB-3, PB-5)", () => {
    const sheet = paletteStyleSheet();
    for (const token of ["acc", "ok", "bad", "term", "floor", "plate"]) {
      expect(sheet).not.toContain(`--${token}:`);
    }
  });

  test("the style sheet has one rule per palette and theme", () => {
    const rules = paletteStyleSheet().split("\n");
    expect(rules).toHaveLength(PALETTE_COUNT * 2);
    const nordLight = rules.find((rule) =>
      rule.startsWith(':root[data-icon-color="nord"][data-theme="light"] {'),
    );
    expect(nordLight).toContain("--pri: #2e6574; --pri-ink: #ffffff;");
    expect(nordLight).toContain(`--bg: ${paletteScheme(NORD, "light").bg};`);
  });

  // 28 combinations: every palette in the dark and the light theme.
  for (const palette of ICON_PALETTES) {
    for (const theme of THEME_NAMES) {
      describe(`${palette.id} ${theme}`, () => {
        const scheme = paletteScheme(palette, theme);
        const color = (token: string) => colorOf(scheme, theme, token);
        const expectRatio = (
          front: string,
          back: string,
          minimum: number,
        ): void => {
          const ratio = contrastRatio(color(front), color(back));
          expect(`${front} on ${back}: ${ratio >= minimum}`).toBe(
            `${front} on ${back}: true`,
          );
        };

        test("main and muted text reach 4.5:1 on every surface", () => {
          for (const surface of [...TEXT_SURFACES, ...SCENE_TEXT_SURFACES]) {
            expectRatio("fg", surface, TEXT_MINIMUM);
            expectRatio("mut", surface, TEXT_MINIMUM);
          }
        });

        test("the texts, the counts, and the focus mark of a project group reach 4.5:1 on its ground (0114/FR-001)", () => {
          for (const surface of GROUP_BACKS) {
            const ground = blend(scheme.fg, scheme[surface], GROUP_OPACITY);
            const unreadable = ["fg", "mut", "acc", "foc"].filter(
              (token) => contrastRatio(color(token), ground) < TEXT_MINIMUM,
            );
            expect({ surface, unreadable }).toEqual({
              surface,
              unreadable: [],
            });
          }
        });

        test("the focus mark and the control borders reach 3:1 (0033/FR-008)", () => {
          for (const surface of [...TEXT_SURFACES, ...SCENE_SURFACES]) {
            expectRatio("foc", surface, PART_MINIMUM);
          }
          for (const surface of ["bg", "s1", "card", "input"]) {
            expectRatio("line", surface, PART_MINIMUM);
          }
        });

        test("a selected row stands apart from the surface under it (0083/FR-004)", () => {
          for (const surface of SELECTION_BACKS) {
            expectRatio("s2", surface, SELECTION_MINIMUM);
          }
        });

        test("a hovered row on the ground of a project stands apart from it, under main text (0114)", () => {
          const ground = blend(scheme.fg, scheme.s1, GROUP_OPACITY);
          const row = blend(scheme.fg, ground, GROUP_ROW_OPACITY);
          expect(contrastRatio(row, ground)).toBeGreaterThanOrEqual(
            GROUP_ROW_MINIMUM,
          );
          expect(contrastRatio(scheme.fg, row)).toBeGreaterThanOrEqual(
            TEXT_MINIMUM,
          );
        });

        test("the attention amber keeps its contrast (0071/PB-1)", () => {
          for (const surface of ["s1", "s2", "tb"]) {
            expectRatio("acc", surface, TEXT_MINIMUM);
          }
          expectRatio("acc", "card", PART_MINIMUM);
        });

        test("the accent meets 0071/FR-008", () => {
          expect(
            hueDistance(hueOf(scheme.pri), hueOf(palette.frontWall)),
          ).toBeLessThanOrEqual(HUE_TOLERANCE_DEGREES);
          for (const surface of [...TEXT_SURFACES, ...SCENE_SURFACES]) {
            expectRatio("pri", surface, TEXT_MINIMUM);
            // The hover fill of a primary button is the accent at 85 percent.
            const hover = blend(scheme.pri, color(surface), HOVER_OPACITY);
            expect(
              contrastRatio(scheme["pri-ink"], hover),
            ).toBeGreaterThanOrEqual(TEXT_MINIMUM);
          }
          expectRatio("pri-ink", "pri", TEXT_MINIMUM);
          for (const surface of TINTED_ROW_SURFACES) {
            const row = blend(scheme.pri, scheme[surface], TINT_OPACITY);
            expect(contrastRatio(scheme.fg, row)).toBeGreaterThanOrEqual(
              TEXT_MINIMUM,
            );
          }
        });
      });
    }
  }
});
