// SPDX-License-Identifier: AGPL-3.0-or-later

import { dataFolderPlatform } from "../core/connection/data-folder-place";
import { isWithoutItsFiles, showsAddressList } from "$shared/file-transfer";

/** Refuses a file drag that no drop target took, so that the window never opens
 * a dropped file (0104/FR-013). */
export function refuseFileDrag(event: DragEvent): void {
  const transfer = event.dataTransfer;
  if (event.defaultPrevented || transfer === null) return;
  if (transfer.types.includes("Files")) {
    event.preventDefault();
    transfer.dropEffect = "none";
    return;
  }
  // On Linux the drag of files looks like the drag of a link until the drop,
  // and the web view sends the page only the drop of a drag that it took.
  if (dataFolderPlatform() === "linux" && showsAddressList(transfer)) {
    event.preventDefault();
  }
}

/** Refuses the drop of files that no drop target took, so that no text field
 * takes their path. A link is left to the field (0104/FR-013). */
export function refuseFileDrop(event: DragEvent): void {
  const transfer = event.dataTransfer;
  if (event.defaultPrevented || transfer === null) return;
  if (transfer.types.includes("Files") || isWithoutItsFiles(transfer)) {
    event.preventDefault();
  }
}
