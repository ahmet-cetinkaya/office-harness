// SPDX-License-Identifier: AGPL-3.0-or-later

import { DECOR_COLORS, type DecorTone } from "./art/decor-colors";
import type { RoomKind } from "./furniture-kinds";

/** A part of the rooms whose color follows the theme. */
export type TokenTone =
  | "floor"
  | "plank"
  | "wall"
  | "frame"
  | "sill"
  | "pane"
  | "rug"
  | "carpet"
  | "glass"
  | "desk"
  | "shadow"
  | "laptop"
  | "pot"
  | "sleep-sign"
  // The placeholder tone of each room prop kind, one for each kind (0064/T5).
  | RoomKind;

/** What a box of the scene shows; the scene picks its colors. */
export type SceneTone = TokenTone | DecorTone;

/**
 * The theme token of each part, so the scene follows the light and the dark
 * theme; the Flat art uses the same tokens where a part exists in both. Each
 * part has one color, and the light of the scene shades its faces (0051/D18).
 */
export const TONE_TOKENS: Record<TokenTone, string> = {
  floor: "--iso-floor",
  plank: "--iso-plank",
  wall: "--iso-wall",
  frame: "--iso-frame",
  sill: "--iso-frame",
  pane: "--pane",
  rug: "--iso-rug",
  carpet: "--iso-carpet",
  glass: "--iso-glass",
  desk: "--desk-t",
  shadow: "--iso-shadow",
  laptop: "--lap-k",
  pot: "--pot-t",
  "sleep-sign": "--fg",
  cabinet: "--iso-cabinet",
  seating: "--iso-seating",
  "water-point": "--iso-water-point",
  "wall-board": "--iso-wall-board",
  "floor-lamp": "--iso-floor-lamp",
};

export type SceneColors = Record<SceneTone, string>;

/** The part of the computed style that holds the theme tokens. */
export type TokenSource = Pick<CSSStyleDeclaration, "getPropertyValue">;

function entriesOf<Key extends string, Value>(
  record: Record<Key, Value>,
): [Key, Value][] {
  return Object.entries(record) as [Key, Value][];
}

/** The color of every tone in the theme that applies to an element's computed style. */
export function sceneColorsOf(style: TokenSource): SceneColors {
  const colors = {} as SceneColors;
  for (const [tone, token] of entriesOf(TONE_TOKENS)) {
    colors[tone] = style.getPropertyValue(token).trim();
  }
  for (const [tone, color] of entriesOf(DECOR_COLORS)) {
    colors[tone] = color;
  }
  return colors;
}
