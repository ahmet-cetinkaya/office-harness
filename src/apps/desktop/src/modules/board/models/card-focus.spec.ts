// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { cardToRefocus, movedCardAfterFocus } from "./card-focus";

describe("card focus rule", () => {
  test("the moved card is refocused when focus is not on it", () => {
    expect(cardToRefocus("c1", null)).toBe("c1");
    expect(cardToRefocus("c1", "c2")).toBe("c1");
  });

  test("nothing is refocused when the card has focus or none was moved", () => {
    expect(cardToRefocus("c1", "c1")).toBeNull();
    expect(cardToRefocus(null, null)).toBeNull();
  });

  test("focus on another place ends the rule; focus on the card keeps it", () => {
    expect(movedCardAfterFocus("c1", "c1")).toBe("c1");
    expect(movedCardAfterFocus("c1", "c2")).toBeNull();
    expect(movedCardAfterFocus("c1", null)).toBeNull();
  });
});
