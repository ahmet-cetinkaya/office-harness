// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  ConeGeometry,
  Quaternion,
  Shape,
  ShapeGeometry,
  Vector3,
  type BufferGeometry,
} from "three";
import { DECOR_COLORS, type DecorTone } from "./art/decor-colors";
import { mergedParts } from "./colored-parts";
import { liftToWorld } from "./isometric-layout";
import type { PropKind } from "./room-furniture";

/*
 * The props that are not boxes (0051/D18): the leaves of a plant, solid
 * blades that lean out of the pot, and the hill painted on the picture. Each
 * prop is one geometry with its colors in the vertices and one normal per
 * face, so all plants share one mesh and the light shades every blade. The
 * shapes follow the design copy in screen px; a height on screen is a larger
 * world height, because the view looks down at the fixed angle.
 */

const CURVE_SEGMENTS = 6;
const LEAF_RADIUS = 4;
/** A leaf is a narrow pyramid with this many sides. */
const LEAF_SIDES = 5;
/** The painting lies a little in front of the paper, so it wins the depth test. */
const PAINT_OFFSET = 0.05;
const UP = new Vector3(0, 1, 0);

interface Part {
  geometry: BufferGeometry;
  tone: DecorTone;
}

type Point = readonly [number, number];

/** A point of the design copy, in screen px up from the base, in world units. */
function worldOf([x, y]: Point): [number, number] {
  return [x, liftToWorld(y)];
}

/**
 * A leaf from the base to its tip: `across` and `up` in screen px as the
 * design copy draws it, and `toward` in world units toward the viewer.
 */
function leaf(across: number, up: number, toward: number): BufferGeometry {
  const tip = new Vector3(...worldOf([across, up]), toward);
  const length = tip.length();
  const blade = new ConeGeometry(LEAF_RADIUS, length, LEAF_SIDES);
  blade.translate(0, length / 2, 0);
  return blade.applyQuaternion(
    new Quaternion().setFromUnitVectors(UP, tip.normalize()),
  );
}

function polygon(points: readonly Point[]): Shape {
  const [start, ...rest] = points.map(worldOf);
  const shape = new Shape();
  shape.moveTo(...start);
  for (const point of rest) shape.lineTo(...point);
  shape.closePath();
  return shape;
}

const PLANT_PARTS: readonly Part[] = [
  { geometry: leaf(-8, 32, -4), tone: "leaf-mid" },
  { geometry: leaf(9, 32, -3), tone: "leaf-light" },
  { geometry: leaf(0, 38, -5), tone: "leaf-dark" },
  { geometry: leaf(-6, 26, 6), tone: "leaf-light" },
  { geometry: leaf(6, 24, 6), tone: "leaf-mid" },
];

const HILL_PARTS: readonly Part[] = [
  {
    geometry: new ShapeGeometry(
      polygon([
        [-16, 0],
        [-4, 14],
        [4, 6],
        [12, 12],
        [18, 0],
      ]),
      CURVE_SEGMENTS,
    ).translate(0, 0, PAINT_OFFSET),
    tone: "hill",
  },
];

const PARTS_BY_KIND: Record<PropKind, readonly Part[]> = {
  plant: PLANT_PARTS,
  hill: HILL_PARTS,
};

/** One geometry for all parts of a prop, colored per vertex, with a normal per face. */
export function propGeometry(kind: PropKind): BufferGeometry {
  return mergedParts(
    PARTS_BY_KIND[kind].map(({ geometry, tone }) => ({
      geometry,
      color: DECOR_COLORS[tone],
    })),
  );
}
