// SPDX-License-Identifier: AGPL-3.0-or-later

/** The part of an element that the guard reads. */
export interface MenuTarget {
  tagName?: string;
  isContentEditable?: boolean;
}

/** The part of a text selection that the guard reads. */
export interface MenuSelection {
  isCollapsed: boolean;
  toString(): string;
  containsNode(node: MenuTarget, allowPartialContainment: boolean): boolean;
}

const TEXT_FIELD_TAGS: ReadonlySet<string> = new Set(["INPUT", "TEXTAREA"]);

function isTextField(target: MenuTarget | null): boolean {
  if (target === null) return false;
  if (target.isContentEditable === true) return true;
  return TEXT_FIELD_TAGS.has(target.tagName?.toUpperCase() ?? "");
}

function isInsideSelection(
  target: MenuTarget | null,
  selection: MenuSelection | null,
): boolean {
  if (target === null || selection === null || selection.isCollapsed) {
    return false;
  }
  return selection.toString() !== "" && selection.containsNode(target, true);
}

/**
 * True when the browser's own menu may show (0075/D7): on a text field, or on
 * a click inside a non-empty text selection. Everywhere else the app owns the
 * secondary click.
 */
export function isDefaultMenuAllowed(
  target: MenuTarget | null,
  selection: MenuSelection | null,
): boolean {
  return isTextField(target) || isInsideSelection(target, selection);
}
