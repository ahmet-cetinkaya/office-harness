// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { contrastRatio } from "./contrast";

const TEXT_MINIMUM = 4.5;
const HUE_TOLERANCE_DEGREES = 10;
const PALETTE_COUNT = 14;
// The surfaces that an accent text, mark, or fill shows on.
const ACCENT_SURFACES = [
  "bg",
  "s1",
  "s2",
  "card",
  "tb",
  "input",
  "floor",
  "plate",
];

const tokensCss = readFileSync(
  join(import.meta.dir, "../../styles/tokens.css"),
  "utf8",
);
// Read as text: shell code may not deep-import the module, and its public
// face also exports a Svelte view.
const palettesSource = readFileSync(
  join(import.meta.dir, "../../modules/icon-color/models/icon-palettes.ts"),
  "utf8",
);

const TOKEN_ENTRY = /--([a-z0-9-]+):\s*(#[0-9a-f]{6});/gi;
const PALETTE_ENTRY =
  /id: "([a-z-]+)",[^}]*?frontWall: "(#[0-9a-f]{6})",[^}]*?accent: \{ dark: "(#[0-9a-f]{6})", light: "(#[0-9a-f]{6})" \}/gi;
const INK_ENTRY =
  /ACCENT_INK: ThemeAccent = \{ dark: "(#[0-9a-f]{6})", light: "(#[0-9a-f]{6})" \}/i;

function tokensIn(block: RegExp): Map<string, string> {
  const body = block.exec(tokensCss)?.[1] ?? "";
  return new Map([...body.matchAll(TOKEN_ENTRY)].map((e) => [e[1], e[2]]));
}

const THEMES = {
  dark: tokensIn(/:root\s*\{([^}]*)\}/),
  light: tokensIn(/:root\[data-theme="light"\]\s*\{([^}]*)\}/),
} as const;

const PALETTES = [...palettesSource.matchAll(PALETTE_ENTRY)].map((entry) => ({
  id: entry[1],
  frontWall: entry[2],
  accent: { dark: entry[3], light: entry[4] },
}));
const inkMatch = INK_ENTRY.exec(palettesSource);
const INK = { dark: inkMatch?.[1] ?? "", light: inkMatch?.[2] ?? "" };

const HOVER_OPACITY = 0.85;
// A selected row or choice chip is the accent at 15 percent under main text,
// on the window and the region surfaces.
const TINT_OPACITY = 0.15;
const TINTED_SURFACES = ["bg", "s1"];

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

describe("icon palette accents", () => {
  test("the source gives 14 palettes and the inks", () => {
    expect(PALETTES).toHaveLength(PALETTE_COUNT);
    expect(INK.dark).not.toBe("");
    expect(INK.light).not.toBe("");
  });

  // 28 combinations: every palette in the dark and the light theme (SC-004).
  for (const palette of PALETTES) {
    for (const theme of ["dark", "light"] as const) {
      test(`${palette.id} ${theme} accent meets 0071/FR-008`, () => {
        const accent = palette.accent[theme];
        expect(
          hueDistance(hueOf(accent), hueOf(palette.frontWall)),
        ).toBeLessThanOrEqual(HUE_TOLERANCE_DEGREES);
        for (const surface of ACCENT_SURFACES) {
          const back = THEMES[theme].get(surface);
          if (!back) throw new Error(`tokens.css has no --${surface}`);
          expect(contrastRatio(accent, back)).toBeGreaterThanOrEqual(
            TEXT_MINIMUM,
          );
        }
        expect(contrastRatio(INK[theme], accent)).toBeGreaterThanOrEqual(
          TEXT_MINIMUM,
        );
        // The hover fill of a primary button is the accent at 85 percent.
        for (const surface of ACCENT_SURFACES) {
          const back = THEMES[theme].get(surface) ?? "";
          expect(
            contrastRatio(INK[theme], blend(accent, back, HOVER_OPACITY)),
          ).toBeGreaterThanOrEqual(TEXT_MINIMUM);
        }
        for (const surface of TINTED_SURFACES) {
          const back = THEMES[theme].get(surface) ?? "";
          const text = THEMES[theme].get("fg") ?? "";
          expect(
            contrastRatio(text, blend(accent, back, TINT_OPACITY)),
          ).toBeGreaterThanOrEqual(TEXT_MINIMUM);
        }
      });
    }
  }
});
