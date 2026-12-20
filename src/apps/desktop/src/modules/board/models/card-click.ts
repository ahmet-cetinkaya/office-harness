// SPDX-License-Identifier: AGPL-3.0-or-later

/** Most pixels the pointer may move between press and release and still be a
 * click; a larger move is a drag or the start of a selection. */
export const CLICK_MOVE_LIMIT_PX = 4;

export interface PointerPlace {
  x: number;
  y: number;
}

export interface Press extends PointerPlace {
  /** True when the press started on the card itself. */
  isOnCard: boolean;
}

export interface Release extends PointerPlace {
  isOnCard: boolean;
  /** True when the target is inside the Actions button or its list. */
  isInActions: boolean;
  /** True when the browser began dragging the card since the press. */
  hasDragStarted: boolean;
}

export interface CardSelection {
  /** True when the selection holds text that lies inside the card. */
  hasTextInCard: boolean;
}

function movedPixels(press: PointerPlace, release: PointerPlace): number {
  return Math.hypot(release.x - press.x, release.y - press.y);
}

/** True when a press and a release on a card are a click that opens it (0090/FR-001). */
export function isOpeningClick(
  press: Press,
  release: Release,
  selection: CardSelection,
): boolean {
  if (!press.isOnCard || !release.isOnCard) return false;
  if (release.isInActions || release.hasDragStarted) return false;
  if (selection.hasTextInCard) return false;
  return movedPixels(press, release) <= CLICK_MOVE_LIMIT_PX;
}
