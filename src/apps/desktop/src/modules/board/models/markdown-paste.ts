// SPDX-License-Identifier: AGPL-3.0-or-later

/** What the page says when a file or a picture is pasted or dropped (0090/FR-005). */
export const PICTURE_REFUSAL = "A picture cannot go into the description";

/** What the editor reads of a paste or a drop, as plain values. */
export interface ClipboardSnapshot {
  /** The number of files and pictures in it. */
  fileCount: number;
  /** Whether the system named files and handed over none of them. */
  isWithoutItsFiles: boolean;
  html: string;
  plain: string;
}

export type PasteVerdict =
  /** A file or a picture: nothing goes into the document. */
  | { kind: "picture" }
  /** Text to read as markdown, with every HTML node of it kept as text. */
  | { kind: "text"; text: string };

/**
 * What the editor does with a paste or a drop from outside it. A file or a
 * picture never reaches the document. Any other content is read as text, the
 * plain flavour first, and the editor reads it as markdown (0090/FR-005).
 */
export function judgePaste(clipboard: ClipboardSnapshot): PasteVerdict {
  if (clipboard.fileCount > 0 || clipboard.isWithoutItsFiles) {
    return { kind: "picture" };
  }
  return {
    kind: "text",
    text: clipboard.plain === "" ? clipboard.html : clipboard.plain,
  };
}
