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

const SVG_DATA_URL_PREFIX = "data:image/svg+xml;charset=utf-8,";

/**
 * The image source of an SVG text. The app's content security policy lets
 * images come only from the app and from `data:` URLs, so a `blob:` URL
 * would not load in the packaged app.
 */
export function svgImageSource(svg: string): string {
  return SVG_DATA_URL_PREFIX + encodeURIComponent(svg);
}

function loadSvgImage(svg: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.addEventListener("load", () => resolve(image));
    image.addEventListener("error", () =>
      reject(new Error("A character cell did not load as an image")),
    );
    image.src = svgImageSource(svg);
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
