// SPDX-License-Identifier: AGPL-3.0-or-later

export {
  defaultKeysOf,
  SHORTCUT_ACTIONS,
  shortcutAction,
  type ShortcutAction,
  type ShortcutKind,
} from "./actions";
export {
  bindingOf,
  isBoundShortcut,
  pressedAppShortcut,
  pressesKind,
} from "./app-shortcuts";
export {
  lostKeysText,
  resolveBindings,
  type ShortcutBinding,
  type ShortcutOverrides,
} from "./bindings";
export { shortcutProblem } from "./problems";
export {
  formatShortcut,
  matchesShortcut,
  parseShortcut,
  pressedKey,
  sameShortcut,
  shortcutFromEvent,
  type Shortcut,
  type ShortcutEvent,
} from "./shortcut";
export {
  isTerminalEditKey,
  terminalKeyAction,
  type SelectionMove,
  type TerminalKeyAction,
} from "./terminal-keys";
export {
  applyOverrides,
  currentBindings,
  isMacPlatform,
  loadShortcuts,
  saveOverrides,
  shortcutState,
  type ShortcutState,
} from "./shortcut-store";
