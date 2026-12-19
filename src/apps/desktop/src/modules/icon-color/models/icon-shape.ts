// SPDX-License-Identifier: AGPL-3.0-or-later

import type { IconPalette } from "./icon-palettes";

/** The side of the icon's square view box, as in `src-tauri/icons/icon.svg`. */
export const ICON_VIEW_SIDE = 512;
/** The corner radius of the tile in the view box. */
export const TILE_RADIUS = 112;
/**
 * The view box units a small icon cuts from each side of the tile, so the
 * building fills more of it and still shows as the app icon (0083/FR-007).
 */
export const CLOSE_TILE_INSET = 52;

/** The parts of the stepped OH building, in the order they are painted. */
export const BUILDING_PARTS = [
  {
    color: "frontWall",
    path: "M174.00,256.00 L256.00,303.34 L228.67,319.12 L174.00,287.56Z M228.67,350.69 L228.67,413.81 L92.00,334.90 L92.00,271.78Z M338.00,161.31 L392.67,192.88 L392.67,319.12 L365.33,303.34 L365.33,208.66 L338.00,192.88Z M310.67,145.53 L283.33,161.31 L256.00,145.53 L256.00,113.97Z M338.00,224.44 L338.00,350.69 L310.67,334.90 L310.67,303.34 L201.33,240.22 L201.33,145.53Z",
  },
  {
    color: "roof",
    path: "M174.00,256.00 L146.67,271.78 L228.67,319.12 L256.00,303.34Z M420.00,177.10 L392.67,192.88 L338.00,161.31 L310.67,177.10 L365.33,208.66 L338.00,224.44 L201.33,145.53 L228.67,129.75 L283.33,161.31 L310.67,145.53 L256.00,113.97 L283.33,98.19Z M92.00,271.78 L174.00,224.44 L310.67,303.34 L228.67,350.69Z",
  },
  {
    color: "sideWall",
    path: "M310.67,366.47 L228.67,413.81 L228.67,350.69 L310.67,303.34Z M174.00,256.00 L174.00,287.56 L146.67,271.78Z M392.67,319.12 L392.67,192.88 L420.00,177.10 L420.00,303.34Z M365.33,334.90 L338.00,350.69 L338.00,224.44 L365.33,208.66Z M310.67,177.10 L338.00,161.31 L338.00,192.88Z",
  },
] as const satisfies readonly {
  color: keyof IconPalette;
  path: string;
}[];

/** One painted part of the icon: its outline and the fill it has in a palette. */
export interface PaintedPart {
  path: string;
  fill: string;
}

/** The parts of the building in paint order, each with its palette color. */
export function paintedParts(palette: IconPalette): PaintedPart[] {
  return BUILDING_PARTS.map((part) => ({
    path: part.path,
    fill: palette[part.color],
  }));
}
