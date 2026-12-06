// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  formatShortcut,
  pressedKey,
  shortcutFromEvent,
  matchesShortcut,
  parseShortcut,
  type ShortcutEvent,
} from "./shortcut";

function keyEvent(overrides: Partial<ShortcutEvent>): ShortcutEvent {
  return {
    key: "a",
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...overrides,
  };
}

describe("parseShortcut", () => {
  test("reads modifiers and the key, ignoring case", () => {
    expect(parseShortcut("ctrl+SHIFT+K")).toEqual({
      ctrl: true,
      alt: false,
      shift: true,
      meta: false,
      key: "k",
    });
  });

  test("knows the short names Esc and Space", () => {
    expect(parseShortcut("Alt+Esc")?.key).toBe("escape");
    expect(parseShortcut("Ctrl+Space")?.key).toBe(" ");
  });

  test("reads function keys with Shift", () => {
    expect(parseShortcut("Ctrl+Shift+F12")).toEqual({
      ctrl: true,
      alt: false,
      shift: true,
      meta: false,
      key: "f12",
    });
    expect(parseShortcut("f1")?.key).toBe("f1");
  });

  test("refuses text without a key", () => {
    expect(parseShortcut("")).toBeNull();
    expect(parseShortcut("Ctrl+")).toBeNull();
  });

  test("refuses text whose last part is a modifier", () => {
    expect(parseShortcut("Ctrl")).toBeNull();
    expect(parseShortcut("Ctrl+Alt")).toBeNull();
    expect(parseShortcut("Shift+Control")).toBeNull();
    expect(parseShortcut("Meta")).toBeNull();
  });
});

describe("matchesShortcut", () => {
  const shortcut = parseShortcut("Ctrl+Shift+F12");

  test("matches the default only with its exact modifiers", () => {
    expect(shortcut).not.toBeNull();
    if (shortcut === null) return;
    const pressed = keyEvent({ key: "F12", ctrlKey: true, shiftKey: true });
    expect(matchesShortcut(shortcut, pressed)).toBe(true);
    expect(matchesShortcut(shortcut, { ...pressed, altKey: true })).toBe(false);
    expect(matchesShortcut(shortcut, { ...pressed, shiftKey: false })).toBe(
      false,
    );
    expect(matchesShortcut(shortcut, { ...pressed, key: "F11" })).toBe(false);
  });

  test("does not match other keys, including a bare Escape and Ctrl+C", () => {
    if (shortcut === null) throw new Error("the default must parse");
    expect(matchesShortcut(shortcut, keyEvent({ key: "Escape" }))).toBe(false);
    expect(
      matchesShortcut(shortcut, keyEvent({ key: "c", ctrlKey: true })),
    ).toBe(false);
  });
});

describe("layout-independent keys", () => {
  const event = (key: string, code: string, modifiers = {}) => ({
    key,
    code,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...modifiers,
  });

  test("a top-row digit is its digit with Shift or on AZERTY", () => {
    expect(pressedKey(event("!", "Digit1", { shiftKey: true }))).toBe("1");
    expect(pressedKey(event("&", "Digit1"))).toBe("1");
  });

  test("a number-pad digit is not a top-row digit", () => {
    expect(pressedKey(event("0", "Numpad0"))).toBe("numpad0");
  });

  test("a letter that Option or another script changes is its letter", () => {
    expect(pressedKey(event("\u02da", "KeyK"))).toBe("k");
    expect(pressedKey(event("\u043b", "KeyK"))).toBe("k");
  });

  test("a Latin letter follows the layout, not the physical key", () => {
    expect(pressedKey(event("k", "KeyT"))).toBe("k");
  });
});

describe("shortcut text", () => {
  test("formats in the form it parses back", () => {
    for (const text of ["Ctrl+Shift+K", "Alt+0", "Shift+F6", "Ctrl+Alt+Up"]) {
      const shortcut = parseShortcut(text);
      if (shortcut === null) throw new Error(text);
      expect(formatShortcut(shortcut, false)).toBe(text);
      expect(parseShortcut(formatShortcut(shortcut, false))).toEqual(shortcut);
    }
  });

  test("names Meta Cmd on macOS and reads Cmd as Meta", () => {
    const shortcut = parseShortcut("Cmd+K");
    expect(shortcut?.meta).toBe(true);
    if (shortcut === null) throw new Error("Cmd+K");
    expect(formatShortcut(shortcut, true)).toBe("Cmd+K");
    expect(formatShortcut(shortcut, false)).toBe("Meta+K");
  });

  test("a modifier alone names no shortcut", () => {
    const shift = {
      key: "Shift",
      ctrlKey: false,
      altKey: false,
      shiftKey: true,
      metaKey: false,
    };
    expect(shortcutFromEvent(shift)).toBeNull();
    expect(shortcutFromEvent({ ...shift, key: "K", code: "KeyK" })).toEqual({
      ctrl: false,
      alt: false,
      shift: true,
      meta: false,
      key: "k",
    });
  });
});
