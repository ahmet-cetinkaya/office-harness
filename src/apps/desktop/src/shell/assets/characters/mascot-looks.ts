// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ArtKind } from "./character-kind";
import type { Point } from "./eye-anchors";

/*
 * The facts of each mascot look that the scene and the small icons of the
 * agents both need: the ink of its eyes and whether it stays opaque when
 * faded. The small icons read them while the scene is Unavailable, so this
 * module imports no 3D code (0076/FR-003).
 */

/** The color of the lines of the eyes: dark on a light face, light on a dark one. */
export type EyeInk = "dark" | "light";

/**
 * Which picture shows for a kind: the look the owner chose, the kind mascot,
 * the 0032 art of the kind when no mascot picture loads, or the placeholder.
 */
export type MascotLook = MascotPictureLook | "art" | "placeholder";

/** The looks that have a mascot picture: the chosen look and the kind mascot. */
export type MascotPictureLook = "chosen" | "kind";

interface ChosenLook {
  eyeInk: EyeInk;
  /** Faded, it stays opaque and is washed toward gray, so it never looks like glass. */
  isOpaqueWhenFaded?: boolean;
}

/**
 * The looks that the owner chose (0051/A15, OD-6). A kind that is not listed
 * shows its kind mascot, so taking a line out turns its kind back.
 */
export const CHOSEN_LOOKS: Partial<Record<ArtKind, ChosenLook>> = {
  claude: { eyeInk: "dark" },
  codex: { eyeInk: "dark" },
  gemini: { eyeInk: "dark" },
  opencode: { eyeInk: "light", isOpaqueWhenFaded: true },
  pi: { eyeInk: "dark" },
  general: { eyeInk: "light" },
};

/** The ink of each kind mascot: the one with the larger contrast against its body color. */
export const KIND_MASCOT_INKS: Record<ArtKind, EyeInk> = {
  claude: "dark",
  codex: "dark",
  gemini: "dark",
  opencode: "dark",
  pi: "dark",
  general: "dark",
  placeholder: "dark",
};

/**
 * The look that shows for `kind` when every look can be made: the chosen
 * look first, then the kind mascot, in the order of the part makers of the
 * scene (0051/FR-009).
 */
export function mascotLookOf(kind: ArtKind): MascotPictureLook {
  return CHOSEN_LOOKS[kind] === undefined ? "kind" : "chosen";
}

/** The ink of the eyes on `look` of `kind`; by default the look that shows. */
export function eyeInkOf(
  kind: ArtKind,
  look: MascotLook = mascotLookOf(kind),
): EyeInk {
  const chosen = CHOSEN_LOOKS[kind];
  if (look === "chosen" && chosen !== undefined) return chosen.eyeInk;
  return KIND_MASCOT_INKS[kind];
}

/**
 * The share by which the still pictures are drawn smaller about the stand point
 * so that the tallest one lies inside the 64 unit frame. The character component
 * draws the eyes and the sleep sign with the same share (0076/D3).
 */
export const PICTURE_FRAME_FACTOR = 0.97;

/**
 * The point of the 64 unit frame about which the factor scales: where the
 * scene stands each mascot. A test pins it to `STAND_POINT` of the scene.
 */
export const PICTURE_FRAME_ORIGIN: Point = { x: 32, y: 46 };

/**
 * Whether the faded mascot of `kind` lets the room show through it, as the
 * faded 0032 art does. It is keyed by kind, as the scene keys it, so every
 * look of a kind fades alike.
 */
export function isSeeThroughWhenFaded(kind: ArtKind): boolean {
  return CHOSEN_LOOKS[kind]?.isOpaqueWhenFaded !== true;
}
