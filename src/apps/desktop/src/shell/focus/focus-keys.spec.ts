// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { resolveBindings } from "../../core/shortcuts";
import { focusKeyAction } from "./focus-keys";

const BINDINGS = resolveBindings({ focus: "Ctrl+Shift+F12" }, false);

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

const outside = { isInTerminal: false, bindings: BINDINGS };
const inTerminal = { isInTerminal: true, bindings: BINDINGS };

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

  test("with the default keys Alt+0 goes to the origin", () => {
    const context = {
      isInTerminal: true,
      bindings: resolveBindings({}, false),
    };
    const key = press("0", { altKey: true });
    expect(focusKeyAction(key, context)).toEqual({ kind: "origin" });
  });
});

describe("changed region keys", () => {
  const bindings = resolveBindings({ region_next: "Ctrl+Shift+N" }, false);
  const context = { isInTerminal: false, bindings };

  test("the new keys move forward and F6 does nothing", () => {
    const key = press("N", { ctrlKey: true, shiftKey: true });
    expect(focusKeyAction(key, context)).toEqual({
      kind: "region",
      direction: 1,
    });
    expect(focusKeyAction(press("F6"), context)).toBeNull();
  });
});
