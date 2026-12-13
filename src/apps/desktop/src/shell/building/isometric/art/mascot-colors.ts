// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ArtKind } from "../../../assets/characters/character-kind";
import { INK } from "../../../assets/characters/eye-shapes";

/**
 * The colors of each kind's art (`assets/characters/<kind>.svg`), which its
 * solid mascot keeps (0051/D19). Like the character art, they keep their
 * color in both themes.
 */
export const MASCOT_COLORS: Record<ArtKind, { body: string; feature: string }> =
  {
    claude: { body: "#b69ad8", feature: "#e6d8f5" },
    codex: { body: "#d8b24a", feature: "#5b4a22" },
    gemini: { body: "#cc5f55", feature: "#cc5f55" },
    opencode: { body: "#b4bcc8", feature: "#8c95a4" },
    pi: { body: "#7fae8f", feature: "#5b8a6c" },
    general: { body: "#a8795a", feature: INK },
    placeholder: { body: "#9a9aa2", feature: INK },
  };

/** The brim of the cap of the codex art. */
export const CAP_BRIM_COLOR = "#3a2f14";

/**
 * The brand color of the provider mascot of the claude kind, which the owner
 * allowed (0051/A15, OD-6).
 */
export const BLOCKY_CREATURE_COLOR = "#d77757";

/*
 * The look-alikes of the public mascots of the tools that the owner allowed
 * (0051/A15, OD-6), made from simple shapes in the colors of the reference
 * looks. Each list of colors runs evenly from the top of the shape down.
 */

/** The cloud of the codex kind: lavender at the top, blue at the bottom. */
export const CLOUD_COLORS: readonly string[] = [
  "#c0b4fe",
  "#8aa3ff",
  "#5468ff",
];

/**
 * The arch of the gemini kind, in rows from its top down. Each row runs from
 * the left side through the middle to the right side: warm at the top, green
 * on the left and violet on the right lower down, and blue at the feet.
 */
export const ARCH_COLOR_ROWS: readonly (readonly string[])[] = [
  ["#eb7d30", "#eb7d30", "#eb7d30"],
  ["#c0bd3c", "#d38344", "#ef523f"],
  ["#6fb07a", "#7d8b8b", "#c2626e"],
  ["#52b095", "#4489d7", "#aa6697"],
  ["#3796d0", "#3389fa", "#6981e3"],
  ["#2e8af1", "#3389fa", "#458bfd"],
];

/** The framed tile of the opencode kind: a dark tile, a light frame, a dark screen. */
export const TILE_COLORS = {
  tile: ["#353535", "#1b1b1b"],
  frame: ["#fdfdfd", "#b5b5b5"],
  screenTop: "#0a0a0a",
  screenBottom: "#4d4c49",
} as const;

/**
 * The three colors of the look-alike of the pi kind, taken from the reference
 * look the owner chose (0053/A7): the top bar and right leg, the left leg with
 * its step, and the short right stroke.
 */
export const PI_BLOCK_COLORS = {
  coral: "#f09082",
  blue: "#4d9abf",
  yellow: "#f1be58",
} as const;

/** The gray that an opaque faded mascot is washed toward. */
export const FADED_WASH_COLOR = "#b4b4b4";

/** The robot head of the general kind: white, with a black visor. */
export const ROBOT_COLORS = {
  head: "#f2f2f2",
  visor: "#1e1e1e",
} as const;
