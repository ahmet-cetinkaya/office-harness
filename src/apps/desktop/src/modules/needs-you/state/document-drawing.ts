// SPDX-License-Identifier: AGPL-3.0-or-later

import { CoreRequestError } from "../../../core/api";
import { htmlPreviewDocument } from "../../../shared/preview-document";
import type { ItemDocument } from "../models/item-document";

/** What the place of a document shows. */
export type DocumentView =
  | { kind: "loading" }
  /** The last drawing began and did not end; the person decides. */
  | { kind: "held" }
  | { kind: "shown"; frameDocument: string }
  | { kind: "missing" }
  | { kind: "failed" };

/** Where the window notes that a document is being drawn. */
export interface DrawingNotes {
  has(documentId: string): Promise<boolean>;
  set(documentId: string, isDrawing: boolean): Promise<void>;
}

interface Drawing {
  document: ItemDocument;
  read: (documentId: string) => Promise<string>;
  /** The frame document of a markdown text; null when it cannot be made. */
  renderMarkdown: (markdown: string) => Promise<string | null>;
  notes: DrawingNotes;
  show: (view: DocumentView) => void;
}

const NOT_FOUND = "not_found";

const failureOf = (error: unknown): DocumentView =>
  error instanceof CoreRequestError && error.code === NOT_FOUND
    ? { kind: "missing" }
    : { kind: "failed" };

/**
 * One drawing of a kept document (0107/FR-006). The note is written before the
 * frame gets content, and taken away when the frame has drawn or the window
 * itself ends the drawing; a note that stays means the window never got there.
 */
export function createDocumentDrawing({
  document,
  read,
  renderMarkdown,
  notes,
  show,
}: Drawing) {
  let isStopped = false;
  let isNoted = false;

  async function removeNote(): Promise<void> {
    if (!isNoted) return;
    isNoted = false;
    await notes.set(document.id, false);
  }

  async function prepare(): Promise<string | null> {
    const text = await read(document.id);
    if (isStopped) return null;
    return document.format === "markdown"
      ? renderMarkdown(text)
      : htmlPreviewDocument(text);
  }

  async function draw(): Promise<void> {
    show({ kind: "loading" });
    let frameDocument: string | null;
    try {
      frameDocument = await prepare();
    } catch (error) {
      if (!isStopped) show(failureOf(error));
      return;
    }
    if (isStopped) return;
    if (frameDocument === null) return show({ kind: "failed" });
    await notes.set(document.id, true);
    isNoted = true;
    if (isStopped) return removeNote();
    show({ kind: "shown", frameDocument });
  }

  return {
    async start(): Promise<void> {
      if (!(await notes.has(document.id))) return draw();
      if (!isStopped) show({ kind: "held" });
    },
    /** The person's "Show the document". */
    draw,
    drawn: removeNote,
    stop(): Promise<void> {
      isStopped = true;
      return removeNote();
    },
  };
}
