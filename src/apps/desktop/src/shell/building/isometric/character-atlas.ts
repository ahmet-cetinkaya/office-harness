// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CharacterLook } from "../../assets/characters/character-eyes";
import { lookOf } from "../../assets/characters/character-eyes";
import {
  ART_SIZE,
  EYE_ANCHORS,
  type Point,
} from "../../assets/characters/eye-anchors";
import {
  EYE_STROKE_WIDTH,
  INK,
  SLEEP_HALO_INK,
  SLEEP_HALO_WIDTH,
  SLEEP_STROKE_WIDTH,
  WHITE,
  marksOfEye,
  sleepSignPathsOf,
  type EyeMark,
} from "../../assets/characters/eye-shapes";
import type { EyeInk } from "../../assets/characters/mascot-looks";

/*
 * The atlas of 0051/D19: every eye form, and the sleep sign, is one cell of
 * one texture. A solid mascot shows its eyes on a small panel in front of its
 * face that picks its cell, so a blink or a new status changes one number,
 * and the eyes stay the ones of `eye-shapes.ts`. Each form
 * comes in two inks: dark for a light face, light for a dark one.
 */

export type EyeVariant =
  | "open-down"
  | "open-forward"
  | "half-forward"
  | "half-aside"
  | "closed"
  | "cross"
  | "blink"
  | "faded-open-forward";

export const EYE_VARIANTS: readonly EyeVariant[] = [
  "open-down",
  "open-forward",
  "half-forward",
  "half-aside",
  "closed",
  "cross",
  "blink",
  "faded-open-forward",
];

const EYE_INKS: readonly EyeInk[] = ["dark", "light"];

const STROKE_OF_INK: Record<EyeInk, string> = { dark: INK, light: WHITE };

export type AtlasCell =
  { type: "eyes"; variant: EyeVariant; ink: EyeInk } | { type: "sleep-sign" };

/** A status whose look is the look of a variant; a blink is its own case. */
const STATUS_OF_VARIANT: Record<Exclude<EyeVariant, "blink">, string> = {
  "open-down": "working",
  "open-forward": "waiting_for_input",
  "half-forward": "starting",
  "half-aside": "interrupted",
  closed: "exited",
  cross: "failed",
  "faded-open-forward": "stopped",
};
const FALLBACK_STATUS = "starting";
/** The closed frame of the blink. */
const BLINK_SCALE_Y = 0.1;
const BLINK_SOURCE_VARIANT = "open-forward";
const BLINKING_VARIANTS: readonly EyeVariant[] = ["open-down", "open-forward"];

function isSameLook(first: CharacterLook, second: CharacterLook): boolean {
  return (
    first.shape === second.shape &&
    first.gaze.x === second.gaze.x &&
    first.gaze.y === second.gaze.y &&
    first.isFaded === second.isFaded
  );
}

function exactVariantOf(look: CharacterLook): EyeVariant | undefined {
  const variants = Object.keys(STATUS_OF_VARIANT) as Exclude<
    EyeVariant,
    "blink"
  >[];
  return variants.find((variant) =>
    isSameLook(look, lookOf(STATUS_OF_VARIANT[variant])),
  );
}

/**
 * The eye form to draw for `look`. A look with no exact form falls back to
 * the form of `starting`, as `lookOf` does for a status word that is new.
 * `areEyesClosed` is the blink moment of the pose.
 */
export function eyeVariantOf(
  look: CharacterLook,
  areEyesClosed: boolean,
): EyeVariant {
  const variant =
    exactVariantOf(look) ?? exactVariantOf(lookOf(FALLBACK_STATUS));
  if (variant === undefined) return "half-forward";
  const isBlinking = areEyesClosed && BLINKING_VARIANTS.includes(variant);
  return isBlinking ? "blink" : variant;
}

/** Every cell: each eye form in each ink, then the one sleep sign. */
export const ATLAS_CELLS: readonly AtlasCell[] = [
  ...EYE_INKS.flatMap((ink) =>
    EYE_VARIANTS.map((variant): AtlasCell => ({ type: "eyes", variant, ink })),
  ),
  { type: "sleep-sign" },
];

export function cellIndexOf(variant: EyeVariant, ink: EyeInk): number {
  return (
    EYE_INKS.indexOf(ink) * EYE_VARIANTS.length + EYE_VARIANTS.indexOf(variant)
  );
}

export const SLEEP_SIGN_CELL = EYE_INKS.length * EYE_VARIANTS.length;

/** A box in art units. */
export interface ArtBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * The smallest common box that holds the body and the feature of every kind
 * with their strokes (the spec checks it against the art files).
 */
export const CROP_BOX: ArtBox = { x: 10, y: 1, width: 44, height: 46 };
/** The sleep signs of the anchors with their strokes and their dark rims. */
export const SLEEP_SIGN_BOX: ArtBox = { x: 42, y: 3, width: 18, height: 18 };
/** Both eyes of the anchors in every form, with their strokes. */
export const EYES_BOX: ArtBox = { x: 20, y: 21, width: 24, height: 12 };
/** The body of the art without its feature; a solid mascot has its size on screen. */
export const BODY_BOX: ArtBox = { x: 17, y: 12, width: 30, height: 34 };

/** Where a character stands: the bottom centre of its body, in art units. */
const STAND_POINT: Point = { x: ART_SIZE / 2, y: 46 };

/** The art of 64 units is drawn at 96 CSS px. */
export const CSS_PX_PER_ART_UNIT = 1.5;
/** The atlas holds twice the CSS size so that a character stays sharp. */
const ATLAS_SCALE = 2;
const PIXELS_PER_ART_UNIT = CSS_PX_PER_ART_UNIT * ATLAS_SCALE;
const CELL_GAP_PX = 2;

/** The size of a cell in CSS px; the scene sizes a character quad from it. */
export const CELL_SIZE_CSS = {
  width: CROP_BOX.width * CSS_PX_PER_ART_UNIT,
  height: CROP_BOX.height * CSS_PX_PER_ART_UNIT,
};
/** Where the character stands inside a cell, in CSS px from its top left. */
export const CELL_ANCHOR_CSS: Point = {
  x: (STAND_POINT.x - CROP_BOX.x) * CSS_PX_PER_ART_UNIT,
  y: (STAND_POINT.y - CROP_BOX.y) * CSS_PX_PER_ART_UNIT,
};
export const CELL_SIZE_PX = {
  width: CROP_BOX.width * PIXELS_PER_ART_UNIT,
  height: CROP_BOX.height * PIXELS_PER_ART_UNIT,
};
const ATLAS_COLUMNS = Math.ceil(Math.sqrt(ATLAS_CELLS.length));
const ATLAS_ROWS = Math.ceil(ATLAS_CELLS.length / ATLAS_COLUMNS);
export const ATLAS_WIDTH_PX =
  ATLAS_COLUMNS * (CELL_SIZE_PX.width + CELL_GAP_PX) - CELL_GAP_PX;
export const ATLAS_HEIGHT_PX =
  ATLAS_ROWS * (CELL_SIZE_PX.height + CELL_GAP_PX) - CELL_GAP_PX;

/** The top left of a cell on the canvas, in px; row 0 is the top row. */
export function cellOriginOf(index: number): Point {
  return {
    x: (index % ATLAS_COLUMNS) * (CELL_SIZE_PX.width + CELL_GAP_PX),
    y: Math.floor(index / ATLAS_COLUMNS) * (CELL_SIZE_PX.height + CELL_GAP_PX),
  };
}

export interface UvRect {
  u0: number;
  v0: number;
  u1: number;
  v1: number;
}

/** The picture of a cell, drawn at the top left of the cell. */
function boxOfCell(cell: AtlasCell): ArtBox {
  return cell.type === "eyes" ? EYES_BOX : SLEEP_SIGN_BOX;
}

/**
 * The texture rectangle of a cell for a `CanvasTexture` with `flipY` true,
 * where the top row of the canvas is the top of the texture. It covers only
 * the picture of the cell, at the top left of the cell.
 */
export function uvRectOf(index: number): UvRect {
  const origin = cellOriginOf(index);
  const box = boxOfCell(ATLAS_CELLS[index]);
  const width = box.width * PIXELS_PER_ART_UNIT;
  const height = box.height * PIXELS_PER_ART_UNIT;
  return {
    u0: origin.x / ATLAS_WIDTH_PX,
    v0: 1 - (origin.y + height) / ATLAS_HEIGHT_PX,
    u1: (origin.x + width) / ATLAS_WIDTH_PX,
    v1: 1 - origin.y / ATLAS_HEIGHT_PX,
  };
}

function markSvgOf(mark: EyeMark): string {
  if (mark.type === "circle") {
    return `<circle cx="${mark.cx}" cy="${mark.cy}" r="${mark.r}" fill="${mark.fill}"/>`;
  }
  const fill = mark.fill === undefined ? "" : ` fill="${mark.fill}"`;
  const width =
    mark.strokeWidth === undefined ? "" : ` stroke-width="${mark.strokeWidth}"`;
  return `<path d="${mark.d}"${fill}${width}/>`;
}

function blinkTransformOf(eye: Point): string {
  return `translate(${eye.x} ${eye.y}) scale(1 ${BLINK_SCALE_Y}) translate(${-eye.x} ${-eye.y})`;
}

/** The eyes of the general art: every mascot wears them (0051/A17). */
function eyesSvgOf(variant: EyeVariant, ink: EyeInk): string {
  const anchors = EYE_ANCHORS.general;
  const isBlink = variant === "blink";
  const drawnVariant = variant === "blink" ? BLINK_SOURCE_VARIANT : variant;
  const look = lookOf(STATUS_OF_VARIANT[drawnVariant]);
  const eyes = [anchors.left, anchors.right].map((eye) => {
    const marks = marksOfEye(eye, anchors.radius, look.shape, look.gaze)
      .map(markSvgOf)
      .join("");
    return isBlink
      ? `<g transform="${blinkTransformOf(eye)}">${marks}</g>`
      : marks;
  });
  return `<g fill="none" stroke="${STROKE_OF_INK[ink]}" stroke-width="${EYE_STROKE_WIDTH}" stroke-linecap="round">${eyes.join("")}</g>`;
}

function wrapSvg(box: ArtBox, content: string): string {
  const width = CELL_SIZE_PX.width;
  const height = CELL_SIZE_PX.height;
  const view = `${box.x} ${box.y} ${CROP_BOX.width} ${CROP_BOX.height}`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="${view}">${content}</svg>`;
}

function sleepSignSvgOf(): string {
  const paths = sleepSignPathsOf(EYE_ANCHORS.general.sleepSign)
    .map((d) => `<path d="${d}"/>`)
    .join("");
  const zeds = (ink: string, width: number) =>
    `<g fill="none" stroke="${ink}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round">${paths}</g>`;
  const rimWidth = SLEEP_STROKE_WIDTH + 2 * SLEEP_HALO_WIDTH;
  return zeds(SLEEP_HALO_INK, rimWidth) + zeds(WHITE, SLEEP_STROKE_WIDTH);
}

/**
 * The standalone SVG of one cell, at the size of a cell in atlas px, with its
 * picture at the top left. A faded form has the eyes of its look; the
 * opacity of a faded mascot is the mesh's job.
 */
export function cellSvg(cell: AtlasCell): string {
  if (cell.type === "sleep-sign") {
    return wrapSvg(SLEEP_SIGN_BOX, sleepSignSvgOf());
  }
  return wrapSvg(EYES_BOX, eyesSvgOf(cell.variant, cell.ink));
}
