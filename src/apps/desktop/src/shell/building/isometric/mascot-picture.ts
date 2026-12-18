// SPDX-License-Identifier: AGPL-3.0-or-later

import { Vector3, type BufferGeometry } from "three";
import {
  CHARACTER_KINDS,
  type ArtKind,
} from "../../assets/characters/character-kind";
import { ART_SIZE, type Point } from "../../assets/characters/eye-anchors";
import {
  CHOSEN_LOOKS,
  PICTURE_FRAME_FACTOR,
} from "../../assets/characters/mascot-looks";
import { CSS_PX_PER_ART_UNIT } from "./character-atlas";
import { DEPTH_TO_SCREEN, HEIGHT_TO_SCREEN, project } from "./isometric-layout";
import { shadeOf } from "./light";
import {
  STAND_POINT,
  chosenPartsOf,
  mascotGeometry,
  partMakersOf,
  type PartMaker,
} from "./mascots";

/*
 * The still pictures of the mascots (0076/D1, D2). Each picture is made from
 * the solid figure of the Isometric scene: its faces that look at the viewer
 * are projected at the angle of the scene with no shrink for depth, drawn from
 * the back to the front in the order of a BSP tree (exact where parts pass
 * into each other), and shaded with the light of the scene. The small icons
 * of the agents only read the files that a script writes from this module, so they load no
 * 3D code.
 */

/** The direction from the figure to the viewer. */
const VIEWER = new Vector3(0, DEPTH_TO_SCREEN, HEIGHT_TO_SCREEN);

/** Every number of a picture is written in hundredths of an art unit. */
const HUNDREDTHS = 100;
/** The ends of a short gradient line are written finer, because a short line moves its colors when they are rounded to a hundredth. */
const GRADIENT_DECIMALS = 3;
const ID_LETTERS = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
/** From this length a gradient line is written to a hundredth like the paths, as a rounding moves its colors little. */
const LONG_GRADIENT = 4;
/** Each polygon has this stroke in its own paint, so no gap shows between neighbours (0076/D1). */
const STROKE_WIDTH = 0.2;
const STROKE_WIDTH_TEXT = ".2";

/** How far a facet may lie from a plane, in world units, and still lie in it. */
const PLANE_TOLERANCE = 1e-3;
/** A facet that looks this little at the viewer is edge-on and shows no area. */
const MIN_FACING = 1e-6;
/** The number of planes tried as the splitter of a node of the BSP tree. */
const SPLITTER_CANDIDATES = 32;
const SPLIT_WEIGHT = 8;

/** The largest distance from the scene's color, in 1/255, that a picture may have inside. */
export const COLOR_TOLERANCE_BYTES = 4;
/** What the generator allows itself, so that rounding does not use up the test's margin. */
const GENERATOR_TOLERANCE_BYTES = 3.9;
const BYTE_MAX = 255;
const SAMPLES_PER_ART_UNIT = 4;
const SAMPLE_OFFSET = 1 / 8;
/** A piece is cut in two while its longest edge is at least this long. */
const MIN_CUTTABLE_EDGE = 0.2;
/** The numbers of stops tried for a gradient, the fewest first. */
const STOP_COUNTS = [2, 3, 5] as const;
/** The checks near each corner lie this share of the way to it, so that a rounded corner still shows the right color. */
const CORNER_SAMPLE_SHARE = 0.8;
const DEGENERATE_AREA = 1e-9;
/** The turns, in radians, from the direction of the greatest change that a gradient may try. */
const GRADIENT_TURNS = [
  0,
  0.1,
  -0.1,
  0.2,
  -0.2,
  0.3,
  -0.3,
  0.45,
  -0.45,
  0.6,
  -0.6,
  0.8,
  -0.8,
  1.0,
  -1.0,
  Math.PI / 2,
];

type Rgb = readonly [number, number, number];

/** One corner of a facet: a world position and its color, linear as the scene blends it. */
interface Corner {
  position: Vector3;
  color: Rgb;
}

/** A convex flat piece of the figure that looks at the viewer. */
interface Facet {
  corners: Corner[];
  normal: Vector3;
}

interface Plane {
  normal: Vector3;
  offset: number;
}

interface TreeNode {
  plane: Plane;
  coplanar: Facet[];
  front: TreeNode | null;
  back: TreeNode | null;
}

/** A gradient along a line, with evenly spaced stops written as `#rrggbb`. */
export interface GradientPaint {
  from: Point;
  to: Point;
  stops: string[];
}

/** A flat fill as `#rrggbb`, or a gradient. */
export type Paint = string | GradientPaint;

/** One path of the picture: pieces of one plane with one paint, in the order they are drawn. */
export interface DrawElement {
  polygons: Point[][];
  paint: Paint;
  /** The plane of the pieces in world units, to tell which piece is nearer. */
  plane: Plane;
}

export interface Extent {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface PictureStats {
  /** The triangles of the figure that look at the viewer. */
  triangles: number;
  /** The facets that the BSP tree cut in two. */
  splits: number;
  /** The pieces that a gradient could not paint within the tolerance and that were cut in two. */
  gradientCuts: number;
  /** The pieces that stay out of the tolerance because no cut is left. */
  unresolved: number;
  paths: number;
  gradients: number;
}

export interface MascotPicture {
  svg: string;
  elements: DrawElement[];
  /** The box of the pieces with half of their stroke, in art units. */
  extent: Extent;
  stats: PictureStats;
}

/** A 2D triangle of a picture with the colors that the scene shows at its corners, shade included. */
interface ColoredTriangle {
  points: [Point, Point, Point];
  colors: [Rgb, Rgb, Rgb];
}

interface PaintedPiece {
  points: Point[];
  paint: Paint;
  plane: Plane;
}

function srgbOf(linear: number): number {
  const clamped = Math.min(1, Math.max(0, linear));
  return clamped <= 0.0031308
    ? clamped * 12.92
    : 1.055 * Math.pow(clamped, 1 / 2.4) - 0.055;
}

/** The color that the scene shows for a linear color, as bytes, not rounded. */
function sceneBytesOf(linear: Rgb): Rgb {
  return [
    srgbOf(linear[0]) * BYTE_MAX,
    srgbOf(linear[1]) * BYTE_MAX,
    srgbOf(linear[2]) * BYTE_MAX,
  ];
}

function hexOf(bytes: Rgb): string {
  return `#${bytes
    .map((byte) =>
      Math.round(Math.min(BYTE_MAX, Math.max(0, byte)))
        .toString(16)
        .padStart(2, "0"),
    )
    .join("")}`;
}

function bytesOfHex(hex: string): Rgb {
  const value = Number.parseInt(hex.slice(1), 16);
  return [(value >> 16) & BYTE_MAX, (value >> 8) & BYTE_MAX, value & BYTE_MAX];
}

/** Where a world point shows in the picture, in art units. */
function artPointOf(position: Vector3): Point {
  const { x, y } = project(position);
  return {
    x: STAND_POINT.x + x / CSS_PX_PER_ART_UNIT,
    y: STAND_POINT.y + y / CSS_PX_PER_ART_UNIT,
  };
}

/** How near a plane is to the viewer at a point of the picture, in art units; larger is nearer. */
export function depthAt({ normal, offset }: Plane, point: Point): number {
  const x = (point.x - STAND_POINT.x) * CSS_PX_PER_ART_UNIT;
  const screenY = (point.y - STAND_POINT.y) * CSS_PX_PER_ART_UNIT;
  const rest = offset - normal.x * x;
  const facing = normal.y * DEPTH_TO_SCREEN + normal.z * HEIGHT_TO_SCREEN;
  const y = (rest * DEPTH_TO_SCREEN - normal.z * screenY) / facing;
  const z = (normal.y * screenY + HEIGHT_TO_SCREEN * rest) / facing;
  return (y * DEPTH_TO_SCREEN + z * HEIGHT_TO_SCREEN) / CSS_PX_PER_ART_UNIT;
}

// ---- The facets of the figure

function facetsOf(geometry: BufferGeometry, frameFactor: number): Facet[] {
  const positions = geometry.getAttribute("position");
  const colors = geometry.getAttribute("color");
  const facets: Facet[] = [];
  for (let first = 0; first < positions.count; first += 3) {
    const corners = [0, 1, 2].map((offset): Corner => {
      const vertex = first + offset;
      return {
        position: new Vector3()
          .fromBufferAttribute(positions, vertex)
          .multiplyScalar(frameFactor),
        color: [colors.getX(vertex), colors.getY(vertex), colors.getZ(vertex)],
      };
    });
    const [a, b, c] = corners.map(({ position }) => position);
    const normal = b.clone().sub(a).cross(c.clone().sub(a));
    if (normal.length() < DEGENERATE_AREA) continue;
    normal.normalize();
    if (normal.dot(VIEWER) > MIN_FACING) facets.push({ corners, normal });
  }
  return facets;
}

// ---- The BSP tree

function planeOf({ corners, normal }: Facet): Plane {
  return { normal, offset: normal.dot(corners[0].position) };
}

function distanceTo(plane: Plane, position: Vector3): number {
  return plane.normal.dot(position) - plane.offset;
}

type Placement = "coplanar" | "front" | "back" | "spanning";

function placementOf(plane: Plane, facet: Facet): Placement {
  const distances = facet.corners.map(({ position }) =>
    distanceTo(plane, position),
  );
  const isFront = distances.some((distance) => distance > PLANE_TOLERANCE);
  const isBack = distances.some((distance) => distance < -PLANE_TOLERANCE);
  if (isFront && isBack) return "spanning";
  if (isFront) return "front";
  return isBack ? "back" : "coplanar";
}

function cornerBetween(from: Corner, to: Corner, share: number): Corner {
  return {
    position: from.position.clone().lerp(to.position, share),
    color: [
      from.color[0] + (to.color[0] - from.color[0]) * share,
      from.color[1] + (to.color[1] - from.color[1]) * share,
      from.color[2] + (to.color[2] - from.color[2]) * share,
    ],
  };
}

/** The two pieces of a facet that a plane cuts, each with the facet's normal. */
function cutFacet(
  plane: Plane,
  { corners, normal }: Facet,
): { front: Facet; back: Facet } {
  const front: Corner[] = [];
  const back: Corner[] = [];
  corners.forEach((corner, index) => {
    const next = corners[(index + 1) % corners.length];
    const here = distanceTo(plane, corner.position);
    const there = distanceTo(plane, next.position);
    (here >= 0 ? front : back).push(corner);
    if (here >= 0 === there >= 0) return;
    const crossing = cornerBetween(corner, next, here / (here - there));
    front.push(crossing);
    back.push(crossing);
  });
  return { front: { corners: front, normal }, back: { corners: back, normal } };
}

interface Partition {
  coplanar: Facet[];
  front: Facet[];
  back: Facet[];
  splits: number;
}

function partition(
  plane: Plane,
  facets: readonly Facet[],
  isCounting: boolean,
): Partition {
  const result: Partition = { coplanar: [], front: [], back: [], splits: 0 };
  for (const facet of facets) {
    const placement = placementOf(plane, facet);
    if (placement === "spanning") {
      result.splits += 1;
      if (isCounting) continue;
      const pieces = cutFacet(plane, facet);
      result.front.push(pieces.front);
      result.back.push(pieces.back);
    } else {
      result[placement].push(facet);
    }
  }
  return result;
}

/** The facet whose plane cuts the fewest others and splits the rest evenly. */
function splitterOf(facets: readonly Facet[]): Facet {
  const stride = Math.max(1, Math.floor(facets.length / SPLITTER_CANDIDATES));
  let best = facets[0];
  let bestScore = Number.POSITIVE_INFINITY;
  for (let index = 0; index < facets.length; index += stride) {
    const counts = partition(planeOf(facets[index]), facets, true);
    const score =
      counts.splits * SPLIT_WEIGHT +
      Math.abs(counts.front.length - counts.back.length) -
      counts.coplanar.length;
    if (score < bestScore) {
      best = facets[index];
      bestScore = score;
    }
  }
  return best;
}

function treeOf(
  facets: readonly Facet[],
  stats: PictureStats,
): TreeNode | null {
  if (facets.length === 0) return null;
  const plane = planeOf(splitterOf(facets));
  const parts = partition(plane, facets, false);
  stats.splits += parts.splits;
  return {
    plane,
    coplanar: parts.coplanar,
    front: treeOf(parts.front, stats),
    back: treeOf(parts.back, stats),
  };
}

/**
 * The coplanar groups of the tree from the back to the front. Every plane of
 * the tree has its facets turned toward the viewer, so the viewer is on its
 * front side: the back is drawn first, then the plane, then the front.
 */
function groupsBackToFront(node: TreeNode | null, groups: Facet[][]): void {
  if (node === null) return;
  groupsBackToFront(node.back, groups);
  groups.push(node.coplanar);
  groupsBackToFront(node.front, groups);
}

// ---- The paint of a piece

function areaOf([a, b, c]: readonly Point[]): number {
  return ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)) / 2;
}

function mixPoints(a: Point, b: Point, share: number): Point {
  return { x: a.x + (b.x - a.x) * share, y: a.y + (b.y - a.y) * share };
}

function mixColors(a: Rgb, b: Rgb, share: number): Rgb {
  return [
    a[0] + (b[0] - a[0]) * share,
    a[1] + (b[1] - a[1]) * share,
    a[2] + (b[2] - a[2]) * share,
  ];
}

/** The color of a paint at a point, in bytes: a gradient blends in sRGB between its two nearest stops. */
export function colorOfPaint(paint: Paint, point: Point): Rgb {
  if (typeof paint === "string") return bytesOfHex(paint);
  const { from, to, stops } = paint;
  const along = { x: to.x - from.x, y: to.y - from.y };
  const length = along.x * along.x + along.y * along.y;
  const share = Math.min(
    1,
    Math.max(
      0,
      ((point.x - from.x) * along.x + (point.y - from.y) * along.y) / length,
    ),
  );
  const segments = stops.length - 1;
  const segment = Math.min(segments - 1, Math.floor(share * segments));
  return mixColors(
    bytesOfHex(stops[segment]),
    bytesOfHex(stops[segment + 1]),
    share * segments - segment,
  );
}

interface Sample {
  point: Point;
  color: Rgb;
}

/** The raster coordinates, offset by 1/8 so that none falls on an edge, from `low` to `high`. */
function gridCoordinates(low: number, high: number): number[] {
  const first = Math.ceil((low - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT);
  const last = Math.floor((high - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT);
  return Array.from(
    { length: Math.max(0, last - first + 1) },
    (_, step) => (first + step) / SAMPLES_PER_ART_UNIT + SAMPLE_OFFSET,
  );
}

/** The points of a triangle where the paint is checked: the raster samples, the middle, and a point toward each corner. */
function samplesOf(triangle: ColoredTriangle): Sample[] {
  const { points, colors } = triangle;
  const area = areaOf(points) * 2;
  const weights: [number, number, number][] = [
    [1 / 3, 1 / 3, 1 / 3],
    ...points.map((_, corner): [number, number, number] => {
      const weight: [number, number, number] = [
        (1 - CORNER_SAMPLE_SHARE) / 2,
        (1 - CORNER_SAMPLE_SHARE) / 2,
        (1 - CORNER_SAMPLE_SHARE) / 2,
      ];
      weight[corner] = CORNER_SAMPLE_SHARE;
      return weight;
    }),
  ];
  const xs = points.map(({ x }) => x);
  const ys = points.map(({ y }) => y);
  const [a, b, c] = points;
  for (const x of gridCoordinates(Math.min(...xs), Math.max(...xs))) {
    for (const y of gridCoordinates(Math.min(...ys), Math.max(...ys))) {
      const first = ((b.x - x) * (c.y - y) - (b.y - y) * (c.x - x)) / area;
      const second = ((c.x - x) * (a.y - y) - (c.y - y) * (a.x - x)) / area;
      const third = 1 - first - second;
      if (first >= 0 && second >= 0 && third >= 0) {
        weights.push([first, second, third]);
      }
    }
  }
  return weights.map(([first, second, third]) => ({
    point: {
      x: a.x * first + b.x * second + c.x * third,
      y: a.y * first + b.y * second + c.y * third,
    },
    color: sceneBytesOf([
      colors[0][0] * first + colors[1][0] * second + colors[2][0] * third,
      colors[0][1] * first + colors[1][1] * second + colors[2][1] * third,
      colors[0][2] * first + colors[1][2] * second + colors[2][2] * third,
    ]),
  }));
}

/** The largest distance in bytes, over the samples, between a paint and the scene's color. */
function deviationOf(paint: Paint, samples: readonly Sample[]): number {
  return Math.max(
    ...samples.map(({ point, color }) => {
      const painted = colorOfPaint(paint, point);
      return Math.max(
        ...color.map((byte, channel) => Math.abs(byte - painted[channel])),
      );
    }),
  );
}

/**
 * The flat color that is nearest to a triangle's colors: the middle of the
 * range of each channel over the corners, because the scene's color along a
 * triangle is largest or smallest at a corner.
 */
function flatPaintOf(triangle: ColoredTriangle): string {
  const corners = triangle.colors.map(sceneBytesOf);
  const middleOf = (channel: number) => {
    const values = corners.map((corner) => corner[channel]);
    return (Math.min(...values) + Math.max(...values)) / 2;
  };
  return hexOf([middleOf(0), middleOf(1), middleOf(2)]);
}

/**
 * A gradient along the direction in which the color of the triangle changes
 * most. Its stops are worked out in linear space and written in sRGB, because
 * the scene blends in linear space and a gradient blends in sRGB.
 */
function gradientPaintOf(
  { points, colors }: ColoredTriangle,
  stopCount: number,
  turn = 0,
): GradientPaint | null {
  const [origin, second, third] = points;
  const edgeA = { x: second.x - origin.x, y: second.y - origin.y };
  const edgeB = { x: third.x - origin.x, y: third.y - origin.y };
  const determinant = edgeA.x * edgeB.y - edgeA.y * edgeB.x;
  if (Math.abs(determinant) < DEGENERATE_AREA) return null;
  // The change of each channel per art unit along x and along y.
  const slopes = [0, 1, 2].map((channel) => {
    const changeA = colors[1][channel] - colors[0][channel];
    const changeB = colors[2][channel] - colors[0][channel];
    return {
      x: (changeA * edgeB.y - changeB * edgeA.y) / determinant,
      y: (changeB * edgeA.x - changeA * edgeB.x) / determinant,
    };
  });
  const xx = slopes.reduce((sum, { x }) => sum + x * x, 0);
  const xy = slopes.reduce((sum, { x, y }) => sum + x * y, 0);
  const yy = slopes.reduce((sum, { y }) => sum + y * y, 0);
  const angle = Math.atan2(2 * xy, xx - yy) / 2 + turn;
  const direction = { x: Math.cos(angle), y: Math.sin(angle) };
  const reaches = points.map(
    ({ x, y }) => (x - origin.x) * direction.x + (y - origin.y) * direction.y,
  );
  const low = Math.min(...reaches);
  const high = Math.max(...reaches);
  if (high - low < DEGENERATE_AREA) return null;
  const stops = Array.from({ length: stopCount }, (_, stop) => {
    const reach = low + ((high - low) * stop) / (stopCount - 1);
    return hexOf(
      sceneBytesOf([
        colors[0][0] +
          (slopes[0].x * direction.x + slopes[0].y * direction.y) * reach,
        colors[0][1] +
          (slopes[1].x * direction.x + slopes[1].y * direction.y) * reach,
        colors[0][2] +
          (slopes[2].x * direction.x + slopes[2].y * direction.y) * reach,
      ]),
    );
  });
  const pointAt = (reach: number): Point => ({
    x: origin.x + direction.x * reach,
    y: origin.y + direction.y * reach,
  });
  return { from: pointAt(low), to: pointAt(high), stops };
}

function longestEdgeOf(points: readonly Point[]): number {
  return Math.max(...[0, 1, 2].map((edge) => edgeLength(points, edge)));
}

/** The two triangles that the midpoint of the longest edge of a triangle makes. */
function cutInTwo(triangle: ColoredTriangle): ColoredTriangle[] {
  const { points, colors } = triangle;
  const longest = [0, 1, 2].reduce((best, edge) =>
    edgeLength(points, edge) > edgeLength(points, best) ? edge : best,
  );
  const start = longest;
  const end = (longest + 1) % 3;
  const apex = (longest + 2) % 3;
  const middle = mixPoints(points[start], points[end], 1 / 2);
  const middleColor = mixColors(colors[start], colors[end], 1 / 2);
  return [
    {
      points: [points[start], middle, points[apex]],
      colors: [colors[start], middleColor, colors[apex]],
    },
    {
      points: [middle, points[end], points[apex]],
      colors: [middleColor, colors[end], colors[apex]],
    },
  ];
}

function edgeLength(points: readonly Point[], edge: number): number {
  const from = points[edge];
  const to = points[(edge + 1) % 3];
  return Math.hypot(from.x - to.x, from.y - to.y);
}

/** The paints to try for a triangle, the cheapest first: a flat fill, then gradients with more stops. */
function* paintCandidatesOf(triangle: ColoredTriangle): Generator<Paint> {
  yield flatPaintOf(triangle);
  for (const stopCount of STOP_COUNTS) {
    for (const turn of GRADIENT_TURNS) {
      const gradient = gradientPaintOf(triangle, stopCount, turn);
      if (gradient !== null) yield writtenGradientOf(gradient);
    }
  }
}

interface Fit {
  paint: Paint;
  deviation: number;
}

/** The first paint within the tolerance, else the closest one. */
function fitOf(triangle: ColoredTriangle): Fit {
  const samples = samplesOf(triangle);
  let closest: Fit = { paint: flatPaintOf(triangle), deviation: Infinity };
  for (const paint of paintCandidatesOf(triangle)) {
    const deviation = deviationOf(paint, samples);
    if (deviation <= GENERATOR_TOLERANCE_BYTES) return { paint, deviation };
    if (deviation < closest.deviation) closest = { paint, deviation };
  }
  return closest;
}

interface PaintedTriangle {
  points: Point[];
  paint: Paint;
}

function paintedTrianglesOf(
  triangle: ColoredTriangle,
  stats: PictureStats,
): PaintedTriangle[] {
  const { paint, deviation } = fitOf(triangle);
  if (deviation <= GENERATOR_TOLERANCE_BYTES) {
    return [{ points: triangle.points, paint }];
  }
  if (longestEdgeOf(triangle.points) >= MIN_CUTTABLE_EDGE) {
    stats.gradientCuts += 1;
    return cutInTwo(triangle).flatMap((piece) =>
      paintedTrianglesOf(piece, stats),
    );
  }
  stats.unresolved += 1;
  return [{ points: triangle.points, paint }];
}

// ---- The draw list and the file

function roundedHundredths(value: number): number {
  return Math.round(value * HUNDREDTHS);
}

function roundedPoint({ x, y }: Point): Point {
  return {
    x: roundedHundredths(x) / HUNDREDTHS,
    y: roundedHundredths(y) / HUNDREDTHS,
  };
}

/** The gradient as the file writes it: its line ends to a thousandth. */
function writtenGradientOf({ from, to, stops }: GradientPaint): GradientPaint {
  const isLong = Math.hypot(to.x - from.x, to.y - from.y) >= LONG_GRADIENT;
  const scale = isLong ? HUNDREDTHS : 10 ** GRADIENT_DECIMALS;
  const written = ({ x, y }: Point): Point => ({
    x: Math.round(x * scale) / scale,
    y: Math.round(y * scale) / scale,
  });
  return { from: written(from), to: written(to), stops };
}

/** A number with no leading zero, to a thousandth, for the line of a gradient. */
function decimalText(value: number): string {
  return Number(value.toFixed(GRADIENT_DECIMALS))
    .toString()
    .replace(/^(-?)0\./, "$1.");
}

function writtenPaint(paint: Paint): Paint {
  return typeof paint === "string" ? paint : writtenGradientOf(paint);
}

function paintKeyOf(paint: Paint): string {
  if (typeof paint === "string") return paint;
  const { from, to, stops } = paint;
  return `${from.x},${from.y},${to.x},${to.y},${stops.join(",")}`;
}

function coloredTriangleOf(
  corners: readonly Corner[],
  shade: number,
): ColoredTriangle {
  return {
    points: corners.map(({ position }) => artPointOf(position)) as [
      Point,
      Point,
      Point,
    ],
    colors: corners.map(({ color }): Rgb => [
      color[0] * shade,
      color[1] * shade,
      color[2] * shade,
    ]) as [Rgb, Rgb, Rgb],
  };
}

/** A convex facet as triangles from its first corner. */
function trianglesOf(facet: Facet): Corner[][] {
  return facet.corners
    .slice(2)
    .map((corner, index) => [
      facet.corners[0],
      facet.corners[index + 1],
      corner,
    ]);
}

/** The pieces of one coplanar group, with the same paints side by side so that they can join. */
function piecesOfGroup(
  group: readonly Facet[],
  stats: PictureStats,
): PaintedPiece[] {
  const pieces = group.flatMap((facet) => {
    const plane = planeOf(facet);
    const shade = shadeOf(facet.normal);
    return trianglesOf(facet).flatMap((corners) => {
      stats.triangles += 1;
      return paintedTrianglesOf(coloredTriangleOf(corners, shade), stats).map(
        ({ points, paint }): PaintedPiece => ({
          points: points.map(roundedPoint),
          paint: writtenPaint(paint),
          plane,
        }),
      );
    });
  });
  return pieces
    .filter(({ points }) => Math.abs(areaOf(points)) > DEGENERATE_AREA)
    .map((piece) =>
      areaOf(piece.points) < 0
        ? { ...piece, points: [...piece.points].reverse() }
        : piece,
    )
    .sort((a, b) => paintKeyOf(a.paint).localeCompare(paintKeyOf(b.paint)));
}

function isSamePlane(a: Plane, b: Plane): boolean {
  return (
    a.normal.dot(b.normal) > 1 - 1e-9 &&
    Math.abs(a.offset - b.offset) < PLANE_TOLERANCE
  );
}

/** Pieces of one plane and one paint that follow each other become one path. */
function elementsOf(pieces: readonly PaintedPiece[]): DrawElement[] {
  const elements: DrawElement[] = [];
  for (const piece of pieces) {
    const last = elements[elements.length - 1];
    const isJoinable =
      last !== undefined &&
      paintKeyOf(last.paint) === paintKeyOf(piece.paint) &&
      isSamePlane(last.plane, piece.plane);
    if (isJoinable) last.polygons.push(piece.points);
    else
      elements.push({
        polygons: [piece.points],
        paint: piece.paint,
        plane: piece.plane,
      });
  }
  return elements;
}

function numberText(hundredths: number): string {
  const sign = hundredths < 0 ? "-" : "";
  const magnitude = Math.abs(hundredths);
  const whole = Math.floor(magnitude / HUNDREDTHS);
  const fraction = magnitude % HUNDREDTHS;
  if (fraction === 0) return `${sign}${whole}`;
  const digits = String(fraction).padStart(2, "0").replace(/0$/, "");
  return `${sign}${whole === 0 ? "" : whole}.${digits}`;
}

/** Numbers one after another: a minus sign is its own separator. */
function numbersText(values: readonly number[]): string {
  return values
    .map(numberText)
    .reduce(
      (text, each, index) =>
        index === 0 ? each : `${text}${each.startsWith("-") ? "" : " "}${each}`,
      "",
    );
}

/** The path data of a polygon: its first corner, then the step to each next corner. */
function polygonPathOf(polygon: readonly Point[]): string {
  const hundredths = polygon.map(({ x, y }) => ({
    x: roundedHundredths(x),
    y: roundedHundredths(y),
  }));
  const steps = hundredths
    .slice(1)
    .flatMap(({ x, y }, index) => [
      x - hundredths[index].x,
      y - hundredths[index].y,
    ]);
  return `M${numbersText([hundredths[0].x, hundredths[0].y])}l${numbersText(steps)}z`;
}

/** The id of the `index`th gradient: letters only, as short as it can be, and never starting with a digit. */
function gradientIdOf(index: number): string {
  const letters = ID_LETTERS.length;
  const head =
    index >= letters ? gradientIdOf(Math.floor(index / letters) - 1) : "";
  return `${head}${ID_LETTERS[index % letters]}`;
}

function gradientMarkup(
  id: string,
  { from, to, stops }: GradientPaint,
): string {
  // The first stop is at 0 without saying so.
  const stopMarkup = stops
    .map((color, index) => {
      const offset = numberText(
        Math.round((index / (stops.length - 1)) * HUNDREDTHS),
      );
      return index === 0
        ? `<stop stop-color="${color}"/>`
        : `<stop offset="${offset}" stop-color="${color}"/>`;
    })
    .join("");
  return `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${decimalText(from.x)}" y1="${decimalText(from.y)}" x2="${decimalText(to.x)}" y2="${decimalText(to.y)}">${stopMarkup}</linearGradient>`;
}

function svgOf(elements: readonly DrawElement[]): {
  svg: string;
  gradients: number;
} {
  const ids = new Map<string, string>();
  const definitions: string[] = [];
  const paths = elements.map(({ polygons, paint }) => {
    let reference = typeof paint === "string" ? paint : "";
    if (typeof paint !== "string") {
      const key = paintKeyOf(paint);
      if (!ids.has(key)) {
        ids.set(key, gradientIdOf(ids.size));
        definitions.push(gradientMarkup(ids.get(key) ?? "", paint));
      }
      reference = `url(#${ids.get(key)})`;
    }
    return `<path fill="${reference}" stroke="${reference}" d="${polygons.map(polygonPathOf).join("")}"/>`;
  });
  const defs =
    definitions.length === 0 ? "" : `<defs>${definitions.join("")}</defs>`;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${ART_SIZE} ${ART_SIZE}">${defs}<g stroke-width="${STROKE_WIDTH_TEXT}" stroke-linejoin="round">${paths.join("")}</g></svg>\n`;
  return { svg, gradients: definitions.length };
}

function extentOf(elements: readonly DrawElement[]): Extent {
  const points = elements.flatMap(({ polygons }) => polygons.flat());
  const half = STROKE_WIDTH / 2;
  return {
    left: Math.min(...points.map(({ x }) => x)) - half,
    top: Math.min(...points.map(({ y }) => y)) - half,
    right: Math.max(...points.map(({ x }) => x)) + half,
    bottom: Math.max(...points.map(({ y }) => y)) + half,
  };
}

/**
 * The picture of a figure that `partMakers` make for `kind`, faded or not,
 * drawn smaller about the stand point by `frameFactor` (0076/D3).
 */
export function mascotPicture(
  kind: ArtKind,
  isFaded: boolean,
  partMakers: readonly PartMaker[] = partMakersOf(kind),
  frameFactor: number = PICTURE_FRAME_FACTOR,
): MascotPicture {
  const geometry = mascotGeometry(kind, isFaded, partMakers);
  const facets = facetsOf(geometry, frameFactor);
  geometry.dispose();
  const stats: PictureStats = {
    triangles: 0,
    splits: 0,
    gradientCuts: 0,
    unresolved: 0,
    paths: 0,
    gradients: 0,
  };
  const groups: Facet[][] = [];
  groupsBackToFront(treeOf(facets, stats), groups);
  const elements = elementsOf(
    groups.flatMap((group) => piecesOfGroup(group, stats)),
  );
  const { svg, gradients } = svgOf(elements);
  stats.paths = elements.length;
  stats.gradients = gradients;
  return { svg, elements, extent: extentOf(elements), stats };
}

/**
 * The largest share, at most 1 and rounded down to a thousandth, by which the
 * pictures with these extents (made at share 1) must shrink about the stand
 * point to lie inside the frame with their strokes (0076/D3).
 */
export function fittingFrameFactor(extents: readonly Extent[]): number {
  const half = STROKE_WIDTH / 2;
  const factorsOf = ({ left, top, right, bottom }: Extent) =>
    [
      [STAND_POINT.x - half, STAND_POINT.x - left],
      [ART_SIZE - STAND_POINT.x - half, right - STAND_POINT.x],
      [STAND_POINT.y - half, STAND_POINT.y - top],
      [ART_SIZE - STAND_POINT.y - half, bottom - STAND_POINT.y],
    ]
      .filter(([, reach]) => reach > 0)
      .map(([room, reach]) => room / reach);
  const largest = Math.min(1, ...extents.flatMap(factorsOf));
  return Math.floor(largest * 1000) / 1000;
}

/** A file of the pictures: which figure it shows and whether it is faded (0076/D2). */
export interface MascotPictureFile {
  name: string;
  kind: ArtKind;
  look: "chosen" | "kind";
  isFaded: boolean;
  partMakers: PartMaker[];
}

/**
 * The files of the pictures: for each kind its kind mascot, and the look the
 * owner chose where there is one, each solid and faded. A look taken out of
 * `CHOSEN_LOOKS` takes its two files out of this list.
 */
export function mascotPictureFiles(): MascotPictureFile[] {
  return CHARACTER_KINDS.flatMap((kind) => {
    const chosen = chosenPartsOf(kind);
    const kindMaker = partMakersOf(kind)[chosen === undefined ? 0 : 1];
    const looks: [MascotPictureFile["look"], string, PartMaker | undefined][] =
      [
        ["kind", `${kind}-kind`, kindMaker],
        ["chosen", kind, CHOSEN_LOOKS[kind] === undefined ? undefined : chosen],
      ];
    return looks.flatMap(([look, stem, maker]) =>
      maker === undefined
        ? []
        : [false, true].map((isFaded) => ({
            name: `${stem}${isFaded ? "-faded" : ""}.svg`,
            kind,
            look,
            isFaded,
            partMakers: [maker],
          })),
    );
  });
}
