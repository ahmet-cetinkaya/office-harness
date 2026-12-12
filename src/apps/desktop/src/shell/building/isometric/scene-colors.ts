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
  | "rug"
  | "carpet"
  | "glass"
  | "desk"
  | "shadow"
  | "laptop"
  | "pot"
  | "sleep-sign";

/** What a box of the scene shows; the scene picks its colors. */
export type SceneTone = TokenTone | DecorTone;

/** The colors of the two faces of a box that the fixed view shows. */
export interface FaceColors {
  top: string;
  front: string;
}

interface FaceTokens {
  top: string;
  front: string;
}

const same = (token: string): FaceTokens => ({ top: token, front: token });

/**
 * The theme tokens of each part, so the scene follows the light and the dark
 * theme; the Flat art uses the same tokens where a part exists in both.
 */
export const TONE_TOKENS: Record<TokenTone, FaceTokens> = {
  floor: { top: "--iso-floor", front: "--iso-slab" },
  plank: same("--iso-plank"),
  wall: { top: "--iso-wall-t", front: "--iso-wall" },
  frame: same("--iso-frame"),
  sill: { top: "--iso-slab", front: "--iso-frame" },
  pane: same("--pane"),
  rug: same("--iso-rug"),
  carpet: same("--iso-carpet"),
  glass: same("--iso-glass"),
  desk: { top: "--desk-t", front: "--desk-f" },
  shadow: same("--iso-shadow"),
  laptop: { top: "--lap-k", front: "--lap-b" },
  pot: { top: "--pot-t", front: "--pot-f" },
  "sleep-sign": same("--fg"),
};

export type SceneColors = Record<SceneTone, FaceColors>;

/** The part of the computed style that holds the theme tokens. */
export type TokenSource = Pick<CSSStyleDeclaration, "getPropertyValue">;

function entriesOf<Key extends string, Value>(
  record: Record<Key, Value>,
): [Key, Value][] {
  return Object.entries(record) as [Key, Value][];
}

/** The colors of every tone in the theme that applies to an element's computed style. */
export function sceneColorsOf(style: TokenSource): SceneColors {
  const valueOf = (token: string) => style.getPropertyValue(token).trim();
  const colors = {} as SceneColors;
  for (const [tone, tokens] of entriesOf(TONE_TOKENS)) {
    colors[tone] = { top: valueOf(tokens.top), front: valueOf(tokens.front) };
  }
  for (const [tone, color] of entriesOf(DECOR_COLORS)) {
    colors[tone] = { top: color, front: color };
  }
  return colors;
}
