// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The published window colors of the editor themes that palettes name
 * (0083, Theme colors table), before the contrast fit of 0083/FR-004.
 */
export interface ThemeColors {
  bg: string;
  s1: string;
  s2: string;
  card: string;
  tb: string;
  input: string;
  /** Hairlines and row lines. */
  hair: string;
  /** Control borders. */
  line: string;
  scroll: string;
  fg: string;
  mut: string;
}

/** A theme's dark colors and its published light variant, if it has one. */
export interface ThemeColorPair {
  dark: ThemeColors;
  light?: ThemeColors;
}

/** Keyed by palette id; a palette not listed tints the neutral grays. */
export const THEME_COLORS: Readonly<Record<string, ThemeColorPair>> = {
  "catppuccin-mocha": {
    dark: {
      bg: "#1e1e2e",
      s1: "#181825",
      s2: "#313244",
      card: "#181825",
      tb: "#11111b",
      input: "#181825",
      hair: "#313244",
      line: "#6c7086",
      scroll: "#45475a",
      fg: "#cdd6f4",
      mut: "#a6adc8",
    },
    // Catppuccin Latte.
    light: {
      bg: "#eff1f5",
      s1: "#e6e9ef",
      s2: "#ccd0da",
      card: "#eff1f5",
      tb: "#dce0e8",
      input: "#eff1f5",
      hair: "#ccd0da",
      line: "#8c8fa1",
      scroll: "#bcc0cc",
      fg: "#4c4f69",
      mut: "#6c6f85",
    },
  },
  dracula: {
    dark: {
      bg: "#282a36",
      s1: "#21222c",
      s2: "#44475a",
      card: "#21222c",
      tb: "#191a21",
      input: "#21222c",
      hair: "#44475a",
      line: "#6272a4",
      scroll: "#44475a",
      fg: "#f8f8f2",
      mut: "#6272a4",
    },
  },
  // GitHub Primer primitives, dark and light default.
  "github-dark": {
    dark: {
      bg: "#0d1117",
      s1: "#010409",
      s2: "#2a313c",
      card: "#151b23",
      tb: "#010409",
      input: "#0d1117",
      hair: "#3d444d",
      line: "#656c76",
      scroll: "#3d444d",
      fg: "#f0f6fc",
      mut: "#9198a1",
    },
    light: {
      bg: "#ffffff",
      s1: "#f6f8fa",
      s2: "#e6eaef",
      card: "#ffffff",
      tb: "#f6f8fa",
      input: "#ffffff",
      hair: "#d1d9e0",
      line: "#818b98",
      scroll: "#d1d9e0",
      fg: "#1f2328",
      mut: "#59636e",
    },
  },
  monokai: {
    dark: {
      bg: "#272822",
      s1: "#1e1f1c",
      s2: "#3e3d32",
      card: "#1e1f1c",
      tb: "#1e1f1c",
      input: "#1e1f1c",
      hair: "#3e3d32",
      line: "#75715e",
      scroll: "#3e3d32",
      fg: "#f8f8f2",
      mut: "#88846f",
    },
  },
  nord: {
    // Polar Night with Snow Storm text.
    dark: {
      bg: "#2e3440",
      s1: "#3b4252",
      s2: "#434c5e",
      card: "#3b4252",
      tb: "#3b4252",
      input: "#3b4252",
      hair: "#434c5e",
      line: "#4c566a",
      scroll: "#4c566a",
      fg: "#d8dee9",
      mut: "#4c566a",
    },
    // Snow Storm with Polar Night text.
    light: {
      bg: "#eceff4",
      s1: "#e5e9f0",
      s2: "#d8dee9",
      card: "#e5e9f0",
      tb: "#e5e9f0",
      input: "#eceff4",
      hair: "#d8dee9",
      line: "#4c566a",
      scroll: "#d8dee9",
      fg: "#2e3440",
      mut: "#4c566a",
    },
  },
  "one-dark": {
    dark: {
      bg: "#282c34",
      s1: "#21252b",
      s2: "#2c313a",
      card: "#21252b",
      tb: "#21252b",
      input: "#1d1f23",
      hair: "#3e4451",
      line: "#5c6370",
      scroll: "#3e4451",
      fg: "#abb2bf",
      mut: "#828997",
    },
    // One Light.
    light: {
      bg: "#fafafa",
      s1: "#eaeaeb",
      s2: "#dbdbdc",
      card: "#fafafa",
      tb: "#eaeaeb",
      input: "#ffffff",
      hair: "#dbdbdc",
      line: "#a0a1a7",
      scroll: "#c5c5c8",
      fg: "#383a42",
      mut: "#696c77",
    },
  },
  "solarized-dark": {
    dark: {
      bg: "#002b36",
      s1: "#00212b",
      s2: "#073642",
      card: "#00212b",
      tb: "#00212b",
      input: "#003847",
      hair: "#073642",
      line: "#586e75",
      scroll: "#073642",
      fg: "#93a1a1",
      mut: "#586e75",
    },
    // Solarized Light; the selected row is base2 a step darker.
    light: {
      bg: "#fdf6e3",
      s1: "#eee8d5",
      s2: "#e4ddc8",
      card: "#fdf6e3",
      tb: "#eee8d5",
      input: "#fdf6e3",
      hair: "#eee8d5",
      line: "#93a1a1",
      scroll: "#93a1a1",
      fg: "#586e75",
      mut: "#657b83",
    },
  },
  "tokyo-night": {
    dark: {
      bg: "#1a1b26",
      s1: "#16161e",
      s2: "#202330",
      card: "#16161e",
      tb: "#16161e",
      input: "#16161e",
      hair: "#292e42",
      line: "#565f89",
      scroll: "#292e42",
      fg: "#c0caf5",
      mut: "#565f89",
    },
    // Tokyo Night Light.
    light: {
      bg: "#e6e7ed",
      s1: "#d6d8df",
      s2: "#c4c8da",
      card: "#e6e7ed",
      tb: "#d6d8df",
      input: "#e6e7ed",
      hair: "#c4c8da",
      line: "#848cb5",
      scroll: "#a1a6c5",
      fg: "#343b59",
      mut: "#6172b0",
    },
  },
};
