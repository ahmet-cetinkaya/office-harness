// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { MASCOT_COLORS } from "../../building/isometric/art/mascot-colors";
import { chosenPartsOf, partMakersOf } from "../../building/isometric/mascots";
import {
  CHARACTER_KINDS,
  PLACEHOLDER_KIND,
  type ArtKind,
} from "./character-kind";
import { INK, WHITE } from "./eye-shapes";
import {
  CHOSEN_LOOKS,
  eyeInkOf,
  isSeeThroughWhenFaded,
  KIND_MASCOT_INKS,
  mascotLookOf,
  type EyeInk,
} from "./mascot-looks";

const ART_KINDS: readonly ArtKind[] = [...CHARACTER_KINDS, PLACEHOLDER_KIND];
const INK_COLORS: Record<EyeInk, string> = { dark: INK, light: WHITE };

/** The relative luminance of an sRGB color, as the contrast ratio of WCAG 2 defines it. */
function luminanceOf(hex: string): number {
  const [red, green, blue] = [1, 3, 5].map((start) => {
    const channel = parseInt(hex.slice(start, start + 2), 16) / 255;
    return channel <= 0.04045
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrastOf(first: string, second: string): number {
  const [lighter, darker] = [luminanceOf(first), luminanceOf(second)].sort(
    (a, b) => b - a,
  );
  return (lighter + 0.05) / (darker + 0.05);
}

describe("the facts of the mascot looks (0076/FR-001)", () => {
  test("each chosen look keeps its ink and its fade", () => {
    expect(CHOSEN_LOOKS).toEqual({
      claude: { eyeInk: "dark" },
      codex: { eyeInk: "dark" },
      gemini: { eyeInk: "dark" },
      opencode: { eyeInk: "light", isOpaqueWhenFaded: true },
      pi: { eyeInk: "dark" },
      general: { eyeInk: "light" },
    });
    expect(ART_KINDS.filter((kind) => !isSeeThroughWhenFaded(kind))).toEqual([
      "opencode",
    ]);
  });

  test("each kind mascot has the ink with the larger contrast against its body", () => {
    for (const kind of ART_KINDS) {
      const { body } = MASCOT_COLORS[kind];
      const [best] = (["dark", "light"] as const)
        .map((ink) => ({ ink, contrast: contrastOf(body, INK_COLORS[ink]) }))
        .sort((a, b) => b.contrast - a.contrast);
      expect({ kind, ink: KIND_MASCOT_INKS[kind] }).toEqual({
        kind,
        ink: best.ink,
      });
    }
  });

  test("the ink follows the look that shows", () => {
    expect(ART_KINDS.map((kind) => eyeInkOf(kind))).toEqual([
      "dark",
      "dark",
      "dark",
      "light",
      "dark",
      "light",
      "dark",
    ]);
    expect(eyeInkOf("opencode", "kind")).toBe(KIND_MASCOT_INKS.opencode);
    expect(eyeInkOf("general", "placeholder")).toBe(KIND_MASCOT_INKS.general);
  });

  test("the looks and the part makers of the scene name the same kinds", () => {
    const withParts = ART_KINDS.filter(
      (kind) => chosenPartsOf(kind) !== undefined,
    );
    const withLooks = ART_KINDS.filter(
      (kind) => CHOSEN_LOOKS[kind] !== undefined,
    );
    expect(withLooks).toEqual(withParts);
  });

  test("the look that shows is the first part maker of the scene", () => {
    for (const kind of ART_KINDS) {
      const isChosenFirst = partMakersOf(kind)[0] === chosenPartsOf(kind);
      expect({ kind, look: mascotLookOf(kind) }).toEqual({
        kind,
        look: isChosenFirst ? "chosen" : "kind",
      });
    }
  });
});

describe("the character modules load no 3D code (0076/FR-003)", () => {
  // Specs may compare with the scene; the modules the app loads may not.
  const SOURCE = /\.(ts|svelte)$/;
  const SPEC = /\.spec\.ts$/;
  const IMPORT_FROM =
    /\bfrom\s+["']([^"']+)["']|\bimport\s*\(\s*["']([^"']+)["']/g;

  test("no module of the characters imports three.js or the isometric modules", () => {
    const modules = readdirSync(import.meta.dir, { recursive: true })
      .map(String)
      .filter((name) => SOURCE.test(name) && !SPEC.test(name));
    expect(modules.length).toBeGreaterThan(0);
    for (const name of modules) {
      const text = readFileSync(join(import.meta.dir, name), "utf8");
      const imports = [...text.matchAll(IMPORT_FROM)].map(
        (match) => match[1] ?? match[2],
      );
      const threeD = imports.filter(
        (path) =>
          path === "three" ||
          path.startsWith("three/") ||
          path.includes("isometric"),
      );
      expect({ name, threeD }).toEqual({ name, threeD: [] });
    }
  });
});
