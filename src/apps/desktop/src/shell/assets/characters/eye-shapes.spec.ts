// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { EYE_ANCHORS } from "./eye-anchors";
import {
  CROSS_STROKE_WIDTH,
  INK,
  WHITE,
  eyeMarksOf,
  sleepSignPathsOf,
} from "./eye-shapes";

const anchors = EYE_ANCHORS.claude;
const FORWARD = { x: 0, y: 0 };

describe("eye marks", () => {
  test("open eyes are a white disc with an ink pupil, left eye first", () => {
    const marks = eyeMarksOf(anchors, "open", FORWARD);
    expect(marks).toHaveLength(4);
    expect(marks[0]).toEqual({
      type: "circle",
      cx: anchors.left.x,
      cy: anchors.left.y,
      r: anchors.radius,
      fill: WHITE,
    });
    expect(marks[1]).toMatchObject({ type: "circle", fill: INK });
    expect(marks[2]).toMatchObject({ cx: anchors.right.x });
  });

  test("the gaze moves each pupil by eye radii and keeps the white", () => {
    const [white, pupil] = eyeMarksOf(anchors, "open", { x: 0.5, y: 0.4 });
    expect(white).toMatchObject({ cx: anchors.left.x, cy: anchors.left.y });
    expect(pupil).toMatchObject({
      cx: anchors.left.x + 0.5 * anchors.radius,
      cy: anchors.left.y + 0.4 * anchors.radius,
      r: anchors.radius / 2,
    });
  });

  test("half eyes are the lower half of the disc and of the pupil", () => {
    const marks = eyeMarksOf(anchors, "half", { x: 0.5, y: 0 });
    expect(marks).toHaveLength(4);
    expect(marks[0]).toMatchObject({ type: "path", fill: WHITE });
    expect(marks[1]).toMatchObject({ type: "path", fill: INK });
    const pupilPath = (marks[1] as { d: string }).d;
    expect(
      pupilPath.startsWith(
        `M${anchors.left.x + 0.5 * anchors.radius - anchors.radius / 2} `,
      ),
    ).toBe(true);
  });

  test("closed eyes are one drooping stroke each with no fill", () => {
    const marks = eyeMarksOf(anchors, "closed", FORWARD);
    expect(marks).toHaveLength(2);
    const [left] = marks;
    expect(left).toEqual({
      type: "path",
      d: `M${anchors.left.x - anchors.radius} ${anchors.left.y}Q${anchors.left.x} ${anchors.left.y + anchors.radius * 0.8} ${anchors.left.x + anchors.radius} ${anchors.left.y}`,
    });
  });

  test("cross eyes are two strokes in one heavier path each", () => {
    const marks = eyeMarksOf(anchors, "cross", FORWARD);
    expect(marks).toHaveLength(2);
    expect(marks[0]).toMatchObject({
      type: "path",
      strokeWidth: CROSS_STROKE_WIDTH,
    });
    expect((marks[0] as { d: string }).d.match(/M/g)).toHaveLength(2);
  });
});

describe("sleep sign", () => {
  test("a big and a small zed, the small one up and to the right", () => {
    const [big, small] = sleepSignPathsOf({ x: 46, y: 12 });
    expect(big).toBe("M46 12h5l-5 5h5");
    expect(small).toBe("M52 6h3.5l-3.5 3.5h3.5");
  });
});
