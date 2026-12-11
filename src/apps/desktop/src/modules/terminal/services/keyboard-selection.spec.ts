// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  movedPosition,
  selectionRange,
  type SelectionGrid,
} from "./keyboard-selection";

const COLUMNS = 10;
// Row 0: "ls -la    ", row 1: "foo bar   ", row 2: empty.
const LINES = ["ls -la", "foo bar", ""];
const grid: SelectionGrid = {
  columns: COLUMNS,
  rowCount: LINES.length,
  lineText: (row) => LINES[row] ?? "",
};
const at = (row: number, column: number) => row * COLUMNS + column;

describe("selection moves", () => {
  test("left and right step one cell and cross the row edge", () => {
    expect(movedPosition(at(1, 0), "left", grid)).toBe(at(0, 9));
    expect(movedPosition(at(0, 9), "right", grid)).toBe(at(1, 0));
    expect(movedPosition(0, "left", grid)).toBe(0);
    expect(movedPosition(at(3, 0), "right", grid)).toBe(at(3, 0));
  });

  test("up and down step one row and stop at the buffer edge", () => {
    expect(movedPosition(at(1, 4), "up", grid)).toBe(at(0, 4));
    expect(movedPosition(at(0, 4), "up", grid)).toBe(0);
    expect(movedPosition(at(1, 4), "down", grid)).toBe(at(2, 4));
    expect(movedPosition(at(2, 4), "down", grid)).toBe(at(3, 0));
  });

  test("line start and line end stop at the row's text", () => {
    expect(movedPosition(at(1, 5), "line_start", grid)).toBe(at(1, 0));
    expect(movedPosition(at(1, 2), "line_end", grid)).toBe(at(1, 7));
    expect(movedPosition(at(2, 3), "line_end", grid)).toBe(at(2, 0));
  });

  test("word moves stop at word starts and word ends", () => {
    expect(movedPosition(at(1, 7), "word_left", grid)).toBe(at(1, 4));
    expect(movedPosition(at(1, 4), "word_left", grid)).toBe(at(1, 0));
    expect(movedPosition(at(1, 0), "word_left", grid)).toBe(at(0, 3));
    expect(movedPosition(at(0, 0), "word_right", grid)).toBe(at(0, 2));
    expect(movedPosition(at(0, 6), "word_right", grid)).toBe(at(1, 3));
    expect(movedPosition(at(1, 7), "word_right", grid)).toBe(at(3, 0));
  });
});

describe("selection range", () => {
  test("runs from the earlier caret, whichever end moved", () => {
    expect(selectionRange(at(1, 4), at(0, 8), COLUMNS)).toEqual({
      column: 8,
      row: 0,
      length: 6,
    });
    expect(selectionRange(at(0, 8), at(1, 4), COLUMNS)).toEqual({
      column: 8,
      row: 0,
      length: 6,
    });
  });

  test("is empty when the carets meet", () => {
    expect(selectionRange(5, 5, COLUMNS)).toBeNull();
  });
});
