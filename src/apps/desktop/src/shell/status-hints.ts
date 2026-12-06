// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ShortcutBinding, ShortcutKind } from "../core/shortcuts";

export interface StatusHint {
  keys: string;
  action: string;
}

/**
 * The two shortcuts the status bar names, so it fits one line; Settings
 * lists every shortcut.
 */
const HINTED_KINDS: readonly ShortcutKind[] = ["jump", "switcher"];

/**
 * The status bar's shortcut hints, with the keys they have now
 * (0031/FR-006). An action without keys, turned off or lost to another
 * action, gets no hint.
 */
export function statusHints(
  bindings: readonly ShortcutBinding[],
): StatusHint[] {
  return HINTED_KINDS.flatMap((kind) =>
    bindings
      .filter(
        (binding) => binding.action.kind === kind && binding.shortcut !== null,
      )
      .map((binding) => ({
        keys: binding.label,
        action: binding.action.title,
      })),
  );
}
