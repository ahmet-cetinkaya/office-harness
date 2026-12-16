// SPDX-License-Identifier: AGPL-3.0-or-later

import { programOf } from "../../../modules/agent";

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
  kind: ArtKind;
  /** The SVG markup, or an empty string when not even the placeholder loaded. */
  svg: string;
}

function isSvg(source: string | undefined): source is string {
  return source !== undefined && source.trimStart().startsWith(SVG_START);
}

/**
 * The art of `kind` from the loaded sources, or the placeholder when that
 * source is missing or is not an SVG (0032/FR-001).
 */
export function characterArtOf(
  kind: CharacterKind,
  sources: Readonly<Record<string, string>>,
): CharacterArt {
  const source = sources[kind];
  if (isSvg(source)) return { kind, svg: source };
  const placeholder = sources[PLACEHOLDER_KIND];
  return {
    kind: PLACEHOLDER_KIND,
    svg: isSvg(placeholder) ? placeholder : "",
  };
}
