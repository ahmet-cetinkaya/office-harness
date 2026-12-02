// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ITheme } from "@xterm/xterm";

/**
 * The lowest contrast xterm.js keeps between a colour that a CLI prints
 * (24-bit colours included) and the background behind it.
 */
export const MINIMUM_CONTRAST_RATIO = 4.5;

/**
 * The two terminal palettes. The spec in shell/theme/contrast.spec.ts measures
 * every ANSI colour against the background and the selection of its palette.
 */
export const TERMINAL_THEMES = {
  dark: {
    background: "#111111",
    foreground: "#f3f4f6",
    cursor: "#f3f4f6",
    selectionBackground: "#1f2d44",
    black: "#9aa0a6",
    red: "#ff6b6b",
    green: "#5fd38a",
    yellow: "#e5c07b",
    blue: "#6aa9ff",
    magenta: "#d68cf0",
    cyan: "#56d4dd",
    white: "#d4d4d4",
    brightBlack: "#a8adb3",
    brightRed: "#ff8a8a",
    brightGreen: "#7fe0a3",
    brightYellow: "#f0d28f",
    brightBlue: "#8bbcff",
    brightMagenta: "#e3a8f7",
    brightCyan: "#7fe3ea",
    brightWhite: "#ffffff",
  },
  light: {
    background: "#fbfbfa",
    foreground: "#1c1c1c",
    cursor: "#1c1c1c",
    selectionBackground: "#d6e4f8",
    black: "#1c1c1c",
    red: "#b42318",
    green: "#196b2d",
    yellow: "#7a5c00",
    blue: "#1d5fd1",
    magenta: "#9b2c9b",
    cyan: "#0a6570",
    white: "#5c5c5c",
    brightBlack: "#5f5f5f",
    brightRed: "#ad2b1d",
    brightGreen: "#1a7030",
    brightYellow: "#8a5300",
    brightBlue: "#265cc0",
    brightMagenta: "#a2309a",
    brightCyan: "#0b6b77",
    brightWhite: "#3d3d3d",
  },
} as const satisfies Record<"dark" | "light", ITheme>;

export type TerminalThemeName = keyof typeof TERMINAL_THEMES;

export const LIGHT_SCHEME_QUERY = "(prefers-color-scheme: light)";

/** The palette for the system setting; no setting means dark (0033/FR-007). */
export function terminalThemeFor(isLight: boolean): ITheme {
  return isLight ? TERMINAL_THEMES.light : TERMINAL_THEMES.dark;
}
