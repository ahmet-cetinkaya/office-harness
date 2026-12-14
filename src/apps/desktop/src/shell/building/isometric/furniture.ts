// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  Color,
  ConeGeometry,
  CylinderGeometry,
  type InstancedMesh,
  Quaternion,
  Shape,
  ShapeGeometry,
  Vector3,
  type BufferGeometry,
} from "three";
import { DECOR_COLORS, type DecorTone } from "./art/decor-colors";
import { mergedParts } from "./colored-parts";
import { liftToWorld } from "./isometric-layout";
import type { PropKind, RoundPropKind } from "./room-furniture";
import type { SceneColors, SceneTone } from "./scene-colors";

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

const PARTS_BY_KIND: Record<
  Exclude<PropKind, RoundPropKind>,
  readonly Part[]
> = {
  plant: PLANT_PARTS,
  hill: HILL_PARTS,
};

/*
 * The round parts of the room props (0064/D5): the base and the shade of the
 * floor lamp and the jug of the water point, as the design copy draws them.
 * Each has one scene tone, which the scene sets on every instance, so the
 * vertices are white and the tone is their only color.
 */
const LAMP_BASE_RADIUS = 7;
const LAMP_BASE_HEIGHT = 2;
const LAMP_BASE_SIDES = 8;
const LAMP_SHADE_HEIGHT = 14;
const LAMP_SHADE_TOP_SHARE = 0.55;
const JUG_RADIUS = 8;
const JUG_HEIGHT = 18;
const JUG_TOP_SHARE = 0.9;
const HEXAGON_SIDES = 6;
const CUP_RADIUS = 4.1;
const CUP_HEIGHT = 8.4;
const CUP_TOP_SHARE = 1.2;
const DESK_SHADE_RADIUS = 6.5;
const DESK_SHADE_HEIGHT = 5;
const DESK_SHADE_TOP_SHARE = 0.6;
const POT_RADIUS = 4.5;
const POT_HEIGHT = 5;
const POT_TOP_SHARE = 1.3;
/*
 * A vertex of a three.js cylinder lies at (r sin t, r cos t), and the design
 * copy puts its first vertex on +x. A hexagon needs a start of a sixth of a
 * half turn to match; an octagon, whose vertices repeat every eighth turn,
 * needs none.
 */
const HEXAGON_START = Math.PI / 6;
const OCTAGON_START = 0;
const WHITE = "white";

/** The tone that the scene sets on each instance of a round part. */
export const ROUND_PROP_TONES: Record<RoundPropKind, SceneTone> = {
  "lamp-base": "laptop",
  "lamp-shade": "paper",
  "water-jug": "glass",
  "cup-body": "paper",
  "desk-lamp-shade": "laptop",
  "plant-pot": "pot",
};

/** A closed cylinder or frustum standing on y = 0, with its sides in the design copy's places. */
function roundPart(
  topRadius: number,
  bottomRadius: number,
  height: number,
  sides: number,
  start: number,
): BufferGeometry {
  return new CylinderGeometry(
    topRadius,
    bottomRadius,
    height,
    sides,
    1,
    false,
    start,
  ).translate(0, height / 2, 0);
}

const ROUND_PARTS: Record<RoundPropKind, () => BufferGeometry> = {
  "lamp-base": () =>
    roundPart(
      LAMP_BASE_RADIUS,
      LAMP_BASE_RADIUS,
      LAMP_BASE_HEIGHT,
      LAMP_BASE_SIDES,
      OCTAGON_START,
    ),
  "lamp-shade": () =>
    roundPart(
      LAMP_BASE_RADIUS * LAMP_SHADE_TOP_SHARE,
      LAMP_BASE_RADIUS,
      LAMP_SHADE_HEIGHT,
      HEXAGON_SIDES,
      HEXAGON_START,
    ),
  "water-jug": () =>
    roundPart(
      JUG_RADIUS * JUG_TOP_SHARE,
      JUG_RADIUS,
      JUG_HEIGHT,
      HEXAGON_SIDES,
      HEXAGON_START,
    ),
  "cup-body": () =>
    roundPart(
      CUP_RADIUS * CUP_TOP_SHARE,
      CUP_RADIUS,
      CUP_HEIGHT,
      HEXAGON_SIDES,
      HEXAGON_START,
    ),
  "desk-lamp-shade": () =>
    roundPart(
      DESK_SHADE_RADIUS * DESK_SHADE_TOP_SHARE,
      DESK_SHADE_RADIUS,
      DESK_SHADE_HEIGHT,
      HEXAGON_SIDES,
      HEXAGON_START,
    ),
  "plant-pot": () =>
    roundPart(
      POT_RADIUS * POT_TOP_SHARE,
      POT_RADIUS,
      POT_HEIGHT,
      HEXAGON_SIDES,
      HEXAGON_START,
    ),
};

export function isRoundKind(kind: PropKind): kind is RoundPropKind {
  return kind in ROUND_PROP_TONES;
}

/** A mesh of round room-prop parts, which the scene tints with the tone of the part. */
export interface TintedPropMesh {
  mesh: InstancedMesh;
  tone: SceneTone;
}

/** Sets the color of the tone of each tinted mesh, in the theme that `colors` holds, on every instance. */
export function tintRoundProps(
  meshes: readonly TintedPropMesh[],
  colors: SceneColors,
): void {
  const color = new Color();
  for (const { mesh, tone } of meshes) {
    for (let index = 0; index < mesh.count; index += 1) {
      mesh.setColorAt(index, color.set(colors[tone]));
    }
    if (mesh.instanceColor !== null) mesh.instanceColor.needsUpdate = true;
  }
}

function roundGeometry(kind: RoundPropKind): BufferGeometry {
  const part = ROUND_PARTS[kind]();
  const merged = mergedParts([{ geometry: part, color: WHITE }]);
  part.dispose();
  return merged;
}

/** One geometry for all parts of a prop, colored per vertex, with a normal per face. */
export function propGeometry(kind: PropKind): BufferGeometry {
  if (isRoundKind(kind)) return roundGeometry(kind);
  return mergedParts(
    PARTS_BY_KIND[kind].map(({ geometry, tone }) => ({
      geometry,
      color: DECOR_COLORS[tone],
    })),
  );
}
