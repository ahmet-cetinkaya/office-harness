// SPDX-License-Identifier: AGPL-3.0-or-later

import { relativeLuminance } from "../../../shared/contrast";
import {
  ACCENT_INK,
  DEFAULT_PALETTE,
  ICON_PALETTES,
  type IconPalette,
} from "./icon-palettes";

export type Theme = "dark" | "light";

/** The window tokens that a palette tints: ground, surfaces, text, borders, focus. */
export const TINTED_TOKENS = [
  "bg",
  "s1",
  "s2",
  "card",
  "tb",
  "input",
  "line",
  "hair",
  "rowline",
  "scroll",
  "fg",
  "mut",
  "foc",
] as const;

export type TintedToken = (typeof TINTED_TOKENS)[number];

/** Every token that a palette sets: the tinted ones and the accent pair. */
export type SchemeToken = TintedToken | "pri" | "pri-ink";

export type PaletteScheme = Record<SchemeToken, string>;

/**
 * The values of styles/tokens.css: the neutral scheme that the default
 * palette keeps and that every other palette tints.
 */
const NEUTRAL_SCHEME: Record<Theme, Record<TintedToken, string>> = {
  dark: {
    bg: "#141414",
    s1: "#1a1a1a",
    s2: "#262626",
    card: "#181818",
    tb: "#141414",
    input: "#141414",
    line: "#6b6b6b",
    hair: "#2b2b2b",
    rowline: "#2b2b2b",
    scroll: "#3a3a3a",
    fg: "#e6e6e6",
    mut: "#9a9a9a",
    foc: "#e6e6e6",
  },
  light: {
    bg: "#f3f3f2",
    s1: "#ebebea",
    s2: "#dcdcda",
    card: "#ffffff",
    tb: "#f3f3f2",
    input: "#ffffff",
    line: "#7a7a7a",
    hair: "#d6d6d4",
    rowline: "#d6d6d4",
    scroll: "#c4c4c2",
    fg: "#1c1c1c",
    mut: "#5c5c5c",
    foc: "#1c1c1c",
  },
};

// The most color a surface or border takes from the palette's hue: enough to
// read as the palette, little enough to stay a calm ground.
const SURFACE_SATURATION = 0.3;
// Text takes less, so it still reads as plain text.
const TEXT_SATURATION = 0.12;
const TEXT_TOKENS: ReadonlySet<TintedToken> = new Set(["fg", "mut", "foc"]);
// Text, borders, and marks that must stand out from the surfaces; the rest
// are surfaces.
const MARK_TOKENS: ReadonlySet<TintedToken> = new Set([
  ...TEXT_TOKENS,
  "line",
  "hair",
  "rowline",
  "scroll",
]);
// Halving the lightness range this many times leaves less than one step of
// eight-bit color.
const LIGHTNESS_SEARCH_STEPS = 24;
const HUE_SECTOR_DEGREES = 60;
const FULL_TURN_DEGREES = 360;
const HALF_SECTOR_DEGREES = 30;
const HALF_SECTORS_PER_TURN = 12;

function channelsOf(hex: string): [number, number, number] {
  const value = parseInt(hex.slice(1), 16);
  return [16, 8, 0].map((shift) => ((value >> shift) & 0xff) / 255) as [
    number,
    number,
    number,
  ];
}

function hexOf(channels: number[]): string {
  return (
    "#" +
    channels
      .map((channel) =>
        Math.round(channel * 255)
          .toString(16)
          .padStart(2, "0"),
      )
      .join("")
  );
}

/** The HSL hue in degrees and the HSL saturation from 0 to 1 of a color. */
function hueAndSaturationOf(hex: string): { hue: number; saturation: number } {
  const [red, green, blue] = channelsOf(hex);
  const max = Math.max(red, green, blue);
  const min = Math.min(red, green, blue);
  const delta = max - min;
  if (delta === 0) return { hue: 0, saturation: 0 };
  const lightness = (max + min) / 2;
  const saturation = delta / (1 - Math.abs(2 * lightness - 1));
  const sector =
    max === red
      ? ((green - blue) / delta) % 6
      : max === green
        ? (blue - red) / delta + 2
        : (red - green) / delta + 4;
  const hue =
    (sector * HUE_SECTOR_DEGREES + FULL_TURN_DEGREES) % FULL_TURN_DEGREES;
  return { hue, saturation };
}

function hslToHex(hue: number, saturation: number, lightness: number): string {
  const halfChroma = ((1 - Math.abs(2 * lightness - 1)) * saturation) / 2;
  const channel = (offset: number): number => {
    const turn = (offset + hue / HALF_SECTOR_DEGREES) % HALF_SECTORS_PER_TURN;
    return (
      lightness - halfChroma * Math.max(-1, Math.min(turn - 3, 9 - turn, 1))
    );
  };
  return hexOf([channel(0), channel(8), channel(4)]);
}

/** Which way a tinted color may round from the neutral color's luminance. */
type Rounding = "lighter" | "darker";

/**
 * The neutral color in the given hue and saturation at the same relative
 * luminance, so every contrast ratio of the neutral scheme holds. Eight-bit
 * rounding moves the luminance a little; `rounding` says which way, so a
 * ratio never drops below the neutral one.
 */
function tinted(
  neutral: string,
  hue: number,
  saturation: number,
  rounding: Rounding,
): string {
  const target = relativeLuminance(neutral);
  let darker = 0;
  let lighter = 1;
  for (let step = 0; step < LIGHTNESS_SEARCH_STEPS; step += 1) {
    const middle = (darker + lighter) / 2;
    if (relativeLuminance(hslToHex(hue, saturation, middle)) < target) {
      darker = middle;
    } else {
      lighter = middle;
    }
  }
  return hslToHex(hue, saturation, rounding === "lighter" ? lighter : darker);
}

/** Surfaces round away from the text on them, and text away from its surface. */
function roundingOf(token: TintedToken, theme: Theme): Rounding {
  const isMark = MARK_TOKENS.has(token);
  return isMark === (theme === "dark") ? "lighter" : "darker";
}

/**
 * The full color scheme of a palette in a theme: the neutral window tokens
 * in the hue of the palette's front wall, and its accent. The default palette
 * keeps the neutral tokens as they are.
 */
export function paletteScheme(
  palette: IconPalette,
  theme: Theme,
): PaletteScheme {
  const neutral = NEUTRAL_SCHEME[theme];
  const { hue, saturation } = hueAndSaturationOf(palette.frontWall);
  const isNeutral = palette.id === DEFAULT_PALETTE.id;
  const scheme = {} as PaletteScheme;
  for (const token of TINTED_TOKENS) {
    const ceiling = TEXT_TOKENS.has(token)
      ? TEXT_SATURATION
      : SURFACE_SATURATION;
    scheme[token] = isNeutral
      ? neutral[token]
      : tinted(
          neutral[token],
          hue,
          Math.min(saturation, ceiling),
          roundingOf(token, theme),
        );
  }
  scheme.pri = palette.accent[theme];
  scheme["pri-ink"] = ACCENT_INK[theme];
  return scheme;
}

function declarationsOf(scheme: PaletteScheme): string {
  return Object.entries(scheme)
    .map(([token, color]) => `--${token}: ${color};`)
    .join(" ");
}

/**
 * One rule per palette and theme, keyed by the root's `data-icon-color`, so
 * a theme change needs no script (0071/FR-008). Without the attribute the
 * tokens keep the default palette's scheme.
 */
export function paletteStyleSheet(): string {
  return ICON_PALETTES.flatMap((palette) => {
    const root = `:root[data-icon-color="${palette.id}"]`;
    return [
      `${root}:not([data-theme="light"]) { ${declarationsOf(paletteScheme(palette, "dark"))} }`,
      `${root}[data-theme="light"] { ${declarationsOf(paletteScheme(palette, "light"))} }`,
    ];
  }).join("\n");
}
