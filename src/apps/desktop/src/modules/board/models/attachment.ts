// SPDX-License-Identifier: AGPL-3.0-or-later

import { visibleBodyText } from "./visible-body-text";

/** The most bytes that one part of an upload or a read carries. */
export const ATTACHMENT_PART_BYTES = 524_288;

export type AttachmentKind =
  "png" | "jpeg" | "gif" | "webp" | "pdf" | "text" | "zip";

/** How the page shows an attachment when the person opens it (0090/D14). */
export type AttachmentView = "image" | "text" | "pdf" | "zip";

const KIND_VIEWS: Record<AttachmentKind, AttachmentView> = {
  png: "image",
  jpeg: "image",
  gif: "image",
  webp: "image",
  text: "text",
  pdf: "pdf",
  zip: "zip",
};

const KIND_TEXTS: Record<AttachmentKind, string> = {
  png: "PNG image",
  jpeg: "JPEG image",
  gif: "GIF image",
  webp: "WebP image",
  text: "Text file",
  pdf: "PDF document",
  zip: "Zip archive",
};

/** The media type that an image kind is shown as, which the page sets itself:
 * the name of the file never decides it. */
const IMAGE_MEDIA_TYPES: Partial<Record<AttachmentKind, string>> = {
  png: "image/png",
  jpeg: "image/jpeg",
  gif: "image/gif",
  webp: "image/webp",
};

/** Who added an attachment; the office writes it apart from the name. */
export type AttachmentAuthor =
  { kind: "person" } | { kind: "agent"; id: string; name: string };

export interface Attachment {
  id: string;
  cardId: string;
  name: string;
  kind: AttachmentKind;
  size: number;
  author: AttachmentAuthor;
  createdAt: number | null;
  /** True when the office has the row but not the file. */
  isMissing: boolean;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function isKind(value: unknown): value is AttachmentKind {
  return typeof value === "string" && value in KIND_VIEWS;
}

function readAuthor(value: unknown): AttachmentAuthor | null {
  if (!isRecord(value)) return null;
  if (value.kind === "person") return { kind: "person" };
  if (
    value.kind === "agent" &&
    typeof value.id === "string" &&
    typeof value.name === "string"
  ) {
    return { kind: "agent", id: value.id, name: value.name };
  }
  return null;
}

/** An attachment from its wire form, or null when it is malformed. */
export function readAttachment(value: unknown): Attachment | null {
  if (!isRecord(value)) return null;
  const author = readAuthor(value.author);
  if (
    typeof value.id !== "string" ||
    typeof value.card_id !== "string" ||
    typeof value.name !== "string" ||
    !isKind(value.kind) ||
    typeof value.size !== "number" ||
    author === null
  ) {
    return null;
  }
  return {
    id: value.id,
    cardId: value.card_id,
    name: value.name,
    kind: value.kind,
    size: value.size,
    author,
    createdAt: typeof value.created_at === "number" ? value.created_at : null,
    isMissing: value.missing === true,
  };
}

/** The attachments of a list, in the order sent; malformed ones are left out. */
export function readAttachments(value: unknown): Attachment[] {
  if (!Array.isArray(value)) return [];
  return value
    .map(readAttachment)
    .filter((attachment): attachment is Attachment => attachment !== null);
}

/** The attachments with this one: a known one is replaced in place, a new one
 * goes last (oldest first). */
export function withAttachment(
  attachments: Attachment[],
  attachment: Attachment,
): Attachment[] {
  return attachments.some((known) => known.id === attachment.id)
    ? attachments.map((known) =>
        known.id === attachment.id ? attachment : known,
      )
    : [...attachments, attachment];
}

export function withoutAttachment(
  attachments: Attachment[],
  id: string,
): Attachment[] {
  return attachments.filter((attachment) => attachment.id !== id);
}

export function viewOf(kind: AttachmentKind): AttachmentView {
  return KIND_VIEWS[kind];
}

export function kindText(kind: AttachmentKind): string {
  return KIND_TEXTS[kind];
}

/** The address of an image from its bytes, of the media type of its checked
 * kind; null for a kind that is not an image. */
export function imageAddress(
  kind: AttachmentKind,
  base64: string,
): string | null {
  const mediaType = IMAGE_MEDIA_TYPES[kind];
  return mediaType === undefined ? null : `data:${mediaType};base64,${base64}`;
}

const KIBIBYTE = 1024;
const MEBIBYTE = KIBIBYTE * KIBIBYTE;
const TENTHS = 10;

function tenthsDown(value: number): string {
  return (Math.floor(value * TENTHS) / TENTHS).toFixed(1);
}

/** A file size: whole bytes below 1 KiB, else KiB or MiB with one decimal
 * rounded down, so a size never reads larger than it is. */
export function sizeText(size: number): string {
  if (size < KIBIBYTE) return `${size} B`;
  if (size < MEBIBYTE) return `${tenthsDown(size / KIBIBYTE)} KiB`;
  return `${tenthsDown(size / MEBIBYTE)} MiB`;
}

/** What the page says of a file that was refused: the file, then the rule. */
export function refusalText(fileName: string, rule: string): string {
  return `${visibleBodyText(fileName)}: ${rule}`;
}

/** How many bytes `String.fromCharCode` takes in one call without a stack
 * overflow. */
const CHARACTER_SLICE = 0x8000;

export function base64Of(bytes: Uint8Array): string {
  let text = "";
  for (let start = 0; start < bytes.length; start += CHARACTER_SLICE) {
    text += String.fromCharCode(
      ...bytes.subarray(start, start + CHARACTER_SLICE),
    );
  }
  return btoa(text);
}

export function bytesOf(base64: string): Uint8Array {
  return Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
}
