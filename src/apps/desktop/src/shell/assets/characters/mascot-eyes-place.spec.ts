// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  CSS_PX_PER_ART_UNIT,
  EYES_BOX,
} from "../../building/isometric/character-atlas";
import {
  mascotPictureFiles,
  mascotPicture,
} from "../../building/isometric/mascot-picture";
import {
  eyesQuadAt,
  project,
  type WorldPoint,
} from "../../building/isometric/isometric-layout";
import { STAND_POINT } from "../../building/isometric/mascots";
import { EYE_ANCHORS, type Point } from "./eye-anchors";
import { PICTURE_FRAME_FACTOR, PICTURE_FRAME_ORIGIN } from "./mascot-looks";

/** How far the eye panel of the scene may lie from `EYES_BOX`: it stands 1/6 art unit below the face (0076/D3). */
const PLACE_TOLERANCE = 0.2;
const ORIGIN: WorldPoint = { x: 0, y: 0, z: 0 };
/**
 * The eyes that stand over an empty cell of the figure, in the scene too: the
 * pi blocks leave the cell under the right eye open, and the scene draws its
 * eye panel there all the same, so the picture shows them as the desk does.
 */
const EYES_OVER_AIR = new Set(["pi:chosen:right"]);

/** Where a world point shows in the picture, in art units. */
function pictureOf(world: WorldPoint): Point {
  const { x, y } = project(world);
  return {
    x: STAND_POINT.x + x / CSS_PX_PER_ART_UNIT,
    y: STAND_POINT.y + y / CSS_PX_PER_ART_UNIT,
  };
}

/** The point of the frame that the CSS scale of the character component puts `point` at. */
function scaledOf(point: Point): Point {
  return {
    x:
      PICTURE_FRAME_ORIGIN.x +
      (point.x - PICTURE_FRAME_ORIGIN.x) * PICTURE_FRAME_FACTOR,
    y:
      PICTURE_FRAME_ORIGIN.y +
      (point.y - PICTURE_FRAME_ORIGIN.y) * PICTURE_FRAME_FACTOR,
  };
}

function isInside(point: Point, polygon: readonly Point[]): boolean {
  return polygon.reduce((isIn, from, index) => {
    const to = polygon[(index + 1) % polygon.length];
    const crosses =
      from.y > point.y !== to.y > point.y &&
      point.x <
        ((to.x - from.x) * (point.y - from.y)) / (to.y - from.y) + from.x;
    return crosses ? !isIn : isIn;
  }, false);
}

describe("the place of the eyes on the mascot pictures (0076/SC-001)", () => {
  test("the frame origin is the stand point of the scene", () => {
    expect(PICTURE_FRAME_ORIGIN).toEqual(STAND_POINT);
  });

  test("the eye panel of the scene, in picture coordinates, is the eyes box", () => {
    const { center, size } = eyesQuadAt(ORIGIN, 0);
    const topLeft = pictureOf({
      x: center.x - size.x / 2,
      y: center.y + size.y / 2,
      z: center.z,
    });
    const bottomRight = pictureOf({
      x: center.x + size.x / 2,
      y: center.y - size.y / 2,
      z: center.z,
    });
    expect(Math.abs(topLeft.x - EYES_BOX.x)).toBeLessThan(PLACE_TOLERANCE);
    expect(Math.abs(topLeft.y - EYES_BOX.y)).toBeLessThan(PLACE_TOLERANCE);
    expect(
      Math.abs(bottomRight.x - (EYES_BOX.x + EYES_BOX.width)),
    ).toBeLessThan(PLACE_TOLERANCE);
    expect(
      Math.abs(bottomRight.y - (EYES_BOX.y + EYES_BOX.height)),
    ).toBeLessThan(PLACE_TOLERANCE);
  });

  describe.each(mascotPictureFiles())("$name", (file) => {
    const { elements } = mascotPicture(
      file.kind,
      file.isFaded,
      file.partMakers,
    );
    const polygons = elements.flatMap((element) => element.polygons);
    const { left, right } = EYE_ANCHORS[file.kind];

    test.each([
      ["left", left],
      ["right", right],
    ])("the %s eye stands on a face", (side, anchor) => {
      const point = scaledOf(anchor);
      const isOverAir = EYES_OVER_AIR.has(`${file.kind}:${file.look}:${side}`);
      expect(polygons.some((polygon) => isInside(point, polygon))).toBe(
        !isOverAir,
      );
    });
  });
});
