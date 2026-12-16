// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ArtKind } from "./character-kind";

export interface Point {
  x: number;
  y: number;
}

export interface EyeAnchors {
  left: Point;
  right: Point;
  /** Radius of one eye in art units. */
  radius: number;
  /** Where the sleep sign starts. */
  sleepSign: Point;
}

/** Every SVG of the art uses a square view box of this many units. */
export const ART_SIZE = 64;

const STANDARD_ANCHORS: EyeAnchors = {
  left: { x: 26, y: 27 },
  right: { x: 38, y: 27 },
  radius: 4.5,
  sleepSign: { x: 46, y: 12 },
};

/**
 * Where the eyes and the sleep sign go on the art of each kind. New art
 * (0032/A1) changes these numbers and the files, and nothing else.
 */
export const EYE_ANCHORS: Record<ArtKind, EyeAnchors> = {
  claude: STANDARD_ANCHORS,
  codex: STANDARD_ANCHORS,
  gemini: STANDARD_ANCHORS,
  opencode: STANDARD_ANCHORS,
  pi: STANDARD_ANCHORS,
  general: STANDARD_ANCHORS,
  placeholder: STANDARD_ANCHORS,
};
