// SPDX-License-Identifier: AGPL-3.0-or-later

import type { ShortcutAction, ShortcutKind } from "./actions";
import type { ShortcutBinding } from "./bindings";
import { matchesShortcut, type ShortcutEvent } from "./shortcut";
import { currentBindings } from "./shortcut-store";

/** The binding whose keys the event presses, or undefined. */
function pressedBinding(
  event: ShortcutEvent,
  bindings: readonly ShortcutBinding[],
): ShortcutBinding | undefined {
  return bindings.find(
    (binding) =>
      binding.shortcut !== null && matchesShortcut(binding.shortcut, event),
  );
}

/**
 * The panel action the event presses: an agent, the switcher, the jump, or
 * the office hold, which all also leave a focused terminal. Null for any
 * other key, the focus and region keys included.
 */
export function pressedAppShortcut(
  event: ShortcutEvent,
  bindings: readonly ShortcutBinding[] = currentBindings(),
): ShortcutAction | null {
  const action = pressedBinding(event, bindings)?.action;
  if (action === undefined) return null;
  if (action.kind === "focus" || action.kind === "region") return null;
  return action;
}

/** True when the event presses the keys of any app shortcut. */
export function isBoundShortcut(
  event: ShortcutEvent,
  bindings: readonly ShortcutBinding[] = currentBindings(),
): boolean {
  return pressedBinding(event, bindings) !== undefined;
}

/** True when the event presses the action kind's keys. */
export function pressesKind(
  event: ShortcutEvent,
  kind: ShortcutKind,
  bindings: readonly ShortcutBinding[] = currentBindings(),
): boolean {
  return pressedBinding(event, bindings)?.action.kind === kind;
}

/** The binding of the action with this id; every action has one. */
export function bindingOf(
  id: string,
  bindings: readonly ShortcutBinding[] = currentBindings(),
): ShortcutBinding | undefined {
  return bindings.find((binding) => binding.action.id === id);
}
