// SPDX-License-Identifier: AGPL-3.0-or-later

import { CanvasTexture, SRGBColorSpace } from "three";

/*
 * The picture of a light pool (0092/FR-010): white at its middle, fading to
 * nothing at its edge, so that the glow color tints it and the blend adds it
 * to the surface under it. Each texel is white with its own alpha.
 */

const POOL_TEXTURE_SIZE = 64;
const RGBA_CHANNELS = 4;
const CHANNEL_MAX = 255;
/** The alpha at a share of the way from the middle to the edge, as `[share, alpha]`. */
const FADE_STOPS: readonly (readonly [number, number])[] = [
  [0, 1],
  [0.35, 0.7],
  [0.7, 0.22],
  [1, 0],
];

function alphaAt(share: number): number {
  for (let index = 1; index < FADE_STOPS.length; index += 1) {
    const [end, endAlpha] = FADE_STOPS[index];
    if (share > end) continue;
    const [start, startAlpha] = FADE_STOPS[index - 1];
    const along = (share - start) / (end - start);
    return startAlpha + (endAlpha - startAlpha) * along;
  }
  return 0;
}

export function poolTextureOf(): CanvasTexture {
  const canvas = document.createElement("canvas");
  canvas.width = POOL_TEXTURE_SIZE;
  canvas.height = POOL_TEXTURE_SIZE;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("The light pool needs a 2D canvas");
  const picture = context.createImageData(POOL_TEXTURE_SIZE, POOL_TEXTURE_SIZE);
  const middle = (POOL_TEXTURE_SIZE - 1) / 2;
  for (let row = 0; row < POOL_TEXTURE_SIZE; row += 1) {
    for (let column = 0; column < POOL_TEXTURE_SIZE; column += 1) {
      const share = Math.hypot(column - middle, row - middle) / middle;
      const offset = (row * POOL_TEXTURE_SIZE + column) * RGBA_CHANNELS;
      picture.data.fill(CHANNEL_MAX, offset, offset + RGBA_CHANNELS - 1);
      picture.data[offset + RGBA_CHANNELS - 1] = Math.round(
        alphaAt(share) * CHANNEL_MAX,
      );
    }
  }
  context.putImageData(picture, 0, 0);
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  return texture;
}
