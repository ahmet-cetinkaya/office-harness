// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Color, type BufferGeometry } from "three";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "../../assets/characters/character-kind";
import { INK } from "../../assets/characters/eye-shapes";
import {
  boxCorners,
  characterBoxAt,
  project,
  type ScreenPoint,
} from "./isometric-layout";
import { BLOCKY_CREATURE_COLOR, MASCOT_COLORS } from "./art/mascot-colors";
import { eyeInkOf, isSeeThroughWhenFaded, mascotGeometry } from "./mascots";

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
  "general",
];
const ON_SCREEN_SLACK = 0.5;
const FACE_DEPTH_DIGITS = 6;
/** The provider mascots with a dark face, where the eyes are drawn light. */
const DARK_FACED_KINDS: readonly ArtKind[] = ["opencode", "general"];

function artOf(kind: ArtKind): string {
  return readFileSync(join(ART_FOLDER, `${kind}.svg`), "utf8");
}

function saturationOf({ r, g, b }: Color): number {
  return Math.max(r, g, b) - Math.min(r, g, b);
}

function firstColorOf(geometry: BufferGeometry): Color {
  const colors = geometry.getAttribute("color");
  return new Color(colors.getX(0), colors.getY(0), colors.getZ(0));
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

  test("the five kinds of SC-012 show five different mascots", () => {
    const signatures = SHOWN_KINDS.map((kind) => {
      const geometry = mascotGeometry(kind, false);
      const signature = signatureOf(geometry);
      geometry.dispose();
      return signature;
    });
    expect(new Set(signatures).size).toBe(SHOWN_KINDS.length);
  });

  test("the claude kind shows the provider mascot that the owner allowed, in its brand color (A15)", () => {
    const geometry = mascotGeometry("claude", false);
    expect(firstColorOf(geometry).getHexString()).toBe(
      new Color(BLOCKY_CREATURE_COLOR).getHexString(),
    );
    geometry.dispose();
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
