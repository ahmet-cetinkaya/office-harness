// SPDX-License-Identifier: AGPL-3.0-or-later

/** What the page says when a drop or a paste holds files that the app does not
 * get (0090/FR-010). */
export const NO_FILES_HANDED =
  "This system does not hand dropped files to the app. Use Attach instead.";

/** What a drop or a paste says about its content. */
type FileTransfer = Pick<DataTransfer, "types"> & {
  files: Pick<FileList, "length">;
};

/**
 * Whether the system named files and handed over none of them, as the web view
 * of Linux does. A picture that is dragged inside the page can name files too;
 * it also holds HTML, which files from outside never do.
 */
export function isWithoutItsFiles(transfer: FileTransfer | null): boolean {
  if (transfer === null || transfer.files.length > 0) return false;
  return (
    transfer.types.includes("Files") && !transfer.types.includes("text/html")
  );
}
