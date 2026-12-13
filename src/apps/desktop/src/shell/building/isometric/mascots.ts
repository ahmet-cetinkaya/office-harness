// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  BoxGeometry,
  CapsuleGeometry,
  Color,
  ConeGeometry,
  CylinderGeometry,
  ExtrudeGeometry,
  IcosahedronGeometry,
  MathUtils,
  Path,
  Quaternion,
  Shape,
  SphereGeometry,
  Vector2,
  Vector3,
  type BufferGeometry,
} from "three";
import type { ArtKind } from "../../assets/characters/character-kind";
import { INK } from "../../assets/characters/eye-shapes";
import type { Point } from "../../assets/characters/eye-anchors";
import {
  ARCH_COLOR_ROWS,
  BLOCKY_CREATURE_COLOR,
  CAP_BRIM_COLOR,
  CLOUD_COLORS,
  FADED_WASH_COLOR,
  MASCOT_COLORS,
  PI_BLOCK_COLORS,
  ROBOT_COLORS,
  TILE_COLORS,
} from "./art/mascot-colors";
import {
  CSS_PX_PER_ART_UNIT,
  type ArtBox,
  type EyeInk,
} from "./character-atlas";
import { mergedParts, type ColoredPart, type PartColor } from "./colored-parts";
import { liftToWorld, MASCOT_SIZE } from "./isometric-layout";

/*
 * The mascots of the Isometric style (0051/FR-009, D19): solid figures made
 * here from simple shapes, with no file, logo, or mark of a provider. Each
 * kind has its kind mascot, the solid form of its 0032 character: the same
 * body color and the same feature, read from its art in art units. The
 * general mascot is the kind mascot of the general character. A kind whose
 * look the owner chose (A15, OD-6) shows that one instead: for a tool, a
 * look-alike of a public look of the tool, and for the general kind a robot
 * head, each made here in the shape and colors of a reference picture,
 * without a logo or name.
 */

/** A faded mascot keeps this much of its color, as the faded Flat art does. */
const FADED_SATURATION = 0.4;
/** A faded mascot shows at the opacity of the faded Flat art. */
export const FADED_OPACITY = 0.55;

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

/** The point of the art, in art units, that a world point stands in front of. */
function artPointOf({ x, y }: Vector3): Point {
  return {
    x: x / CSS_PX_PER_ART_UNIT + STAND_POINT.x,
    y: STAND_POINT.y - y / liftToWorld(CSS_PX_PER_ART_UNIT),
  };
}

function hexOf(color: Color): string {
  return `#${color.getHexString()}`;
}

/** The color at `share` (0 to 1) of `colors`, spread evenly from the first to the last. */
function colorAlong(colors: readonly string[], share: number): Color {
  const position = MathUtils.clamp(share, 0, 1) * (colors.length - 1);
  const index = Math.min(Math.floor(position), colors.length - 2);
  return new Color(colors[index]).lerp(
    new Color(colors[index + 1]),
    position - index,
  );
}

/** Colors that run evenly down the art from the art height `top` to `bottom`. */
function gradientDown(
  colors: readonly string[],
  top: number,
  bottom: number,
): PartColor {
  return (point) =>
    hexOf(colorAlong(colors, (artPointOf(point).y - top) / (bottom - top)));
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

/** A box over `box` of the art, with its face at `front` and `thickness` deep. */
function plate(
  box: ArtBox,
  front: number,
  thickness: number,
  color: PartColor,
): ColoredPart {
  const { x, y } = worldOf({
    x: box.x + box.width / 2,
    y: box.y + box.height / 2,
  });
  return {
    geometry: new BoxGeometry(
      worldLength(box.width),
      liftToWorld(worldLength(box.height)),
      thickness,
    ).translate(x, y, front - thickness / 2),
    color,
  };
}

/** A box of the art from `left`, `top` to `right`, `bottom`, as deep as a mascot. */
function block(
  left: number,
  top: number,
  right: number,
  bottom: number,
  color: string,
): ColoredPart {
  const box = { x: left, y: top, width: right - left, height: bottom - top };
  return plate(box, 0, MASCOT_SIZE.depth, color);
}

/** How round the edges of a slab are by default, in world units. */
const SLAB_BEVEL = 1;
const SLAB_BEVEL_SEGMENTS = 2;
const CORNER_POINTS = 4;

function flatPointsOf(outline: readonly Point[]): Vector2[] {
  return outline.map((point) => {
    const { x, y } = worldOf(point);
    return new Vector2(x, y);
  });
}

/** A flat solid: its outline in the art, its face at `front`, and its round edges. */
interface Slab {
  outline: readonly Point[];
  holes?: readonly (readonly Point[])[];
  front: number;
  thickness: number;
  bevel?: number;
  color: PartColor;
}

function slab({
  outline,
  holes = [],
  front,
  thickness,
  bevel = SLAB_BEVEL,
  color,
}: Slab): ColoredPart {
  const shape = new Shape(flatPointsOf(outline));
  shape.holes = holes.map((hole) => new Path(flatPointsOf(hole)));
  const depth = thickness - 2 * bevel;
  const geometry = new ExtrudeGeometry(shape, {
    depth,
    bevelEnabled: true,
    bevelThickness: bevel,
    bevelSize: bevel,
    bevelOffset: -bevel,
    bevelSegments: SLAB_BEVEL_SEGMENTS,
  });
  return {
    geometry: geometry.translate(0, 0, front - depth - bevel),
    color,
  };
}

/** The outline of `box` of the art with corners rounded by `radius`. */
function roundedBoxOutline(box: ArtBox, radius: number): Point[] {
  const left = box.x + radius;
  const right = box.x + box.width - radius;
  const top = box.y + radius;
  const bottom = box.y + box.height - radius;
  const cornerCenters = [
    { x: left, y: top },
    { x: right, y: top },
    { x: right, y: bottom },
    { x: left, y: bottom },
  ];
  return cornerCenters.flatMap((center, corner) =>
    Array.from({ length: CORNER_POINTS + 1 }, (_, step) => {
      const angle = Math.PI + (corner + step / CORNER_POINTS) * (Math.PI / 2);
      return {
        x: center.x + radius * Math.cos(angle),
        y: center.y + radius * Math.sin(angle),
      };
    }),
  );
}

/**
 * The provider mascot of the claude kind: a blocky creature with a body wider
 * than tall, two short arms, and four short legs, in its brand color. Its face
 * covers the eye panel, so it shows the eyes of its status like every mascot.
 */
function blockyCreature(): ColoredPart[] {
  const color = BLOCKY_CREATURE_COLOR;
  return [
    block(14, 18, 50, 41, color),
    block(11, 26, 14, 32, color),
    block(50, 26, 53, 32, color),
    block(16, 41, 20, 46, color),
    block(22, 41, 26, 46, color),
    block(38, 41, 42, 46, color),
    block(44, 41, 48, 46, color),
  ];
}

/** The cloud is a disc of this radius in art units, with its middle here. */
const CLOUD_RADIUS = 19.5;
const CLOUD_CENTER: Point = { x: 32, y: STAND_POINT.y - CLOUD_RADIUS };
/**
 * The cloud's edge is the outline of round lobes around its middle, as on the
 * reference look: this many, the first at this angle (clockwise from the
 * right), each this far out and this big, as shares of the cloud's radius.
 */
const CLOUD_LOBES = 6;
const CLOUD_FIRST_LOBE = Math.PI / 12;
const CLOUD_LOBE_REACH = 0.4;
const CLOUD_LOBE_SIZE = 0.6;
const CLOUD_EDGE_POINTS = 72;
const CLOUD_BEVEL = 3;

/** How far the edge of the cloud is from its middle at `angle`, in art units. */
function cloudReachAt(angle: number): number {
  const reach = CLOUD_LOBE_REACH * CLOUD_RADIUS;
  const size = CLOUD_LOBE_SIZE * CLOUD_RADIUS;
  const lobeAngles = Array.from(
    { length: CLOUD_LOBES },
    (_, lobe) => CLOUD_FIRST_LOBE + (lobe * 2 * Math.PI) / CLOUD_LOBES,
  );
  // The far side of each lobe along the ray; the lobes are big enough to cross every ray.
  return Math.max(
    ...lobeAngles.map((lobeAngle) => {
      const across = reach * Math.sin(angle - lobeAngle);
      return (
        reach * Math.cos(angle - lobeAngle) +
        Math.sqrt(size * size - across * across)
      );
    }),
  );
}

function cloudOutline(): Point[] {
  return Array.from({ length: CLOUD_EDGE_POINTS }, (_, step) => {
    const angle = (step * 2 * Math.PI) / CLOUD_EDGE_POINTS;
    const reach = cloudReachAt(angle);
    return {
      x: CLOUD_CENTER.x + reach * Math.cos(angle),
      y: CLOUD_CENTER.y + reach * Math.sin(angle),
    };
  });
}

/**
 * The provider mascot of the codex kind: a puffy cloud of round lobes,
 * lavender at the top and blue at the bottom, with the eyes on its middle.
 */
function cloud(): ColoredPart[] {
  const top = CLOUD_CENTER.y - CLOUD_RADIUS;
  return [
    slab({
      outline: cloudOutline(),
      front: 0,
      thickness: MASCOT_SIZE.depth,
      bevel: CLOUD_BEVEL,
      color: gradientDown(CLOUD_COLORS, top, STAND_POINT.y),
    }),
  ];
}

/** One height of the arch: its half width there, in art units. */
interface ArchRow {
  y: number;
  halfWidth: number;
}

/** The outer edge of the arch from its top down, after the reference look. */
const ARCH_OUTER: readonly ArchRow[] = [
  { y: 7, halfWidth: 0 },
  { y: 7.7, halfWidth: 2.5 },
  { y: 9.2, halfWidth: 4.7 },
  { y: 10.7, halfWidth: 6.1 },
  { y: 12.1, halfWidth: 7.1 },
  { y: 13.6, halfWidth: 7.8 },
  { y: 16.6, halfWidth: 9.1 },
  { y: 19.5, halfWidth: 10 },
  { y: 22.4, halfWidth: 10.8 },
  { y: 25.4, halfWidth: 11.6 },
  { y: 28.3, halfWidth: 12.5 },
  { y: 31.3, halfWidth: 13.5 },
  { y: 34.2, halfWidth: 14.5 },
  { y: 37.1, halfWidth: 15.8 },
  { y: 40.1, halfWidth: 17.6 },
  { y: 41.5, halfWidth: 19.1 },
  { y: 43, halfWidth: 20.3 },
  { y: 44.5, halfWidth: 20.6 },
  { y: 46, halfWidth: 20.6 },
];
/**
 * The edge of the gap between the legs, from its top down. The gap starts
 * below the eyes, lower than on the reference look, so the eyes sit on the arch.
 */
const ARCH_GAP: readonly ArchRow[] = [
  { y: 34, halfWidth: 0 },
  { y: 34.5, halfWidth: 2.8 },
  { y: 35.4, halfWidth: 5 },
  { y: 36.4, halfWidth: 6.4 },
  { y: 38.3, halfWidth: 8.3 },
  { y: 40.2, halfWidth: 10 },
  { y: 42.2, halfWidth: 12 },
  { y: 44.1, halfWidth: 14.7 },
  { y: 45, halfWidth: 16.5 },
  { y: 46, halfWidth: 17 },
];
const ARCH_TOP = ARCH_OUTER[0].y;
/** Below this art height the arch is all in the colors of the last row. */
const ARCH_COLOR_BOTTOM = 31;
const ARCH_THICKNESS = 16;

function halfWidthAt(rows: readonly ArchRow[], y: number): number {
  const next = rows.findIndex((row) => row.y >= y);
  if (next <= 0) return rows[next === 0 ? 0 : rows.length - 1].halfWidth;
  const above = rows[next - 1];
  const below = rows[next];
  const share = (y - above.y) / (below.y - above.y);
  return MathUtils.lerp(above.halfWidth, below.halfWidth, share);
}

function archSide(rows: readonly ArchRow[], side: -1 | 1): Point[] {
  return rows.map(({ y, halfWidth }) => ({
    x: STAND_POINT.x + side * halfWidth,
    y,
  }));
}

/** Up the outer left edge, down the outer right, up the gap's right edge, down its left. */
function archOutline(): Point[] {
  return [
    ...archSide(ARCH_OUTER, -1).reverse(),
    ...archSide(ARCH_OUTER, 1).slice(1),
    ...archSide(ARCH_GAP, 1).reverse(),
    ...archSide(ARCH_GAP, -1).slice(1),
  ];
}

/** The color of the arch at a point: across its row from left to right, then down the rows. */
function archColorAt(point: Vector3): string {
  const { x, y } = artPointOf(point);
  const side = (x - STAND_POINT.x) / halfWidthAt(ARCH_OUTER, y);
  const rowColors = ARCH_COLOR_ROWS.map((row) =>
    hexOf(colorAlong(row, (side + 1) / 2)),
  );
  return hexOf(
    colorAlong(rowColors, (y - ARCH_TOP) / (ARCH_COLOR_BOTTOM - ARCH_TOP)),
  );
}

/**
 * The provider mascot of the gemini kind: an arch like a letter A without its
 * bar, warm at the top and blue at its feet, with the eyes on its upper part.
 */
function arch(): ColoredPart[] {
  return [
    slab({
      outline: archOutline(),
      front: 0,
      thickness: ARCH_THICKNESS,
      color: archColorAt,
    }),
  ];
}

const TILE_BOX: ArtBox = { x: 11.5, y: 9, width: 41, height: 37 };
const TILE_CORNER = 7;
const TILE_FRONT = -1.5;
const TILE_BEVEL = 2;
const FRAME_BOX: ArtBox = { x: 17, y: 14, width: 30, height: 27 };
const FRAME_CORNER = 1;
const FRAME_THICKNESS = 2.5;
const SCREEN_BOX: ArtBox = { x: 21, y: 18, width: 22, height: 17 };
const SCREEN_TOP_HEIGHT = 8;
const SCREEN_FRONT = -1;
const SCREEN_THICKNESS = 1;

/**
 * The provider mascot of the opencode kind: a dark tile with round corners,
 * a light frame on its face, and a dark screen in the frame with the eyes on it.
 */
function framedTile(): ColoredPart[] {
  const { tile, frame, screenTop, screenBottom } = TILE_COLORS;
  const tileBottom = TILE_BOX.y + TILE_BOX.height;
  const frameBottom = FRAME_BOX.y + FRAME_BOX.height;
  const screenTopBox = { ...SCREEN_BOX, height: SCREEN_TOP_HEIGHT };
  const screenBottomBox = {
    ...SCREEN_BOX,
    y: SCREEN_BOX.y + SCREEN_TOP_HEIGHT,
    height: SCREEN_BOX.height - SCREEN_TOP_HEIGHT,
  };
  return [
    slab({
      outline: roundedBoxOutline(TILE_BOX, TILE_CORNER),
      front: TILE_FRONT,
      thickness: MASCOT_SIZE.depth + TILE_FRONT,
      bevel: TILE_BEVEL,
      color: gradientDown(tile, TILE_BOX.y, tileBottom),
    }),
    slab({
      outline: roundedBoxOutline(FRAME_BOX, FRAME_CORNER),
      holes: [roundedBoxOutline(SCREEN_BOX, FRAME_CORNER)],
      front: 0,
      thickness: FRAME_THICKNESS,
      color: gradientDown(frame, FRAME_BOX.y, frameBottom),
    }),
    plate(screenTopBox, SCREEN_FRONT, SCREEN_THICKNESS, screenTop),
    plate(screenBottomBox, SCREEN_FRONT, SCREEN_THICKNESS, screenBottom),
  ];
}

const HEAD_BOX: ArtBox = { x: 13, y: 10, width: 38, height: 36 };
const HEAD_CORNER = 12;
const HEAD_FRONT = -1;
const HEAD_BEVEL = 3;
const VISOR_BOX: ArtBox = { x: 17, y: 16, width: 30, height: 22 };
const VISOR_CORNER = 7;
const VISOR_THICKNESS = 2;
const EAR_RADIUS = 3.5;

/**
 * The general mascot in the look the owner chose: a white robot head with a black
 * visor that carries the eyes, and two small pointed ears, without arms.
 */
function robotHead(): ColoredPart[] {
  const { head, visor } = ROBOT_COLORS;
  return [
    slab({
      outline: roundedBoxOutline(HEAD_BOX, HEAD_CORNER),
      front: HEAD_FRONT,
      thickness: MASCOT_SIZE.depth + HEAD_FRONT,
      bevel: HEAD_BEVEL,
      color: head,
    }),
    slab({
      outline: roundedBoxOutline(VISOR_BOX, VISOR_CORNER),
      front: 0,
      thickness: VISOR_THICKNESS,
      color: visor,
    }),
    cone({ x: 21, y: 11.5 }, { x: 18.5, y: 6 }, EAR_RADIUS, head),
    cone({ x: 43, y: 11.5 }, { x: 45.5, y: 6 }, EAR_RADIUS, head),
  ];
}

/** The look-alike of the pi kind is a grid of this many cells on a side. */
const PI_GRID_SIZE = 4;
const PI_CELL_SIZE = 10;
/** The grid is as wide as it is tall, centered on the middle of the art and standing on the floor. */
const PI_GRID_LEFT = STAND_POINT.x - (PI_GRID_SIZE * PI_CELL_SIZE) / 2;
const PI_GRID_TOP = STAND_POINT.y - PI_GRID_SIZE * PI_CELL_SIZE;

/** A cell of the grid, counted from the top left. */
export interface PiCell {
  row: number;
  column: number;
}

/** The cells of each color of the look-alike of the pi kind (0053/A7). */
export const PI_CELLS: readonly { color: string; cells: readonly PiCell[] }[] =
  [
    {
      color: PI_BLOCK_COLORS.coral,
      cells: [
        { row: 0, column: 0 },
        { row: 0, column: 1 },
        { row: 0, column: 2 },
        { row: 1, column: 2 },
      ],
    },
    {
      color: PI_BLOCK_COLORS.blue,
      cells: [
        { row: 1, column: 0 },
        { row: 2, column: 0 },
        { row: 3, column: 0 },
        { row: 2, column: 1 },
      ],
    },
    {
      color: PI_BLOCK_COLORS.yellow,
      cells: [
        { row: 2, column: 3 },
        { row: 3, column: 3 },
      ],
    },
  ];

/** The box of `cell` in the art, in art units. */
export function piCellBox({ row, column }: PiCell): ArtBox {
  return {
    x: PI_GRID_LEFT + column * PI_CELL_SIZE,
    y: PI_GRID_TOP + row * PI_CELL_SIZE,
    width: PI_CELL_SIZE,
    height: PI_CELL_SIZE,
  };
}

/**
 * The provider mascot of the pi kind: square blocks, each as deep as it is
 * wide, that form the pi shape of the reference look in its three colors.
 * The eye panel stands where the art of every kind puts it, on the front.
 */
function piBlocks(): ColoredPart[] {
  const depth = worldLength(PI_CELL_SIZE);
  return PI_CELLS.flatMap(({ color, cells }) =>
    cells.map((cell) => plate(piCellBox(cell), 0, depth, color)),
  );
}

/** A mascot in a chosen look: its parts, and the ink of the eyes that suits its face. */
interface ChosenMascot {
  parts: () => ColoredPart[];
  eyeInk: EyeInk;
  /** Faded, it stays opaque and is washed toward gray, so it never looks like glass. */
  isOpaqueWhenFaded?: boolean;
}

/**
 * The mascots in the looks that the owner chose (A15, OD-6). A kind that is not
 * listed shows its kind mascot, so taking a line out turns its kind back.
 */
const CHOSEN_MASCOTS: Partial<Record<ArtKind, ChosenMascot>> = {
  claude: { parts: blockyCreature, eyeInk: "dark" },
  codex: { parts: cloud, eyeInk: "dark" },
  gemini: { parts: arch, eyeInk: "dark" },
  opencode: { parts: framedTile, eyeInk: "light", isOpaqueWhenFaded: true },
  pi: { parts: piBlocks, eyeInk: "dark" },
  general: { parts: robotHead, eyeInk: "light" },
};

/** The ink of the eyes on the mascot of `kind`: light on a dark face. */
export function eyeInkOf(kind: ArtKind): EyeInk {
  return CHOSEN_MASCOTS[kind]?.eyeInk ?? "dark";
}

/** Whether the faded mascot of `kind` lets the room show through it, as the faded Flat art does. */
export function isSeeThroughWhenFaded(kind: ArtKind): boolean {
  return CHOSEN_MASCOTS[kind]?.isOpaqueWhenFaded !== true;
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
    case "pi":
      return [ball({ x: 32, y: 8 }, 4.5, feature)];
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
  return hexOf(target.lerp(new Color(gray, gray, gray), 1 - FADED_SATURATION));
}

/**
 * The faded color of an opaque mascot: washed toward gray by as much as a
 * see-through faded mascot lets the room through.
 */
function washedFadedColorOf(color: string): string {
  return hexOf(
    new Color(fadedColorOf(color)).lerp(
      new Color(FADED_WASH_COLOR),
      1 - FADED_OPACITY,
    ),
  );
}

function fadedPartColorOf(
  color: PartColor,
  fade: (color: string) => string,
): PartColor {
  if (typeof color === "string") return fade(color);
  return (point) => fade(color(point));
}

type PartMaker = () => ColoredPart[];

/** The kind whose kind mascot is the general mascot. */
const GENERAL_KIND: ArtKind = "general";

function kindMascotParts(kind: ArtKind): ColoredPart[] {
  return [body(MASCOT_COLORS[kind].body), ...featureOf(kind)];
}

/**
 * The ways to make the mascot of `kind`, best first: the look the owner chose,
 * the kind mascot, then the general mascot that every other program shows,
 * and its own kind mascot last (0051/FR-009).
 */
export function partMakersOf(kind: ArtKind): PartMaker[] {
  const makers = [
    CHOSEN_MASCOTS[kind]?.parts,
    () => kindMascotParts(kind),
    CHOSEN_MASCOTS[GENERAL_KIND]?.parts,
    () => kindMascotParts(GENERAL_KIND),
  ];
  return makers.filter((maker) => maker !== undefined);
}

/** The parts of the first maker that does not fail; the last failure stands if all fail. */
function firstMadeParts(makers: readonly PartMaker[]): ColoredPart[] {
  const [maker, ...fallbacks] = makers;
  if (fallbacks.length === 0) return maker();
  try {
    return maker();
  } catch {
    return firstMadeParts(fallbacks);
  }
}

/**
 * The mascot of `kind`, standing on the origin with its face at z = 0,
 * with its colors in the vertices; a faded one keeps less of its color. A
 * mascot that cannot be made gives way to the next of `partMakers`.
 */
export function mascotGeometry(
  kind: ArtKind,
  isFaded: boolean,
  partMakers: readonly PartMaker[] = partMakersOf(kind),
): BufferGeometry {
  const parts = firstMadeParts(partMakers);
  const fade = isSeeThroughWhenFaded(kind) ? fadedColorOf : washedFadedColorOf;
  const colored = parts.map(({ geometry, color }) => ({
    geometry,
    color: isFaded ? fadedPartColorOf(color, fade) : color,
  }));
  const geometry = mergedParts(colored);
  for (const part of parts) part.geometry.dispose();
  return geometry;
}
