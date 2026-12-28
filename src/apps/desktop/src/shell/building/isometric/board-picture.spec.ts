// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";

import { createBoardPicture } from "./board-picture";

interface TestBoard {
  name: string;
  size: { x: number; y: number; z: number };
}

function boardOf(name: string, width = 160): TestBoard {
  return { name, size: { x: width, y: 50, z: 0 } };
}

/** A canvas whose context takes every call and draws nothing. */
function blankCanvas(): HTMLCanvasElement {
  const context = new Proxy({}, { get: () => () => undefined });
  return {
    width: 0,
    height: 0,
    getContext: () => context,
  } as unknown as HTMLCanvasElement;
}

function pictureWithLog() {
  const painted: string[] = [];
  const picture = createBoardPicture<TestBoard>(blankCanvas(), {
    keyOf: ({ name }) => name,
    paint: (_context, { name }) => painted.push(name),
  });
  /** The names of the boards that the last update painted. */
  const takePainted = () => painted.splice(0);
  return { picture, takePainted };
}

describe("createBoardPicture (0115/SC-004)", () => {
  test("paints every board at first, and none while nothing changes", () => {
    const { picture, takePainted } = pictureWithLog();
    const boards = [boardOf("a"), boardOf("b"), boardOf("c")];
    expect(picture.update(boards, 1)).toBe("size");
    expect(takePainted()).toEqual(["a", "b", "c"]);
    expect(picture.update([...boards], 1)).toBe("none");
    expect(takePainted()).toEqual([]);
  });

  test("paints only the board that changed, and leaves each one in its place", () => {
    const { picture, takePainted } = pictureWithLog();
    picture.update([boardOf("a"), boardOf("b"), boardOf("c")], 1);
    const rects = picture.rects();
    takePainted();
    const change = picture.update(
      [boardOf("a"), boardOf("b2"), boardOf("c")],
      1,
    );
    expect(change).toBe("faces");
    expect(takePainted()).toEqual(["b2"]);
    expect(picture.rects()).toEqual(rects);
  });

  test("paints every board again for another number, size, or pixel density", () => {
    const { picture, takePainted } = pictureWithLog();
    picture.update([boardOf("a")], 1);
    takePainted();
    const more = [boardOf("a"), boardOf("b")];
    const wider = [boardOf("a", 200), boardOf("b", 200)];
    for (const [boards, pixelRatio] of [
      [more, 1],
      [wider, 1],
      [wider, 2],
    ] as const) {
      expect(picture.update(boards, pixelRatio)).toBe("size");
      expect(takePainted()).toEqual(["a", "b"]);
    }
  });
});
