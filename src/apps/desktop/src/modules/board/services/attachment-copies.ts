// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  openAttachmentCopy,
  saveAttachmentCopy,
  toCoreRequestError,
} from "../../../core/api";

/** What the page shows after a copy was asked for. A closed save dialog is a
 * result with no saved name, not a failure. */
export type CopyResult =
  | { readonly isDone: true; readonly savedName: string | null }
  | { readonly isDone: false; readonly message: string };

/**
 * The two ways to take a copy of an attachment out of the office: a PDF opens
 * from a private copy that the core makes, and any attachment saves where the
 * person picks. The core decides every path (0090/D14).
 */
export function createAttachmentCopies(
  open: (bytes: Uint8Array) => Promise<void> = openAttachmentCopy,
  save: (
    attachmentId: string,
    fileName: string,
  ) => Promise<string | null> = saveAttachmentCopy,
) {
  async function attempt(
    work: () => Promise<string | null>,
  ): Promise<CopyResult> {
    try {
      return { isDone: true, savedName: await work() };
    } catch (rejection) {
      return { isDone: false, message: toCoreRequestError(rejection).message };
    }
  }

  return {
    openPdf: (bytes: Uint8Array): Promise<CopyResult> =>
      attempt(async () => {
        await open(bytes);
        return null;
      }),
    save: (attachmentId: string, fileName: string): Promise<CopyResult> =>
      attempt(() => save(attachmentId, fileName)),
  };
}
