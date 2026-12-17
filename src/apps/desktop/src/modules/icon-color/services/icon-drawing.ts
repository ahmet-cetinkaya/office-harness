// SPDX-License-Identifier: AGPL-3.0-or-later

import { ICON_PALETTES, type IconPalette } from "../models/icon-palettes";
import {
  BUILDING_PARTS,
  ICON_VIEW_SIDE,
  TILE_RADIUS,
} from "../models/icon-shape";

/**
 * The icon of a palette as a PNG of the view box's size, the one size the
 * core takes. It draws paths, not an image, so the canvas never counts as
 * tainted and can always give its pixels.
 */
async function drawIconPng(palette: IconPalette): Promise<Uint8Array> {
  const canvas = document.createElement("canvas");
  canvas.width = ICON_VIEW_SIDE;
  canvas.height = ICON_VIEW_SIDE;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("The canvas cannot draw in 2D.");
  context.fillStyle = palette.tile;
  context.beginPath();
  context.roundRect(0, 0, ICON_VIEW_SIDE, ICON_VIEW_SIDE, TILE_RADIUS);
  context.fill();
  for (const part of BUILDING_PARTS) {
    context.fillStyle = palette[part.color];
    context.fill(new Path2D(part.path));
  }
  const blob = await new Promise<Blob | null>((resolve) =>
    canvas.toBlob(resolve, "image/png"),
  );
  if (blob === null) throw new Error("The canvas gave no PNG.");
  return new Uint8Array(await blob.arrayBuffer());
}

/** The pause between two background draws, so they never hold the window. */
const BACKGROUND_DRAW_GAP_MS = 100;

const drawnIcons = new Map<string, Promise<Uint8Array>>();

/**
 * The icon PNG of a palette, drawn once per session. The PNG encoder can
 * take a second on a busy machine, so a pick that finds its icon drawn sends
 * it at once (0071/FR-002). A failed draw is dropped, so the next call tries
 * again.
 */
export function iconPngOf(palette: IconPalette): Promise<Uint8Array> {
  const drawn = drawnIcons.get(palette.id);
  if (drawn !== undefined) return drawn;
  const drawing = drawIconPng(palette);
  drawnIcons.set(palette.id, drawing);
  drawing.catch(() => drawnIcons.delete(palette.id));
  return drawing;
}

/** Draws every palette's icon in the background, one at a time. */
export async function drawEveryIconInBackground(): Promise<void> {
  for (const palette of ICON_PALETTES) {
    await new Promise((resolve) => setTimeout(resolve, BACKGROUND_DRAW_GAP_MS));
    // A palette that cannot draw now is drawn again when it is picked.
    await iconPngOf(palette).catch(() => undefined);
  }
}
