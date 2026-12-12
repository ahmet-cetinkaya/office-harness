// SPDX-License-Identifier: AGPL-3.0-or-later

import type { MeshBasicMaterial } from "three";
import {
  DEPTH_TO_SCREEN,
  HEIGHT_TO_SCREEN,
  type FloorView,
} from "./isometric-layout";

/*
 * Each floor is seen in perspective from its own eye (0051/A2, as changed):
 * the view of the building stays straight from the front, and every vertex of
 * a floor shrinks toward the point that the floor's eye aims at, by how far
 * it lies behind the eye's plane, as `projectInFloor` computes for the
 * overlay. The
 * shrink comes after the camera matrix, so the scroll and the pinned CEO
 * floor keep the coordinates of the building.
 */

/**
 * The per-instance attribute with the perspective of the instance's floor:
 * the aim point (x, y; its z is 0), the depth of the eye's plane, and the
 * eye's distance.
 */
export const FLOOR_VIEW_ATTRIBUTE = "floorView";
export const FLOOR_VIEW_SIZE = 4;

/** The values of the floor view attribute for one instance. */
export function floorViewValues(view: FloorView): number[] {
  return [view.aim.x, view.aim.y, view.near, view.eyeDistance];
}

const DECIMALS = 6;

function glslFloat(value: number): string {
  return value.toFixed(DECIMALS);
}

/**
 * `inFloorView(clip, world)` moves the clip position of the world point
 * `world` toward the floor's aim point. The shrink goes into `w`, so the
 * graphics chip divides it out and the textures follow the perspective. The
 * camera's world matrix is the identity, so a view position is a world point.
 */
export const FLOOR_VIEW_GLSL = /* glsl */ `
  attribute vec4 ${FLOOR_VIEW_ATTRIBUTE};

  vec4 inFloorView(vec4 clip, vec3 world) {
    float viewDepth =
      world.y * ${glslFloat(DEPTH_TO_SCREEN)} + world.z * ${glslFloat(HEIGHT_TO_SCREEN)};
    float behind = ${FLOOR_VIEW_ATTRIBUTE}.z - viewDepth;
    float eyeDistance = ${FLOOR_VIEW_ATTRIBUTE}.w;
    float shrink = eyeDistance / (eyeDistance + behind);
    vec4 aim = projectionMatrix * vec4(${FLOOR_VIEW_ATTRIBUTE}.xy, 0.0, 1.0);
    vec2 shown = aim.xy + (clip.xy - aim.xy) * shrink;
    return vec4(shown, clip.z, 1.0) / shrink;
  }
`;

/** Makes a basic material draw every vertex in its floor's perspective. */
export function seeInFloorView(material: MeshBasicMaterial): void {
  material.onBeforeCompile = (shader) => {
    shader.vertexShader = shader.vertexShader
      .replace("void main() {", `${FLOOR_VIEW_GLSL}\nvoid main() {`)
      .replace(
        "#include <project_vertex>",
        "#include <project_vertex>\ngl_Position = inFloorView(gl_Position, mvPosition.xyz);",
      );
  };
}
