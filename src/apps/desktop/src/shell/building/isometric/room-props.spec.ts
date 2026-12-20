// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  Color,
  InstancedMesh,
  MeshBasicMaterial,
  Vector3,
  type BufferGeometry,
} from "three";
import {
  isRoundKind,
  propGeometry,
  ROUND_PROP_TONES,
  tintRoundProps,
} from "./furniture";
import { ROOM_FOOTPRINTS, ROOM_KINDS, type RoomKind } from "./furniture-kinds";
import type { WorldBox } from "./prop-obstacles";
import type { PlacedRoomProp } from "./prop-placement";
import { PROP_SIZES, type ScenePropPlacement } from "./room-furniture";
import { buildProp, propPartsOf, type PropParts } from "./room-props";
import { sceneColorsOf, TONE_TOKENS } from "./scene-colors";
import { shadeOf } from "./light";

const TOKENS_FILE = join(import.meta.dir, "../../../styles/tokens.css");
const TOLERANCE = 1e-6;
/** Positions are compared at a ten-thousandth of a unit, and the sum with 0 turns -0 into 0. */
const VERTEX_TOLERANCE = 1e-4;
const POSITION_SCALE = 1e4;
/** The top, the front, and a side differ in shade by this share of the brightest (mascots D20). */
const MIN_SHADE_GAP = 0.1;
/** A part that shows a face is at least this many units across on every axis. */
const MIN_SHOWN_SIZE = 1;
/** The smallest channel difference (0 to 255) between the top and the front shade of a tone. */
const MIN_CHANNEL_GAP = 5;
const TOP = new Vector3(0, 1, 0);
const FRONT = new Vector3(0, 0, 1);
const SIDE = new Vector3(1, 0, 0);
const STANDING_KINDS = ROOM_KINDS.filter(
  (kind) => ROOM_FOOTPRINTS[kind].mounting === "standing",
);
const ROUND_KINDS = ["lamp-base", "lamp-shade", "water-jug"] as const;
/** The round parts that only desk props use (0064/T11). */
const DESK_ROUND_KINDS = ["cup-body", "desk-lamp-shade", "plant-pot"] as const;
const ALL_ROUND_KINDS = [...ROUND_KINDS, ...DESK_ROUND_KINDS];

function placeOf(kind: RoomKind): WorldBox {
  const { width, height, depth } = ROOM_FOOTPRINTS[kind];
  return {
    center: { x: 100, y: 50 + height / 2, z: 40 },
    size: { x: width, y: height, z: depth },
  };
}

function partsOf(kind: RoomKind): PropParts {
  return buildProp(kind, placeOf(kind))!;
}

function shapeBoxOf({ kind, base }: ScenePropPlacement): WorldBox {
  const size = PROP_SIZES[kind];
  return {
    center: { x: base.x, y: base.y + size.y / 2, z: base.z },
    size,
  };
}

function isInside(part: WorldBox, place: WorldBox): boolean {
  return (["x", "y", "z"] as const).every(
    (axis) =>
      part.center[axis] - part.size[axis] / 2 >=
        place.center[axis] - place.size[axis] / 2 - TOLERANCE &&
      part.center[axis] + part.size[axis] / 2 <=
        place.center[axis] + place.size[axis] / 2 + TOLERANCE,
  );
}

function placedAt(kind: RoomKind, box: WorldBox | null): PlacedRoomProp {
  // A slot of no wall, so the prop faces the viewer.
  return { kind, slot: `slot:${kind}`, box, isVisible: box !== null };
}

describe("buildProp (0064/D5)", () => {
  test("every room kind has parts inside the footprint cap of its kind", () => {
    for (const kind of ROOM_KINDS) {
      const place = placeOf(kind);
      const parts = buildProp(kind, place)!;
      expect(parts.boxes.length).toBeGreaterThan(0);
      for (const part of [...parts.boxes, ...parts.shapes.map(shapeBoxOf)]) {
        expect(isInside(part, place)).toBe(true);
      }
    }
  });

  test("a prop turned to face into the room from a side wall keeps its parts inside its turned footprint (0089)", () => {
    for (const facing of ["left", "right"] as const) {
      for (const kind of STANDING_KINDS) {
        const front = placeOf(kind);
        const turned: WorldBox = {
          center: front.center,
          size: { x: front.size.z, y: front.size.y, z: front.size.x },
        };
        const parts = buildProp(kind, turned, facing)!;
        for (const part of [...parts.boxes, ...parts.shapes.map(shapeBoxOf)]) {
          expect(isInside(part, turned)).toBe(true);
        }
      }
    }
  });

  test("a turned cabinet shows its doors on the face toward the room, its back toward the wall (0089)", () => {
    const front = placeOf("cabinet");
    const turned: WorldBox = {
      center: front.center,
      size: { x: front.size.z, y: front.size.y, z: front.size.x },
    };
    const [body, ...doorMarks] = buildProp("cabinet", turned, "left")!.boxes;
    for (const mark of doorMarks) {
      expect(mark.center.x).toBeLessThan(body.center.x - body.size.x / 2 + 1);
    }
    const [rightBody, ...rightMarks] = buildProp(
      "cabinet",
      turned,
      "right",
    )!.boxes;
    for (const mark of rightMarks) {
      expect(mark.center.x).toBeGreaterThan(
        rightBody.center.x + rightBody.size.x / 2 - 1,
      );
    }
  });

  test("a place with no volume makes no parts", () => {
    const flat = placeOf("cabinet");
    flat.size.y = 0;
    expect(buildProp("cabinet", flat)).toBeNull();
  });

  test("the parts follow the place, with the form standing on its bottom", () => {
    const place = placeOf("cabinet");
    const moved: WorldBox = {
      center: { ...place.center, x: place.center.x + 30 },
      size: place.size,
    };
    const first = buildProp("cabinet", place)!.boxes;
    const second = buildProp("cabinet", moved)!.boxes;
    first.forEach((part, index) => {
      expect(second[index].center.x - part.center.x).toBeCloseTo(30);
      expect(second[index].center.y).toBeCloseTo(part.center.y);
    });
    const bottom = place.center.y - place.size.y / 2;
    expect(first[0].center.y - first[0].size.y / 2).toBeCloseTo(bottom);
  });

  test("a standing kind shows a top, a front, and a side in three shades under the scene light", () => {
    const shades = [TOP, FRONT, SIDE].map(shadeOf);
    const brightest = Math.max(...shades);
    for (const [index, shade] of shades.entries()) {
      for (const other of shades.slice(index + 1)) {
        expect(Math.abs(shade - other) / brightest).toBeGreaterThanOrEqual(
          MIN_SHADE_GAP,
        );
      }
    }
    for (const kind of STANDING_KINDS) {
      const hasSolidBox = partsOf(kind).boxes.some(({ size }) =>
        [size.x, size.y, size.z].every((side) => side >= MIN_SHOWN_SIZE),
      );
      expect(hasSolidBox).toBe(true);
    }
  });

  test("the wall board shows a front and an edge in two shades", () => {
    expect(
      Math.abs(shadeOf(FRONT) - shadeOf(SIDE)) /
        Math.max(shadeOf(FRONT), shadeOf(SIDE)),
    ).toBeGreaterThanOrEqual(MIN_SHADE_GAP);
    const [back] = partsOf("wall-board").boxes;
    expect(back.size.z).toBeGreaterThanOrEqual(MIN_SHOWN_SIZE);
    expect(back.size.x).toBeGreaterThan(back.size.z);
  });

  test("no part is a flat picture", () => {
    for (const kind of ROOM_KINDS) {
      for (const { size } of partsOf(kind).boxes) {
        expect(size.x).toBeGreaterThan(0);
        expect(size.y).toBeGreaterThan(0);
        expect(size.z).toBeGreaterThan(0);
      }
    }
  });

  test("a round part is a closed solid: each edge of its geometry joins two triangles", () => {
    for (const kind of ALL_ROUND_KINDS) {
      const geometry = propGeometry(kind);
      for (const count of edgeUseCounts(geometry).values()) {
        expect(count).toBe(2);
      }
      geometry.dispose();
    }
  });

  test("the sides of a round part sit where the design copy puts them", () => {
    const jug = propGeometry("water-jug");
    expect(hasVertexAt(jug, 8, 0, 0)).toBe(true);
    expect(hasVertexAt(jug, 0, 0, 8)).toBe(false);
    const base = propGeometry("lamp-base");
    expect(hasVertexAt(base, 7, 0, 0)).toBe(true);
    expect(hasVertexAt(base, 0, 0, 7)).toBe(true);
    expect(hasVertexAt(base, 7 * Math.SQRT1_2, 0, 7 * Math.SQRT1_2)).toBe(true);
    jug.dispose();
    base.dispose();
  });

  test("a part carries only tones and geometry, so no text shows", () => {
    for (const kind of ROOM_KINDS) {
      const { boxes, shapes } = partsOf(kind);
      for (const part of boxes) {
        expect(Object.keys(part).sort()).toEqual(["center", "size", "tone"]);
      }
      for (const shape of shapes) {
        expect(Object.keys(shape).sort()).toEqual(["base", "kind"]);
      }
    }
  });
});

function edgeUseCounts(geometry: BufferGeometry): Map<string, number> {
  const positions = geometry.getAttribute("position");
  const keyOf = (vertex: number) =>
    [positions.getX, positions.getY, positions.getZ]
      .map(
        (read) => Math.round(read.call(positions, vertex) * POSITION_SCALE) + 0,
      )
      .join(",");
  const counts = new Map<string, number>();
  for (let corner = 0; corner < positions.count; corner += 3) {
    for (const [from, to] of [
      [0, 1],
      [1, 2],
      [2, 0],
    ]) {
      const edge = [keyOf(corner + from), keyOf(corner + to)].sort().join("|");
      counts.set(edge, (counts.get(edge) ?? 0) + 1);
    }
  }
  return counts;
}

function hasVertexAt(
  geometry: BufferGeometry,
  x: number,
  y: number,
  z: number,
): boolean {
  const positions = geometry.getAttribute("position");
  return Array.from({ length: positions.count }, (_, vertex) =>
    new Vector3().fromBufferAttribute(positions, vertex),
  ).some(
    (point) =>
      Math.abs(point.x - x) < VERTEX_TOLERANCE &&
      Math.abs(point.y - y) < VERTEX_TOLERANCE &&
      Math.abs(point.z - z) < VERTEX_TOLERANCE,
  );
}

describe("propPartsOf (0051/FR-008, 0064/D5)", () => {
  const cabinet = placedAt("cabinet", placeOf("cabinet"));
  const seating = placedAt("seating", placeOf("seating"));

  test("makes the parts of every placed prop and skips a prop without a place", () => {
    const parts = propPartsOf([cabinet, placedAt("floor-lamp", null), seating]);
    expect(parts.boxes).toEqual([
      ...partsOf("cabinet").boxes,
      ...partsOf("seating").boxes,
    ]);
    expect(parts.shapes).toEqual([]);
  });

  test("leaves out a kind whose build throws, and the others still draw", () => {
    const failing = (kind: RoomKind, place: WorldBox) => {
      if (kind === "cabinet") throw new Error("cannot build");
      return buildProp(kind, place);
    };
    const parts = propPartsOf([cabinet, seating], failing);
    expect(parts.boxes).toEqual(partsOf("seating").boxes);
  });

  test("leaves out a kind whose build gives nothing", () => {
    const empty = (kind: RoomKind, place: WorldBox) =>
      kind === "seating" ? null : buildProp(kind, place);
    const parts = propPartsOf([cabinet, seating], empty);
    expect(parts.boxes).toEqual(partsOf("cabinet").boxes);
  });
});

describe("the round parts of the room props", () => {
  test("the tint map covers exactly the new round kinds, each with a scene tone", () => {
    const colors = sceneColorsOf({ getPropertyValue: () => "#ffffff" });
    expect(Object.keys(ROUND_PROP_TONES).sort()).toEqual(
      [...ALL_ROUND_KINDS].sort(),
    );
    for (const kind of ALL_ROUND_KINDS) {
      expect(isRoundKind(kind)).toBe(true);
      expect(colors).toHaveProperty(ROUND_PROP_TONES[kind]);
    }
    expect(isRoundKind("plant")).toBe(false);
    expect(isRoundKind("hill")).toBe(false);
  });

  test("each instance of a round part takes the color of its tone in the theme that paints it", () => {
    const themes = {
      light: sceneColorsOf({ getPropertyValue: () => "#f0e0d0" }),
      dark: sceneColorsOf({ getPropertyValue: () => "#102030" }),
    };
    const INSTANCES = 3;
    for (const kind of ALL_ROUND_KINDS) {
      const mesh = new InstancedMesh(
        propGeometry(kind),
        new MeshBasicMaterial(),
        INSTANCES,
      );
      const meshes = [{ mesh, tone: ROUND_PROP_TONES[kind] }];
      for (const [theme, colors] of Object.entries(themes)) {
        tintRoundProps(meshes, colors);
        const expected = new Color(colors[ROUND_PROP_TONES[kind]]);
        const tinted = new Color();
        for (let index = 0; index < INSTANCES; index += 1) {
          mesh.getColorAt(index, tinted);
          expect({ kind, theme, color: tinted.getHexString() }).toEqual({
            kind,
            theme,
            color: expected.getHexString(),
          });
        }
      }
    }
  });

  test("a form's round parts are the kinds of the tint map", () => {
    const shapes = ROOM_KINDS.flatMap((kind) => partsOf(kind).shapes);
    expect(new Set(shapes.map(({ kind }) => kind))).toEqual(
      new Set(ROUND_KINDS),
    );
  });
});

/** The color value of each token in the dark theme (the page default) and the light theme. */
function themeTokens(): Record<"dark" | "light", Map<string, string>> {
  const css = readFileSync(TOKENS_FILE, "utf8");
  const blockOf = (selector: string) => {
    const start = css.indexOf(`${selector} {`);
    return css.slice(start, css.indexOf("\n}", start));
  };
  const tokensOf = (block: string) =>
    new Map(
      [...block.matchAll(/^\s*(--[\w-]+):\s*(#[0-9a-fA-F]{6});/gm)].map(
        ([, name, value]) => [name, value],
      ),
    );
  return {
    dark: tokensOf(blockOf(":root")),
    light: tokensOf(blockOf(':root[data-theme="light"]')),
  };
}

function shadedChannels(hex: string, shade: number): number[] {
  return [1, 3, 5].map((start) =>
    Math.min(
      255,
      Math.round(parseInt(hex.slice(start, start + 2), 16) * shade),
    ),
  );
}

describe("every tone shows a top and a front that differ (0051/FR-008 as modified)", () => {
  test(`the top and the front shade of each tone differ by at least ${MIN_CHANNEL_GAP} of 255 on a channel, in both themes`, () => {
    const themes = themeTokens();
    let smallest = Infinity;
    for (const [theme, tokens] of Object.entries(themes)) {
      for (const [tone, token] of Object.entries(TONE_TOKENS)) {
        const hex = tokens.get(token) ?? themes.dark.get(token);
        expect(hex).toBeDefined();
        const top = shadedChannels(hex!, shadeOf(TOP));
        const front = shadedChannels(hex!, shadeOf(FRONT));
        const gap = Math.max(...top.map((c, i) => Math.abs(c - front[i])));
        smallest = Math.min(smallest, gap);
        expect({ theme, tone, differs: gap >= MIN_CHANNEL_GAP }).toEqual({
          theme,
          tone,
          differs: true,
        });
      }
    }
    console.log(`T6: smallest top-to-front channel gap ${smallest} of 255`);
  });
});
