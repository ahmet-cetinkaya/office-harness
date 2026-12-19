// SPDX-License-Identifier: AGPL-3.0-or-later

import { contrastRatio, relativeLuminance } from "../../../shared/contrast";
import {
  ACCENT_INK,
  DEFAULT_PALETTE,
  ICON_PALETTES,
  type IconPalette,
} from "./icon-palettes";
import { THEME_COLORS, type ThemeColors } from "./theme-colors";

export type Theme = "dark" | "light";

/** The window tokens that a palette sets: ground, surfaces, text, borders, focus. */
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

/**
 * Every token that a palette sets: the tinted ones, the accent pair, and the
 * walls of the app icon without its tile.
 */
export type SchemeToken =
  TintedToken | "pri" | "pri-ink" | "icon-front" | "icon-side";

export type PaletteScheme = Record<SchemeToken, string>;

type WindowColors = Record<TintedToken, string>;

/**
 * The values of styles/tokens.css: the neutral scheme that the default
 * palette keeps and that the palettes without theme colors tint.
 */
const NEUTRAL_SCHEME: Record<Theme, WindowColors> = {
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

/** The tokens of styles/tokens.css that every palette keeps but must contrast with. */
export const FIXED_TOKENS: Record<
  Theme,
  Record<"acc" | "floor" | "plate" | "slab" | "carpet", string>
> = {
  dark: {
    acc: "#f2b441",
    floor: "#1f1f1f",
    plate: "#2a2a2a",
    slab: "#0e0e0e",
    carpet: "#242424",
  },
  light: {
    acc: "#8a5300",
    floor: "#e6e5e2",
    plate: "#ffffff",
    slab: "#dad8d3",
    carpet: "#dad8d3",
  },
};

const TEXT_MINIMUM = 4.5;
const PART_MINIMUM = 3;
// The window surfaces that text, marks, and the accent show on.
const WINDOW_SURFACES = ["bg", "s1", "s2", "card", "tb", "input"] as const;
// The surfaces that the control borders of fields and cards sit on.
const BORDER_SURFACES = ["bg", "s1", "card", "input"] as const;
// Surfaces under amber counts and texts, and the card under the amber line.
const AMBER_TEXT_SURFACES = ["s1", "s2", "tb"] as const;
const AMBER_PART_SURFACES = ["card"] as const;
// A selected row or choice chip is the accent at 15 percent under main text.
const TINT_OPACITY = 0.15;
const TINTED_ROW_SURFACES = ["bg", "s1"] as const;
// The hover fill of a primary button is the accent at 85 percent.
const HOVER_OPACITY = 0.85;
// The surfaces under a selected or hovered row, tab, or button, which is s2.
const SELECTION_BACKS = ["bg", "s1", "card"] as const;
type SelectionBack = (typeof SELECTION_BACKS)[number];
// A selected row stands apart from the surface under it at least as much as
// the closest published pair: GitHub light's sidebar and selected row, 1.13:1.
const SELECTION_MINIMUM = 1.12;

// The most color a surface or border takes from the hue: enough to read as
// the palette, little enough to stay a calm ground.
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
// The lightness step of the contrast fit: about one step of eight-bit color.
const FIT_STEP = 1 / 255;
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

interface Hsl {
  /** In degrees. */
  hue: number;
  /** From 0 to 1. */
  saturation: number;
  /** From 0 to 1. */
  lightness: number;
}

function hslOf(hex: string): Hsl {
  const [red, green, blue] = channelsOf(hex);
  const max = Math.max(red, green, blue);
  const min = Math.min(red, green, blue);
  const delta = max - min;
  const lightness = (max + min) / 2;
  if (delta === 0) return { hue: 0, saturation: 0, lightness };
  const saturation = delta / (1 - Math.abs(2 * lightness - 1));
  const sector =
    max === red
      ? ((green - blue) / delta) % 6
      : max === green
        ? (blue - red) / delta + 2
        : (red - green) / delta + 4;
  const hue =
    (sector * HUE_SECTOR_DEGREES + FULL_TURN_DEGREES) % FULL_TURN_DEGREES;
  return { hue, saturation, lightness };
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

/** `front` at `opacity` over `back`, as the browser paints it. */
function blend(front: string, back: string, opacity: number): string {
  const [frontChannels, backChannels] = [channelsOf(front), channelsOf(back)];
  return hexOf(
    frontChannels.map(
      (channel, index) =>
        channel * opacity + backChannels[index] * (1 - opacity),
    ),
  );
}

/** Which way a color may move from where it is. */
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

/** Marks move away from surfaces: lighter in the dark theme. */
function markRounding(theme: Theme): Rounding {
  return theme === "dark" ? "lighter" : "darker";
}

/** Surfaces move away from the text on them. */
function surfaceRounding(theme: Theme): Rounding {
  return theme === "dark" ? "darker" : "lighter";
}

/** The neutral scheme in the hue of `hueSource`, at its own luminance. */
function tintedNeutral(hueSource: string, theme: Theme): WindowColors {
  const neutral = NEUTRAL_SCHEME[theme];
  const { hue, saturation } = hslOf(hueSource);
  // A gray or black has no hue to give.
  if (saturation === 0) return { ...neutral };
  const colors = {} as WindowColors;
  for (const token of TINTED_TOKENS) {
    const ceiling = TEXT_TOKENS.has(token)
      ? TEXT_SATURATION
      : SURFACE_SATURATION;
    const rounding = MARK_TOKENS.has(token)
      ? markRounding(theme)
      : surfaceRounding(theme);
    colors[token] = tinted(
      neutral[token],
      hue,
      Math.min(saturation, ceiling),
      rounding,
    );
  }
  return colors;
}

function windowColorsOf(colors: ThemeColors): WindowColors {
  return { ...colors, rowline: colors.hair, foc: colors.fg };
}

/**
 * The window colors before the contrast fit: the default palette keeps the
 * neutral grays; an editor theme shows its published colors, or, in a theme
 * it has no variant for, the neutral grays in the hue of its dark ground
 * (0083/FR-001, FR-002); a palette named for two colors shows the neutral
 * grays in the hue of its tile (0083/FR-003).
 */
function publishedColors(palette: IconPalette, theme: Theme): WindowColors {
  if (palette.id === DEFAULT_PALETTE.id) return { ...NEUTRAL_SCHEME[theme] };
  const themeColors = THEME_COLORS[palette.id];
  if (themeColors === undefined) return tintedNeutral(palette.tile, theme);
  const variant = themeColors[theme];
  return variant === undefined
    ? tintedNeutral(themeColors.dark.bg, theme)
    : windowColorsOf(variant);
}

/**
 * `color` as it is when it passes `isFit`, else with its HSL lightness moved
 * the least toward `rounding` that passes (0083/FR-004).
 */
function fitted(
  color: string,
  isFit: (candidate: string) => boolean,
  rounding: Rounding,
): string {
  if (isFit(color)) return color;
  const { hue, saturation, lightness } = hslOf(color);
  const step = rounding === "lighter" ? FIT_STEP : -FIT_STEP;
  let candidate = color;
  for (let next = lightness + step; next >= 0 && next <= 1; next += step) {
    candidate = hslToHex(hue, saturation, next);
    if (isFit(candidate)) return candidate;
  }
  return candidate;
}

function reaches(
  front: string,
  backs: readonly string[],
  minimum: number,
): boolean {
  return backs.every((back) => contrastRatio(front, back) >= minimum);
}

/**
 * The selected row apart from the surfaces under it: the row moves away from
 * them, or, where the amber on the row stops it, they move away from the row.
 */
function withSelectionContrast(
  colors: WindowColors,
  theme: Theme,
): WindowColors {
  const amber = FIXED_TOKENS[theme].acc;
  const result = { ...colors };
  const isSelectionFit = (selected: string): boolean =>
    reaches(
      selected,
      SELECTION_BACKS.map((token) => result[token]),
      SELECTION_MINIMUM,
    ) && contrastRatio(amber, selected) >= TEXT_MINIMUM;
  const selected = fitted(result.s2, isSelectionFit, markRounding(theme));
  if (isSelectionFit(selected)) {
    result.s2 = selected;
    return result;
  }
  // The surfaces move together, so each keeps its own step from the others:
  // the sidebar never meets the ground.
  const stepOf = (token: SelectionBack): number =>
    contrastRatio(result[token], result.s2);
  const spread = SELECTION_MINIMUM / Math.min(...SELECTION_BACKS.map(stepOf));
  for (const token of SELECTION_BACKS) {
    const target = stepOf(token) * spread;
    result[token] = fitted(
      result[token],
      (surface) => contrastRatio(surface, result.s2) >= target,
      surfaceRounding(theme),
    );
  }
  return result;
}

/**
 * The surfaces with the contrast of the fixed attention amber and apart from
 * the selected row, and the control borders with their contrast against
 * those surfaces.
 */
function withSurfaceContrast(colors: WindowColors, theme: Theme): WindowColors {
  const fixed = FIXED_TOKENS[theme];
  const result = { ...colors };
  for (const token of AMBER_TEXT_SURFACES) {
    result[token] = fitted(
      result[token],
      (surface) => contrastRatio(fixed.acc, surface) >= TEXT_MINIMUM,
      surfaceRounding(theme),
    );
  }
  for (const token of AMBER_PART_SURFACES) {
    result[token] = fitted(
      result[token],
      (surface) => contrastRatio(fixed.acc, surface) >= PART_MINIMUM,
      surfaceRounding(theme),
    );
  }
  const separated = withSelectionContrast(result, theme);
  const borderBacks = BORDER_SURFACES.map((token) => separated[token]);
  separated.line = fitted(
    separated.line,
    (line) => reaches(line, borderBacks, PART_MINIMUM),
    markRounding(theme),
  );
  return separated;
}

/**
 * The walls of the app icon without its tile, each moved the least that
 * reaches 3:1 on the sidebar it shows on (0083/FR-007).
 */
function bareIconWalls(
  palette: IconPalette,
  sidebar: string,
  theme: Theme,
): Record<"icon-front" | "icon-side", string> {
  const wall = (color: string): string =>
    fitted(
      color.toLowerCase(),
      (candidate) => contrastRatio(candidate, sidebar) >= PART_MINIMUM,
      markRounding(theme),
    );
  return {
    "icon-front": wall(palette.frontWall),
    "icon-side": wall(palette.sideWall),
  };
}

/** The accent with the contrast of 0071/FR-008 on these surfaces. */
function fittedAccent(
  accent: string,
  colors: WindowColors,
  theme: Theme,
): string {
  const ink = ACCENT_INK[theme];
  const fixed = FIXED_TOKENS[theme];
  const backs = [
    ...WINDOW_SURFACES.map((token) => colors[token]),
    fixed.floor,
    fixed.plate,
  ];
  const isFit = (candidate: string): boolean =>
    reaches(candidate, backs, TEXT_MINIMUM) &&
    contrastRatio(ink, candidate) >= TEXT_MINIMUM &&
    backs.every(
      (back) =>
        contrastRatio(ink, blend(candidate, back, HOVER_OPACITY)) >=
        TEXT_MINIMUM,
    );
  return fitted(accent, isFit, markRounding(theme));
}

/**
 * The text with its contrast on the surfaces, on the office scene, and on
 * the rows that the accent tints.
 */
function withTextContrast(
  colors: WindowColors,
  accent: string,
  theme: Theme,
): WindowColors {
  const fixed = FIXED_TOKENS[theme];
  const textBacks = [
    ...WINDOW_SURFACES.map((token) => colors[token]),
    ...TINTED_ROW_SURFACES.map((token) =>
      blend(accent, colors[token], TINT_OPACITY),
    ),
    fixed.floor,
    fixed.plate,
    fixed.slab,
    fixed.carpet,
  ];
  const result = { ...colors };
  for (const token of TEXT_TOKENS) {
    result[token] = fitted(
      result[token],
      (text) => reaches(text, textBacks, TEXT_MINIMUM),
      markRounding(theme),
    );
  }
  return result;
}

/**
 * The full color scheme of a palette in a theme: the window colors that its
 * name promises and its accent, with the contrast that the app needs
 * (0083/FR-004): surfaces first, then the accent on them, then the text.
 */
export function paletteScheme(
  palette: IconPalette,
  theme: Theme,
): PaletteScheme {
  const surfaces = withSurfaceContrast(publishedColors(palette, theme), theme);
  const accent = fittedAccent(palette.accent[theme], surfaces, theme);
  return {
    ...withTextContrast(surfaces, accent, theme),
    pri: accent,
    "pri-ink": ACCENT_INK[theme],
    ...bareIconWalls(palette, surfaces.s1, theme),
  };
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
