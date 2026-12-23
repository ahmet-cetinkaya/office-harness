// SPDX-License-Identifier: AGPL-3.0-or-later

// The note that a document is being drawn (0107/FR-006). The shell keeps it on
// disk, so it survives a forced end of the window.

import { invoke } from "@tauri-apps/api/core";

/** A call that fails leaves the document drawable: without a note store the
 * guard is lost, not the document. */
export async function hasDrawingNote(documentId: string): Promise<boolean> {
  try {
    return (await invoke<boolean>("has_drawing_note", { documentId })) === true;
  } catch {
    return false;
  }
}

export async function setDrawingNote(
  documentId: string,
  isDrawing: boolean,
): Promise<void> {
  try {
    await invoke("set_drawing_note", { documentId, isDrawing });
  } catch {
    // See `hasDrawingNote`.
  }
}
