// SPDX-License-Identifier: AGPL-3.0-or-later

import type { IsometricLayout } from "./isometric-layout";

/*
 * Where a signal runs in the visible part of the building (0081/FR-006, A3):
 * a straight line between two desks, cut to the visible part. A floor that
 * scrolls hides under the pinned CEO floor, so a line between two such floors
 * is cut below the pinned band; a line with an end on the pinned floor must
 * cross the band and is not.
 */

/** How far down the desk's art box the line ends: the top of the desk, under the mascot. */
const DESK_POINT_SHARE = 0.62;

export interface Point {
  x: number;
  y: number;
}

/** Where a desk is in the building, and whether its floor stays pinned. */
export interface DeskPlace {
  point: Point;
  isPinned: boolean;
  /** The top of the desk's floor, where a pinned floor sits in the view. */
  floorTop: number;
}

/** The visible part: its top in the building, its size, and the pinned band. */
export interface SignalView {
  top: number;
  width: number;
  height: number;
  pinnedHeight: number;
}

/** A line in view coordinates and the top below which it shows. */
export interface ViewLine {
  from: Point;
  to: Point;
  clipTop: number;
}

/** The desk of every agent that has one in the layout (0081/FR-006). */
export function deskPlacesOf(layout: IsometricLayout): Map<string, DeskPlace> {
  const places = new Map<string, DeskPlace>();
  for (const { desks, isPinned, top } of layout.floors) {
    for (const { desk, artBox } of desks) {
      places.set(desk.agentId, {
        point: {
          x: artBox.left + artBox.width / 2,
          y: artBox.top + artBox.height * DESK_POINT_SHARE,
        },
        isPinned,
        floorTop: top,
      });
    }
  }
  return places;
}

function viewPointOf(place: DeskPlace, view: SignalView): Point {
  const shift = place.isPinned ? place.floorTop : view.top;
  return { x: place.point.x, y: place.point.y - shift };
}

export function viewLineOf(
  from: DeskPlace,
  to: DeskPlace,
  view: SignalView,
): ViewLine {
  const crossesBand = from.isPinned || to.isPinned;
  return {
    from: viewPointOf(from, view),
    to: viewPointOf(to, view),
    clipTop: crossesBand ? 0 : view.pinnedHeight,
  };
}

export function lengthOf({ from, to }: ViewLine): number {
  return Math.hypot(to.x - from.x, to.y - from.y);
}

/**
 * True when some part of the line lies in the visible part below its clip
 * top: the segment is clipped against each edge in turn (Liang and Barsky).
 */
export function isLineInView(line: ViewLine, view: SignalView): boolean {
  const { from, to, clipTop } = line;
  const deltaX = to.x - from.x;
  const deltaY = to.y - from.y;
  const edges: [number, number][] = [
    [-deltaX, from.x],
    [deltaX, view.width - from.x],
    [-deltaY, from.y - clipTop],
    [deltaY, view.height - from.y],
  ];
  let enter = 0;
  let leave = 1;
  for (const [direction, distance] of edges) {
    if (direction === 0) {
      if (distance < 0) return false;
      continue;
    }
    const share = distance / direction;
    if (direction < 0) enter = Math.max(enter, share);
    else leave = Math.min(leave, share);
    if (enter > leave) return false;
  }
  return true;
}
