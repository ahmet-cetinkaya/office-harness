// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import {
  isDefaultMenuAllowed,
  type MenuPoint,
  type MenuSelection,
  type MenuTarget,
} from "./menu-guard";

const element = (tagName: string, isContentEditable = false): MenuTarget => ({
  tagName,
  isContentEditable,
});

const TEXT_BOX = { left: 10, top: 10, right: 110, bottom: 30 };
const ON_TEXT: MenuPoint = { x: 50, y: 20 };
const OFF_TEXT: MenuPoint = { x: 500, y: 400 };

/** A selection whose one line of text fills the box; the guard reads no node. */
function selection(text: string): MenuSelection {
  return {
    isCollapsed: text === "",
    rangeCount: 1,
    toString: () => text,
    getRangeAt: () => ({ getClientRects: () => [TEXT_BOX] }),
  };
}

describe("isDefaultMenuAllowed", () => {
  test("allows an input, a textarea, and a content-editable element", () => {
    expect(isDefaultMenuAllowed(element("INPUT"), null, OFF_TEXT)).toBe(true);
    expect(isDefaultMenuAllowed(element("textarea"), null, OFF_TEXT)).toBe(
      true,
    );
    expect(isDefaultMenuAllowed(element("DIV", true), null, OFF_TEXT)).toBe(
      true,
    );
  });

  test("allows a click on the selected text", () => {
    expect(
      isDefaultMenuAllowed(element("P"), selection("some text"), ON_TEXT),
    ).toBe(true);
  });

  test("blocks a click on an ancestor of the selection, away from its text", () => {
    expect(
      isDefaultMenuAllowed(element("BODY"), selection("some text"), OFF_TEXT),
    ).toBe(false);
  });

  test("blocks an empty selection, even at the point of its box", () => {
    expect(isDefaultMenuAllowed(element("P"), selection(""), ON_TEXT)).toBe(
      false,
    );
  });

  test("blocks everything else, a missing target too", () => {
    expect(isDefaultMenuAllowed(element("DIV"), null, ON_TEXT)).toBe(false);
    expect(isDefaultMenuAllowed(element("BUTTON"), null, ON_TEXT)).toBe(false);
    expect(isDefaultMenuAllowed(null, selection("text"), ON_TEXT)).toBe(false);
    expect(isDefaultMenuAllowed(null, null, ON_TEXT)).toBe(false);
  });
});
