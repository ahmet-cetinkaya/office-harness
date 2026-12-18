// SPDX-License-Identifier: AGPL-3.0-or-later

import { programOf } from "../../../modules/agent";
import type { MascotLook, MascotPictureLook } from "./mascot-looks";

export const CHARACTER_KINDS = [
  "claude",
  "codex",
  "gemini",
  "opencode",
  "pi",
  "general",
] as const;

export type CharacterKind = (typeof CHARACTER_KINDS)[number];

/** The kind that stands in when the art of a kind does not load. */
export const PLACEHOLDER_KIND = "placeholder";

export type ArtKind = CharacterKind | typeof PLACEHOLDER_KIND;

const GENERAL_KIND: CharacterKind = "general";
const SVG_START = "<svg";
const MASCOT_FOLDER = "mascots/";
const KIND_MASCOT_SUFFIX = "-kind";
const FADED_SUFFIX = "-faded";
/** A program that shows the kind of the program it follows (0066/FR-001). */
const KIND_OF_SUCCESSOR = new Map<string, CharacterKind>([["agy", "gemini"]]);

/** The program name as the server reads it: no folder, one extension, any case. */
function programStemOf(command: string): string {
  return programOf(command)
    .replace(/\.[^.]*$/, "")
    .toLowerCase();
}

/** The kind of the program that `command` runs, by its program name. */
export function characterKindOf(command: string): CharacterKind {
  const program = programStemOf(command);
  return (
    KIND_OF_SUCCESSOR.get(program) ??
    CHARACTER_KINDS.find((kind) => kind === program) ??
    GENERAL_KIND
  );
}

export interface CharacterArt {
  /** The kind whose picture shows; the placeholder when none of the kind did. */
  kind: ArtKind;
  look: MascotLook;
  /** The name of the source that holds the picture, empty when none loaded. */
  name: string;
  /** The SVG markup, or an empty string when not even the placeholder loaded. */
  svg: string;
}

const MASCOT_PICTURE_LOOKS: readonly MascotPictureLook[] = ["chosen", "kind"];

function isSvg(source: string | undefined): source is string {
  return source !== undefined && source.trimStart().startsWith(SVG_START);
}

/** The source name of the picture of `look` of `kind` in `mascots/`. */
export function mascotPictureNameOf(
  kind: CharacterKind,
  look: MascotPictureLook,
  isFaded: boolean,
): string {
  const stem = look === "chosen" ? kind : kind + KIND_MASCOT_SUFFIX;
  return MASCOT_FOLDER + stem + (isFaded ? FADED_SUFFIX : "");
}

/** The first mascot picture that loaded, in the order of the scene's part makers. */
function mascotPictureOf(
  kind: CharacterKind,
  sources: Readonly<Record<string, string>>,
  isFaded: boolean,
): CharacterArt | undefined {
  for (const candidate of [kind, GENERAL_KIND]) {
    for (const look of MASCOT_PICTURE_LOOKS) {
      const name = mascotPictureNameOf(candidate, look, isFaded);
      const svg = sources[name];
      if (isSvg(svg)) return { kind: candidate, look, name, svg };
    }
  }
  return undefined;
}

/**
 * The picture that shows for `kind` (0076/FR-001): the mascot of the Office
 * view, as the chosen look, the kind mascot, then the chosen look and the
 * kind mascot of `general`; when no mascot picture loads, the 0032 art of the
 * kind, then the placeholder (0032/FR-001). A missing or non-SVG source is
 * skipped. A faded agent gets the faded picture of the mascot.
 */
export function characterArtOf(
  kind: CharacterKind,
  sources: Readonly<Record<string, string>>,
  isFaded = false,
): CharacterArt {
  const mascot = mascotPictureOf(kind, sources, isFaded);
  if (mascot !== undefined) return mascot;
  const art = sources[kind];
  if (isSvg(art)) return { kind, look: "art", name: kind, svg: art };
  const placeholder = sources[PLACEHOLDER_KIND];
  const hasPlaceholder = isSvg(placeholder);
  return {
    kind: PLACEHOLDER_KIND,
    look: "placeholder",
    name: hasPlaceholder ? PLACEHOLDER_KIND : "",
    svg: hasPlaceholder ? placeholder : "",
  };
}
