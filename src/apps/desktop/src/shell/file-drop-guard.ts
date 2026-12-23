// SPDX-License-Identifier: AGPL-3.0-or-later

/** Refuses a file drag that no drop target took, so that the window never opens
 * a dropped file (0104/FR-013). */
export function refuseFileDrag(event: DragEvent): void {
  const transfer = event.dataTransfer;
  if (event.defaultPrevented || transfer === null) return;
  if (!transfer.types.includes("Files")) return;
  event.preventDefault();
  transfer.dropEffect = "none";
}
