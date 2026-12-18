// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Color, Vector3, type BufferGeometry } from "three";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "../../assets/characters/character-kind";
import { INK } from "../../assets/characters/eye-shapes";
import {
  boxCorners,
  characterBoxAt,
  liftToWorld,
  project,
  type ScreenPoint,
} from "./isometric-layout";
import {
  ARCH_COLOR_ROWS,
  BLOCKY_CREATURE_COLOR,
  CLOUD_COLORS,
  MASCOT_COLORS,
  PI_BLOCK_COLORS,
  ROBOT_COLORS,
  TILE_COLORS,
} from "./art/mascot-colors";
import {
  eyeInkOf,
  isSeeThroughWhenFaded,
} from "../../assets/characters/mascot-looks";
import { CSS_PX_PER_ART_UNIT } from "./character-atlas";
import { shadeOf } from "./light";
import {
  mascotGeometry,
  partMakersOf,
  PI_CELLS,
  piCellBox,
  type PiCell,
} from "./mascots";

const ART_FOLDER = join(import.meta.dir, "../../assets/characters");
const ART_KINDS: readonly ArtKind[] = [...CHARACTER_KINDS, PLACEHOLDER_KIND];
const BODY_FILL =
  /<g class="body"[\s\S]*?<rect\b[^>]*width="30"[^>]*fill="(#[0-9a-f]{6})"/;
/** The kinds that SC-012 names: four programs and another command. */
const SHOWN_KINDS: readonly ArtKind[] = [
  "claude",
  "codex",
  "gemini",
  "opencode",
  "pi",
  "general",
];
const ON_SCREEN_SLACK = 0.5;
const FACE_DEPTH_DIGITS = 6;
/** The provider mascots with a dark face, where the eyes are drawn light. */
const DARK_FACED_KINDS: readonly ArtKind[] = ["opencode", "general"];
const PI_GRID_SIZE = 4;
/** Where a mascot stands in its art, as in `mascots.ts`. */
const STAND_POINT = { x: 32, y: 46 };
/** A triangle is on the face of the mascot when all its corners are this near z = 0. */
const FRONT_TOLERANCE = 1e-6;
const TRIANGLE_VERTICES = 3;
/** A color that each shown mascot has, from the look that the owner chose (A15). */
const LOOK_COLORS: Record<string, string> = {
  claude: BLOCKY_CREATURE_COLOR,
  codex: CLOUD_COLORS[0],
  gemini: ARCH_COLOR_ROWS[0][0],
  opencode: TILE_COLORS.tile[0],
  pi: PI_BLOCK_COLORS.coral,
  general: ROBOT_COLORS.head,
};
/** Gradients are sampled at vertices, so a look color is matched within this much of each channel sum. */
const COLOR_TOLERANCE = 0.06;
/** D20: the top, the front, and a side of an object differ in shade by this share of the brightest. */
const MIN_SHADE_GAP = 0.1;
/** The normals of the faces that show: the top, the front, and the left side. */
const FACE_NORMALS = [
  new Vector3(0, 1, 0),
  new Vector3(0, 0, 1),
  new Vector3(-1, 0, 0),
];

function artOf(kind: ArtKind): string {
  return readFileSync(join(ART_FOLDER, `${kind}.svg`), "utf8");
}

function saturationOf({ r, g, b }: Color): number {
  return Math.max(r, g, b) - Math.min(r, g, b);
}

/** Whether a vertex has the color, or one so near it that a gradient of the look passes through it. */
function hasColorNear(geometry: BufferGeometry, look: string): boolean {
  const colors = geometry.getAttribute("color");
  const wanted = new Color(look);
  return Array.from(
    { length: colors.count },
    (_, vertex) =>
      new Color(colors.getX(vertex), colors.getY(vertex), colors.getZ(vertex)),
  ).some(
    (color) =>
      Math.abs(color.r - wanted.r) +
        Math.abs(color.g - wanted.g) +
        Math.abs(color.b - wanted.b) <=
      COLOR_TOLERANCE,
  );
}

function firstColorOf(geometry: BufferGeometry): Color {
  const colors = geometry.getAttribute("color");
  return new Color(colors.getX(0), colors.getY(0), colors.getZ(0));
}

/** The colors of the front triangles whose middle lies in the art box of `cell`, as hex texts. */
function frontColorsIn(geometry: BufferGeometry, cell: PiCell): Set<string> {
  const { x, y, width, height } = piCellBox(cell);
  const positions = geometry.getAttribute("position");
  const colors = geometry.getAttribute("color");
  const found = new Set<string>();
  for (let first = 0; first < positions.count; first += TRIANGLE_VERTICES) {
    const corners = Array.from({ length: TRIANGLE_VERTICES }, (_, step) =>
      new Vector3().fromBufferAttribute(positions, first + step),
    );
    const isFront = corners.every(
      (corner) => Math.abs(corner.z) < FRONT_TOLERANCE,
    );
    const middle = corners
      .reduce((sum, corner) => sum.add(corner), new Vector3())
      .divideScalar(TRIANGLE_VERTICES);
    const artX = middle.x / CSS_PX_PER_ART_UNIT + STAND_POINT.x;
    const artY = STAND_POINT.y - middle.y / liftToWorld(CSS_PX_PER_ART_UNIT);
    const isInside =
      artX > x && artX < x + width && artY > y && artY < y + height;
    if (!isFront || !isInside) continue;
    found.add(
      new Color(
        colors.getX(first),
        colors.getY(first),
        colors.getZ(first),
      ).getHexString(),
    );
  }
  return found;
}

/** The vertices and colors of a geometry, as one text to compare shapes by. */
function signatureOf(geometry: BufferGeometry): string {
  const positions = geometry.getAttribute("position");
  return `${positions.count}:${[...positions.array].slice(-9).join(",")}`;
}

describe("the kind mascots (0051/FR-009, D19)", () => {
  test("each kind takes the body color of its Flat art", () => {
    for (const kind of ART_KINDS) {
      expect(BODY_FILL.exec(artOf(kind))?.[1]).toBe(MASCOT_COLORS[kind].body);
    }
  });

  test("the color of each kind's feature is a color of its art", () => {
    for (const kind of ART_KINDS) {
      const { feature } = MASCOT_COLORS[kind];
      if (feature === INK) continue;
      expect(artOf(kind)).toContain(`fill="${feature}"`);
    }
  });

  test("the six kinds of SC-007 show six different mascots", () => {
    const signatures = SHOWN_KINDS.map((kind) => {
      const geometry = mascotGeometry(kind, false);
      const signature = signatureOf(geometry);
      geometry.dispose();
      return signature;
    });
    expect(new Set(signatures).size).toBe(SHOWN_KINDS.length);
  });

  test("each shown kind has a color of its look (A15, SC-012)", () => {
    for (const kind of SHOWN_KINDS) {
      const geometry = mascotGeometry(kind, false);
      expect(hasColorNear(geometry, LOOK_COLORS[kind])).toBe(true);
      geometry.dispose();
    }
  });

  test("the face of each provider mascot is at z = 0, right behind the eye panel", () => {
    for (const kind of SHOWN_KINDS) {
      const geometry = mascotGeometry(kind, false);
      geometry.computeBoundingBox();
      expect(geometry.boundingBox?.max.z).toBeCloseTo(0, FACE_DEPTH_DIGITS);
      geometry.dispose();
    }
  });

  test("the placeholder shows its kind mascot, in the body color of its art", () => {
    const geometry = mascotGeometry(PLACEHOLDER_KIND, false);
    expect(firstColorOf(geometry).getHexString()).toBe(
      new Color(MASCOT_COLORS[PLACEHOLDER_KIND].body).getHexString(),
    );
    geometry.dispose();
  });

  test("a mascot with a dark face wears light eyes, every other mascot dark eyes", () => {
    for (const kind of ART_KINDS) {
      const ink = DARK_FACED_KINDS.includes(kind) ? "light" : "dark";
      expect(eyeInkOf(kind)).toBe(ink);
    }
  });

  test("a faded mascot keeps less of its color", () => {
    const solid = mascotGeometry("claude", false);
    const faded = mascotGeometry("claude", true);
    expect(saturationOf(firstColorOf(faded))).toBeLessThan(
      saturationOf(firstColorOf(solid)),
    );
    solid.dispose();
    faded.dispose();
  });

  test("the faded opencode mascot stays opaque and is washed lighter; the others let the room through", () => {
    for (const kind of ART_KINDS) {
      expect(isSeeThroughWhenFaded(kind)).toBe(kind !== "opencode");
    }
    const solid = mascotGeometry("opencode", false);
    const faded = mascotGeometry("opencode", true);
    const lightnessOf = (color: Color) => color.getHSL({ h: 0, s: 0, l: 0 }).l;
    expect(lightnessOf(firstColorOf(faded))).toBeGreaterThan(
      lightnessOf(firstColorOf(solid)),
    );
    solid.dispose();
    faded.dispose();
  });

  test("the top, the front, and a side of a mascot differ in shade by at least 10 percent (D20)", () => {
    const shades = FACE_NORMALS.map(shadeOf);
    const brightest = Math.max(...shades);
    for (const [index, shade] of shades.entries()) {
      for (const other of shades.slice(index + 1)) {
        expect(Math.abs(shade - other) / brightest).toBeGreaterThanOrEqual(
          MIN_SHADE_GAP,
        );
      }
    }
  });

  test("every mascot has faces that look up, to the front, and to the side", () => {
    const FACING = 0.9;
    for (const kind of SHOWN_KINDS) {
      const geometry = mascotGeometry(kind, false);
      const normals = geometry.getAttribute("normal");
      const faces = (axis: "getX" | "getY" | "getZ") =>
        Array.from({ length: normals.count }, (_, vertex) =>
          Math.abs(normals[axis](vertex)),
        ).some((component) => component >= FACING);
      expect([faces("getY"), faces("getZ"), faces("getX")]).toEqual([
        true,
        true,
        true,
      ]);
      geometry.dispose();
    }
  });

  test("a mascot that cannot be made shows its kind mascot (FR-009)", () => {
    const failing = () => {
      throw new Error("no model");
    };
    const kindMascot = mascotGeometry("claude", false, [
      partMakersOf("claude")[1],
    ]);
    const fallen = mascotGeometry("claude", false, [
      failing,
      ...partMakersOf("claude").slice(1),
    ]);
    expect(signatureOf(fallen)).toBe(signatureOf(kindMascot));
    expect(firstColorOf(fallen).getHexString()).toBe(
      new Color(MASCOT_COLORS.claude.body).getHexString(),
    );
    expect(signatureOf(fallen)).not.toBe(
      signatureOf(mascotGeometry("claude", false)),
    );
    for (const geometry of [kindMascot, fallen]) geometry.dispose();
  });

  test("a mascot and its kind mascot that cannot be made show the general mascot (FR-009)", () => {
    const failing = () => {
      throw new Error("no model");
    };
    const general = mascotGeometry("general", false);
    const fallen = mascotGeometry("claude", false, [
      failing,
      failing,
      ...partMakersOf("claude").slice(2),
    ]);
    expect(signatureOf(fallen)).toBe(signatureOf(general));
    for (const geometry of [general, fallen]) geometry.dispose();
  });

  test("the pi mascot has the cells of each color of the 4 by 4 grid, and no other cell (0053/A7)", () => {
    const geometry = mascotGeometry("pi", false);
    const expected = new Map<string, string>(
      PI_CELLS.flatMap(({ color, cells }) =>
        cells.map((cell): [string, string] => [
          `${cell.row},${cell.column}`,
          new Color(color).getHexString(),
        ]),
      ),
    );
    expect(expected.size).toBe(10);
    for (let row = 0; row < PI_GRID_SIZE; row += 1) {
      for (let column = 0; column < PI_GRID_SIZE; column += 1) {
        const colors = [...frontColorsIn(geometry, { row, column })];
        const color = expected.get(`${row},${column}`);
        expect(colors).toEqual(color === undefined ? [] : [color]);
      }
    }
    geometry.dispose();
  });

  test("the pi cells are the coral, blue, and yellow of the owner's look at the places of D13", () => {
    const places = PI_CELLS.map(({ color, cells }) => [
      color,
      cells.map(({ row, column }) => `${row}${column}`).sort(),
    ]);
    expect(places).toEqual([
      [PI_BLOCK_COLORS.coral, ["00", "01", "02", "12"]],
      [PI_BLOCK_COLORS.blue, ["10", "20", "21", "30"]],
      [PI_BLOCK_COLORS.yellow, ["23", "33"]],
    ]);
  });

  test("every kind, the pi kind too, falls back to its kind mascot, then to the general mascot (FR-009, OD-7)", () => {
    const failing = () => {
      throw new Error("no model");
    };
    const general = mascotGeometry("general", false);
    for (const kind of SHOWN_KINDS.filter((kind) => kind !== "general")) {
      const kindMascot = mascotGeometry(kind, false, [partMakersOf(kind)[1]]);
      const fallenToKind = mascotGeometry(kind, false, [
        failing,
        ...partMakersOf(kind).slice(1),
      ]);
      const fallenToGeneral = mascotGeometry(kind, false, [
        failing,
        failing,
        ...partMakersOf(kind).slice(2),
      ]);
      expect(signatureOf(fallenToKind)).toBe(signatureOf(kindMascot));
      expect(signatureOf(fallenToGeneral)).toBe(signatureOf(general));
      for (const geometry of [kindMascot, fallenToKind, fallenToGeneral]) {
        geometry.dispose();
      }
    }
    general.dispose();
  });

  test("a mascot that no way can make is an error", () => {
    const failing = () => {
      throw new Error("no model");
    };
    expect(() => mascotGeometry("claude", false, [failing])).toThrow(
      "no model",
    );
  });

  test("every mascot is a solid shape, shaded per face", () => {
    for (const kind of ART_KINDS) {
      const geometry = mascotGeometry(kind, false);
      const count = geometry.getAttribute("position").count;
      expect(count).toBeGreaterThan(0);
      expect(geometry.getAttribute("normal").count).toBe(count);
      expect(geometry.getAttribute("color").count).toBe(count);
      geometry.dispose();
    }
  });

  test("on screen every mascot stays inside its character box, so a pointer on it reaches its desk", () => {
    const home = { x: 0, y: 0, z: 0 };
    const { center, size } = characterBoxAt(home);
    const corners = boxCorners(center, size).map(project);
    const isInside = ({ x, y }: ScreenPoint) =>
      x >= Math.min(...corners.map((corner) => corner.x)) - ON_SCREEN_SLACK &&
      x <= Math.max(...corners.map((corner) => corner.x)) + ON_SCREEN_SLACK &&
      y >= Math.min(...corners.map((corner) => corner.y)) - ON_SCREEN_SLACK &&
      y <= Math.max(...corners.map((corner) => corner.y)) + ON_SCREEN_SLACK;
    for (const kind of ART_KINDS) {
      const geometry = mascotGeometry(kind, false);
      const positions = geometry.getAttribute("position");
      for (let vertex = 0; vertex < positions.count; vertex += 1) {
        const point = project({
          x: positions.getX(vertex),
          y: positions.getY(vertex),
          z: positions.getZ(vertex),
        });
        expect(isInside(point)).toBe(true);
      }
      geometry.dispose();
    }
  });
});
