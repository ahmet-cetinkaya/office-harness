// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  formatShortcut,
  parseShortcut,
  sameShortcut,
  type Shortcut,
} from "./shortcut";
import { isTerminalEditKey } from "./terminal-keys";

const FUNCTION_KEY = /^f([1-9]|1\d|2[0-4])$/;
const SINGLE_CHARACTER = /^.$/u;
const LETTER = /^[a-z]$/;
/** Keys that screen readers use as their own modifier. */
const SCREEN_READER_KEYS = ["insert", "capslock"];
/** Ctrl+Shift letters that terminals and input methods keep: copy, paste, Unicode input. */
const TERMINAL_CTRL_SHIFT_LETTERS = ["c", "v", "u"];

/**
 * Keys that an operating system, a desktop, or a screen reader takes before
 * the app sees them, on the OS where they apply.
 */
const SYSTEM_KEYS: { mac: readonly string[]; other: readonly string[] } = {
  mac: [
    "Cmd+Q",
    "Cmd+W",
    "Cmd+H",
    "Cmd+Alt+H",
    "Cmd+M",
    "Cmd+Tab",
    "Cmd+Space",
    "Cmd+Shift+3",
    "Cmd+Shift+4",
    "Cmd+Shift+5",
    "Cmd+Alt+Escape",
    "Cmd+F5",
    "Cmd+Ctrl+Q",
    "Cmd+Ctrl+F",
    "Cmd+Ctrl+Space",
  ],
  other: [
    "Alt+Tab",
    "Alt+Shift+Tab",
    "Alt+F4",
    "Alt+Space",
    "Ctrl+Alt+Delete",
    "Ctrl+Shift+Escape",
    "Ctrl+Escape",
    "Ctrl+Alt+T",
    "Ctrl+Alt+L",
    "Ctrl+Alt+N",
    "Ctrl+Alt+Up",
    "Ctrl+Alt+Down",
    "Ctrl+Alt+Left",
    "Ctrl+Alt+Right",
  ],
};

function isSystemKey(shortcut: Shortcut, isMac: boolean): boolean {
  const list = isMac ? SYSTEM_KEYS.mac : SYSTEM_KEYS.other;
  return list.some((text) => {
    const system = parseShortcut(text);
    return system !== null && sameShortcut(system, shortcut);
  });
}

function typesCharacter(shortcut: Shortcut): boolean {
  return !shortcut.ctrl && !shortcut.alt && !shortcut.meta;
}

/** Ctrl with a character and nothing else is a control code a CLI reads. */
function isTerminalControlKey(shortcut: Shortcut): boolean {
  if (!shortcut.ctrl || shortcut.alt || shortcut.meta) return false;
  if (shortcut.shift) return TERMINAL_CTRL_SHIFT_LETTERS.includes(shortcut.key);
  return SINGLE_CHARACTER.test(shortcut.key);
}

/** Alt with a letter and no Ctrl is a word command for a CLI, or a typed character on macOS. */
function isTerminalAltLetter(shortcut: Shortcut): boolean {
  return (
    shortcut.alt &&
    !shortcut.ctrl &&
    !shortcut.meta &&
    LETTER.test(shortcut.key)
  );
}

/**
 * Why the keys cannot be an app shortcut, or null when they can. App keys
 * also leave a focused terminal, so they must not take what a CLI reads,
 * what the OS or a desktop takes, or a screen reader key.
 */
export function shortcutProblem(
  shortcut: Shortcut,
  isMac: boolean,
): string | null {
  const keys = formatShortcut(shortcut, isMac);
  if (SCREEN_READER_KEYS.includes(shortcut.key)) {
    return `${keys} uses a key that screen readers keep for themselves.`;
  }
  if (isTerminalEditKey(shortcut, isMac)) {
    return `${keys} edits or selects text in the terminal.`;
  }
  const isFunctionKey = FUNCTION_KEY.test(shortcut.key);
  if (typesCharacter(shortcut) && !isFunctionKey) {
    const modifiers = isMac ? "Ctrl, Alt, or Cmd" : "Ctrl or Alt";
    return `${keys} types or edits text. Hold ${modifiers} with it, or use an F-key.`;
  }
  if (isTerminalControlKey(shortcut)) {
    return `${keys} is a terminal key that CLIs read. Add Shift, or use another key.`;
  }
  if (isTerminalAltLetter(shortcut)) {
    return `${keys} is a word command that CLIs read. Use Ctrl+Shift with the letter instead.`;
  }
  if (shortcut.meta && !isMac) {
    return `${keys} belongs to the desktop on this system.`;
  }
  if (
    !isMac &&
    shortcut.ctrl &&
    shortcut.alt &&
    SINGLE_CHARACTER.test(shortcut.key)
  ) {
    return `${keys} is how AltGr types characters on many keyboards.`;
  }
  if (!isMac && shortcut.ctrl && shortcut.alt && isFunctionKey) {
    return `${keys} switches the system console on Linux.`;
  }
  if (isSystemKey(shortcut, isMac)) {
    return `${keys} is taken by the system before the app sees it.`;
  }
  return null;
}
