// SPDX-License-Identifier: AGPL-3.0-or-later

import { matchesShortcut, type Shortcut } from "../../core/shortcuts";
import type { Direction } from "./region-order";

/** What a key press asks of the focus, or nothing. */
export type FocusKeyAction =
  { kind: "region"; direction: Direction } | { kind: "origin" };

export interface FocusKeyContext {
  /** True while keyboard focus is in a terminal. */
  isInTerminal: boolean;
  focusShortcut: Shortcut | null;
}

type KeyEvent = Pick<
  KeyboardEvent,
  "key" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey"
>;

const REGION_KEY = "F6";

/**
 * In a terminal only the focus shortcut is the window's key: it moves focus
 * to the origin. Elsewhere F6 and Shift+F6 move between the regions. Every
 * other key, F6 included while a terminal has focus, is not ours (0033/PB-1).
 */
export function focusKeyAction(
  event: KeyEvent,
  context: FocusKeyContext,
): FocusKeyAction | null {
  if (context.isInTerminal) {
    const { focusShortcut } = context;
    const isFocusShortcut =
      focusShortcut !== null && matchesShortcut(focusShortcut, event);
    return isFocusShortcut ? { kind: "origin" } : null;
  }
  const hasOtherModifier = event.ctrlKey || event.altKey || event.metaKey;
  if (event.key !== REGION_KEY || hasOtherModifier) return null;
  return { kind: "region", direction: event.shiftKey ? -1 : 1 };
}
