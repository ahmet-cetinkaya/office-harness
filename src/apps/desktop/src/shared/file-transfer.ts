// SPDX-License-Identifier: AGPL-3.0-or-later

/** What the page says when a drop or a paste holds files that the app does not
 * get (0090/FR-010). */
export const NO_FILES_HANDED =
  "This system does not hand files to the app. Use Attach instead.";

/** What the page says when the app has no name of a dropped file, as when the
 * drop came before the system had named it. */
export const DROP_NOT_READ =
  "The app did not get the dropped file. Drop it again, or use Attach.";

const ADDRESS_LIST_TYPE = "text/uri-list";

/** What a drop or a paste says about its content. */
type FileTransfer = Pick<DataTransfer, "types" | "getData"> & {
  files: Pick<FileList, "length">;
};

/**
 * Whether the system withheld the files of a drop or a paste. The web view of
 * Linux then names an address list and gives an empty one, because it hides
 * the addresses of files. The list of a web link or of a picture of the page
 * holds its address. Only the drop or the paste itself can tell: while a drag
 * moves, every list reads as empty.
 */
export function isWithoutItsFiles(transfer: FileTransfer | null): boolean {
  if (transfer === null || transfer.files.length > 0) return false;
  return (
    transfer.types.includes(ADDRESS_LIST_TYPE) &&
    transfer.getData(ADDRESS_LIST_TYPE) === ""
  );
}

/** Whether a drag or a drop names an address list, as one of files on Linux
 * does and one of a link does everywhere. */
export function showsAddressList(
  transfer: Pick<DataTransfer, "types"> | null,
): boolean {
  return transfer?.types.includes(ADDRESS_LIST_TYPE) === true;
}
