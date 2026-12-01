// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { APP_SHORTCUT_TABLE } from "../core/shortcuts";
import { statusHints } from "./status-hints";

describe("status hints", () => {
  test("lists each shortcut of the table with its keys", () => {
    expect(statusHints(APP_SHORTCUT_TABLE, false)).toEqual([
      {
        keys: "Ctrl+Shift+F1 to Ctrl+Shift+F9",
        action: "Open agent 1 to 9",
      },
      { keys: "Ctrl+Shift+F10", action: "Switch agent" },
      { keys: "Ctrl+Shift+F11", action: "Next that needs you" },
      { keys: "Ctrl+Shift+H", action: "Hold the office" },
    ]);
  });

  test("lists 0 hints for a key that does not exist", () => {
    const withoutHold = APP_SHORTCUT_TABLE.filter(
      (entry) => entry.kind !== "office_hold",
    );
    const hints = statusHints(withoutHold, false);
    expect(hints.filter((hint) => hint.action === "Hold the office")).toEqual(
      [],
    );
    expect(statusHints([], false)).toEqual([]);
  });

  test("lists no jump hint while the focus shortcut holds its key", () => {
    const hints = statusHints(APP_SHORTCUT_TABLE, true);
    expect(hints.map((hint) => hint.action)).not.toContain(
      "Next that needs you",
    );
    expect(hints).toHaveLength(3);
  });

  test("a single agent key names its own position", () => {
    const onlyFirst = APP_SHORTCUT_TABLE.slice(0, 1);
    expect(statusHints(onlyFirst, false)).toEqual([
      { keys: "Ctrl+Shift+F1", action: "Open agent 1" },
    ]);
  });

  test("every hint's keys come from the table", () => {
    const labels = new Set(APP_SHORTCUT_TABLE.map((entry) => entry.label));
    for (const hint of statusHints(APP_SHORTCUT_TABLE, false)) {
      const parts = hint.keys.split(" to ");
      for (const part of parts) expect(labels.has(part)).toBe(true);
    }
  });
});
