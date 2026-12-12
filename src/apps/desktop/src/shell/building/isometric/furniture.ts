// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  BufferGeometry,
  Color,
  Float32BufferAttribute,
  Shape,
  ShapeGeometry,
} from "three";
import { DECOR_COLORS, type DecorTone } from "./art/decor-colors";
import { liftToWorld } from "./isometric-layout";
import type { PropKind } from "./room-furniture";

/*
 * The props of the design copy that are not boxes: the leaves of a plant and
 * the hill on the picture (0051/D16). Each is a flat shape that faces the
 * viewer, with its colors in the vertices, so all plants share one mesh.
 * The shapes follow the design copy in screen px; a height on screen is a
 * larger world height, because the view looks down at the fixed angle.
 */

const CURVE_SEGMENTS = 6;
/** The parts of a prop overlap; each lies this far in front of the one before. */
const PART_SPACING = 0.05;

interface Part {
  shape: Shape;
  tone: DecorTone;
}

type Point = readonly [number, number];
type Curve = readonly [Point, Point, Point];

/** A point of the design copy, in screen px up from the base, in world units. */
function worldOf([x, y]: Point): [number, number] {
  return [x, liftToWorld(y)];
}

/** A leaf from the base: a curve out to its tip, and a curve back. */
function leaf(out: Curve, back: Curve): Shape {
  const shape = new Shape();
  shape.moveTo(0, 0);
  for (const curve of [out, back]) {
    const [first, second, end] = curve.map(worldOf);
    shape.bezierCurveTo(...first, ...second, ...end);
  }
  return shape;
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
  {
    shape: leaf(
      [
        [-14, 16],
        [-16, 28],
        [-8, 32],
      ],
      [
        [-4, 22],
        [0, 12],
        [0, 0],
      ],
    ),
    tone: "leaf-mid",
  },
  {
    shape: leaf(
      [
        [14, 14],
        [16, 26],
        [9, 32],
      ],
      [
        [4, 22],
        [0, 12],
        [0, 0],
      ],
    ),
    tone: "leaf-light",
  },
  {
    shape: leaf(
      [
        [-2, 18],
        [2, 28],
        [0, 38],
      ],
      [
        [6, 26],
        [6, 12],
        [0, 0],
      ],
    ),
    tone: "leaf-dark",
  },
];

const HILL_PARTS: readonly Part[] = [
  {
    shape: polygon([
      [-16, 0],
      [-4, 14],
      [4, 6],
      [12, 12],
      [18, 0],
    ]),
    tone: "hill",
  },
];

const PARTS_BY_KIND: Record<PropKind, readonly Part[]> = {
  plant: PLANT_PARTS,
  hill: HILL_PARTS,
};

/** One geometry for all parts of a prop, colored per vertex; later parts lie in front. */
export function propGeometry(kind: PropKind): BufferGeometry {
  const positions: number[] = [];
  const colors: number[] = [];
  const color = new Color();
  PARTS_BY_KIND[kind].forEach(({ shape, tone }, order) => {
    const part = new ShapeGeometry(shape, CURVE_SEGMENTS).toNonIndexed();
    const partPositions = part.getAttribute("position");
    color.set(DECOR_COLORS[tone]);
    for (let vertex = 0; vertex < partPositions.count; vertex += 1) {
      positions.push(
        partPositions.getX(vertex),
        partPositions.getY(vertex),
        order * PART_SPACING,
      );
      colors.push(color.r, color.g, color.b);
    }
    part.dispose();
  });
  const geometry = new BufferGeometry();
  geometry.setAttribute("position", new Float32BufferAttribute(positions, 3));
  geometry.setAttribute("color", new Float32BufferAttribute(colors, 3));
  return geometry;
}
