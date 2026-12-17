// SPDX-License-Identifier: AGPL-3.0-or-later

import type { OfficeScene } from "./scene";
import { sceneColorsOf } from "./scene-colors";

/**
 * Loads the scene module on demand, so the app does not wait for it, and paints
 * the eyes and the sleep sign before the first drawing. Rejects when the scene
 * cannot start, as when the drawing context cannot be created.
 */
export async function loadOfficeScene(
  canvas: HTMLCanvasElement,
): Promise<OfficeScene> {
  const [{ createOfficeScene }, { paintAtlas }] = await Promise.all([
    import("./scene"),
    import("./paint-atlas"),
  ]);
  const atlas = await paintAtlas(document);
  return createOfficeScene(
    canvas,
    sceneColorsOf(getComputedStyle(canvas)),
    atlas,
  );
}
