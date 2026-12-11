// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  matchesShortcut,
  parseShortcut,
  sameShortcut,
  type Shortcut,
  type ShortcutEvent,
} from "./shortcut";

/** How the keyboard selection moves its free end (0038/FR-005). */
export type SelectionMove =
  | "left"
  | "right"
  | "up"
  | "down"
  | "word_left"
  | "word_right"
  | "line_start"
  | "line_end";

/**
 * What a text-edit key does in the terminal (0038, Keys): send a sequence
 * that line editors bind to the edit, or an action of the view itself.
 */
export type TerminalKeyAction =
  | { kind: "send"; sequence: string }
  | { kind: "select"; move: SelectionMove }
  | { kind: "copy" }
  | { kind: "paste" }
  | { kind: "select_all" };

interface TerminalKey {
  keys: string;
  action: TerminalKeyAction;
}

interface ParsedTerminalKey {
  shortcut: Shortcut;
  action: TerminalKeyAction;
}

const ESC = "\x1b";
/** readline unix-word-rubout: delete the word before the cursor. */
const DELETE_WORD_BEFORE = "\x17";
/** readline kill-word: delete the word after the cursor. */
const DELETE_WORD_AFTER = `${ESC}d`;
const LINE_START = "\x01";
const LINE_END = "\x05";
/** readline unix-line-discard: delete from the line start to the cursor. */
const DELETE_TO_LINE_START = "\x15";

const send = (sequence: string): TerminalKeyAction => ({
  kind: "send",
  sequence,
});
const select = (move: SelectionMove): TerminalKeyAction => ({
  kind: "select",
  move,
});

const SELECTION_KEYS: TerminalKey[] = [
  { keys: "Shift+Left", action: select("left") },
  { keys: "Shift+Right", action: select("right") },
  { keys: "Shift+Up", action: select("up") },
  { keys: "Shift+Down", action: select("down") },
  { keys: "Shift+Home", action: select("line_start") },
  { keys: "Shift+End", action: select("line_end") },
];

const OTHER_KEYS: TerminalKey[] = [
  // The xterm.js sequences, named so the app keeps them off its shortcuts.
  { keys: "Ctrl+Left", action: send(`${ESC}[1;5D`) },
  { keys: "Ctrl+Right", action: send(`${ESC}[1;5C`) },
  { keys: "Ctrl+Backspace", action: send(DELETE_WORD_BEFORE) },
  { keys: "Ctrl+Delete", action: send(DELETE_WORD_AFTER) },
  ...SELECTION_KEYS,
  { keys: "Ctrl+Shift+Left", action: select("word_left") },
  { keys: "Ctrl+Shift+Right", action: select("word_right") },
  { keys: "Ctrl+Shift+C", action: { kind: "copy" } },
  { keys: "Ctrl+Shift+V", action: { kind: "paste" } },
  { keys: "Ctrl+Shift+A", action: { kind: "select_all" } },
];

const MAC_KEYS: TerminalKey[] = [
  { keys: "Alt+Left", action: send(`${ESC}b`) },
  { keys: "Alt+Right", action: send(`${ESC}f`) },
  { keys: "Alt+Backspace", action: send(DELETE_WORD_BEFORE) },
  { keys: "Alt+Delete", action: send(DELETE_WORD_AFTER) },
  { keys: "Cmd+Left", action: send(LINE_START) },
  { keys: "Cmd+Right", action: send(LINE_END) },
  { keys: "Cmd+Backspace", action: send(DELETE_TO_LINE_START) },
  ...SELECTION_KEYS,
  { keys: "Alt+Shift+Left", action: select("word_left") },
  { keys: "Alt+Shift+Right", action: select("word_right") },
  { keys: "Cmd+Shift+Left", action: select("line_start") },
  { keys: "Cmd+Shift+Right", action: select("line_end") },
  { keys: "Cmd+C", action: { kind: "copy" } },
  { keys: "Cmd+V", action: { kind: "paste" } },
  { keys: "Cmd+A", action: { kind: "select_all" } },
];

function parsed(table: TerminalKey[]): ParsedTerminalKey[] {
  return table.map(({ keys, action }) => {
    const shortcut = parseShortcut(keys);
    if (shortcut === null) throw new Error(`Unreadable terminal key ${keys}`);
    return { shortcut, action };
  });
}

const PARSED_OTHER_KEYS = parsed(OTHER_KEYS);
const PARSED_MAC_KEYS = parsed(MAC_KEYS);

function tableFor(isMac: boolean): ParsedTerminalKey[] {
  return isMac ? PARSED_MAC_KEYS : PARSED_OTHER_KEYS;
}

/** What the pressed keys do in the terminal, or null for xterm.js to handle. */
export function terminalKeyAction(
  event: ShortcutEvent,
  isMac: boolean,
): TerminalKeyAction | null {
  return (
    tableFor(isMac).find(({ shortcut }) => matchesShortcut(shortcut, event))
      ?.action ?? null
  );
}

/** True when the terminal uses the keys for text editing (0038/FR-008). */
export function isTerminalEditKey(shortcut: Shortcut, isMac: boolean): boolean {
  return tableFor(isMac).some((entry) =>
    sameShortcut(entry.shortcut, shortcut),
  );
}
