// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  defaultKeysOf,
  formatShortcut,
  parseShortcut,
  sameShortcut,
  shortcutAction,
  shortcutProblem,
  type Shortcut,
  type ShortcutBinding,
  type ShortcutOverrides,
} from "../../../core/shortcuts";

/** The changes to store, or why the change cannot be made. */
export type ShortcutChange =
  | { kind: "change"; overrides: ShortcutOverrides; text: string }
  | { kind: "refused"; problem: string };

const FOCUS_ACTION_ID = "focus";

function refused(problem: string): ShortcutChange {
  return { kind: "refused", problem };
}

/** The other action that has these keys now, if any. */
function holderOf(
  shortcut: Shortcut,
  actionId: string,
  bindings: readonly ShortcutBinding[],
): ShortcutBinding | undefined {
  return bindings.find(
    (binding) =>
      binding.action.id !== actionId &&
      binding.shortcut !== null &&
      sameShortcut(binding.shortcut, shortcut),
  );
}

/**
 * Gives the action new keys. Keys that a CLI, the system, or a screen reader
 * needs are refused, and so are keys another action has now: the person
 * frees them there first, so no change takes keys away silently.
 */
export function changeKeys(
  actionId: string,
  shortcut: Shortcut,
  bindings: readonly ShortcutBinding[],
  overrides: ShortcutOverrides,
  isMac: boolean,
): ShortcutChange {
  const keys = formatShortcut(shortcut, isMac);
  const problem = shortcutProblem(shortcut, isMac);
  if (problem !== null) return refused(problem);
  const holder = holderOf(shortcut, actionId, bindings);
  if (holder !== undefined) {
    return refused(`${keys} is already used by "${holder.action.title}".`);
  }
  return {
    kind: "change",
    overrides: { ...overrides, [actionId]: keys },
    text: keys,
  };
}

/** Gives the action its default keys back, unless another action has them now. */
export function resetKeys(
  actionId: string,
  bindings: readonly ShortcutBinding[],
  overrides: ShortcutOverrides,
  isMac: boolean,
): ShortcutChange {
  const action = shortcutAction(actionId);
  if (action === undefined) return refused("This shortcut does not exist.");
  const keys = defaultKeysOf(action, isMac);
  const shortcut = parseShortcut(keys);
  if (shortcut === null) return refused("This shortcut has no default.");
  const holder = holderOf(shortcut, actionId, bindings);
  if (holder !== undefined) {
    return refused(
      `The default ${keys} is used by "${holder.action.title}" now. Change that shortcut first.`,
    );
  }
  const rest = { ...overrides };
  delete rest[actionId];
  return {
    kind: "change",
    overrides: rest,
    text: formatShortcut(shortcut, isMac),
  };
}

/** Takes the keys away from the action; the focus shortcut always keeps keys. */
export function turnOff(
  actionId: string,
  overrides: ShortcutOverrides,
): ShortcutChange {
  if (actionId === FOCUS_ACTION_ID) {
    return refused(
      "The terminal always needs a way out, so this shortcut keeps its keys.",
    );
  }
  return {
    kind: "change",
    overrides: { ...overrides, [actionId]: "" },
    text: "",
  };
}

/** The summary of the shortcut list, which names how many the person changed (0049). */
export function shortcutsSummary(bindings: readonly ShortcutBinding[]): string {
  const changedCount = bindings.filter((binding) => !binding.isDefault).length;
  if (changedCount === 0) return "Show all shortcuts, none changed";
  return `Show all shortcuts, ${changedCount} changed`;
}
