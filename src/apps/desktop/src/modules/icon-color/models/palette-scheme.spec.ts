// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "../../../shared/contrast";
import { DEFAULT_PALETTE, ICON_PALETTES } from "./icon-palettes";
import {
  paletteScheme,
  paletteStyleSheet,
  TINTED_TOKENS,
  type PaletteScheme,
  type Theme,
} from "./palette-scheme";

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
// A selected row or choice chip is the accent at 15 percent under main text.
const TINT_OPACITY = 0.15;
const TINTED_ROW_SURFACES = ["bg", "s1"] as const;
const HOVER_OPACITY = 0.85;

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

  test("every other palette changes every window token of both themes", () => {
    for (const palette of ICON_PALETTES.slice(1)) {
      for (const theme of THEME_NAMES) {
        const scheme = paletteScheme(palette, theme);
        const neutral = paletteScheme(DEFAULT_PALETTE, theme);
        const unchanged = TINTED_TOKENS.filter(
          (token) =>
            scheme[token] === neutral[token] &&
            !(theme === "light" && scheme[token] === "#ffffff"),
        );
        expect(`${palette.id} ${theme}: ${unchanged.join(" ")}`).toBe(
          `${palette.id} ${theme}: `,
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
          for (const surface of TEXT_SURFACES) {
            expectRatio("fg", surface, TEXT_MINIMUM);
            expectRatio("mut", surface, TEXT_MINIMUM);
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

        test("the window tokens take the hue of the palette", () => {
          if (palette.id === DEFAULT_PALETTE.id) return;
          expect(
            hueDistance(hueOf(scheme.line), hueOf(palette.frontWall)),
          ).toBeLessThanOrEqual(HUE_TOLERANCE_DEGREES);
        });
      });
    }
  }
});
