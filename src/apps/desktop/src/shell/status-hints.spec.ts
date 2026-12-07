// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { resolveBindings } from "../core/shortcuts";
import { statusHints } from "./status-hints";

describe("status hints", () => {
  test("names the jump and the switcher with their default keys", () => {
    expect(statusHints(resolveBindings({}, false))).toEqual([
      { keys: "Ctrl+Shift+J", action: "Next that needs you" },
      { keys: "Ctrl+Shift+K", action: "Switch agent" },
    ]);
  });

  test("shows the keys the person chose", () => {
    const hints = statusHints(
      resolveBindings({ switcher: "Ctrl+Shift+P" }, false),
    );
    expect(hints).toContainEqual({
      keys: "Ctrl+Shift+P",
      action: "Switch agent",
    });
  });

  test("lists no hint for an action without keys", () => {
    const lost = statusHints(resolveBindings({ focus: "Ctrl+Shift+J" }, false));
    expect(lost.map((hint) => hint.action)).toEqual(["Switch agent"]);
    expect(statusHints(resolveBindings({ switcher: "" }, false))).toHaveLength(
      1,
    );
  });
});
