// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
  Color,
  LinearSRGBColorSpace,
  SRGBColorSpace,
  Vector3,
  type BufferGeometry,
} from "three";
import { CHARACTER_KINDS } from "../../assets/characters/character-kind";
import { ART_SIZE, type Point } from "../../assets/characters/eye-anchors";
import {
  CHOSEN_LOOKS,
  PICTURE_FRAME_FACTOR,
} from "../../assets/characters/mascot-looks";
import { MASCOT_COLORS, FADED_WASH_COLOR } from "./art/mascot-colors";
import { CSS_PX_PER_ART_UNIT } from "./character-atlas";
import {
  colorOfPaint,
  depthAt,
  fittingFrameFactor,
  mascotPictureFiles,
  mascotPicture,
  type DrawElement,
  type MascotPictureFile,
  type MascotPicture,
} from "./mascot-picture";
import { DEPTH_TO_SCREEN, HEIGHT_TO_SCREEN, project } from "./isometric-layout";
import { shadeOf } from "./light";
import { BLOCKY_CREATURE_COLOR } from "./art/mascot-colors";
import { STAND_POINT, mascotGeometry } from "./mascots";

const PICTURE_FOLDER = join(import.meta.dir, "../../assets/characters/mascots");
const BYTE_MAX = 255;
/** The folder's committed files may differ from a new run by this much (0076/D1). */
const NUMBER_TOLERANCE = 0.01;
const DRIFT_COLOR_TOLERANCE = 1;
const LIGHT_COLOR_TOLERANCE = 1;
const COLOR_TOLERANCE = 4;
const SAMPLES_PER_ART_UNIT = 4;
const SAMPLE_OFFSET = 1 / 8;
const DEPTH_TOLERANCE = 0.01;
const STROKE_WIDTH = 0.2;
/** A sample this near an edge of the figure may fall on either side of it once the file rounds the corners. */
const EDGE_MARGIN = 0.05;
const HALF_STROKE = 0.1;
const FRAME_FACTOR_STEP = 0.001;
const FADE_SATURATION = 0.4;
const FADE_OPACITY = 0.55;
const FRONT_COLUMN = 32;
const FRONT_ROW = 30;
const VIEWER = new Vector3(0, DEPTH_TO_SCREEN, HEIGHT_TO_SCREEN);

type Rgb = readonly [number, number, number];

const FILES = mascotPictureFiles();
const PICTURES = new Map<string, MascotPicture>(
  FILES.map((file) => [file.name, pictureOf(file)]),
);

function pictureOf({ kind, isFaded, partMakers }: MascotPictureFile) {
  return mascotPicture(kind, isFaded, partMakers);
}

function pictureNamed(name: string): MascotPicture {
  const picture = PICTURES.get(name);
  if (picture === undefined) throw new Error(`no picture ${name}`);
  return picture;
}

function srgbBytesOf(linear: Rgb): Rgb {
  const clamped = linear.map((value) => Math.min(1, Math.max(0, value)));
  const color = new Color().setRGB(
    clamped[0],
    clamped[1],
    clamped[2],
    LinearSRGBColorSpace,
  );
  const { r, g, b } = color.getRGB(new Color(), SRGBColorSpace);
  return [r * BYTE_MAX, g * BYTE_MAX, b * BYTE_MAX];
}

function linearOfHex(hex: string): Rgb {
  const { r, g, b } = new Color(hex);
  return [r, g, b];
}

function bytesOfHex(hex: string): Rgb {
  const value = Number.parseInt(hex.slice(1), 16);
  return [(value >> 16) & BYTE_MAX, (value >> 8) & BYTE_MAX, value & BYTE_MAX];
}

function largestDifference(a: Rgb, b: Rgb): number {
  return Math.max(...a.map((value, channel) => Math.abs(value - b[channel])));
}

/** The color of `hex` under a light that shows `shade` of it, in bytes. */
function litBytesOf(hex: string, shade: number): Rgb {
  const [r, g, b] = linearOfHex(hex);
  return srgbBytesOf([r * shade, g * shade, b * shade]);
}

// ---- The figure as the scene shows it

interface SceneTriangle {
  points: Point[];
  worlds: Vector3[];
  colors: Rgb[];
  normal: Vector3;
}

function artPointOf(world: Vector3): Point {
  const { x, y } = project(world);
  return {
    x: STAND_POINT.x + x / CSS_PX_PER_ART_UNIT,
    y: STAND_POINT.y + y / CSS_PX_PER_ART_UNIT,
  };
}

function sceneTrianglesOf(geometry: BufferGeometry): SceneTriangle[] {
  const positions = geometry.getAttribute("position");
  const colors = geometry.getAttribute("color");
  const normals = geometry.getAttribute("normal");
  const triangles: SceneTriangle[] = [];
  for (let first = 0; first < positions.count; first += 3) {
    const normal = new Vector3().fromBufferAttribute(normals, first);
    if (normal.dot(VIEWER) <= 0) continue;
    const vertices = [first, first + 1, first + 2];
    const worlds = vertices.map((vertex) =>
      new Vector3()
        .fromBufferAttribute(positions, vertex)
        .multiplyScalar(PICTURE_FRAME_FACTOR),
    );
    triangles.push({
      points: worlds.map(artPointOf),
      worlds,
      colors: vertices.map((vertex): Rgb => [
        colors.getX(vertex),
        colors.getY(vertex),
        colors.getZ(vertex),
      ]),
      normal,
    });
  }
  return triangles;
}

function sceneOf(file: MascotPictureFile): SceneTriangle[] {
  const geometry = mascotGeometry(file.kind, file.isFaded, file.partMakers);
  const triangles = sceneTrianglesOf(geometry);
  geometry.dispose();
  return triangles;
}

// ---- The raster

const GRID = ART_SIZE * SAMPLES_PER_ART_UNIT;

function coordinateOf(index: number): number {
  return index / SAMPLES_PER_ART_UNIT + SAMPLE_OFFSET;
}

/** Calls `visit` with each raster sample inside the triangle and its weights. */
function forEachSampleIn(
  [a, b, c]: readonly Point[],
  visit: (column: number, row: number, weights: Rgb) => void,
): void {
  const area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
  if (Math.abs(area) < 1e-12) return;
  const indexRange = (values: number[]): [number, number] => [
    Math.max(
      0,
      Math.ceil((Math.min(...values) - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT),
    ),
    Math.min(
      GRID - 1,
      Math.floor((Math.max(...values) - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT),
    ),
  ];
  const [firstColumn, lastColumn] = indexRange([a.x, b.x, c.x]);
  const [firstRow, lastRow] = indexRange([a.y, b.y, c.y]);
  for (let column = firstColumn; column <= lastColumn; column += 1) {
    for (let row = firstRow; row <= lastRow; row += 1) {
      const x = coordinateOf(column);
      const y = coordinateOf(row);
      const first = ((b.x - x) * (c.y - y) - (b.y - y) * (c.x - x)) / area;
      const second = ((c.x - x) * (a.y - y) - (c.y - y) * (a.x - x)) / area;
      const third = 1 - first - second;
      if (first >= 0 && second >= 0 && third >= 0) {
        visit(column, row, [first, second, third]);
      }
    }
  }
}

/** Calls `visit` with each raster sample that is within `EDGE_MARGIN` of an edge of the triangle. */
function forEachSampleNearEdgeOf(
  [a, b, c]: readonly Point[],
  visit: (column: number, row: number) => void,
): void {
  const corners = [a, b, c];
  const area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
  if (Math.abs(area) < 1e-12) return;
  const turn = Math.sign(area);
  const reachOf = (values: number[], toward: 1 | -1) =>
    toward === 1
      ? Math.max(...values) + EDGE_MARGIN
      : Math.min(...values) - EDGE_MARGIN;
  const columnOf = (value: number, round: (x: number) => number) =>
    round((value - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT);
  const xs = corners.map(({ x }) => x);
  const ys = corners.map(({ y }) => y);
  const firstColumn = Math.max(0, columnOf(reachOf(xs, -1), Math.ceil));
  const lastColumn = Math.min(GRID - 1, columnOf(reachOf(xs, 1), Math.floor));
  const firstRow = Math.max(0, columnOf(reachOf(ys, -1), Math.ceil));
  const lastRow = Math.min(GRID - 1, columnOf(reachOf(ys, 1), Math.floor));
  for (let column = firstColumn; column <= lastColumn; column += 1) {
    for (let row = firstRow; row <= lastRow; row += 1) {
      const x = coordinateOf(column);
      const y = coordinateOf(row);
      const inside = corners.map((from, index) => {
        const to = corners[(index + 1) % 3];
        const length = Math.hypot(to.x - from.x, to.y - from.y);
        return (
          (turn *
            ((to.x - from.x) * (y - from.y) - (to.y - from.y) * (x - from.x))) /
          length
        );
      });
      if (
        Math.min(...inside) >= -EDGE_MARGIN &&
        Math.min(...inside) <= EDGE_MARGIN
      ) {
        visit(column, row);
      }
    }
  }
}

interface NearestScene {
  /** Samples that lie by an edge of some triangle of the figure. */
  isByEdge: Uint8Array;
  depth: Float64Array;
  triangle: Int32Array;
  weights: Float64Array;
}

function nearestSceneOf(triangles: readonly SceneTriangle[]): NearestScene {
  const nearest: NearestScene = {
    depth: new Float64Array(GRID * GRID).fill(-Infinity),
    triangle: new Int32Array(GRID * GRID).fill(-1),
    weights: new Float64Array(GRID * GRID * 3),
    isByEdge: new Uint8Array(GRID * GRID),
  };
  triangles.forEach(({ points, worlds }, index) => {
    forEachSampleNearEdgeOf(points, (column, row) => {
      nearest.isByEdge[column * GRID + row] = 1;
    });
    forEachSampleIn(points, (column, row, weights) => {
      const world = new Vector3();
      worlds.forEach((each, corner) =>
        world.addScaledVector(each, weights[corner]),
      );
      const depth =
        (world.y * DEPTH_TO_SCREEN + world.z * HEIGHT_TO_SCREEN) /
        CSS_PX_PER_ART_UNIT;
      const cell = column * GRID + row;
      const known = nearest.triangle[cell];
      if (
        known >= 0 &&
        Math.abs(depth - nearest.depth[cell]) <= DEPTH_TOLERANCE &&
        triangles[known].normal.dot(triangles[index].normal) < 1 - 1e-9
      ) {
        nearest.isByEdge[cell] = 1;
      }
      if (depth <= nearest.depth[cell]) return;
      nearest.depth[cell] = depth;
      nearest.triangle[cell] = index;
      nearest.weights.set(weights, cell * 3);
    });
  });
  return nearest;
}

/** The index of the last element of the draw list that covers each sample, or -1. */
function topElementsOf(elements: readonly DrawElement[]): Int32Array {
  const top = new Int32Array(GRID * GRID).fill(-1);
  elements.forEach(({ polygons }, index) => {
    for (const polygon of polygons) {
      forEachSampleIn(polygon, (column, row) => {
        top[column * GRID + row] = index;
      });
    }
  });
  return top;
}

function distanceToSegment(point: Point, from: Point, to: Point): number {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  const length = dx * dx + dy * dy;
  const share =
    length === 0
      ? 0
      : Math.min(
          1,
          Math.max(
            0,
            ((point.x - from.x) * dx + (point.y - from.y) * dy) / length,
          ),
        );
  return Math.hypot(
    point.x - (from.x + dx * share),
    point.y - (from.y + dy * share),
  );
}

/** The samples that the strokes of the draw list reach, which paint where a rounded corner leaves a hairline of fill. */
function strokeCoverOf(elements: readonly DrawElement[]): Uint8Array {
  const covered = new Uint8Array(GRID * GRID);
  for (const { polygons } of elements) {
    for (const polygon of polygons) {
      const xs = polygon.map(({ x }) => x);
      const ys = polygon.map(({ y }) => y);
      const from = (values: number[]) =>
        Math.max(
          0,
          Math.ceil(
            (Math.min(...values) - HALF_STROKE - SAMPLE_OFFSET) *
              SAMPLES_PER_ART_UNIT,
          ),
        );
      const to = (values: number[]) =>
        Math.min(
          GRID - 1,
          Math.floor(
            (Math.max(...values) + HALF_STROKE - SAMPLE_OFFSET) *
              SAMPLES_PER_ART_UNIT,
          ),
        );
      for (let column = from(xs); column <= to(xs); column += 1) {
        for (let row = from(ys); row <= to(ys); row += 1) {
          const point = { x: coordinateOf(column), y: coordinateOf(row) };
          const isNear = polygon.some(
            (corner, index) =>
              distanceToSegment(
                point,
                corner,
                polygon[(index + 1) % polygon.length],
              ) <= HALF_STROKE,
          );
          if (isNear) covered[column * GRID + row] = 1;
        }
      }
    }
  }
  return covered;
}

function sceneColorAt(
  triangle: SceneTriangle,
  weights: ArrayLike<number>,
  offset: number,
): Rgb {
  const shade = shadeOf(triangle.normal);
  const channelOf = (channel: number) =>
    shade *
    triangle.colors.reduce(
      (sum, color, corner) => sum + color[channel] * weights[offset + corner],
      0,
    );
  const blend: Rgb = [channelOf(0), channelOf(1), channelOf(2)];
  return srgbBytesOf(blend);
}

// ---- Reading a file

interface Tag {
  name: string;
  attributes: [string, string][];
}

function tagsOf(svg: string): Tag[] {
  return [...svg.matchAll(/<([a-zA-Z]+)([^>]*?)\/?>/g)].map(
    ([, name, rest]) => ({
      name,
      attributes: [...rest.matchAll(/([a-z0-9-]+)="([^"]*)"/g)].map(
        ([, key, value]) => [key, value] as [string, string],
      ),
    }),
  );
}

/** A path as its commands and numbers, so that two files compare number by number. */
function tokensOf(value: string): (string | number)[] {
  return [...value.matchAll(/#[0-9a-f]{6}|-?\d*\.?\d+|[a-zA-Z]/g)].map(
    ([token]) => (/^[-\d.]/.test(token) ? Number(token) : token),
  );
}

function expectSameWithinTolerance(actual: string, expected: string): void {
  const actualTags = tagsOf(actual);
  const expectedTags = tagsOf(expected);
  expect(actualTags.map(({ name }) => name)).toEqual(
    expectedTags.map(({ name }) => name),
  );
  actualTags.forEach(({ attributes }, index) => {
    const wanted = expectedTags[index].attributes;
    expect(attributes.map(([key]) => key)).toEqual(wanted.map(([key]) => key));
    attributes.forEach(([key, value], position) => {
      const wantedTokens = tokensOf(wanted[position][1]);
      const tokens = tokensOf(value);
      if (
        key === "id" ||
        key.startsWith("xmlns") ||
        key === "fill" ||
        key === "stroke"
      ) {
        // A gradient id or a reference is a name, a color is a color.
        if (!value.startsWith("#")) {
          expect(value).toBe(wanted[position][1]);
          return;
        }
      }
      expect(tokens.length).toBe(wantedTokens.length);
      tokens.forEach((token, at) => {
        const other = wantedTokens[at];
        if (typeof token === "number") {
          expect(Math.abs(token - (other as number))).toBeLessThanOrEqual(
            NUMBER_TOLERANCE + 1e-9,
          );
        } else if (token.startsWith("#")) {
          expect(
            largestDifference(bytesOfHex(token), bytesOfHex(other as string)),
          ).toBeLessThanOrEqual(DRIFT_COLOR_TOLERANCE);
        } else {
          expect(token).toBe(other as string);
        }
      });
    });
  });
}

function fillsOf(svg: string): Rgb[] {
  return [...svg.matchAll(/ fill="(#[0-9a-f]{6})"/g)].map(([, hex]) =>
    bytesOfHex(hex),
  );
}

function hasFillNear(svg: string, expected: Rgb, tolerance: number): boolean {
  return fillsOf(svg).some(
    (fill) => largestDifference(fill, expected) <= tolerance,
  );
}

// ---- The tests

describe("the pictures of the mascots (0076/D1 to D3)", () => {
  test("the same input gives the same picture", () => {
    for (const file of FILES.filter(({ kind }) => kind === "general")) {
      expect(pictureOf(file).svg).toBe(pictureNamed(file.name).svg);
    }
  });

  test("the files are the kind mascot and the chosen look of each kind, solid and faded (D4)", () => {
    const expected = CHARACTER_KINDS.flatMap((kind) => [
      `${kind}-kind.svg`,
      `${kind}-kind-faded.svg`,
      ...(CHOSEN_LOOKS[kind] === undefined
        ? []
        : [`${kind}.svg`, `${kind}-faded.svg`]),
    ]);
    expect(FILES.map(({ name }) => name).sort()).toEqual(expected.sort());
    expect(readdirSync(PICTURE_FOLDER).sort()).toEqual(expected.sort());
  });

  test.each(FILES.map(({ name }) => name))(
    "%s equals the new picture within the tolerance (drift)",
    (name) => {
      const committed = readFileSync(join(PICTURE_FOLDER, name), "utf8");
      expectSameWithinTolerance(committed, pictureNamed(name).svg);
    },
  );

  test.each(FILES.map(({ name }) => name))(
    "%s has no text, image, link, laptop, or foreign reference",
    (name) => {
      const { svg } = pictureNamed(name);
      expect(svg).not.toMatch(/<(text|tspan|image)\b|href|laptop-/);
      const defined = new Set(
        [...svg.matchAll(/<linearGradient id="([^"]+)"/g)].map(([, id]) => id),
      );
      const referenced = [...svg.matchAll(/url\(([^)]*)\)/g)].map(
        ([, id]) => id,
      );
      for (const reference of referenced) {
        expect(defined.has(reference.slice(1))).toBe(true);
        expect(reference.startsWith("#")).toBe(true);
      }
    },
  );

  test("a top face and a front face of one color show the color under the light of the scene", () => {
    const { svg } = pictureNamed("claude.svg");
    const top = litBytesOf(
      BLOCKY_CREATURE_COLOR,
      shadeOf(new Vector3(0, 1, 0)),
    );
    const front = litBytesOf(
      BLOCKY_CREATURE_COLOR,
      shadeOf(new Vector3(0, 0, 1)),
    );
    expect(hasFillNear(svg, top, LIGHT_COLOR_TOLERANCE)).toBe(true);
    expect(hasFillNear(svg, front, LIGHT_COLOR_TOLERANCE)).toBe(true);
    expect(largestDifference(top, front)).toBeGreaterThan(20);
  });

  describe.each(FILES)("$name", (file) => {
    const picture = pictureNamed(file.name);
    const scene = sceneOf(file);
    const nearest = nearestSceneOf(scene);
    const top = topElementsOf(picture.elements);
    const strokeCover = strokeCoverOf(picture.elements);

    test("the order is exact at every sample (no wrong sample)", () => {
      let wrong = 0;
      for (let cell = 0; cell < GRID * GRID; cell += 1) {
        if (nearest.triangle[cell] < 0 || nearest.isByEdge[cell] === 1)
          continue;
        const column = Math.floor(cell / GRID);
        const row = cell % GRID;
        const element = top[cell];
        if (element < 0) {
          if (strokeCover[cell] === 0) wrong += 1;
          continue;
        }
        const point = { x: coordinateOf(column), y: coordinateOf(row) };
        const depth = depthAt(picture.elements[element].plane, point);
        if (depth < nearest.depth[cell] - DEPTH_TOLERANCE) wrong += 1;
      }
      expect(wrong).toBe(0);
    });

    test("the color is right at every visible sample", () => {
      let worst = 0;
      for (let cell = 0; cell < GRID * GRID; cell += 1) {
        const triangle = nearest.triangle[cell];
        if (triangle < 0 || nearest.isByEdge[cell] === 1) continue;
        if (top[cell] < 0) {
          expect(strokeCover[cell]).toBe(1);
          continue;
        }
        const point = {
          x: coordinateOf(Math.floor(cell / GRID)),
          y: coordinateOf(cell % GRID),
        };
        const painted = colorOfPaint(picture.elements[top[cell]].paint, point);
        const wanted = sceneColorAt(scene[triangle], nearest.weights, cell * 3);
        worst = Math.max(worst, largestDifference(painted, wanted));
      }
      expect(worst).toBeLessThanOrEqual(COLOR_TOLERANCE);
    });

    test("each path has the stroke in its own paint, with round joins", () => {
      const tags = tagsOf(picture.svg);
      const group = tags.find(({ name }) => name === "g");
      expect(group?.attributes).toEqual([
        ["stroke-width", ".2"],
        ["stroke-linejoin", "round"],
      ]);
      const paths = tags.filter(({ name }) => name === "path");
      expect(paths.length).toBe(picture.elements.length);
      for (const { attributes } of paths) {
        const attribute = (key: string) =>
          attributes.find(([name]) => name === key)?.[1];
        expect(attribute("stroke")).toBe(attribute("fill"));
      }
    });

    test("it lies inside the frame, strokes included", () => {
      const { left, top: highest, right, bottom } = picture.extent;
      expect(left).toBeGreaterThanOrEqual(0);
      expect(highest).toBeGreaterThanOrEqual(0);
      expect(right).toBeLessThanOrEqual(ART_SIZE);
      expect(bottom).toBeLessThanOrEqual(ART_SIZE);
    });
  });

  test("the frame factor is the largest that fits every picture", () => {
    const unscaled = FILES.map(
      (file) =>
        mascotPicture(file.kind, file.isFaded, file.partMakers, 1).extent,
    );
    const largest = fittingFrameFactor(unscaled);
    expect(largest).toBeLessThanOrEqual(1);
    expect(PICTURE_FRAME_FACTOR).toBeLessThanOrEqual(largest);
    expect(largest - PICTURE_FRAME_FACTOR).toBeLessThan(FRAME_FACTOR_STEP);
  });

  test("the picture of a look is wider than the stroke and drawn about the stand point", () => {
    const { extent } = pictureNamed("general.svg");
    expect(extent.right - extent.left).toBeGreaterThan(STROKE_WIDTH);
    expect(extent.left).toBeLessThan(STAND_POINT.x);
    expect(extent.right).toBeGreaterThan(STAND_POINT.x);
  });
});

describe("the faded pictures (0076/D3)", () => {
  /** The colors of the faded look, written again from the fade of the scene. */
  function fadedHexOf(color: string, isWashed: boolean): string {
    const target = new Color(color);
    const gray = (target.r + target.g + target.b) / 3;
    const faded = target.lerp(new Color(gray, gray, gray), 1 - FADE_SATURATION);
    if (!isWashed) return `#${faded.getHexString()}`;
    const washed = new Color(`#${faded.getHexString()}`).lerp(
      new Color(FADED_WASH_COLOR),
      1 - FADE_OPACITY,
    );
    return `#${washed.getHexString()}`;
  }

  /** The color that the middle of the body shows, from the normal of the body there. */
  function bodyColorAt(name: string, kind: keyof typeof MASCOT_COLORS) {
    const file = FILES.find((each) => each.name === name);
    if (file === undefined) throw new Error(name);
    const scene = sceneOf(file);
    const nearest = nearestSceneOf(scene);
    const column = Math.floor(
      (FRONT_COLUMN - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT,
    );
    const row = Math.floor((FRONT_ROW - SAMPLE_OFFSET) * SAMPLES_PER_ART_UNIT);
    const cell = column * GRID + row;
    const normal = scene[nearest.triangle[cell]].normal;
    const isWashed = kind === "opencode";
    const point = { x: coordinateOf(column), y: coordinateOf(row) };
    const picture = pictureNamed(name);
    const element = topElementsOf(picture.elements)[cell];
    return {
      painted: colorOfPaint(picture.elements[element].paint, point),
      wanted: litBytesOf(
        fadedHexOf(MASCOT_COLORS[kind].body, isWashed),
        shadeOf(normal),
      ),
    };
  }

  test.each(["claude", "codex", "gemini", "general"] as const)(
    "the faded kind mascot of %s keeps 40 percent of its color",
    (kind) => {
      const { painted, wanted } = bodyColorAt(`${kind}-kind-faded.svg`, kind);
      expect(largestDifference(painted, wanted)).toBeLessThanOrEqual(
        LIGHT_COLOR_TOLERANCE + 1,
      );
    },
  );

  test("both faded files of opencode are washed toward gray and stay opaque", () => {
    const { painted, wanted } = bodyColorAt(
      "opencode-kind-faded.svg",
      "opencode",
    );
    expect(largestDifference(painted, wanted)).toBeLessThanOrEqual(
      LIGHT_COLOR_TOLERANCE + 1,
    );
    const seeThrough = litBytesOf(
      fadedHexOf(MASCOT_COLORS.opencode.body, false),
      1,
    );
    expect(largestDifference(wanted, seeThrough)).toBeGreaterThan(0);
  });
});
