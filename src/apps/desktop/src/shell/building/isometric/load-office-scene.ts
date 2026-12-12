// SPDX-License-Identifier: AGPL-3.0-or-later

import { SOURCE_BY_KIND } from "../../assets/characters/character-sources";
import type { OfficeScene } from "./scene";
import { sceneColorsOf } from "./scene-colors";

/**
 * Loads the scene module on demand, so Flat users never load it, and paints
 * the character pictures before the first drawing. Rejects when the scene
 * cannot start, as when the drawing context cannot be created.
 */
export async function loadOfficeScene(
  canvas: HTMLCanvasElement,
): Promise<OfficeScene> {
  const [{ createOfficeScene }, { paintAtlas }] = await Promise.all([
    import("./scene"),
    import("./paint-atlas"),
  ]);
  const atlas = await paintAtlas(SOURCE_BY_KIND, document);
  return createOfficeScene(
    canvas,
    sceneColorsOf(getComputedStyle(canvas)),
    atlas,
  );
}
