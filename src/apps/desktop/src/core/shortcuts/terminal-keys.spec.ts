// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  parseShortcut,
  shortcutProblem,
  terminalKeyAction,
  type ShortcutEvent,
  type TerminalKeyAction,
} from "./index";

function pressed(text: string): ShortcutEvent {
  const shortcut = parseShortcut(text);
  if (shortcut === null) throw new Error(`must parse: ${text}`);
  return {
    key: shortcut.key,
    ctrlKey: shortcut.ctrl,
    altKey: shortcut.alt,
    shiftKey: shortcut.shift,
    metaKey: shortcut.meta,
  };
}

const send = (sequence: string): TerminalKeyAction => ({
  kind: "send",
  sequence,
});
const select = (move: string): TerminalKeyAction =>
  ({ kind: "select", move }) as TerminalKeyAction;

const SELECTION_ROWS: [string, TerminalKeyAction][] = [
  ["Shift+Left", select("left")],
  ["Shift+Right", select("right")],
  ["Shift+Up", select("up")],
  ["Shift+Down", select("down")],
  ["Shift+Home", select("line_start")],
  ["Shift+End", select("line_end")],
];

describe("terminal keys on Linux and Windows", () => {
  test.each<[string, TerminalKeyAction]>([
    ["Ctrl+Left", send("\x1b[1;5D")],
    ["Ctrl+Right", send("\x1b[1;5C")],
    ["Ctrl+Backspace", send("\x17")],
    ["Ctrl+Delete", send("\x1bd")],
    ...SELECTION_ROWS,
    ["Ctrl+Shift+Left", select("word_left")],
    ["Ctrl+Shift+Right", select("word_right")],
    ["Ctrl+Shift+C", { kind: "copy" }],
    ["Ctrl+Shift+V", { kind: "paste" }],
    ["Ctrl+Shift+A", { kind: "select_all" }],
  ])("%s", (keys, action) => {
    expect(terminalKeyAction(pressed(keys), false)).toEqual(action);
  });
});

describe("terminal keys on macOS", () => {
  test.each<[string, TerminalKeyAction]>([
    ["Alt+Left", send("\x1bb")],
    ["Alt+Right", send("\x1bf")],
    ["Alt+Backspace", send("\x17")],
    ["Alt+Delete", send("\x1bd")],
    ["Cmd+Left", send("\x01")],
    ["Cmd+Right", send("\x05")],
    ["Cmd+Backspace", send("\x15")],
    ...SELECTION_ROWS,
    ["Alt+Shift+Left", select("word_left")],
    ["Alt+Shift+Right", select("word_right")],
    ["Cmd+Shift+Left", select("line_start")],
    ["Cmd+Shift+Right", select("line_end")],
    ["Cmd+C", { kind: "copy" }],
    ["Cmd+V", { kind: "paste" }],
    ["Cmd+A", { kind: "select_all" }],
  ])("%s", (keys, action) => {
    expect(terminalKeyAction(pressed(keys), true)).toEqual(action);
  });
});

describe("keys the table does not name", () => {
  test.each([
    ["Home", false],
    ["End", false],
    ["Ctrl+C", false],
    ["Ctrl+A", false],
    ["Ctrl+Shift+C", true],
    ["Cmd+C", false],
    ["Backspace", false],
    ["Left", true],
    ["Alt+Left", false],
  ] as const)("%s (macOS %p) goes to xterm.js", (keys, isMac) => {
    expect(terminalKeyAction(pressed(keys), isMac)).toBeNull();
  });

  test("a letter key keeps its letter when the layout types another character", () => {
    const event = { ...pressed("Ctrl+Shift+C"), key: "Ç", code: "KeyC" };
    expect(terminalKeyAction(event, false)).toEqual({ kind: "copy" });
  });
});

describe("terminal keys are no app shortcut", () => {
  test.each([
    ["Ctrl+Shift+A", false],
    ["Ctrl+Shift+Left", false],
    ["Ctrl+Backspace", false],
    ["Cmd+A", true],
    ["Cmd+Left", true],
    ["Alt+Shift+Right", true],
  ] as const)("%s (macOS %p) is refused", (keys, isMac) => {
    const shortcut = parseShortcut(keys);
    if (shortcut === null) throw new Error(keys);
    expect(shortcutProblem(shortcut, isMac)).toBe(
      `${keys} edits or selects text in the terminal.`,
    );
  });
});
