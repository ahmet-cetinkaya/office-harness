// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EyeShape } from "./character-eyes";
import type { EyeAnchors, Point } from "./eye-anchors";

export const INK = "#1d1d22";
export const WHITE = "#ffffff";
export const EYE_STROKE_WIDTH = 1.2;
export const CROSS_STROKE_WIDTH = 1.8;
export const SLEEP_STROKE_WIDTH = 1.6;
/**
 * The dark rim that the scene draws round the sleep sign on each side, so the
 * white zeds read over the pale day sky and the dark night sky alike (0092).
 */
export const SLEEP_HALO_WIDTH = 1;
export const SLEEP_HALO_INK = "#000000";

const PUPIL_SHARE = 0.5;
const CROSS_SHARE = 0.7;
const CLOSED_DROOP = 0.8;
const SLEEP_SIGN_SIZE = 5;
const SMALL_SIGN_SIZE = 3.5;
const SMALL_SIGN_OFFSET: Point = { x: 6, y: -6 };

/** One drawn part of an eye; the stroke is the one of the eye group. */
export type EyeMark =
  | { type: "circle"; cx: number; cy: number; r: number; fill: string }
  | { type: "path"; d: string; fill?: string; strokeWidth?: number };

function zed(corner: Point, size: number): string {
  return `M${corner.x} ${corner.y}h${size}l${-size} ${size}h${size}`;
}

function lowerHalf(centre: Point, radius: number): string {
  return `M${centre.x - radius} ${centre.y}A${radius} ${radius} 0 0 0 ${centre.x + radius} ${centre.y}Z`;
}

function openMarks(eye: Point, pupil: Point, radius: number): EyeMark[] {
  return [
    { type: "circle", cx: eye.x, cy: eye.y, r: radius, fill: WHITE },
    {
      type: "circle",
      cx: pupil.x,
      cy: pupil.y,
      r: radius * PUPIL_SHARE,
      fill: INK,
    },
  ];
}

function halfMarks(eye: Point, pupil: Point, radius: number): EyeMark[] {
  return [
    { type: "path", d: lowerHalf(eye, radius), fill: WHITE },
    { type: "path", d: lowerHalf(pupil, radius * PUPIL_SHARE), fill: INK },
  ];
}

function closedMarks(eye: Point, radius: number): EyeMark[] {
  const droop = eye.y + radius * CLOSED_DROOP;
  return [
    {
      type: "path",
      d: `M${eye.x - radius} ${eye.y}Q${eye.x} ${droop} ${eye.x + radius} ${eye.y}`,
    },
  ];
}

function crossMarks(eye: Point, radius: number): EyeMark[] {
  const reach = radius * CROSS_SHARE;
  const left = eye.x - reach;
  const right = eye.x + reach;
  const top = eye.y - reach;
  const bottom = eye.y + reach;
  return [
    {
      type: "path",
      d: `M${left} ${top}L${right} ${bottom}M${right} ${top}L${left} ${bottom}`,
      strokeWidth: CROSS_STROKE_WIDTH,
    },
  ];
}

/** The marks of one eye centred on `eye`; `gaze` is in eye radii. */
export function marksOfEye(
  eye: Point,
  radius: number,
  shape: EyeShape,
  gaze: Point,
): EyeMark[] {
  const pupil = { x: eye.x + gaze.x * radius, y: eye.y + gaze.y * radius };
  switch (shape) {
    case "open":
      return openMarks(eye, pupil, radius);
    case "half":
      return halfMarks(eye, pupil, radius);
    case "closed":
      return closedMarks(eye, radius);
    case "cross":
      return crossMarks(eye, radius);
  }
}

/** The marks of both eyes, left first. */
export function eyeMarksOf(
  anchors: EyeAnchors,
  shape: EyeShape,
  gaze: Point,
): EyeMark[] {
  return [anchors.left, anchors.right].flatMap((eye) =>
    marksOfEye(eye, anchors.radius, shape, gaze),
  );
}

/** The path data of the big and the small sleep sign. */
export function sleepSignPathsOf(origin: Point): string[] {
  const small = {
    x: origin.x + SMALL_SIGN_OFFSET.x,
    y: origin.y + SMALL_SIGN_OFFSET.y,
  };
  return [zed(origin, SLEEP_SIGN_SIZE), zed(small, SMALL_SIGN_SIZE)];
}
