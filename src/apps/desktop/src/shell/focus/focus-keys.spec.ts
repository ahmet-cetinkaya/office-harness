// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { parseShortcut } from "../../core/shortcuts";
import { focusKeyAction } from "./focus-keys";

const FOCUS_SHORTCUT = parseShortcut("Ctrl+Shift+F12");

const press = (
  key: string,
  modifiers: Partial<Record<string, boolean>> = {},
) => ({
  key,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
  ...modifiers,
});

const outside = { isInTerminal: false, focusShortcut: FOCUS_SHORTCUT };
const inTerminal = { isInTerminal: true, focusShortcut: FOCUS_SHORTCUT };

describe("outside a terminal", () => {
  test("F6 moves forward and Shift+F6 backward", () => {
    expect(focusKeyAction(press("F6"), outside)).toEqual({
      kind: "region",
      direction: 1,
    });
    expect(focusKeyAction(press("F6", { shiftKey: true }), outside)).toEqual({
      kind: "region",
      direction: -1,
    });
  });

  test("F6 with Ctrl, Alt, or Meta is not ours", () => {
    expect(focusKeyAction(press("F6", { ctrlKey: true }), outside)).toBeNull();
    expect(focusKeyAction(press("F6", { altKey: true }), outside)).toBeNull();
    expect(focusKeyAction(press("F6", { metaKey: true }), outside)).toBeNull();
  });

  test("the focus shortcut does nothing outside a terminal", () => {
    const key = press("F12", { ctrlKey: true, shiftKey: true });
    expect(focusKeyAction(key, outside)).toBeNull();
  });
});

describe("in a terminal", () => {
  test("the focus shortcut goes to the origin", () => {
    const key = press("F12", { ctrlKey: true, shiftKey: true });
    expect(focusKeyAction(key, inTerminal)).toEqual({ kind: "origin" });
  });

  test.each(["F6", "ArrowLeft", "ArrowRight", "Escape", "Tab", "Home", "End"])(
    "%s reaches the CLI",
    (key) => {
      expect(focusKeyAction(press(key), inTerminal)).toBeNull();
    },
  );

  test("Shift+F6 reaches the CLI", () => {
    expect(
      focusKeyAction(press("F6", { shiftKey: true }), inTerminal),
    ).toBeNull();
  });

  test("without a loaded focus shortcut no key leaves the terminal", () => {
    const key = press("F12", { ctrlKey: true, shiftKey: true });
    const context = { isInTerminal: true, focusShortcut: null };
    expect(focusKeyAction(key, context)).toBeNull();
  });
});
