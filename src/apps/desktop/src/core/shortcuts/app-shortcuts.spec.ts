// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  bindingOf,
  defaultKeysOf,
  isBoundShortcut,
  parseShortcut,
  pressedAppShortcut,
  resolveBindings,
  SHORTCUT_ACTIONS,
  shortcutProblem,
  type ShortcutEvent,
} from "./index";
import { readOverrides, withLegacyFocus } from "./shortcut-store";

const PLATFORMS = [
  { name: "macOS", isMac: true },
  { name: "Linux and Windows", isMac: false },
];

function pressed(text: string): ShortcutEvent {
  const shortcut = parseShortcut(text);
  if (shortcut === null) throw new Error(`must parse: ${text}`);
  return {
    key: shortcut.key.toUpperCase(),
    ctrlKey: shortcut.ctrl,
    altKey: shortcut.alt,
    shiftKey: shortcut.shift,
    metaKey: shortcut.meta,
  };
}

describe("the default keys", () => {
  test.each(PLATFORMS)(
    "on $name each action has its own keys, and every key is allowed",
    ({ isMac }) => {
      const bindings = resolveBindings({}, isMac);
      expect(bindings.every((binding) => binding.lostTo === null)).toBe(true);
      for (const action of SHORTCUT_ACTIONS) {
        const shortcut = parseShortcut(defaultKeysOf(action, isMac));
        if (shortcut === null) throw new Error(action.id);
        expect(shortcutProblem(shortcut, isMac)).toBeNull();
      }
    },
  );

  test("Linux and Windows use Alt+0 to leave the terminal and Ctrl+Shift for the rest", () => {
    const labels = resolveBindings({}, false).map((binding) => binding.label);
    expect(labels).toEqual([
      "Alt+0",
      "F6",
      "Shift+F6",
      "Ctrl+Shift+K",
      "Ctrl+Shift+J",
      "Ctrl+Shift+H",
    ]);
  });

  test("macOS uses Cmd, which never reaches a terminal", () => {
    const labels = resolveBindings({}, true).map((binding) => binding.label);
    expect(labels).toContain("Cmd+0");
    // Cmd+9 was the last agent position key; no position key remains (0040/SC-013).
    expect(labels).not.toContain("Cmd+9");
    expect(labels).toContain("Cmd+K");
    expect(labels).toContain("Cmd+J");
    expect(labels).toContain("Cmd+Shift+H");
  });
});

describe("pressedAppShortcut", () => {
  const bindings = resolveBindings({}, false);

  test("finds the switcher, jump, and hold keys", () => {
    expect(pressedAppShortcut(pressed("Ctrl+Shift+K"), bindings)?.kind).toBe(
      "switcher",
    );
    expect(pressedAppShortcut(pressed("Ctrl+Shift+J"), bindings)?.kind).toBe(
      "jump",
    );
    expect(pressedAppShortcut(pressed("Ctrl+Shift+H"), bindings)?.kind).toBe(
      "office_hold",
    );
  });

  test("leaves the focus and region keys and other keys alone", () => {
    for (const text of [
      "Alt+0",
      "F6",
      "Shift+F6",
      "Ctrl+C",
      "Ctrl+Shift+F1",
      "Alt+3",
    ]) {
      expect(pressedAppShortcut(pressed(text), bindings)).toBeNull();
    }
  });

  test("follows changed keys, and the old keys do nothing", () => {
    const changed = resolveBindings({ switcher: "Ctrl+Shift+P" }, false);
    expect(pressedAppShortcut(pressed("Ctrl+Shift+P"), changed)?.kind).toBe(
      "switcher",
    );
    expect(pressedAppShortcut(pressed("Ctrl+Shift+K"), changed)).toBeNull();
  });
});

describe("isBoundShortcut", () => {
  const tabMove: ShortcutEvent = {
    key: "ArrowLeft",
    ctrlKey: true,
    altKey: false,
    shiftKey: true,
    metaKey: false,
  };

  test("finds any action's keys, the focus key included", () => {
    const bindings = resolveBindings({}, false);
    expect(isBoundShortcut(pressed("Alt+0"), bindings)).toBe(true);
    expect(isBoundShortcut(pressed("Ctrl+Shift+K"), bindings)).toBe(true);
    expect(isBoundShortcut(tabMove, bindings)).toBe(false);
  });

  test("finds the tab move keys once a person binds them (0082)", () => {
    const changed = resolveBindings({ switcher: "Ctrl+Shift+Left" }, false);
    expect(isBoundShortcut(tabMove, changed)).toBe(true);
  });
});

describe("changed keys", () => {
  test("an empty text turns an action off, but never the focus shortcut", () => {
    const bindings = resolveBindings({ jump: "", focus: "" }, false);
    expect(bindingOf("jump", bindings)?.shortcut).toBeNull();
    expect(bindingOf("focus", bindings)?.label).toBe("Alt+0");
  });

  test("an unreadable text gives the default", () => {
    const bindings = resolveBindings({ switcher: "Ctrl+" }, false);
    expect(bindingOf("switcher", bindings)?.label).toBe("Ctrl+Shift+K");
  });

  test("when two actions share keys the earlier keeps them and the later names it", () => {
    const bindings = resolveBindings({ focus: "Ctrl+Shift+J" }, false);
    const jump = bindingOf("jump", bindings);
    expect(bindingOf("focus", bindings)?.label).toBe("Ctrl+Shift+J");
    expect(jump?.shortcut).toBeNull();
    expect(jump?.lostTo?.id).toBe("focus");
  });

  test("marks the actions the person changed", () => {
    const bindings = resolveBindings({ switcher: "Ctrl+Shift+1" }, false);
    expect(bindingOf("switcher", bindings)?.isDefault).toBe(false);
    expect(bindingOf("jump", bindings)?.isDefault).toBe(true);
  });
});

describe("stored settings", () => {
  test("a broken app_shortcuts text holds no changes", () => {
    for (const text of ["", "not json", "[]", "null", "3"]) {
      expect(readOverrides(text)).toEqual({});
    }
  });

  test("keeps the text values and drops the rest", () => {
    expect(readOverrides('{"jump":"Ctrl+Shift+N","switcher":5}')).toEqual({
      jump: "Ctrl+Shift+N",
    });
  });

  test("drops the open agent keys that the app no longer has, and keeps the other changes (0040/SC-013)", () => {
    expect(
      readOverrides('{"agent_3":"Alt+3","switcher":"Ctrl+Shift+P"}'),
    ).toEqual({ switcher: "Ctrl+Shift+P" });
  });

  test("no app shortcut opens an agent by its position (0040/SC-013)", () => {
    const positionKeys = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const otherLabels = resolveBindings({}, false).map(
      (binding) => binding.label,
    );
    const macLabels = resolveBindings({}, true).map((binding) => binding.label);
    for (const digit of positionKeys) {
      expect(otherLabels).not.toContain(`Alt+${digit}`);
      expect(macLabels).not.toContain(`Cmd+${digit}`);
    }
  });

  test("carries a focus_shortcut that the person chose over", () => {
    expect(withLegacyFocus({}, "Ctrl+Alt+F11")).toEqual({
      focus: "Ctrl+Alt+F11",
    });
  });

  test("ignores the old focus_shortcut default in any spelling", () => {
    expect(withLegacyFocus({}, "Ctrl+Shift+F12")).toEqual({});
    expect(withLegacyFocus({}, "shift+ctrl+f12")).toEqual({});
  });

  test("a focus change in app_shortcuts wins over focus_shortcut", () => {
    expect(withLegacyFocus({ focus: "Alt+9" }, "Ctrl+Alt+F11")).toEqual({
      focus: "Alt+9",
    });
  });
});

describe("refused keys", () => {
  test.each([
    ["K", false],
    ["Shift+K", false],
    ["Ctrl+C", false],
    ["Ctrl+K", true],
    ["Ctrl+Shift+V", false],
    ["Ctrl+Shift+U", false],
    ["Alt+B", false],
    ["Alt+F4", false],
    ["Ctrl+Alt+F2", false],
    ["Ctrl+Alt+E", false],
    ["Meta+K", false],
    ["Cmd+Q", true],
    ["Cmd+Space", true],
    ["Ctrl+Insert", false],
    ["Tab", false],
  ] as const)("%s (macOS %p)", (text, isMac) => {
    const shortcut = parseShortcut(text);
    if (shortcut === null) throw new Error(text);
    expect(shortcutProblem(shortcut, isMac)).not.toBeNull();
  });

  test.each([
    ["Ctrl+Shift+N", false],
    ["Alt+5", false],
    ["F8", false],
    ["Ctrl+F5", false],
    ["Cmd+Shift+N", true],
  ] as const)("%s is allowed (macOS %p)", (text, isMac) => {
    const shortcut = parseShortcut(text);
    if (shortcut === null) throw new Error(text);
    expect(shortcutProblem(shortcut, isMac)).toBeNull();
  });
});
