// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  ATLAS_CELLS,
  ATLAS_HEIGHT_PX,
  ATLAS_WIDTH_PX,
  CELL_SIZE_PX,
  cellOriginOf,
  cellSvg,
  type AtlasCell,
} from "./character-atlas";

const SVG_TYPE = "image/svg+xml";

function loadSvgImage(svg: string): Promise<HTMLImageElement> {
  const url = URL.createObjectURL(new Blob([svg], { type: SVG_TYPE }));
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.addEventListener("load", () => {
      URL.revokeObjectURL(url);
      resolve(image);
    });
    image.addEventListener("error", () => {
      URL.revokeObjectURL(url);
      reject(new Error("A character cell did not load as an image"));
    });
    image.src = url;
  });
}

async function paintCell(
  context: CanvasRenderingContext2D,
  cell: AtlasCell,
  index: number,
  sourceByKind: Readonly<Record<string, string>>,
): Promise<void> {
  const image = await loadSvgImage(cellSvg(cell, sourceByKind));
  const origin = cellOriginOf(index);
  context.drawImage(
    image,
    origin.x,
    origin.y,
    CELL_SIZE_PX.width,
    CELL_SIZE_PX.height,
  );
}

/** Draws every cell of the character atlas into one canvas. */
export async function paintAtlas(
  sourceByKind: Readonly<Record<string, string>>,
  document: Document,
): Promise<HTMLCanvasElement> {
  const canvas = document.createElement("canvas");
  canvas.width = ATLAS_WIDTH_PX;
  canvas.height = ATLAS_HEIGHT_PX;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("A 2D canvas is not available");
  await Promise.all(
    ATLAS_CELLS.map((cell, index) =>
      paintCell(context, cell, index, sourceByKind),
    ),
  );
  return canvas;
}
