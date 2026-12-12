// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CanvasTexture,
  Color,
  LinearFilter,
  ShaderMaterial,
  SRGBColorSpace,
} from "three";
import { FLOOR_VIEW_GLSL } from "./floor-perspective";

/*
 * The pictures of the characters and their sleep signs (0051/D16): one
 * texture holds every cell, and each instance of a mesh reads its own cell
 * from the `cellRect` attribute, so a blink changes four numbers and no
 * material. The cells are cut-outs: a pixel either shows or not, so the
 * pictures need no sorting against the rooms.
 */

/** The per-instance attribute with the cell's texture rectangle: u0, v0, u1, v1. */
export const CELL_RECT_ATTRIBUTE = "cellRect";
export const CELL_RECT_SIZE = 4;
/** Below this alpha a texel is outside the art. */
const CUT_OUT_ALPHA = 0.5;

const VERTEX_SHADER = /* glsl */ `
  attribute vec4 ${CELL_RECT_ATTRIBUTE};
  varying vec2 cellUv;
  ${FLOOR_VIEW_GLSL}

  void main() {
    cellUv = mix(${CELL_RECT_ATTRIBUTE}.xy, ${CELL_RECT_ATTRIBUTE}.zw, uv);
    vec4 world = modelViewMatrix * instanceMatrix * vec4(position, 1.0);
    gl_Position = inFloorView(projectionMatrix * world, world.xyz);
  }
`;

const FRAGMENT_SHADER = /* glsl */ `
  uniform sampler2D atlas;
  uniform vec3 tint;
  uniform float opacity;
  varying vec2 cellUv;

  void main() {
    vec4 texel = texture2D(atlas, cellUv);
    if (texel.a < ${CUT_OUT_ALPHA.toFixed(1)}) discard;
    gl_FragColor = vec4(texel.rgb * tint, opacity);
    #include <colorspace_fragment>
  }
`;

/**
 * The texture of the painted atlas. Its scale never changes, so it has no
 * mipmaps, which would also blend neighbouring cells.
 */
export function atlasTexture(canvas: HTMLCanvasElement): CanvasTexture {
  const texture = new CanvasTexture(canvas);
  texture.colorSpace = SRGBColorSpace;
  texture.generateMipmaps = false;
  texture.minFilter = LinearFilter;
  texture.magFilter = LinearFilter;
  return texture;
}

/**
 * A material that draws each instance's cell of the atlas. A see-through
 * picture is drawn after the solid parts and writes no depth.
 */
export function spriteMaterial(
  texture: CanvasTexture,
  opacity: number,
): ShaderMaterial {
  const isSeeThrough = opacity < 1;
  return new ShaderMaterial({
    uniforms: {
      atlas: { value: texture },
      tint: { value: new Color(1, 1, 1) },
      opacity: { value: opacity },
    },
    vertexShader: VERTEX_SHADER,
    fragmentShader: FRAGMENT_SHADER,
    transparent: isSeeThrough,
    depthWrite: !isSeeThrough,
  });
}

/** Sets the color that multiplies a material's cells, such as the theme's ink for the sleep sign. */
export function setSpriteTint(material: ShaderMaterial, color: string): void {
  (material.uniforms.tint.value as Color).set(color);
}
