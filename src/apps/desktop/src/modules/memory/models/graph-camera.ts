// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Point } from "./hub-places";

/** Where a place of the graph shows: `x * scale + left`. */
export interface GraphCamera {
  scale: number;
  left: number;
  top: number;
}

export interface GraphSize {
  width: number;
  height: number;
}

export interface GraphBounds {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

const RIM = 46;
const MOST_FITTED_SCALE = 2.4;
const MOST_SCALE = 5;
/** The person can zoom out to this share of the scale that shows all. */
const LEAST_SHARE = 0.6;

export function onScreen(camera: GraphCamera, { x, y }: Point): Point {
  return {
    x: x * camera.scale + camera.left,
    y: y * camera.scale + camera.top,
  };
}

export function inGraph(camera: GraphCamera, { x, y }: Point): Point {
  return {
    x: (x - camera.left) / camera.scale,
    y: (y - camera.top) / camera.scale,
  };
}

/** The bounds of the places, x and y by turns; null without any. */
export function boundsOf(places: Float32Array): GraphBounds | null {
  if (places.length === 0) return null;
  const bounds = {
    left: Infinity,
    top: Infinity,
    right: -Infinity,
    bottom: -Infinity,
  };
  for (let index = 0; index < places.length; index += 2) {
    bounds.left = Math.min(bounds.left, places[index]!);
    bounds.right = Math.max(bounds.right, places[index]!);
    bounds.top = Math.min(bounds.top, places[index + 1]!);
    bounds.bottom = Math.max(bounds.bottom, places[index + 1]!);
  }
  return bounds;
}

/** The camera that shows all of the bounds, in the middle of the picture. */
export function fitTo(bounds: GraphBounds, size: GraphSize): GraphCamera {
  const width = Math.max(1, bounds.right - bounds.left);
  const height = Math.max(1, bounds.bottom - bounds.top);
  const scale = Math.max(
    0.01,
    Math.min(
      MOST_FITTED_SCALE,
      (size.width - 2 * RIM) / width,
      (size.height - 2 * RIM) / height,
    ),
  );
  return {
    scale,
    left: size.width / 2 - (scale * (bounds.left + bounds.right)) / 2,
    top: size.height / 2 - (scale * (bounds.top + bounds.bottom)) / 2,
  };
}

/** Zooms while the place under `spot` stays where it is. */
export function zoomAt(
  camera: GraphCamera,
  spot: Point,
  factor: number,
  fittedScale: number,
): GraphCamera {
  const scale = Math.min(
    MOST_SCALE,
    Math.max(fittedScale * LEAST_SHARE, camera.scale * factor),
  );
  const growth = scale / camera.scale;
  return {
    scale,
    left: spot.x - (spot.x - camera.left) * growth,
    top: spot.y - (spot.y - camera.top) * growth,
  };
}

/** A share of the way from one camera to another; 1 is the whole way. */
export function between(
  from: GraphCamera,
  to: GraphCamera,
  share: number,
): GraphCamera {
  return {
    scale: from.scale + (to.scale - from.scale) * share,
    left: from.left + (to.left - from.left) * share,
    top: from.top + (to.top - from.top) * share,
  };
}
