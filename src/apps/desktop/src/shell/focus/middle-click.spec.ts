// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { closeOnMiddleClick, suppressMiddlePress } from "./middle-click";

function mouseEvent(button: number): MouseEvent & { isPrevented: boolean } {
  const event = {
    button,
    isPrevented: false,
    preventDefault() {
      event.isPrevented = true;
    },
  };
  return event as unknown as MouseEvent & { isPrevented: boolean };
}

describe("the middle click on a tab", () => {
  test("closes the tab and stops the default of the click", () => {
    const event = mouseEvent(1);
    let closeCount = 0;
    closeOnMiddleClick(event, () => (closeCount += 1));
    expect(closeCount).toBe(1);
    expect(event.isPrevented).toBe(true);
  });

  test("is the only button that closes", () => {
    for (const button of [0, 2, 3, 4]) {
      let closeCount = 0;
      closeOnMiddleClick(mouseEvent(button), () => (closeCount += 1));
      expect(closeCount).toBe(0);
    }
  });

  test("blocks the paste and the autoscroll of the press, for the middle button only", () => {
    const middle = mouseEvent(1);
    suppressMiddlePress(middle);
    expect(middle.isPrevented).toBe(true);
    for (const button of [0, 2]) {
      const other = mouseEvent(button);
      suppressMiddlePress(other);
      expect(other.isPrevented).toBe(false);
    }
  });
});
