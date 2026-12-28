// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  BACK_WALL_SHRINK,
  HEIGHT_TO_SCREEN,
  type WorldPoint,
} from "./isometric-layout";

/*
 * One picture that holds the faces of all boards of one kind, so that they are
 * one draw call. A pixel of the picture is one of the screen, because a face
 * has the size at which the back wall shows it.
 */

/**
 * Faces beside each other in the picture, so that many floors stay under the
 * size limit of a texture.
 */
const FACES_PER_ROW = 8;

/** The place of a face in the picture, in its pixels from the top left. */
export interface FaceCell {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface FaceGrid {
  width: number;
  height: number;
  cells: FaceCell[];
}

/** The texture rectangle of a cell: u0, v0, u1, v1, with v from the bottom. */
export type CellRect = [number, number, number, number];

/** A cell for each face, at least one, all of the size of the largest. */
export function faceGridOf(
  sizes: readonly WorldPoint[],
  pixelRatio: number,
): FaceGrid {
  const toPixels = BACK_WALL_SHRINK * pixelRatio;
  const cellWidth = Math.ceil(Math.max(...sizes.map(({ x }) => x)) * toPixels);
  const cellHeight = Math.ceil(
    Math.max(...sizes.map(({ y }) => y)) * HEIGHT_TO_SCREEN * toPixels,
  );
  const columns = Math.min(sizes.length, FACES_PER_ROW);
  return {
    width: columns * cellWidth,
    height: Math.ceil(sizes.length / columns) * cellHeight,
    cells: sizes.map((_, index) => ({
      left: (index % columns) * cellWidth,
      top: Math.floor(index / columns) * cellHeight,
      width: cellWidth,
      height: cellHeight,
    })),
  };
}

function rectOf(cell: FaceCell, { width, height }: FaceGrid): CellRect {
  return [
    cell.left / width,
    1 - (cell.top + cell.height) / height,
    (cell.left + cell.width) / width,
    1 - cell.top / height,
  ];
}

/** Paints one face at the origin of `context`, in CSS px. */
export type FacePainter = (
  context: CanvasRenderingContext2D,
  index: number,
  face: { width: number; height: number },
) => void;

/** Paints the faces of `sizes`, at least one, into `canvas`, and tells where each one is. */
export function paintFaces(
  canvas: HTMLCanvasElement,
  sizes: readonly WorldPoint[],
  pixelRatio: number,
  paintFace: FacePainter,
): CellRect[] {
  const grid = faceGridOf(sizes, pixelRatio);
  canvas.width = grid.width;
  canvas.height = grid.height;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("The boards need a 2D canvas");
  grid.cells.forEach((cell, index) => {
    context.save();
    context.beginPath();
    context.rect(cell.left, cell.top, cell.width, cell.height);
    context.clip();
    context.translate(cell.left, cell.top);
    context.scale(pixelRatio, pixelRatio);
    paintFace(context, index, {
      width: cell.width / pixelRatio,
      height: cell.height / pixelRatio,
    });
    context.restore();
  });
  return grid.cells.map((cell) => rectOf(cell, grid));
}
