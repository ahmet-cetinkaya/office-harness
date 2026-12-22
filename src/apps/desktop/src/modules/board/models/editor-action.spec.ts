// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { ariaKey, EDITOR_ACTIONS, shownKey } from "./editor-action";

describe("editor actions", () => {
  test("each action has its own name and its own key", () => {
    const count = EDITOR_ACTIONS.length;
    expect(new Set(EDITOR_ACTIONS.map((item) => item.label)).size).toBe(count);
    expect(new Set(EDITOR_ACTIONS.map((item) => item.key)).size).toBe(count);
  });

  test("a key reads as the system names it", () => {
    expect(shownKey("Mod-Alt-1", false)).toBe("Ctrl+Alt+1");
    expect(shownKey("Mod-b", true)).toBe("Cmd+B");
    expect(ariaKey("Mod-Shift-b", false)).toBe("Control+Shift+B");
    expect(ariaKey("Mod-e", true)).toBe("Meta+E");
  });
});
