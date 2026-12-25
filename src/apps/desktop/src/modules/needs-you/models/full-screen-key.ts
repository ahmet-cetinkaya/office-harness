// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  formatShortcut,
  matchesShortcut,
  parseShortcut,
  type Shortcut,
  type ShortcutEvent,
} from "../../../core/shortcuts";

const shortcutOf = (isMac: boolean): Shortcut =>
  parseShortcut(isMac ? "Cmd+Shift+F" : "Ctrl+Shift+F") as Shortcut;

/** The keys that open a document in full screen, as text (0107/FR-014). */
export const fullScreenKeys = (isMac: boolean): string =>
  formatShortcut(shortcutOf(isMac), isMac);

export const isFullScreenKey = (
  event: ShortcutEvent,
  isMac: boolean,
): boolean => matchesShortcut(shortcutOf(isMac), event);
