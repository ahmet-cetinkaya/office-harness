// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  BINARY_FILE_TEXT,
  contentLines,
  EMPTY_FILE_TEXT,
  SIZE_LIMIT_BYTES,
  tooLargeText,
} from "../../files";

/** What the page shows of a text attachment: its lines in visible form, or a
 * sentence when the file is not shown (0090/FR-010, 0016/FR-009). */
export type TextView =
  { kind: "lines"; text: string } | { kind: "notice"; text: string };

const NUL = "\u0000";

/** True when the page may read the file at all; a larger file is not read. */
export function isTextReadable(size: number): boolean {
  return size <= SIZE_LIMIT_BYTES;
}

export function tooLargeView(name: string, size: number): TextView {
  return { kind: "notice", text: tooLargeText(name, size) };
}

/** The bytes as UTF-8 text with each invalid sequence replaced, every control
 * and bidirectional format character shown as a sign, a tab kept. A file
 * with a NUL byte is binary and is not shown. */
export function textViewOf(bytes: Uint8Array): TextView {
  const text = new TextDecoder("utf-8", { fatal: false }).decode(bytes);
  if (text.includes(NUL)) return { kind: "notice", text: BINARY_FILE_TEXT };
  const lines = contentLines(text);
  if (lines.length === 0) return { kind: "notice", text: EMPTY_FILE_TEXT };
  return { kind: "lines", text: lines.join("\n") };
}
