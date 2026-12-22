// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { lookOf } from "../../assets/characters/character-eyes";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "../../assets/characters/character-kind";
import { EYE_ANCHORS } from "../../assets/characters/eye-anchors";
import {
  INK,
  SLEEP_HALO_INK,
  SLEEP_HALO_WIDTH,
} from "../../assets/characters/eye-shapes";
import {
  ATLAS_CELLS,
  ATLAS_HEIGHT_PX,
  ATLAS_WIDTH_PX,
  BODY_BOX,
  CELL_ANCHOR_CSS,
  CELL_SIZE_CSS,
  CELL_SIZE_PX,
  CROP_BOX,
  EYE_VARIANTS,
  EYES_BOX,
  SLEEP_SIGN_BOX,
  SLEEP_SIGN_CELL,
  cellIndexOf,
  cellOriginOf,
  cellSvg,
  eyeVariantOf,
  uvRectOf,
  type EyeVariant,
} from "./character-atlas";

const ART_FOLDER = join(import.meta.dir, "../../assets/characters");
const ART_KINDS: readonly ArtKind[] = [...CHARACTER_KINDS, PLACEHOLDER_KIND];
const STROKE_HALF_WIDTH = 0.75;
const MITER_REACH = 2.2;
const SLEEP_STROKE_REACH = 0.8 * MITER_REACH + SLEEP_HALO_WIDTH;

const sourceByKind = Object.fromEntries(
  ART_KINDS.map((kind) => [
    kind,
    readFileSync(join(ART_FOLDER, `${kind}.svg`), "utf8"),
  ]),
);

const EXPECTED_VARIANT_BY_STATUS: Record<string, EyeVariant> = {
  working: "open-down",
  waiting_for_input: "open-forward",
  failed: "cross",
  asleep: "closed",
  stopped: "faded-open-forward",
  starting: "half-forward",
  exited: "closed",
  interrupted: "half-aside",
  a_word_the_server_added_later: "half-forward",
};

describe("eyeVariantOf", () => {
  for (const [status, variant] of Object.entries(EXPECTED_VARIANT_BY_STATUS)) {
    test(`${status} draws ${variant}`, () => {
      expect(eyeVariantOf(lookOf(status), false)).toBe(variant);
    });
  }

  test("a blink closes open eyes and leaves other forms alone", () => {
    expect(eyeVariantOf(lookOf("working"), true)).toBe("blink");
    expect(eyeVariantOf(lookOf("waiting_for_input"), true)).toBe("blink");
    expect(eyeVariantOf(lookOf("asleep"), true)).toBe("closed");
    expect(eyeVariantOf(lookOf("failed"), true)).toBe("cross");
    expect(eyeVariantOf(lookOf("stopped"), true)).toBe("faded-open-forward");
    expect(eyeVariantOf(lookOf("starting"), true)).toBe("half-forward");
  });

  test("a look with no exact form falls back to the form of starting", () => {
    const odd = { ...lookOf("working"), gaze: { x: 0.9, y: 0.9 } };
    expect(eyeVariantOf(odd, false)).toBe("half-forward");
  });
});

describe("cells", () => {
  test("every eye form in each ink has its own index in range", () => {
    const indexes = (["dark", "light"] as const).flatMap((ink) =>
      EYE_VARIANTS.map((variant) => cellIndexOf(variant, ink)),
    );
    expect(new Set(indexes).size).toBe(indexes.length);
    expect(Math.max(...indexes)).toBeLessThan(SLEEP_SIGN_CELL);
    expect(Math.min(...indexes)).toBe(0);
  });

  test("the sleep sign is the last of the cells", () => {
    expect(ATLAS_CELLS).toHaveLength(SLEEP_SIGN_CELL + 1);
    expect(ATLAS_CELLS[SLEEP_SIGN_CELL]).toEqual({ type: "sleep-sign" });
    expect(ATLAS_CELLS[cellIndexOf("cross", "light")]).toEqual({
      type: "eyes",
      variant: "cross",
      ink: "light",
    });
  });

  test("the cells fit the canvas with a gap of at least 2 px", () => {
    const first = cellOriginOf(0);
    const second = cellOriginOf(1);
    expect(second.x - first.x - CELL_SIZE_PX.width).toBeGreaterThanOrEqual(2);
    const last = cellOriginOf(SLEEP_SIGN_CELL);
    expect(last.x + CELL_SIZE_PX.width).toBeLessThanOrEqual(ATLAS_WIDTH_PX);
    expect(last.y + CELL_SIZE_PX.height).toBeLessThanOrEqual(ATLAS_HEIGHT_PX);
    expect(Math.abs(ATLAS_WIDTH_PX - ATLAS_HEIGHT_PX)).toBeLessThan(
      CELL_SIZE_PX.height,
    );
  });

  test("a cell is 2 atlas px per CSS px and the anchor stands inside it", () => {
    expect(CELL_SIZE_PX.width).toBe(CELL_SIZE_CSS.width * 2);
    expect(CELL_ANCHOR_CSS).toEqual({ x: 33, y: 67.5 });
    expect(CELL_ANCHOR_CSS.y).toBeLessThanOrEqual(CELL_SIZE_CSS.height);
  });
});

describe("uvRectOf", () => {
  test("the first cell covers only the eyes, at the top left of the texture", () => {
    const rect = uvRectOf(0);
    expect(rect.u0).toBe(0);
    expect(rect.v1).toBe(1);
    expect(rect.u1).toBeCloseTo((EYES_BOX.width * 3) / ATLAS_WIDTH_PX);
    expect(rect.v0).toBeCloseTo(1 - (EYES_BOX.height * 3) / ATLAS_HEIGHT_PX);
  });

  test("the last eyes cell is inside the texture", () => {
    const rect = uvRectOf(SLEEP_SIGN_CELL - 1);
    expect(rect.u0).toBeGreaterThanOrEqual(0);
    expect(rect.u1).toBeLessThanOrEqual(1);
    expect(rect.v0).toBeGreaterThanOrEqual(0);
    expect(rect.v1).toBeLessThanOrEqual(1);
  });

  test("the sleep sign cell covers only the sign", () => {
    const rect = uvRectOf(SLEEP_SIGN_CELL);
    const origin = cellOriginOf(SLEEP_SIGN_CELL);
    expect(rect.u0).toBeCloseTo(origin.x / ATLAS_WIDTH_PX);
    expect(rect.v1).toBeCloseTo(1 - origin.y / ATLAS_HEIGHT_PX);
    expect((rect.u1 - rect.u0) * ATLAS_WIDTH_PX).toBeCloseTo(
      SLEEP_SIGN_BOX.width * 3,
    );
  });
});

describe("cellSvg", () => {
  const OPEN = cellSvg(ATLAS_CELLS[cellIndexOf("open-down", "dark")]);

  test("an eyes cell holds only the eyes, at the size of a cell", () => {
    expect(OPEN).toContain(`width="${CELL_SIZE_PX.width}"`);
    expect(OPEN).toContain(`height="${CELL_SIZE_PX.height}"`);
    expect(OPEN).toContain(
      `viewBox="${EYES_BOX.x} ${EYES_BOX.y} ${CROP_BOX.width} ${CROP_BOX.height}"`,
    );
    expect(OPEN).toContain(`cx="${EYE_ANCHORS.general.left.x}"`);
    expect(OPEN).not.toContain("class=");
    expect(OPEN).not.toContain("var(");
    expect(OPEN).not.toContain("<text");
    expect(OPEN).not.toContain("filter");
  });

  test("every cell is a standalone picture", () => {
    for (const cell of ATLAS_CELLS) {
      expect(cellSvg(cell).startsWith("<svg")).toBe(true);
    }
  });

  test("the blink squashes each eye about its own centre", () => {
    const svg = cellSvg(ATLAS_CELLS[cellIndexOf("blink", "dark")]);
    const squashes = svg.match(/scale\(1 0\.1\)/g);
    expect(squashes).toHaveLength(2);
    expect(svg).toContain("translate(26 27)");
    expect(svg).toContain("translate(38 27)");
  });

  test("the faded form has the eyes of waiting; the mesh fades it", () => {
    expect(
      cellSvg(ATLAS_CELLS[cellIndexOf("faded-open-forward", "dark")]),
    ).toBe(cellSvg(ATLAS_CELLS[cellIndexOf("open-forward", "dark")]));
  });

  test("the light eyes are the dark eyes with white lines, for a dark face", () => {
    const light = cellSvg(ATLAS_CELLS[cellIndexOf("open-down", "light")]);
    expect(OPEN).toContain(`stroke="${INK}"`);
    expect(light).toBe(OPEN.replace(`stroke="${INK}"`, 'stroke="#ffffff"'));
  });

  test("the sleep sign is two white zeds with a dark rim in its own box", () => {
    const svg = cellSvg(ATLAS_CELLS[SLEEP_SIGN_CELL]);
    expect(svg).toContain('stroke="#ffffff"');
    expect(svg).toContain(`stroke="${SLEEP_HALO_INK}"`);
    expect(svg.match(/<path/g)).toHaveLength(4);
    expect(svg).toContain(
      `viewBox="${SLEEP_SIGN_BOX.x} ${SLEEP_SIGN_BOX.y} ${CROP_BOX.width} ${CROP_BOX.height}"`,
    );
    expect(svg).not.toContain("class=");
  });
});

interface Bounds {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

function boundsOfPoints(points: [number, number][], pad: number): Bounds {
  const xs = points.map(([x]) => x);
  const ys = points.map(([, y]) => y);
  return {
    minX: Math.min(...xs) - pad,
    minY: Math.min(...ys) - pad,
    maxX: Math.max(...xs) + pad,
    maxY: Math.max(...ys) + pad,
  };
}

function numbersOf(text: string): number[] {
  return (text.match(/-?\d*\.?\d+/g) ?? []).map(Number);
}

function attributeOf(tag: string, name: string): number {
  return Number(new RegExp(`\\s${name}="([^"]+)"`).exec(tag)?.[1] ?? 0);
}

const ARGUMENT_COUNT: Record<string, number> = {
  m: 2,
  l: 2,
  h: 1,
  v: 1,
  c: 6,
  s: 4,
  q: 4,
  a: 7,
};

/** The points a path passes or steers through (control points included). */
function pointsOfPath(d: string): [number, number][] {
  const points: [number, number][] = [];
  let x = 0;
  let y = 0;
  for (const [, command, rest] of d.matchAll(/([a-zA-Z])([^a-zA-Z]*)/g)) {
    const letter = command.toLowerCase();
    if (letter === "z") continue;
    const isRelative = command === letter;
    const count = ARGUMENT_COUNT[letter];
    const values = numbersOf(rest);
    for (let start = 0; start < values.length; start += count) {
      const chunk = values.slice(start, start + count);
      const keepsX = isRelative || letter === "v";
      const keepsY = isRelative || letter === "h";
      const baseX = keepsX ? x : 0;
      const baseY = keepsY ? y : 0;
      const pairs = letter === "a" ? [chunk.slice(5)] : pairsOf(chunk, letter);
      for (const [px, py] of pairs) points.push([baseX + px, baseY + py]);
      const [endX, endY] = pairs[pairs.length - 1];
      x = letter === "v" ? x : baseX + endX;
      y = letter === "h" ? y : baseY + endY;
    }
  }
  return points;
}

function pairsOf(chunk: number[], letter: string): [number, number][] {
  if (letter === "h") return [[chunk[0], 0]];
  if (letter === "v") return [[0, chunk[0]]];
  return Array.from(
    { length: chunk.length / 2 },
    (_, index): [number, number] => [chunk[index * 2], chunk[index * 2 + 1]],
  );
}

function shapeBoundsOf(source: string): Bounds[] {
  const withoutLaptop = source.replace(
    /<g class="laptop-(?:closed|lit)"[\s\S]*?<\/g>/g,
    "",
  );
  return [...withoutLaptop.matchAll(/<(rect|circle|path)\b[^>]*>/g)].map(
    ([tag, name]) => {
      const hasStroke = !tag.includes('stroke="none"');
      const pad = hasStroke ? STROKE_HALF_WIDTH : 0;
      if (name === "rect") {
        const x = attributeOf(tag, "x");
        const y = attributeOf(tag, "y");
        const corners: [number, number][] = [
          [x, y],
          [x + attributeOf(tag, "width"), y + attributeOf(tag, "height")],
        ];
        return boundsOfPoints(corners, pad);
      }
      if (name === "circle") {
        const radius = attributeOf(tag, "r") + pad;
        const cx = attributeOf(tag, "cx");
        const cy = attributeOf(tag, "cy");
        return {
          minX: cx - radius,
          minY: cy - radius,
          maxX: cx + radius,
          maxY: cy + radius,
        };
      }
      return boundsOfPoints(
        pointsOfPath(/\sd="([^"]+)"/.exec(tag)?.[1] ?? ""),
        pad,
      );
    },
  );
}

function isInside(bounds: Bounds, box: typeof CROP_BOX): boolean {
  return (
    bounds.minX >= box.x &&
    bounds.minY >= box.y &&
    bounds.maxX <= box.x + box.width &&
    bounds.maxY <= box.y + box.height
  );
}

describe("crop box", () => {
  const allBounds = ART_KINDS.flatMap((kind) =>
    shapeBoundsOf(sourceByKind[kind]),
  );

  test("holds every shape of every kind with its stroke", () => {
    expect(allBounds.length).toBeGreaterThan(ART_KINDS.length * 2);
    for (const bounds of allBounds) {
      expect(isInside(bounds, CROP_BOX)).toBe(true);
    }
  });

  test("is the smallest box that does, within one art unit per side", () => {
    const minX = Math.min(...allBounds.map((b) => b.minX));
    const minY = Math.min(...allBounds.map((b) => b.minY));
    const maxX = Math.max(...allBounds.map((b) => b.maxX));
    const maxY = Math.max(...allBounds.map((b) => b.maxY));
    expect(minX - CROP_BOX.x).toBeLessThanOrEqual(1);
    expect(minY - CROP_BOX.y).toBeLessThanOrEqual(1);
    expect(CROP_BOX.x + CROP_BOX.width - maxX).toBeLessThanOrEqual(1);
    expect(CROP_BOX.y + CROP_BOX.height - maxY).toBeLessThanOrEqual(1);
  });

  test("holds the eyes of every kind, and the eyes box holds them too", () => {
    for (const kind of ART_KINDS) {
      const { left, right, radius } = EYE_ANCHORS[kind];
      const eyes = boundsOfPoints(
        [
          [left.x, left.y],
          [right.x, right.y],
        ],
        radius + 1,
      );
      expect(isInside(eyes, CROP_BOX)).toBe(true);
      expect(isInside(eyes, EYES_BOX)).toBe(true);
    }
  });

  test("the body box is the body of every kind's art", () => {
    for (const kind of ART_KINDS) {
      const body =
        /<g class="body"[^>]*>[\s\S]*?<rect\b[^>]*width="30"[^>]*>/.exec(
          sourceByKind[kind],
        )?.[0];
      const rect = body?.slice(body.lastIndexOf("<rect")) ?? "";
      expect([
        attributeOf(rect, "x"),
        attributeOf(rect, "y"),
        attributeOf(rect, "width"),
        attributeOf(rect, "height"),
      ]).toEqual([BODY_BOX.x, BODY_BOX.y, BODY_BOX.width, BODY_BOX.height]);
    }
  });

  test("the sleep sign box holds both zeds with their stroke reach", () => {
    const { sleepSign } = EYE_ANCHORS.general;
    const signs = boundsOfPoints(
      [
        [sleepSign.x, sleepSign.y + 5],
        [sleepSign.x + 9.5, sleepSign.y - 6],
      ],
      SLEEP_STROKE_REACH,
    );
    expect(isInside(signs, SLEEP_SIGN_BOX)).toBe(true);
  });
});
