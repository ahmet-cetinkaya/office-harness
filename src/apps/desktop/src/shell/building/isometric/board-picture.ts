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

/** What decides and what paints the face of one board. */
export interface FacePainting<Board> {
  /** Two boards with equal keys have the same `face`. */
  keyOf: (board: Board, face: FaceSize) => string;
  /** Paints the whole face at the origin of `context`, in CSS px. */
  paint: (
    context: CanvasRenderingContext2D,
    board: Board,
    face: FaceSize,
  ) => void;
}

/** A face as the screen shows it, in CSS px. */
export interface FaceSize {
  width: number;
  height: number;
}

/** What an update did to the picture. */
export type PictureChange = "none" | "faces" | "size";

export interface BoardPicture<Board> {
  canvas: HTMLCanvasElement;
  /** Where each board of the last update is. */
  rects(): CellRect[];
  /** Shows `boards`, at least one, and paints only the faces that changed. */
  update(boards: readonly Board[], pixelRatio: number): PictureChange;
}

function faceOf(cell: FaceCell, pixelRatio: number): FaceSize {
  return { width: cell.width / pixelRatio, height: cell.height / pixelRatio };
}

function paintFace<Board>(
  context: CanvasRenderingContext2D,
  board: Board,
  cell: FaceCell,
  pixelRatio: number,
  paint: FacePainting<Board>["paint"],
): void {
  context.save();
  context.beginPath();
  context.rect(cell.left, cell.top, cell.width, cell.height);
  context.clip();
  context.translate(cell.left, cell.top);
  context.scale(pixelRatio, pixelRatio);
  paint(context, board, faceOf(cell, pixelRatio));
  context.restore();
}

export function createBoardPicture<Board extends { size: WorldPoint }>(
  canvas: HTMLCanvasElement,
  { keyOf, paint }: FacePainting<Board>,
): BoardPicture<Board> {
  let grid: FaceGrid = { width: 0, height: 0, cells: [] };
  let paintedGridKey: string | null = null;
  let paintedKeys: string[] = [];

  return {
    canvas,

    rects: () => grid.cells.map((cell) => rectOf(cell, grid)),

    update(boards, pixelRatio) {
      const sizes = boards.map(({ size }) => size);
      grid = faceGridOf(sizes, pixelRatio);
      const gridKey = JSON.stringify([grid, pixelRatio]);
      const isNewGrid = gridKey !== paintedGridKey;
      const { cells } = grid;
      const keys = boards.map((board, index) =>
        keyOf(board, faceOf(cells[index], pixelRatio)),
      );
      const changed = boards.flatMap((board, index) =>
        isNewGrid || keys[index] !== paintedKeys[index]
          ? [{ board, cell: cells[index] }]
          : [],
      );
      if (changed.length === 0) return "none";
      if (isNewGrid) {
        // This also clears the canvas.
        canvas.width = grid.width;
        canvas.height = grid.height;
      }
      const context = canvas.getContext("2d");
      if (context === null) throw new Error("The boards need a 2D canvas");
      for (const { board, cell } of changed) {
        paintFace(context, board, cell, pixelRatio, paint);
      }
      paintedGridKey = gridKey;
      paintedKeys = keys;
      return isNewGrid ? "size" : "faces";
    },
  };
}
