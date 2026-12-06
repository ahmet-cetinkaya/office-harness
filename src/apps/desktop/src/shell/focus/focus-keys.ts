// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  matchesShortcut,
  pressesKind,
  type ShortcutBinding,
  type ShortcutEvent,
} from "../../core/shortcuts";
import type { Direction } from "./region-order";

/** What a key press asks of the focus, or nothing. */
export type FocusKeyAction =
  { kind: "region"; direction: Direction } | { kind: "origin" };

export interface FocusKeyContext {
  /** True while keyboard focus is in a terminal. */
  isInTerminal: boolean;
  bindings: readonly ShortcutBinding[];
}

/**
 * In a terminal only the focus shortcut is the window's key: it moves focus
 * to the origin. Elsewhere the region keys (F6 and Shift+F6 by default) move
 * between the regions. Every other key, the region keys included while a
 * terminal has focus, is not ours (0033/PB-1).
 */
export function focusKeyAction(
  event: ShortcutEvent,
  context: FocusKeyContext,
): FocusKeyAction | null {
  const { bindings } = context;
  if (context.isInTerminal) {
    return pressesKind(event, "focus", bindings) ? { kind: "origin" } : null;
  }
  const pressed = bindings.find(
    (binding) =>
      binding.shortcut !== null && matchesShortcut(binding.shortcut, event),
  );
  if (pressed?.action.kind !== "region") return null;
  return { kind: "region", direction: pressed.action.position === -1 ? -1 : 1 };
}
