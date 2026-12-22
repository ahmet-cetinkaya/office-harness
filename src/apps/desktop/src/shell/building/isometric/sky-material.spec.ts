// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { STRIP_PANES } from "./room-furniture";
import { skyCellOf } from "./sky-material";
import { SKY_PICTURE_COUNT } from "./sky-picture";

const cellsOfWindow = (window: number): [number, number][] =>
  Array.from({ length: STRIP_PANES }, (_, pane) =>
    skyCellOf(window * STRIP_PANES + pane),
  );

describe("the part of the sky that a pane shows (0092/FR-009)", () => {
  test("gives the panes of a window the columns of one picture, in order", () => {
    const cells = cellsOfWindow(0);
    expect(cells.map(([column]) => column)).toEqual([0, 1, 2]);
    expect(new Set(cells.map(([, row]) => row)).size).toBe(1);
  });

  test("gives neighbouring windows different pictures, and takes turns", () => {
    const rows = Array.from(
      { length: SKY_PICTURE_COUNT + 1 },
      (_, window) => cellsOfWindow(window)[0][1],
    );
    expect(new Set(rows.slice(0, SKY_PICTURE_COUNT)).size).toBe(
      SKY_PICTURE_COUNT,
    );
    expect(rows[SKY_PICTURE_COUNT]).toBe(rows[0]);
  });
});
