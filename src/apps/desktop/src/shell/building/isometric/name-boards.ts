// SPDX-License-Identifier: AGPL-3.0-or-later

import { DECOR_COLORS, NAME_BOARD_INKS } from "./art/decor-colors";
import {
  BACK_WALL_SHRINK,
  HEIGHT_TO_SCREEN,
  type WorldPoint,
} from "./isometric-layout";

/*
 * The names on the wall boards of the team floors (0114/FR-005): the team on
 * the first line, underlined, and the project on the second, each in its ink,
 * with a small slant. One picture holds the papers of all boards, so they are
 * one draw call, and it is painted again only when a name, a size, the font,
 * or the pixel density changes (0114/SC-005).
 */

/** The names on one board, and the front of its paper. */
export interface NameBoard {
  team: string;
  /** Null for a team without a project, whose board has no second line. */
  project: string | null;
  center: WorldPoint;
  size: WorldPoint;
}

const TEAM_TEXT_PX = 12;
const PROJECT_TEXT_PX = 10;
const TEXT_WEIGHT = 600;
/** The share of a letter's height by which its top leans to the right. */
const SLANT = 0.14;
const SIDE_PADDING_PX = 4;
/** Where the middle of a line stands, as a share of the height of the paper. */
const TEAM_MIDDLE = 0.27;
const PROJECT_MIDDLE = 0.78;
const ONLY_LINE_MIDDLE = 0.46;
/** From the middle of the team to the line under it. */
const UNDERLINE_DROP_PX = 6.5;
const UNDERLINE_WIDTH_PX = 1;
const ELLIPSIS = "…";
/** The letters of the scripts that read from the right: Hebrew, Arabic, and their kin. */
const RIGHT_TO_LEFT_LETTER = /[\u0590-\u08ff\ufb1d-\ufdff\ufe70-\ufeff]/;
const ANY_LETTER = /\p{L}/u;
/**
 * Boards beside each other in the picture, so that many floors stay under the
 * size limit of a texture.
 */
const BOARDS_PER_ROW = 8;

/** The part of a 2D context that measures a text in its current font. */
export type TextMeasure = (text: string) => number;

/** `name` as it fits in `maxWidth`: whole, or cut with an ellipsis. */
export function fittedName(
  name: string,
  maxWidth: number,
  measure: TextMeasure,
): string {
  if (measure(name) <= maxWidth) return name;
  const letters = Array.from(name);
  while (letters.length > 1) {
    letters.pop();
    const cut = letters.join("").trimEnd() + ELLIPSIS;
    if (measure(cut) <= maxWidth) return cut;
  }
  return ELLIPSIS;
}

/** The direction of reading of a name: that of its first letter. */
export function directionOf(name: string): "ltr" | "rtl" {
  const firstLetter = Array.from(name).find((sign) => ANY_LETTER.test(sign));
  return firstLetter !== undefined && RIGHT_TO_LEFT_LETTER.test(firstLetter)
    ? "rtl"
    : "ltr";
}

/** A cell of the picture, in its pixels from the top left. */
interface PaperCell {
  left: number;
  top: number;
  width: number;
  height: number;
}

interface PaperGrid {
  width: number;
  height: number;
  cells: PaperCell[];
}

/** The paper as it shows on the back wall, so that a pixel of the picture is one of the screen. */
function paperGridOf(
  boards: readonly NameBoard[],
  pixelRatio: number,
): PaperGrid {
  const toPixels = BACK_WALL_SHRINK * pixelRatio;
  const cellWidth = Math.ceil(
    Math.max(...boards.map(({ size }) => size.x)) * toPixels,
  );
  const cellHeight = Math.ceil(
    Math.max(...boards.map(({ size }) => size.y)) * HEIGHT_TO_SCREEN * toPixels,
  );
  const columns = Math.min(boards.length, BOARDS_PER_ROW);
  return {
    width: columns * cellWidth,
    height: Math.ceil(boards.length / columns) * cellHeight,
    cells: boards.map((_, index) => ({
      left: (index % columns) * cellWidth,
      top: Math.floor(index / columns) * cellHeight,
      width: cellWidth,
      height: cellHeight,
    })),
  };
}

/** The texture rectangle of a cell: u0, v0, u1, v1, with v from the bottom. */
export type CellRect = [number, number, number, number];

function rectOf(cell: PaperCell, { width, height }: PaperGrid): CellRect {
  return [
    cell.left / width,
    1 - (cell.top + cell.height) / height,
    (cell.left + cell.width) / width,
    1 - cell.top / height,
  ];
}

interface PaperLine {
  name: string;
  ink: string;
  textPx: number;
  middle: number;
  isUnderlined: boolean;
}

function linesOf({ team, project }: NameBoard): PaperLine[] {
  const teamLine: PaperLine = {
    name: team,
    ink: NAME_BOARD_INKS.team,
    textPx: TEAM_TEXT_PX,
    middle: project === null ? ONLY_LINE_MIDDLE : TEAM_MIDDLE,
    isUnderlined: true,
  };
  if (project === null) return [teamLine];
  return [
    teamLine,
    {
      name: project,
      ink: NAME_BOARD_INKS.project,
      textPx: PROJECT_TEXT_PX,
      middle: PROJECT_MIDDLE,
      isUnderlined: false,
    },
  ];
}

function paintLine(
  context: CanvasRenderingContext2D,
  line: PaperLine,
  paper: { width: number; height: number },
  fontFamily: string,
): void {
  const { name, ink, textPx, middle, isUnderlined } = line;
  context.save();
  context.translate(paper.width / 2, paper.height * middle);
  context.transform(1, 0, -SLANT, 1, 0, 0);
  context.font = `${TEXT_WEIGHT} ${textPx}px ${fontFamily}`;
  context.textAlign = "center";
  context.textBaseline = "middle";
  context.direction = directionOf(name);
  context.fillStyle = ink;
  const measure: TextMeasure = (text) => context.measureText(text).width;
  const shown = fittedName(name, paper.width - 2 * SIDE_PADDING_PX, measure);
  context.fillText(shown, 0, 0);
  if (isUnderlined) {
    const width = measure(shown);
    context.fillRect(-width / 2, UNDERLINE_DROP_PX, width, UNDERLINE_WIDTH_PX);
  }
  context.restore();
}

function paintPaper(
  context: CanvasRenderingContext2D,
  board: NameBoard,
  cell: PaperCell,
  pixelRatio: number,
  fontFamily: string,
): void {
  context.save();
  context.beginPath();
  context.rect(cell.left, cell.top, cell.width, cell.height);
  context.clip();
  context.fillStyle = DECOR_COLORS.paper;
  context.fillRect(cell.left, cell.top, cell.width, cell.height);
  context.translate(cell.left, cell.top);
  context.scale(pixelRatio, pixelRatio);
  const paper = {
    width: cell.width / pixelRatio,
    height: cell.height / pixelRatio,
  };
  for (const line of linesOf(board)) {
    paintLine(context, line, paper, fontFamily);
  }
  context.restore();
}

/** What decides the picture: two equal keys give the same one. */
export function nameBoardsKey(
  boards: readonly NameBoard[],
  pixelRatio: number,
  fontFamily: string,
): string {
  return JSON.stringify([
    boards.map(({ team, project, size }) => [team, project, size.x, size.y]),
    pixelRatio,
    fontFamily,
  ]);
}

/** Paints the papers of the boards, at least one, into `canvas`, and tells where each one is. */
export function paintNameBoards(
  canvas: HTMLCanvasElement,
  boards: readonly NameBoard[],
  pixelRatio: number,
  fontFamily: string,
): CellRect[] {
  const grid = paperGridOf(boards, pixelRatio);
  canvas.width = grid.width;
  canvas.height = grid.height;
  const context = canvas.getContext("2d");
  if (context === null) throw new Error("The name boards need a 2D canvas");
  boards.forEach((board, index) =>
    paintPaper(context, board, grid.cells[index], pixelRatio, fontFamily),
  );
  return grid.cells.map((cell) => rectOf(cell, grid));
}
