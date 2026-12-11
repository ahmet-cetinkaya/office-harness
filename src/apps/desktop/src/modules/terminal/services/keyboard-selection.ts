// SPDX-License-Identifier: AGPL-3.0-or-later

import type { SelectionMove } from "../../../core/shortcuts";

/**
 * The terminal text that the keyboard selection moves over. A position is a
 * caret between cells, counted from the first cell of the buffer:
 * `row * columns + column`.
 */
export interface SelectionGrid {
  columns: number;
  rowCount: number;
  /** The text of one buffer row. */
  lineText: (row: number) => string;
}

/** The cells that `Terminal.select` takes: a start and a length. */
export interface SelectionRange {
  column: number;
  row: number;
  length: number;
}

const SPACE = " ";

function characterAt(grid: SelectionGrid, position: number): string {
  const row = Math.floor(position / grid.columns);
  return grid.lineText(row).charAt(position % grid.columns) || SPACE;
}

function isWordCharacter(grid: SelectionGrid, position: number): boolean {
  return characterAt(grid, position).trim() !== "";
}

/** The start of the word before the caret, as readline's backward-word. */
function wordStartBefore(grid: SelectionGrid, position: number): number {
  let caret = position;
  while (caret > 0 && !isWordCharacter(grid, caret - 1)) caret -= 1;
  while (caret > 0 && isWordCharacter(grid, caret - 1)) caret -= 1;
  return caret;
}

/** The end of the word after the caret, as readline's forward-word. */
function wordEndAfter(grid: SelectionGrid, position: number): number {
  const last = grid.rowCount * grid.columns;
  let caret = position;
  while (caret < last && !isWordCharacter(grid, caret)) caret += 1;
  while (caret < last && isWordCharacter(grid, caret)) caret += 1;
  return caret;
}

/** Where the caret goes for one selection key (0038/FR-005). */
export function movedPosition(
  position: number,
  move: SelectionMove,
  grid: SelectionGrid,
): number {
  const last = grid.rowCount * grid.columns;
  const rowStart = position - (position % grid.columns);
  switch (move) {
    case "left":
      return Math.max(0, position - 1);
    case "right":
      return Math.min(last, position + 1);
    case "up":
      return Math.max(0, position - grid.columns);
    case "down":
      return Math.min(last, position + grid.columns);
    case "line_start":
      return rowStart;
    case "line_end": {
      const row = rowStart / grid.columns;
      return rowStart + grid.lineText(row).trimEnd().length;
    }
    case "word_left":
      return wordStartBefore(grid, position);
    case "word_right":
      return wordEndAfter(grid, position);
  }
}

/** The cells between the two carets, or null when they meet. */
export function selectionRange(
  anchor: number,
  focus: number,
  columns: number,
): SelectionRange | null {
  if (anchor === focus) return null;
  const start = Math.min(anchor, focus);
  return {
    column: start % columns,
    row: Math.floor(start / columns),
    length: Math.abs(focus - anchor),
  };
}
