// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SceneTone } from "./isometric-layout";

/**
 * The theme token that colors each part of the rooms, the same tokens as the
 * Flat art, so the scene follows the light and the dark theme.
 */
export const TONE_TOKENS: Record<SceneTone, string> = {
  floor: "--floor",
  wall: "--wall",
  pane: "--pane",
  carpet: "--carpet",
  partition: "--pane-line",
  desk: "--desk-t",
  shadow: "--slab",
};

export type SceneColors = Record<SceneTone, string>;

/** The part of the computed style that holds the theme tokens. */
export type TokenSource = Pick<CSSStyleDeclaration, "getPropertyValue">;

/** The room colors of the theme that applies to an element's computed style. */
export function sceneColorsOf(style: TokenSource): SceneColors {
  const valueOf = (tone: SceneTone) =>
    style.getPropertyValue(TONE_TOKENS[tone]).trim();
  return {
    floor: valueOf("floor"),
    wall: valueOf("wall"),
    pane: valueOf("pane"),
    carpet: valueOf("carpet"),
    partition: valueOf("partition"),
    desk: valueOf("desk"),
    shadow: valueOf("shadow"),
  };
}
