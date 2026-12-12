// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  CapsuleGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  IcosahedronGeometry,
  Quaternion,
  SphereGeometry,
  Vector3,
  type BufferGeometry,
} from "three";
import type { ArtKind } from "../../assets/characters/character-kind";
import { INK } from "../../assets/characters/eye-shapes";
import type { Point } from "../../assets/characters/eye-anchors";
import { CAP_BRIM_COLOR, MASCOT_COLORS } from "./art/mascot-colors";
import { CSS_PX_PER_ART_UNIT } from "./character-atlas";
import { mergedParts, type ColoredPart } from "./colored-parts";
import { liftToWorld, MASCOT_SIZE } from "./isometric-layout";

/*
 * The mascots of the Isometric style (0051/FR-009, D19): solid figures made
 * here from simple shapes, with no file, logo, or mark of a provider. Each
 * kind has its kind mascot, the solid form of its 0032 character: the same
 * body color and the same feature, read from its art in art units. The
 * general mascot is the kind mascot of the general character. A provider's
 * own mascot waits for the owner's decision (A15).
 */

/** A faded mascot keeps this much of its color, as the faded Flat art does. */
const FADED_SATURATION = 0.4;

/** Where a mascot stands in its art: the bottom middle of the body. */
const STAND_POINT: Point = { x: 32, y: 46 };
/** Few sides, so that the light shows each face. */
const ROUND_SIDES = 10;
const BODY_CAP_SEGMENTS = 3;
const STROKE_RADIUS = 0.75;
const ROD_SIDES = 5;
const UP = new Vector3(0, 1, 0);

/** The middle of the mascot's depth, where its features stand. */
const MIDDLE_DEPTH = -MASCOT_SIZE.depth / 2;

/** A point of the art, in art units, as a world point on the middle of the depth. */
function worldOf({ x, y }: Point): Vector3 {
  return new Vector3(
    (x - STAND_POINT.x) * CSS_PX_PER_ART_UNIT,
    liftToWorld((STAND_POINT.y - y) * CSS_PX_PER_ART_UNIT),
    MIDDLE_DEPTH,
  );
}

function worldLength(artUnits: number): number {
  return artUnits * CSS_PX_PER_ART_UNIT;
}

/** A shape along +y from the origin, turned and moved to run from `from` to `to`. */
function alongSegment(
  shape: BufferGeometry,
  length: number,
  from: Vector3,
  to: Vector3,
): BufferGeometry {
  const direction = to.clone().sub(from).normalize();
  return shape
    .translate(0, length / 2, 0)
    .applyQuaternion(new Quaternion().setFromUnitVectors(UP, direction))
    .translate(from.x, from.y, from.z);
}

function rod(from: Point, to: Point, color: string): ColoredPart {
  const start = worldOf(from);
  const end = worldOf(to);
  const length = start.distanceTo(end);
  const radius = worldLength(STROKE_RADIUS);
  return {
    geometry: alongSegment(
      new CylinderGeometry(radius, radius, length, ROD_SIDES),
      length,
      start,
      end,
    ),
    color,
  };
}

function cone(
  base: Point,
  tip: Point,
  radius: number,
  color: string,
): ColoredPart {
  const start = worldOf(base);
  const end = worldOf(tip);
  const length = start.distanceTo(end);
  return {
    geometry: alongSegment(
      new ConeGeometry(worldLength(radius), length, ROUND_SIDES / 2),
      length,
      start,
      end,
    ),
    color,
  };
}

function ball(center: Point, radius: number, color: string): ColoredPart {
  const { x, y, z } = worldOf(center);
  return {
    geometry: new IcosahedronGeometry(worldLength(radius), 1).translate(
      x,
      y,
      z,
    ),
    color,
  };
}

/**
 * The body: a rounded upright pill as wide and as tall as the art's body,
 * standing on the origin with its face at z = 0.
 */
function body(color: string): ColoredPart {
  const { width, height, depth } = MASCOT_SIZE;
  const unitRadius = 0.5;
  const middle = height / width - 2 * unitRadius;
  return {
    geometry: new CapsuleGeometry(
      unitRadius,
      middle,
      BODY_CAP_SEGMENTS,
      ROUND_SIDES,
    )
      .scale(width, width, depth)
      .translate(0, height / 2, -depth / 2),
    color,
  };
}

/** The cap of the codex art: a dome over the head and a band around it. */
function cap(color: string): ColoredPart[] {
  const { depth } = MASCOT_SIZE;
  const crownBase = worldOf({ x: 32, y: 19 });
  const crownTop = worldOf({ x: 32, y: 6 });
  const crownRadius = worldLength(15) + 1;
  const crown = new SphereGeometry(
    1,
    ROUND_SIDES,
    4,
    0,
    2 * Math.PI,
    0,
    Math.PI / 2,
  )
    .scale(crownRadius, crownTop.y - crownBase.y, depth / 2 + 1)
    .translate(crownBase.x, crownBase.y, crownBase.z);
  const brimMiddle = worldOf({ x: 32, y: 19.5 });
  const brimRadius = worldLength(17);
  const brim = new CylinderGeometry(
    brimRadius,
    brimRadius,
    liftToWorld(worldLength(3)),
    ROUND_SIDES,
  )
    .scale(1, 1, (depth / 2 + 3) / brimRadius)
    .translate(brimMiddle.x, brimMiddle.y, brimMiddle.z);
  return [
    { geometry: crown, color },
    { geometry: brim, color: CAP_BRIM_COLOR },
  ];
}

/** The parts of each kind's feature, as its art draws it. */
function featureOf(kind: ArtKind): ColoredPart[] {
  const { feature } = MASCOT_COLORS[kind];
  switch (kind) {
    case "claude":
      return [
        rod({ x: 32, y: 12 }, { x: 32, y: 6 }, INK),
        ball({ x: 32, y: 4.5 }, 2.5, feature),
      ];
    case "codex":
      return cap(feature);
    case "gemini":
      return [
        cone({ x: 24.5, y: 15.5 }, { x: 21, y: 5 }, 4, feature),
        cone({ x: 39.5, y: 15.5 }, { x: 43, y: 5 }, 4, feature),
      ];
    case "opencode":
      return [
        ball({ x: 15, y: 28 }, 4, feature),
        ball({ x: 49, y: 28 }, 4, feature),
      ];
    case "general":
      return [
        rod({ x: 32, y: 12 }, { x: 31, y: 8 }, feature),
        rod({ x: 31, y: 8 }, { x: 33, y: 5 }, feature),
        rod({ x: 33, y: 5 }, { x: 36, y: 4 }, feature),
      ];
    case "placeholder":
      return [];
  }
}

function fadedColorOf(color: string): string {
  const target = new Color(color);
  const { r, g, b } = target;
  const gray = (r + g + b) / 3;
  return `#${target.lerp(new Color(gray, gray, gray), 1 - FADED_SATURATION).getHexString()}`;
}

/**
 * The kind mascot of `kind`, standing on the origin with its face at z = 0,
 * with its colors in the vertices; a faded one keeps less of its color.
 */
export function mascotGeometry(
  kind: ArtKind,
  isFaded: boolean,
): BufferGeometry {
  const parts = [body(MASCOT_COLORS[kind].body), ...featureOf(kind)];
  const colored = parts.map(({ geometry, color }) => ({
    geometry,
    color: isFaded ? fadedColorOf(color) : color,
  }));
  const geometry = mergedParts(colored);
  for (const part of parts) part.geometry.dispose();
  return geometry;
}
