// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  parseShortcut,
  resolveBindings,
  type Shortcut,
} from "../../../core/shortcuts";
import {
  changeKeys,
  resetKeys,
  shortcutsSummary,
  turnOff,
} from "./shortcut-change";

function keys(text: string): Shortcut {
  const shortcut = parseShortcut(text);
  if (shortcut === null) throw new Error(text);
  return shortcut;
}

const defaults = resolveBindings({}, false);

describe("changeKeys", () => {
  test("stores free keys under the action", () => {
    expect(
      changeKeys("switcher", keys("Ctrl+Shift+P"), defaults, {}, false),
    ).toEqual({
      kind: "change",
      overrides: { switcher: "Ctrl+Shift+P" },
      text: "Ctrl+Shift+P",
    });
  });

  test("refuses keys another action has and names it", () => {
    const change = changeKeys(
      "switcher",
      keys("Ctrl+Shift+J"),
      defaults,
      {},
      false,
    );
    expect(change).toEqual({
      kind: "refused",
      problem: 'Ctrl+Shift+J is already used by "Next that needs you".',
    });
  });

  test("accepts the action's own keys again", () => {
    expect(
      changeKeys("switcher", keys("Ctrl+Shift+K"), defaults, {}, false).kind,
    ).toBe("change");
  });

  test("refuses keys a CLI reads", () => {
    expect(
      changeKeys("switcher", keys("Ctrl+R"), defaults, {}, false).kind,
    ).toBe("refused");
  });
});

describe("resetKeys", () => {
  test("drops the change", () => {
    const overrides = { switcher: "Ctrl+Shift+P", jump: "Ctrl+Shift+N" };
    const bindings = resolveBindings(overrides, false);
    expect(resetKeys("switcher", bindings, overrides, false)).toEqual({
      kind: "change",
      overrides: { jump: "Ctrl+Shift+N" },
      text: "Ctrl+Shift+K",
    });
  });

  test("refuses while another action has the default keys", () => {
    const overrides = { switcher: "Ctrl+Shift+P", jump: "Ctrl+Shift+K" };
    const bindings = resolveBindings(overrides, false);
    expect(resetKeys("switcher", bindings, overrides, false).kind).toBe(
      "refused",
    );
  });
});

describe("turnOff", () => {
  test("stores an empty text", () => {
    expect(turnOff("jump", {})).toEqual({
      kind: "change",
      overrides: { jump: "" },
      text: "",
    });
  });

  test("keeps the focus shortcut", () => {
    expect(turnOff("focus", {}).kind).toBe("refused");
  });
});

describe("shortcutsSummary", () => {
  test("says none changed for the defaults (0049/SC-002)", () => {
    expect(shortcutsSummary(defaults)).toBe("Show all shortcuts, none changed");
  });

  test("counts a changed and a turned-off action (0049/SC-002)", () => {
    const bindings = resolveBindings(
      { switcher: "Ctrl+Alt+Q", jump: "" },
      false,
    );
    expect(shortcutsSummary(bindings)).toBe("Show all shortcuts, 2 changed");
  });
});
