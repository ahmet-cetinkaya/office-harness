// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import type { CardStatus } from "../../../modules/board";
import type { TeamTasks } from "../team-tasks";
import {
  CORK_BOARD_FACE,
  NOTE_HEIGHT_PX,
  NOTE_WIDTH_PX,
  pinnedNotesOf,
  type PinnedNote,
} from "./cork-boards";

/** The cork of a board in a window 1440 CSS px wide. */
const FACE = { width: 183, height: 37 };
const NARROWEST_FACE = { width: 85, height: 37 };
const NO_TASKS: TeamTasks = { todo: [], doing: [], blocked: [], done: [] };

function idsOf(prefix: string, count: number): string[] {
  return Array.from({ length: count }, (_, index) => `${prefix}-${index}`);
}

function tasksOf(counts: Partial<Record<CardStatus, number>>): TeamTasks {
  return {
    todo: idsOf("todo", counts.todo ?? 0),
    doing: idsOf("doing", counts.doing ?? 0),
    blocked: idsOf("blocked", counts.blocked ?? 0),
    done: idsOf("done", counts.done ?? 0),
  };
}

function countsOf(notes: readonly PinnedNote[]): Record<CardStatus, number> {
  const countOf = (status: CardStatus) =>
    notes.filter((note) => note.status === status).length;
  return {
    todo: countOf("todo"),
    doing: countOf("doing"),
    blocked: countOf("blocked"),
    done: countOf("done"),
  };
}

function overlappingPairsOf(notes: readonly PinnedNote[]): number {
  return notes.flatMap((first, index) =>
    notes
      .slice(index + 1)
      .filter(
        (second) =>
          Math.abs(first.x - second.x) < NOTE_WIDTH_PX &&
          Math.abs(first.y - second.y) < NOTE_HEIGHT_PX,
      ),
  ).length;
}

/** The most notes that one column of `FACE` holds in its grid. */
const PLACES = (() => {
  let count = 1;
  while (
    overlappingPairsOf(pinnedNotesOf(tasksOf({ todo: count }), FACE)) === 0
  )
    count += 1;
  return count - 1;
})();

describe("pinnedNotesOf (0115)", () => {
  test("a board without tasks, or before the cards are read, has no note", () => {
    expect(pinnedNotesOf(NO_TASKS, FACE)).toEqual([]);
    expect(pinnedNotesOf(null, FACE)).toEqual([]);
  });

  test("a grid holds at least 9 notes of a column, and no note covers another", () => {
    expect(PLACES).toBeGreaterThanOrEqual(9);
    const counts = { todo: 5, doing: 3, blocked: 1, done: 3 };
    const notes = pinnedNotesOf(tasksOf(counts), FACE);
    expect(countsOf(notes)).toEqual(counts);
    expect(overlappingPairsOf(notes)).toBe(0);
  });

  test("the four columns stand from left to right and share no place", () => {
    const full = tasksOf({ todo: 40, doing: 40, blocked: 40, done: 40 });
    const notes = pinnedNotesOf(full, FACE);
    const edges = (["todo", "doing", "blocked", "done"] as const).map(
      (status) => {
        const xs = notes
          .filter((note) => note.status === status)
          .map(({ x }) => x);
        return [
          Math.min(...xs) - NOTE_WIDTH_PX / 2,
          Math.max(...xs) + NOTE_WIDTH_PX / 2,
        ];
      },
    );
    for (let column = 1; column < edges.length; column += 1) {
      expect(edges[column][0]).toBeGreaterThan(edges[column - 1][1]);
    }
  });

  test("the notes beyond the grid hang loose over the others, and the first ones stay in order", () => {
    const full = pinnedNotesOf(tasksOf({ todo: PLACES }), FACE);
    const crowded = pinnedNotesOf(tasksOf({ todo: PLACES + 1 }), FACE);
    expect(crowded.slice(0, PLACES)).toEqual(full);
    const [loose] = crowded.slice(PLACES);
    expect(overlappingPairsOf([...full, loose])).toBeGreaterThan(0);
  });

  test("every note hangs inside its column, at every width of the cork", () => {
    for (const face of [FACE, NARROWEST_FACE]) {
      const notes = pinnedNotesOf(tasksOf({ todo: 200 }), face);
      expect(notes).toHaveLength(200);
      for (const { x, y } of notes) {
        expect(x).toBeGreaterThanOrEqual(NOTE_WIDTH_PX / 2);
        expect(x).toBeLessThanOrEqual(face.width / 4);
        expect(y).toBeGreaterThanOrEqual(NOTE_HEIGHT_PX / 2);
        expect(y).toBeLessThanOrEqual(face.height - NOTE_HEIGHT_PX / 2);
      }
    }
  });

  test.each([10, 200 - PLACES])(
    "%i loose notes reach into each quarter of their column",
    (count) => {
      const loose = pinnedNotesOf(
        tasksOf({ todo: PLACES + count }),
        FACE,
      ).slice(PLACES);
      const middleX = FACE.width / 8;
      const middleY = FACE.height / 2;
      const quarters = new Set(
        loose.map(({ x, y }) => `${x < middleX} ${y < middleY}`),
      );
      expect(quarters.size).toBe(4);
    },
  );

  test("one loose note hides no other note, whatever its card is", () => {
    const grid = pinnedNotesOf(tasksOf({ todo: PLACES }), FACE);
    const ids = idsOf("todo", PLACES);
    for (const extraId of idsOf("extra", 500)) {
      const tasks = { ...NO_TASKS, todo: [...ids, extraId] };
      const loose = pinnedNotesOf(tasks, FACE)[PLACES];
      for (const note of grid) {
        const apart = Math.hypot(loose.x - note.x, loose.y - note.y);
        expect(apart).toBeGreaterThan(2);
      }
    }
  });

  test("done notes show the last ones of the column and never crowd", () => {
    const many = tasksOf({ done: 60 });
    const notes = pinnedNotesOf(many, FACE);
    expect(notes).toHaveLength(PLACES);
    expect(overlappingPairsOf(notes)).toBe(0);
    const last = { ...NO_TASKS, done: many.done.slice(-PLACES) };
    expect(notes).toEqual(pinnedNotesOf(last, FACE));
  });

  test("when a card leaves the grid, the next ones move up, and no other loose note moves", () => {
    const before = tasksOf({ todo: 40 });
    const after = { ...before, todo: before.todo.slice(1) };
    const looseBefore = pinnedNotesOf(before, FACE).slice(PLACES + 1);
    const looseAfter = pinnedNotesOf(after, FACE).slice(PLACES);
    expect(looseAfter).toEqual(looseBefore);
  });

  test("a change of a loose card moves no other note", () => {
    const before = tasksOf({ todo: 40 });
    const after = { ...before, todo: before.todo.slice(0, -1) };
    expect(pinnedNotesOf(after, FACE)).toEqual(
      pinnedNotesOf(before, FACE).slice(0, -1),
    );
  });
});

describe("CORK_BOARD_FACE", () => {
  const board = (tasks: TeamTasks | null, x: number) => ({
    tasks,
    center: { x, y: 0, z: 0 },
    size: { x: 244, y: 56, z: 0 },
  });

  test("changes its key with the tasks, not with the place of the board", () => {
    const { keyOf } = CORK_BOARD_FACE;
    const tasks = tasksOf({ todo: 2 });
    const key = keyOf(board(tasks, 0), FACE);
    expect(keyOf(board(tasks, 90), FACE)).toBe(key);
    expect(keyOf(board(tasksOf({ todo: 3 }), 0), FACE)).not.toBe(key);
    expect(keyOf(board(null, 0), FACE)).not.toBe(key);
  });

  test("keeps its key when a done task without a note changes", () => {
    const { keyOf } = CORK_BOARD_FACE;
    const tasks = tasksOf({ done: PLACES + 5 });
    const withoutOldest = { ...tasks, done: tasks.done.slice(1) };
    const withoutNewest = { ...tasks, done: tasks.done.slice(0, -1) };
    const key = keyOf(board(tasks, 0), FACE);
    expect(keyOf(board(withoutOldest, 0), FACE)).toBe(key);
    expect(keyOf(board(withoutNewest, 0), FACE)).not.toBe(key);
  });
});
