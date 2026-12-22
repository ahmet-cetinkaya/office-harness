// SPDX-License-Identifier: AGPL-3.0-or-later

import type { DiffState, ReadState } from "./file-view";
import type { KeyedLine } from "./live-load";

/** Row indexes of one table: the line that the selection began on and the one it reaches now. */
export interface LineSelection {
  anchor: number;
  focus: number;
}

/** The line cursor and the selection of one table; the cursor is the row that keys move. */
export interface LineCursorState {
  cursor: number | null;
  selection: LineSelection | null;
}

/** The side of a diff that a reference counts its lines on; a file has only the new side. */
export type ReferenceSide = "new" | "old";

export interface LineReference {
  side: ReferenceSide;
  firstLine: number;
  lastLine: number;
}

type Rows = readonly KeyedLine[];

const KEY_STEPS: Record<string, number> = { ArrowUp: -1, ArrowDown: 1 };
const SELECT_KEY = " ";
const CLEAR_KEY = "Escape";
const ADD_REFERENCE_KEY = "r";

/** The rows of a file, one per line, numbered on the new side only. */
export function fileRows(lines: readonly string[]): KeyedLine[] {
  return lines.map((text, index) => ({
    key: String(index),
    line: { kind: "context", oldNumber: null, newNumber: index + 1, text },
  }));
}

/** A hunk header and the no-newline note carry no number, so they hold no selection. */
export function isSelectableRow(row: KeyedLine): boolean {
  return row.line.kind !== "hunk" && row.line.kind !== "note";
}

/** FR-004: only a loaded text file or diff that holds lines offers a selection. */
export function allowsLineSelection(surface: {
  phase: "loading" | "ready" | "failed";
  state: ReadState | DiffState | null;
  hasLines: boolean;
}): boolean {
  const showsLines = surface.state === "text" || surface.state === "diff";
  return surface.phase === "ready" && showsLines && surface.hasLines;
}

/** The first and last selectable row of the hunk that holds the row; a file is one hunk. */
function hunkRange(rows: Rows, index: number): [number, number] {
  let start = index;
  while (start > 0 && rows[start].line.kind !== "hunk") start -= 1;
  let end = index;
  while (end + 1 < rows.length && rows[end + 1].line.kind !== "hunk") end += 1;
  const selectable: number[] = [];
  for (let at = start; at <= end; at += 1) {
    if (isSelectableRow(rows[at])) selectable.push(at);
  }
  if (selectable.length === 0) return [index, index];
  return [selectable[0], selectable[selectable.length - 1]];
}

/** A selection never leaves the hunk of its anchor (FR-004). */
function clampToHunk(rows: Rows, anchor: number, index: number): number {
  const [first, last] = hunkRange(rows, anchor);
  return Math.min(Math.max(index, first), last);
}

/** The nearest selectable row from the row in the direction of the step, or the row itself. */
function moveCursor(rows: Rows, from: number, step: number): number {
  for (
    let index = from + step;
    index >= 0 && index < rows.length;
    index += step
  ) {
    if (isSelectableRow(rows[index])) return index;
  }
  return from;
}

function orderedRange(selection: LineSelection): [number, number] {
  return [
    Math.min(selection.anchor, selection.focus),
    Math.max(selection.anchor, selection.focus),
  ];
}

function sideNumbers(
  rows: Rows,
  first: number,
  last: number,
): Record<ReferenceSide, number[]> {
  const numbers: Record<ReferenceSide, number[]> = { new: [], old: [] };
  for (const { line } of rows.slice(first, last + 1)) {
    if (line.kind === "removed" && line.oldNumber !== null) {
      numbers.old.push(line.oldNumber);
    }
    if (line.newNumber !== null) numbers.new.push(line.newNumber);
  }
  return numbers;
}

function referencesOfRows(rows: Rows, first: number, last: number) {
  const numbers = sideNumbers(rows, first, last);
  const references: LineReference[] = [];
  for (const side of ["new", "old"] as const) {
    if (numbers[side].length === 0) continue;
    references.push({
      side,
      firstLine: Math.min(...numbers[side]),
      lastLine: Math.max(...numbers[side]),
    });
  }
  return references;
}

/**
 * One reference per side that the selection holds: the new side for added and
 * context lines, the old side for removed lines (US3/S2).
 */
export function referencesOf(
  rows: Rows,
  selection: LineSelection,
): LineReference[] {
  const [first, last] = orderedRange(selection);
  return referencesOfRows(rows, first, last);
}

/**
 * The reference of the hunk that starts at the header row: its new side, or its
 * old side when the hunk has no new line (US3/S3).
 */
export function addHunk(rows: Rows, headerIndex: number): LineReference[] {
  const [first, last] = hunkRange(rows, headerIndex);
  // The new side comes first, so the first reference is the old side only when
  // the hunk has no new line.
  return referencesOfRows(rows, first, last).slice(0, 1);
}

/** A press on a line number: one line, or with Shift the range from the anchor. */
export function pressRow(
  rows: Rows,
  state: LineCursorState,
  index: number,
  isExtending: boolean,
): LineCursorState {
  if (!isSelectableRow(rows[index])) return state;
  const anchor = isExtending
    ? (state.selection?.anchor ?? state.cursor ?? index)
    : index;
  const focus = clampToHunk(rows, anchor, index);
  return { cursor: focus, selection: { anchor, focus } };
}

/** The pointer moves over another row while it is held down. */
export function dragTo(
  rows: Rows,
  state: LineCursorState,
  index: number,
): LineCursorState {
  if (state.selection === null) return state;
  const focus = clampToHunk(rows, state.selection.anchor, index);
  return { cursor: focus, selection: { ...state.selection, focus } };
}

function extendByKey(
  rows: Rows,
  state: LineCursorState,
  cursor: number,
  step: number,
): LineCursorState {
  const anchor = state.selection?.anchor ?? cursor;
  const from = state.selection?.focus ?? cursor;
  const next = moveCursor(rows, from, step);
  if (clampToHunk(rows, anchor, next) !== next) return state;
  return { cursor: next, selection: { anchor, focus: next } };
}

function moveByKey(
  rows: Rows,
  state: LineCursorState,
  step: number,
): LineCursorState {
  const from = state.cursor ?? (step > 0 ? -1 : rows.length);
  const cursor = moveCursor(rows, from, step);
  return { cursor: cursor === from ? state.cursor : cursor, selection: null };
}

/**
 * The state after a key of the line table, or null for a key that the table
 * does not handle, so the key keeps its other meaning.
 */
export function applyLineKey(
  rows: Rows,
  state: LineCursorState,
  key: string,
  isExtending: boolean,
): LineCursorState | null {
  if (!rows.some(isSelectableRow)) return null;
  const step = KEY_STEPS[key];
  if (step !== undefined) {
    if (isExtending && state.cursor !== null) {
      return extendByKey(rows, state, state.cursor, step);
    }
    return moveByKey(rows, state, step);
  }
  if (key === SELECT_KEY && state.cursor !== null) {
    return {
      cursor: state.cursor,
      selection: { anchor: state.cursor, focus: state.cursor },
    };
  }
  if (key === CLEAR_KEY && state.selection !== null) {
    return { cursor: state.cursor, selection: null };
  }
  return null;
}

/** The state with a selection that the rows no longer hold removed, after a live read. */
export function keepSelectionInRows(
  rows: Rows,
  state: LineCursorState,
): LineCursorState {
  const indexes = [
    state.cursor,
    state.selection?.anchor,
    state.selection?.focus,
  ];
  const isLost = indexes.some(
    (index) => index !== null && index !== undefined && index >= rows.length,
  );
  return isLost ? { cursor: null, selection: null } : state;
}

function rangePhrase(reference: LineReference): string {
  const { firstLine, lastLine } = reference;
  return firstLine === lastLine
    ? `line ${firstLine}`
    : `lines ${firstLine} to ${lastLine}`;
}

/** The polite line that tells what the selection holds. */
export function selectionText(rows: Rows, selection: LineSelection): string {
  const references = referencesOf(rows, selection);
  if (references.length === 0) return "";
  if (references.length === 1) {
    const phrase = rangePhrase(references[0]);
    return `${phrase.charAt(0).toUpperCase()}${phrase.slice(1)} selected`;
  }
  const [added, removed] = references;
  return `New ${rangePhrase(added)} and old ${rangePhrase(removed)} selected`;
}

/**
 * Ctrl+Shift+R, or Cmd+Shift+R on macOS, adds the selection, unless an app
 * shortcut already owns the keys: the person who bound them gets the shortcut.
 */
export function isAddReferenceKey(
  event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "shiftKey">,
  isMac: boolean,
  isBoundShortcut: boolean,
): boolean {
  if (isBoundShortcut || !event.shiftKey) return false;
  const hasModifier = isMac ? event.metaKey : event.ctrlKey;
  return hasModifier && event.key.toLowerCase() === ADD_REFERENCE_KEY;
}
