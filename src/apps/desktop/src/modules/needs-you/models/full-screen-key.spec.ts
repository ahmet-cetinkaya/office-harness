// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { fullScreenKeys, isFullScreenKey } from "./full-screen-key";

const NO_MODIFIERS = {
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  metaKey: false,
};

describe("the full screen keys", () => {
  test("are Ctrl+Shift+F, and Cmd+Shift+F on macOS", () => {
    const withShift = { ...NO_MODIFIERS, key: "F", shiftKey: true };

    expect(fullScreenKeys(false)).toBe("Ctrl+Shift+F");
    expect(fullScreenKeys(true)).toBe("Cmd+Shift+F");
    expect(isFullScreenKey({ ...withShift, ctrlKey: true }, false)).toBeTrue();
    expect(isFullScreenKey({ ...withShift, metaKey: true }, true)).toBeTrue();
    expect(isFullScreenKey({ ...withShift, ctrlKey: true }, true)).toBeFalse();
    expect(isFullScreenKey(withShift, false)).toBeFalse();
  });
});
