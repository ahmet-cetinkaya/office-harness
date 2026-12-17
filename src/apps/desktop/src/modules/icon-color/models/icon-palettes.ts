// SPDX-License-Identifier: AGPL-3.0-or-later

/** The colors of one theme's accent: the fill and the text on that fill. */
export interface ThemeAccent {
  dark: string;
  light: string;
}

/** One fixed set of icon colors and the accent that follows it (0071). */
export interface IconPalette {
  id: string;
  name: string;
  tile: string;
  roof: string;
  frontWall: string;
  sideWall: string;
  /**
   * The front wall's hue and saturation, with its lightness moved the least
   * that reaches 4.5:1 on every accent surface and under the ink (0071/FR-008).
   */
  accent: ThemeAccent;
}

/** The text on an accent fill, per theme; 4.5:1 on every palette's accent. */
export const ACCENT_INK: ThemeAccent = { dark: "#0b0b0b", light: "#ffffff" };

/** The palettes in their fixed order (the spec's Palette table). */
export const ICON_PALETTES: readonly IconPalette[] = [
  {
    id: "teal-navy",
    name: "Teal and navy (default)",
    tile: "#0C1929",
    roof: "#FFFFFF",
    frontWall: "#22AAA3",
    sideWall: "#105A61",
    accent: { dark: "#22aaa3", light: "#156a66" },
  },
  {
    id: "amber-indigo",
    name: "Amber and indigo",
    tile: "#1B1E35",
    roof: "#FAF9F5",
    frontWall: "#E98B2F",
    sideWall: "#A85A17",
    accent: { dark: "#e98b2f", light: "#8f4f0f" },
  },
  {
    id: "mint-charcoal",
    name: "Mint and charcoal",
    tile: "#1C1D1F",
    roof: "#DBF6E2",
    frontWall: "#77D39A",
    sideWall: "#49A973",
    accent: { dark: "#77d39a", light: "#236b3e" },
  },
  {
    id: "electric-blue",
    name: "Electric blue",
    tile: "#0B1020",
    roof: "#FFFFFF",
    frontWall: "#3B82F6",
    sideWall: "#1D4ED8",
    accent: { dark: "#4f8ff7", light: "#0a58d7" },
  },
  {
    id: "grey",
    name: "Grey",
    tile: "#111111",
    roof: "#FFFFFF",
    frontWall: "#9CA3AF",
    sideWall: "#4B5563",
    accent: { dark: "#9ca3af", light: "#565d6a" },
  },
  {
    id: "gold-black",
    name: "Gold and black",
    tile: "#0A0A0A",
    roof: "#FFF8E1",
    frontWall: "#F2B705",
    sideWall: "#B07C00",
    accent: { dark: "#f2b705", light: "#765902" },
  },
  {
    id: "catppuccin-mocha",
    name: "Catppuccin Mocha",
    tile: "#1E1E2E",
    roof: "#CDD6F4",
    frontWall: "#F5C2E7",
    sideWall: "#F38BA8",
    accent: { dark: "#f5c2e7", light: "#b01d88" },
  },
  {
    id: "dracula",
    name: "Dracula",
    tile: "#282A36",
    roof: "#F8F8F2",
    frontWall: "#BD93F9",
    sideWall: "#6272A4",
    accent: { dark: "#bd93f9", light: "#7a25f3" },
  },
  {
    id: "github-dark",
    name: "Dark (GitHub style)",
    tile: "#0D1117",
    roof: "#E6EDF3",
    frontWall: "#3FB950",
    sideWall: "#238636",
    accent: { dark: "#3fb950", light: "#256c2f" },
  },
  {
    id: "monokai",
    name: "Monokai",
    tile: "#272822",
    roof: "#F8F8F2",
    frontWall: "#F92672",
    sideWall: "#AD0541",
    accent: { dark: "#fa508d", light: "#c10549" },
  },
  {
    id: "nord",
    name: "Nord",
    tile: "#2E3440",
    roof: "#ECEFF4",
    frontWall: "#88C0D0",
    sideWall: "#5E81AC",
    accent: { dark: "#88c0d0", light: "#2e6574" },
  },
  {
    id: "one-dark",
    name: "One Dark",
    tile: "#282C34",
    roof: "#ABB2BF",
    frontWall: "#61AFEF",
    sideWall: "#1371BD",
    accent: { dark: "#61afef", light: "#1161a3" },
  },
  {
    id: "solarized-dark",
    name: "Solarized Dark",
    tile: "#002B36",
    roof: "#FDF6E3",
    frontWall: "#B58900",
    sideWall: "#705500",
    accent: { dark: "#b68a00", light: "#765900" },
  },
  {
    id: "tokyo-night",
    name: "Tokyo Night",
    tile: "#1A1B26",
    roof: "#C0CAF5",
    frontWall: "#7AA2F7",
    sideWall: "#3D59A1",
    accent: { dark: "#7aa2f7", light: "#0e53e5" },
  },
];

export const DEFAULT_PALETTE: IconPalette = ICON_PALETTES[0];

/** The palette with this id, or undefined for an id that is not listed. */
export function paletteById(id: string): IconPalette | undefined {
  return ICON_PALETTES.find((palette) => palette.id === id);
}

/**
 * One rule per palette and theme, keyed by the root's `data-icon-color`, so
 * a theme change needs no script (0071/FR-008). Without the attribute the
 * tokens keep the default palette's accent.
 */
export function accentStyleSheet(): string {
  return ICON_PALETTES.flatMap((palette) => {
    const root = `:root[data-icon-color="${palette.id}"]`;
    return [
      `${root}:not([data-theme="light"]) { --pri: ${palette.accent.dark}; --pri-ink: ${ACCENT_INK.dark}; }`,
      `${root}[data-theme="light"] { --pri: ${palette.accent.light}; --pri-ink: ${ACCENT_INK.light}; }`,
    ];
  }).join("\n");
}
