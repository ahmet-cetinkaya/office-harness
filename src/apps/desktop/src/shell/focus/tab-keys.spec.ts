// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { tabIndexAfterKey } from "./tab-keys";

describe("the keys that move between tabs", () => {
  test("Right and Left move by one and wrap at the ends", () => {
    expect(tabIndexAfterKey("ArrowRight", 0, 3)).toBe(1);
    expect(tabIndexAfterKey("ArrowRight", 2, 3)).toBe(0);
    expect(tabIndexAfterKey("ArrowLeft", 1, 3)).toBe(0);
    expect(tabIndexAfterKey("ArrowLeft", 0, 3)).toBe(2);
  });

  test("Home and End go to the first and the last tab", () => {
    expect(tabIndexAfterKey("Home", 2, 3)).toBe(0);
    expect(tabIndexAfterKey("End", 0, 3)).toBe(2);
  });

  test("a single tab stays where it is", () => {
    expect(tabIndexAfterKey("ArrowRight", 0, 1)).toBe(0);
    expect(tabIndexAfterKey("ArrowLeft", 0, 1)).toBe(0);
  });

  test("every other key is left alone", () => {
    expect(tabIndexAfterKey("ArrowDown", 0, 3)).toBeNull();
    expect(tabIndexAfterKey("Enter", 0, 3)).toBeNull();
  });
});
