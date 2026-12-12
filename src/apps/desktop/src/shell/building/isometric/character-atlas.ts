// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CharacterLook } from "../../assets/characters/character-eyes";
import { lookOf } from "../../assets/characters/character-eyes";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "../../assets/characters/character-kind";
import {
  ART_SIZE,
  EYE_ANCHORS,
  type Point,
} from "../../assets/characters/eye-anchors";
import {
  EYE_STROKE_WIDTH,
  INK,
  SLEEP_STROKE_WIDTH,
  WHITE,
  marksOfEye,
  sleepSignPathsOf,
  type EyeMark,
} from "../../assets/characters/eye-shapes";

/*
 * The character atlas of 0051/D16: every art kind with every eye form is one
 * cell of one texture, so the scene draws all characters from one image.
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

export const ART_KINDS: readonly ArtKind[] = [
  ...CHARACTER_KINDS,
  PLACEHOLDER_KIND,
];

export type AtlasCell =
  | { type: "character"; kind: ArtKind; variant: EyeVariant }
  | { type: "sleep-sign" };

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
/** The closed frame of the Flat blink keyframe. */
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

/** Every cell: each kind with each eye form, then the one sleep sign. */
export const ATLAS_CELLS: readonly AtlasCell[] = [
  ...ART_KINDS.flatMap((kind) =>
    EYE_VARIANTS.map((variant): AtlasCell => ({
      type: "character",
      kind,
      variant,
    })),
  ),
  { type: "sleep-sign" },
];

export function cellIndexOf(kind: ArtKind, variant: EyeVariant): number {
  return (
    ART_KINDS.indexOf(kind) * EYE_VARIANTS.length +
    EYE_VARIANTS.indexOf(variant)
  );
}

export const SLEEP_SIGN_CELL = ART_KINDS.length * EYE_VARIANTS.length;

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
/** The sleep signs of the anchors with their strokes. */
export const SLEEP_SIGN_BOX: ArtBox = { x: 43, y: 4, width: 16, height: 16 };

/** Where a character stands: the bottom centre of its body, in art units. */
const STAND_POINT: Point = { x: ART_SIZE / 2, y: 46 };

/** Flat draws the 64 art units at 96 CSS px. */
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
/** The size of the sleep sign picture in CSS px. */
export const SLEEP_SIGN_SIZE_CSS = {
  width: SLEEP_SIGN_BOX.width * CSS_PX_PER_ART_UNIT,
  height: SLEEP_SIGN_BOX.height * CSS_PX_PER_ART_UNIT,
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

/**
 * The texture rectangle of a cell for a `CanvasTexture` with `flipY` true,
 * where the top row of the canvas is the top of the texture. The sleep sign
 * cell covers only the picture of the sign, at the top left of its cell.
 */
export function uvRectOf(index: number): UvRect {
  const origin = cellOriginOf(index);
  const isSleepSign = index === SLEEP_SIGN_CELL;
  const width = isSleepSign
    ? SLEEP_SIGN_BOX.width * PIXELS_PER_ART_UNIT
    : CELL_SIZE_PX.width;
  const height = isSleepSign
    ? SLEEP_SIGN_BOX.height * PIXELS_PER_ART_UNIT
    : CELL_SIZE_PX.height;
  return {
    u0: origin.x / ATLAS_WIDTH_PX,
    v0: 1 - (origin.y + height) / ATLAS_HEIGHT_PX,
    u1: (origin.x + width) / ATLAS_WIDTH_PX,
    v1: 1 - origin.y / ATLAS_HEIGHT_PX,
  };
}

const FADED_FILTER_ID = "faded";
const FADED_SATURATION = 0.4;
const LAPTOP_GROUPS = /<g class="laptop-(?:closed|lit)"[\s\S]*?<\/g>/g;
const STYLE_WITH_VARIABLE = /\sstyle="[^"]*var\([^"]*"/g;
const SVG_CONTENT = /<svg[^>]*>([\s\S]*)<\/svg>/;

function artWithoutLaptopOf(source: string): string {
  const content = SVG_CONTENT.exec(source)?.[1] ?? "";
  return content.replace(LAPTOP_GROUPS, "").replace(STYLE_WITH_VARIABLE, "");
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

function eyesSvgOf(kind: ArtKind, variant: EyeVariant): string {
  const anchors = EYE_ANCHORS[kind];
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
  return `<g fill="none" stroke="${INK}" stroke-width="${EYE_STROKE_WIDTH}" stroke-linecap="round">${eyes.join("")}</g>`;
}

function wrapSvg(box: ArtBox, content: string): string {
  const width = CELL_SIZE_PX.width;
  const height = CELL_SIZE_PX.height;
  const view = `${box.x} ${box.y} ${CROP_BOX.width} ${CROP_BOX.height}`;
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="${view}">${content}</svg>`;
}

function fadedWrapperOf(content: string): string {
  return (
    `<defs><filter id="${FADED_FILTER_ID}"><feColorMatrix type="saturate" values="${FADED_SATURATION}"/></filter></defs>` +
    `<g filter="url(#${FADED_FILTER_ID})">${content}</g>`
  );
}

function sleepSignSvgOf(): string {
  const paths = sleepSignPathsOf(EYE_ANCHORS.general.sleepSign)
    .map((d) => `<path d="${d}"/>`)
    .join("");
  return `<g fill="none" stroke="${WHITE}" stroke-width="${SLEEP_STROKE_WIDTH}" stroke-linecap="round">${paths}</g>`;
}

/**
 * The standalone SVG of one cell, at the size of a cell in atlas px. The
 * faded form is desaturated here; its opacity is the mesh's job.
 */
export function cellSvg(
  cell: AtlasCell,
  sourceByKind: Readonly<Record<string, string>>,
): string {
  if (cell.type === "sleep-sign")
    return wrapSvg(SLEEP_SIGN_BOX, sleepSignSvgOf());
  const source = sourceByKind[cell.kind];
  if (source === undefined) throw new Error(`No art for ${cell.kind}`);
  const content =
    artWithoutLaptopOf(source) + eyesSvgOf(cell.kind, cell.variant);
  const isFaded = cell.variant === "faded-open-forward";
  return wrapSvg(CROP_BOX, isFaded ? fadedWrapperOf(content) : content);
}
