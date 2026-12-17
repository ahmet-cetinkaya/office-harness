// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  isDefaultMenuAllowed,
  type MenuSelection,
  type MenuTarget,
} from "./menu-guard";

const element = (tagName: string, isContentEditable = false): MenuTarget => ({
  tagName,
  isContentEditable,
});

function selection(text: string, containsTarget: boolean): MenuSelection {
  return {
    isCollapsed: text === "",
    toString: () => text,
    containsNode: () => containsTarget,
  };
}

describe("isDefaultMenuAllowed", () => {
  test("allows an input, a textarea, and a content-editable element", () => {
    expect(isDefaultMenuAllowed(element("INPUT"), null)).toBe(true);
    expect(isDefaultMenuAllowed(element("textarea"), null)).toBe(true);
    expect(isDefaultMenuAllowed(element("DIV", true), null)).toBe(true);
  });

  test("allows a click inside a non-empty selection", () => {
    expect(
      isDefaultMenuAllowed(element("P"), selection("some text", true)),
    ).toBe(true);
  });

  test("blocks a click outside the selection", () => {
    expect(
      isDefaultMenuAllowed(element("P"), selection("some text", false)),
    ).toBe(false);
  });

  test("blocks an empty selection, even one that holds the target", () => {
    expect(isDefaultMenuAllowed(element("P"), selection("", true))).toBe(false);
  });

  test("blocks everything else, a missing target too", () => {
    expect(isDefaultMenuAllowed(element("DIV"), null)).toBe(false);
    expect(isDefaultMenuAllowed(element("BUTTON"), null)).toBe(false);
    expect(isDefaultMenuAllowed(null, selection("text", true))).toBe(false);
    expect(isDefaultMenuAllowed(null, null)).toBe(false);
  });
});
