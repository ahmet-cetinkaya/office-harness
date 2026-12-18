// SPDX-License-Identifier: AGPL-3.0-or-later

import { isPointInRect, type PointerRect } from "./pointer-anchor";

/** The part of an element that the guard reads. */
export interface MenuTarget {
  tagName?: string;
  isContentEditable?: boolean;
}

/** The part of a selected range that the guard reads. */
export interface MenuRange {
  getClientRects(): ArrayLike<PointerRect>;
}

/** The part of a text selection that the guard reads. */
export interface MenuSelection {
  isCollapsed: boolean;
  rangeCount: number;
  toString(): string;
  getRangeAt(index: number): MenuRange;
}

/** Where the secondary click happened, in client coordinates. */
export interface MenuPoint {
  x: number;
  y: number;
}

const TEXT_FIELD_TAGS: ReadonlySet<string> = new Set(["INPUT", "TEXTAREA"]);

function isTextField(target: MenuTarget | null): boolean {
  if (target === null) return false;
  if (target.isContentEditable === true) return true;
  return TEXT_FIELD_TAGS.has(target.tagName?.toUpperCase() ?? "");
}

// The selected text's own boxes decide, not `containsNode`: that call is true
// for every ancestor of the selection, so a click on empty space around the
// text would show the page's menu.
function isOnSelectedText(
  point: MenuPoint,
  selection: MenuSelection | null,
): boolean {
  if (selection === null || selection.isCollapsed) return false;
  if (selection.toString() === "") return false;
  for (let index = 0; index < selection.rangeCount; index += 1) {
    const rects = Array.from(selection.getRangeAt(index).getClientRects());
    if (rects.some((rect) => isPointInRect(point, rect))) return true;
  }
  return false;
}

/**
 * True when the browser's own menu may show (0075/D7): on a text field, or on
 * a click inside a non-empty text selection. Everywhere else the app owns the
 * secondary click.
 */
export function isDefaultMenuAllowed(
  target: MenuTarget | null,
  selection: MenuSelection | null,
  point: MenuPoint,
): boolean {
  if (target === null) return false;
  return isTextField(target) || isOnSelectedText(point, selection);
}
