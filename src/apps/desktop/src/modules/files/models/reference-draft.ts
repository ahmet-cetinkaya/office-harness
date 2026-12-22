// SPDX-License-Identifier: AGPL-3.0-or-later

import type { DiffLine } from "./file-view";
import type { LineReference, ReferenceSide } from "./line-selection";

/** Where the lines were taken: a file as it is, or one of the two diffs of the Changes part. */
export type ReferenceSource = "file" | "since_last_commit" | "against_base";

/** What a line selection or a hunk offers the tray: the lines as the view showed them. */
export interface ReferenceDraft {
  path: string;
  side: ReferenceSide;
  source: ReferenceSource;
  first: number;
  last: number;
  /** The lines in visible form, one text per line. */
  text: string[];
  /** The full id of the commit that an old-side reference counts in, or null. */
  commit: string | null;
  /** True for a file that looked like a secret and was revealed. */
  isSecret: boolean;
}

/** Where one view took its lines from. */
export interface DraftOrigin {
  path: string;
  source: ReferenceSource;
  commit: string | null;
  isSecret: boolean;
}

function draftOf(
  origin: DraftOrigin,
  reference: LineReference,
  text: string[],
): ReferenceDraft {
  return {
    ...origin,
    side: reference.side,
    first: reference.firstLine,
    last: reference.lastLine,
    text,
  };
}

/** The drafts of a file, whose line numbers count from 1 on the new side. */
export function fileDrafts(
  origin: DraftOrigin,
  lines: readonly string[],
  references: readonly LineReference[],
): ReferenceDraft[] {
  return references.map((reference) =>
    draftOf(
      origin,
      reference,
      lines.slice(reference.firstLine - 1, reference.lastLine),
    ),
  );
}

function numberOnSide(line: DiffLine, side: ReferenceSide): number | null {
  return side === "new" ? line.newNumber : line.oldNumber;
}

function isInRange(line: DiffLine, reference: LineReference): boolean {
  const number = numberOnSide(line, reference.side);
  return (
    number !== null &&
    number >= reference.firstLine &&
    number <= reference.lastLine
  );
}

/** The drafts of a diff: the lines that carry a number of the reference's side inside its range. */
export function diffDrafts(
  origin: DraftOrigin,
  lines: readonly DiffLine[],
  references: readonly LineReference[],
): ReferenceDraft[] {
  return references.map((reference) =>
    draftOf(
      origin,
      reference,
      lines
        .filter((line) => isInRange(line, reference))
        .map((line) => line.text),
    ),
  );
}
