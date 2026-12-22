// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  InstancedBufferAttribute,
  MeshBasicMaterial,
  type BufferGeometry,
  type Texture,
} from "three";
import { seeInFloorView } from "./floor-perspective";
import { STRIP_PANES } from "./room-furniture";
import { SKY_PICTURE_COUNT } from "./sky-picture";

/*
 * The panes are instances of one box, so each instance says which part of the
 * sky texture it shows: its column in its window, and the picture of its
 * window (0092/FR-009).
 */

const CELL_ATTRIBUTE = "skyCell";
const CELL_SIZE = 2;

/** The column and the row (counted from the bottom) of the texture for the pane at `paneIndex`. */
export function skyCellOf(paneIndex: number): [number, number] {
  const column = paneIndex % STRIP_PANES;
  const windowIndex = Math.floor(paneIndex / STRIP_PANES);
  const row = SKY_PICTURE_COUNT - 1 - (windowIndex % SKY_PICTURE_COUNT);
  return [column, row];
}

/** Gives the geometry of the pane mesh its cells; the panes of a window follow each other. */
export function setSkyCells(geometry: BufferGeometry, paneCount: number): void {
  const cells = new Float32Array(paneCount * CELL_SIZE);
  for (let index = 0; index < paneCount; index += 1) {
    cells.set(skyCellOf(index), index * CELL_SIZE);
  }
  geometry.setAttribute(
    CELL_ATTRIBUTE,
    new InstancedBufferAttribute(cells, CELL_SIZE),
  );
}

/** An unlit material: the sky shows its own colors, whatever the lights. */
export function skyMaterialOf(texture: Texture): MeshBasicMaterial {
  const material = new MeshBasicMaterial({ map: texture });
  seeInFloorView(material);
  const seeInFloor = material.onBeforeCompile;
  material.onBeforeCompile = (shader, renderer) => {
    seeInFloor.call(material, shader, renderer);
    shader.vertexShader = shader.vertexShader
      .replace(
        "void main() {",
        `attribute vec2 ${CELL_ATTRIBUTE};\nvoid main() {`,
      )
      .replace(
        "#include <uv_vertex>",
        `#include <uv_vertex>\nvMapUv = (vMapUv + ${CELL_ATTRIBUTE}) / vec2(${STRIP_PANES}.0, ${SKY_PICTURE_COUNT}.0);`,
      );
  };
  return material;
}
