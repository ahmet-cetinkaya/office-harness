// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The fixed colors of the decoration in the design copy (0051/D16): book
 * spines, the picture, the leaves, the lit laptop screen, and the chairs.
 * Like the character art, they keep their color in both themes.
 */
export const DECOR_COLORS = {
  "book-red": "#c46a4a",
  "book-blue": "#4f7fa8",
  "book-gold": "#d8b24a",
  "book-green": "#6a9a6f",
  "book-plum": "#9a6aa8",
  paper: "#f7efe0",
  hill: "#7ea58a",
  "leaf-dark": "#3f7a4d",
  "leaf-mid": "#4f8a5b",
  "leaf-light": "#5f9d6b",
  "screen-lit": "#f4e9a8",
  chair: "#5d6873",
} as const;

export type DecorTone = keyof typeof DECOR_COLORS;

/**
 * The marker inks of the name boards (0114/FR-005): on the paper above, each
 * keeps a contrast of at least 4.5:1 by day and at night, in both themes.
 */
export const NAME_BOARD_INKS = { team: "#1f3f8f", project: "#8f2023" } as const;
