// SPDX-License-Identifier: AGPL-3.0-or-later

import { DECOR_COLORS, type DecorTone } from "./art/decor-colors";

/** A part of the rooms whose color follows the theme. */
export type TokenTone =
  | "floor"
  | "plank"
  | "wall"
  | "frame"
  | "sill"
  | "pane"
  | "sky-day"
  | "sky-night"
  | "sky-cloud"
  | "rug"
  | "carpet"
  | "glass"
  | "desk"
  | "shadow"
  | "laptop"
  | "pot"
  | "lamp-glow";

/** What a box of the scene shows; the scene picks its colors. */
export type SceneTone = TokenTone | DecorTone;

/**
 * The theme token of each part, so the scene follows the light and the dark
 * theme. Each
 * part has one color, and the light of the scene shades its faces (0051/D18).
 */
export const TONE_TOKENS: Record<TokenTone, string> = {
  floor: "--iso-floor",
  plank: "--iso-plank",
  wall: "--iso-wall",
  frame: "--iso-frame",
  sill: "--iso-frame",
  pane: "--pane",
  "sky-day": "--iso-sky-day",
  "sky-night": "--iso-sky-night",
  "sky-cloud": "--iso-sky-cloud",
  rug: "--iso-rug",
  carpet: "--iso-carpet",
  glass: "--iso-glass",
  desk: "--desk-t",
  shadow: "--iso-shadow",
  laptop: "--lap-k",
  pot: "--pot-t",
  "lamp-glow": "--iso-lamp-glow",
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
