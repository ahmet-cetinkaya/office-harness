// SPDX-License-Identifier: AGPL-3.0-or-later

import { COLUMNS, type CardStatus } from "../../../modules/board";
import type { TeamTasks } from "../team-tasks";
import { CORK_BOARD_COLORS, NOTE_COLORS } from "./art/decor-colors";
import { paintFaces, type CellRect } from "./board-picture";
import type { WorldPoint } from "./isometric-layout";
import { hashText, seededPicker } from "./prop-identity";

/*
 * The paper notes on the cork boards of the team floors (0115): one note for
 * each task, in four columns as in the Tasks view. The first notes of a column
 * stand in its grid. The notes beyond the grid are pinned at random, over and
 * between the ones in it. The place and the turn of such a note come from the
 * id of its card alone, so it stays where it is when another card changes, and
 * every window shows the same board.
 */

/** The tasks on one board, and the front of its cork. */
export interface CorkBoard {
  /** Null before the cards are read: a cork without notes. */
  tasks: TeamTasks | null;
  center: WorldPoint;
  size: WorldPoint;
}

/** A note as the wall shows it, in CSS px from the top left of the cork. */
export interface PinnedNote {
  status: CardStatus;
  /** The middle of the note. */
  x: number;
  y: number;
  /** Clockwise, in degrees. */
  turn: number;
}

export const NOTE_WIDTH_PX = 11;
export const NOTE_HEIGHT_PX = 10;
const NOTE_GAP_PX = 2;
const COLUMN_STEP_PX = NOTE_WIDTH_PX + NOTE_GAP_PX;
const ROW_STEP_PX = NOTE_HEIGHT_PX + NOTE_GAP_PX;
const CORK_PADDING_PX = 1;
const COLUMN_GAP_PX = 5;
const GRID_TURN_DEGREES = 4;
const LOOSE_TURN_DEGREES = 16;
/** How far a loose note hangs from the middle of its gap, to each side. */
const GAP_SPREAD_PX = 2;

interface FaceSize {
  width: number;
  height: number;
}

interface ColumnArea extends FaceSize {
  left: number;
  top: number;
}

function columnAreaOf(column: number, face: FaceSize): ColumnArea {
  const inner = face.width - 2 * CORK_PADDING_PX;
  const width = (inner - (COLUMNS.length - 1) * COLUMN_GAP_PX) / COLUMNS.length;
  return {
    left: CORK_PADDING_PX + column * (width + COLUMN_GAP_PX),
    top: CORK_PADDING_PX,
    width,
    height: face.height - 2 * CORK_PADDING_PX,
  };
}

/** How many notes of `size` fit beside each other in `space`, at least one. */
function fitCount(space: number, size: number): number {
  return Math.max(1, Math.floor((space + NOTE_GAP_PX) / (size + NOTE_GAP_PX)));
}

/** The ordered places of a column, beside and under each other. */
interface NoteGrid {
  area: ColumnArea;
  notesPerRow: number;
  rowCount: number;
  /** The left edge of the first note of a row. */
  left: number;
}

function noteGridOf(area: ColumnArea): NoteGrid {
  const notesPerRow = fitCount(area.width, NOTE_WIDTH_PX);
  const rowWidth = notesPerRow * COLUMN_STEP_PX - NOTE_GAP_PX;
  return {
    area,
    notesPerRow,
    rowCount: fitCount(area.height, NOTE_HEIGHT_PX),
    left: area.left + (area.width - rowWidth) / 2,
  };
}

/** A number from -1 to 1. */
function signed(pick: () => number): number {
  return 2 * pick() - 1;
}

type NotePlace = Omit<PinnedNote, "status">;

function gridNote(cardId: string, index: number, grid: NoteGrid): NotePlace {
  const pick = seededPicker(hashText(cardId));
  const column = index % grid.notesPerRow;
  const row = Math.floor(index / grid.notesPerRow);
  return {
    x: grid.left + column * COLUMN_STEP_PX + NOTE_WIDTH_PX / 2,
    y: grid.area.top + row * ROW_STEP_PX + NOTE_HEIGHT_PX / 2,
    turn: GRID_TURN_DEGREES * signed(pick),
  };
}

/** A place near the middle of one of the gaps between `count` notes, `step` apart. */
function placeAtGap(
  pick: () => number,
  start: number,
  count: number,
  step: number,
): number {
  const gap = 1 + Math.floor(pick() * (count - 1));
  return start + gap * step - NOTE_GAP_PX / 2 + GAP_SPREAD_PX * signed(pick);
}

/**
 * A note beyond the grid. It hangs over a gap between two rows or two notes of
 * a row, anywhere along that gap, so that it never hides one of them alone.
 */
function looseNote(cardId: string, grid: NoteGrid): NotePlace {
  const { area, notesPerRow, rowCount, left } = grid;
  const pick = seededPicker(hashText(cardId));
  const isOverColumnGap = notesPerRow > 1 && (rowCount === 1 || pick() < 0.5);
  const isOverRowGap = !isOverColumnGap && rowCount > 1;
  return {
    x: isOverColumnGap
      ? placeAtGap(pick, left, notesPerRow, COLUMN_STEP_PX)
      : area.left + NOTE_WIDTH_PX / 2 + pick() * (area.width - NOTE_WIDTH_PX),
    y: isOverRowGap
      ? placeAtGap(pick, area.top, rowCount, ROW_STEP_PX)
      : area.top + NOTE_HEIGHT_PX / 2 + pick() * (area.height - NOTE_HEIGHT_PX),
    turn: LOOSE_TURN_DEGREES * signed(pick),
  };
}

/** The notes of a board on a cork of `face`, the lowest first. */
export function pinnedNotesOf(
  tasks: TeamTasks | null,
  face: FaceSize,
): PinnedNote[] {
  if (tasks === null) return [];
  return COLUMNS.flatMap(({ status }, column) => {
    const grid = noteGridOf(columnAreaOf(column, face));
    const places = grid.notesPerRow * grid.rowCount;
    // Done cards stay on the Tasks view for good, so the board shows the
    // newest that its grid holds and none beyond it (0115/FR-003).
    const ids = status === "done" ? tasks.done.slice(-places) : tasks[status];
    return ids.map((cardId, index) => ({
      status,
      ...(index < places
        ? gridNote(cardId, index, grid)
        : looseNote(cardId, grid)),
    }));
  });
}

function paintCork(context: CanvasRenderingContext2D, face: FaceSize): void {
  context.fillStyle = CORK_BOARD_COLORS.cork;
  context.fillRect(0, 0, face.width, face.height);
  context.fillStyle = CORK_BOARD_COLORS.seam;
  for (let column = 1; column < COLUMNS.length; column += 1) {
    const { left } = columnAreaOf(column, face);
    context.fillRect(left - COLUMN_GAP_PX / 2 - 0.5, 3, 1, face.height - 6);
  }
}

function paintNote(context: CanvasRenderingContext2D, note: PinnedNote): void {
  const left = -NOTE_WIDTH_PX / 2;
  const top = -NOTE_HEIGHT_PX / 2;
  context.save();
  context.translate(note.x, note.y);
  context.rotate((note.turn * Math.PI) / 180);
  context.fillStyle = CORK_BOARD_COLORS.shadow;
  context.fillRect(left + 0.75, top + 1, NOTE_WIDTH_PX, NOTE_HEIGHT_PX);
  context.fillStyle = NOTE_COLORS[note.status];
  context.fillRect(left, top, NOTE_WIDTH_PX, NOTE_HEIGHT_PX);
  context.fillStyle = CORK_BOARD_COLORS.writing;
  context.fillRect(left + 2, top + 4.5, NOTE_WIDTH_PX - 4, 0.75);
  context.fillRect(left + 2, top + 6.75, NOTE_WIDTH_PX - 6, 0.75);
  context.fillStyle = CORK_BOARD_COLORS.pin;
  context.beginPath();
  context.arc(0, top + 1.75, 1.1, 0, 2 * Math.PI);
  context.fill();
  context.restore();
}

/** What decides the picture: two equal keys give the same one. */
export function corkBoardsKey(
  boards: readonly CorkBoard[],
  pixelRatio: number,
): string {
  return JSON.stringify([
    boards.map(({ tasks, size }) => [tasks, size.x, size.y]),
    pixelRatio,
  ]);
}

/** Paints the boards, at least one, into `canvas`, and tells where each one is. */
export function paintCorkBoards(
  canvas: HTMLCanvasElement,
  boards: readonly CorkBoard[],
  pixelRatio: number,
): CellRect[] {
  return paintFaces(
    canvas,
    boards.map(({ size }) => size),
    pixelRatio,
    (context, index, face) => {
      paintCork(context, face);
      for (const note of pinnedNotesOf(boards[index].tasks, face)) {
        paintNote(context, note);
      }
    },
  );
}
