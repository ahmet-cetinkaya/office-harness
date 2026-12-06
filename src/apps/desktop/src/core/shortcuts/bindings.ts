// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  defaultKeysOf,
  SHORTCUT_ACTIONS,
  type ShortcutAction,
} from "./actions";
import {
  formatShortcut,
  parseShortcut,
  sameShortcut,
  type Shortcut,
} from "./shortcut";

/** The person's changes: action id to keys text, "" for no keys. */
export type ShortcutOverrides = Readonly<Record<string, string>>;

/** One action with the keys it has now. */
export interface ShortcutBinding {
  action: ShortcutAction;
  /** The keys, or null when the action has none now. */
  shortcut: Shortcut | null;
  /** The keys as shown, "" when the action has none. */
  label: string;
  /** True when the person did not change the action's keys. */
  isDefault: boolean;
  /** The earlier action that holds the same keys, which this one lost. */
  lostTo: ShortcutAction | null;
}

function parsedDefault(action: ShortcutAction, isMac: boolean): Shortcut {
  const text = defaultKeysOf(action, isMac);
  const shortcut = parseShortcut(text);
  if (shortcut === null) throw new Error(`The default must parse: ${text}`);
  return shortcut;
}

/**
 * The keys an action asks for. A text that does not parse gives the
 * default, and the focus shortcut never goes without keys: a terminal must
 * always have a way out.
 */
function wantedShortcut(
  action: ShortcutAction,
  overrides: ShortcutOverrides,
  isMac: boolean,
): Shortcut | null {
  const text = overrides[action.id];
  if (text === undefined) return parsedDefault(action, isMac);
  if (text === "" && action.kind !== "focus") return null;
  return parseShortcut(text) ?? parsedDefault(action, isMac);
}

/**
 * Why the action has no keys while another holds them, as the person reads
 * it, or null when it has keys or the person turned it off.
 */
export function lostKeysText(binding: ShortcutBinding): string | null {
  const holder = binding.lostTo;
  if (holder === null) return null;
  return `The "${binding.action.title}" shortcut is off because "${holder.title}" uses the same keys. Change one of them in Settings, under Shortcuts.`;
}

/**
 * Every action with its keys. When two actions ask for the same keys, the
 * earlier one in `SHORTCUT_ACTIONS` keeps them and the later one has none
 * and names the earlier one, so one key press never runs two actions.
 */
export function resolveBindings(
  overrides: ShortcutOverrides,
  isMac: boolean,
): ShortcutBinding[] {
  const bindings: ShortcutBinding[] = [];
  for (const action of SHORTCUT_ACTIONS) {
    const wanted = wantedShortcut(action, overrides, isMac);
    const holder =
      wanted === null
        ? undefined
        : bindings.find(
            (binding) =>
              binding.shortcut !== null &&
              sameShortcut(binding.shortcut, wanted),
          );
    const shortcut = holder === undefined ? wanted : null;
    bindings.push({
      action,
      shortcut,
      label: shortcut === null ? "" : formatShortcut(shortcut, isMac),
      isDefault: overrides[action.id] === undefined,
      lostTo: holder?.action ?? null,
    });
  }
  return bindings;
}
