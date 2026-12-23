// SPDX-License-Identifier: AGPL-3.0-or-later

/** How a document is drawn (0107 protocol). */
export type DocumentFormat = "markdown" | "html";

/** The kept copy of the file that explains an item, without its content. */
export interface ItemDocument {
  id: string;
  /** The file name in visible form. */
  name: string;
  format: DocumentFormat;
  /** The bytes of the kept copy. */
  size: number;
  /** Unix ms. */
  copied_at: number;
}

/** One part of `needs_you.document.read`. */
export interface DocumentPart {
  /** Base64. */
  data: string;
  end: boolean;
  /** The bytes of the whole shown content. */
  size: number;
  /** Of the whole shown content: it changes when the content does. */
  fingerprint: string;
}

/** The document of an item; missing or bad input is no document. */
export function readDocument(value: unknown): ItemDocument | null {
  if (typeof value !== "object" || value === null) return null;
  const { id, name, format, size, copied_at } = value as Record<
    string,
    unknown
  >;
  if (
    typeof id !== "string" ||
    typeof name !== "string" ||
    (format !== "markdown" && format !== "html") ||
    typeof size !== "number" ||
    typeof copied_at !== "number"
  ) {
    return null;
  }
  return { id, name, format, size, copied_at };
}

/** The answer of one part; null when it is not a part. */
export function readDocumentPart(value: unknown): DocumentPart | null {
  if (typeof value !== "object" || value === null) return null;
  const { data, end, size, fingerprint } = value as Record<string, unknown>;
  if (
    typeof data !== "string" ||
    typeof end !== "boolean" ||
    typeof size !== "number" ||
    typeof fingerprint !== "string"
  ) {
    return null;
  }
  return { data, end, size, fingerprint };
}

/** The choices of a report; a server that sends none offers none. */
export function readChoices(value: unknown): string[] {
  return Array.isArray(value)
    ? value.filter((choice): choice is string => typeof choice === "string")
    : [];
}
