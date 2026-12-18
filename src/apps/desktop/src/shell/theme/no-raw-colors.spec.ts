// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join, relative } from "node:path";

const SOURCE_ROOT = join(import.meta.dir, "../..");
const SCANNED_EXTENSIONS = [".svelte", ".ts"];
const SKIPPED_SUFFIX = ".spec.ts";
const GENERATED_FOLDER = "generated";
// The terminal palettes, the icon palettes, their schemes and theme colors,
// and the character art, flat and isometric, keep their own colours.
const OWN_COLOUR_FILES = [
  "terminal-theme.ts",
  "icon-palettes.ts",
  "palette-scheme.ts",
  "theme-colors.ts",
];
const OWN_COLOUR_FOLDERS = [
  "shell/assets/characters",
  "shell/building/isometric/art",
];

const PALETTE_COLOURS =
  "(?:neutral|gray|grey|slate|zinc|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)";
const COLOUR_UTILITIES =
  "(?:bg|text|border|outline|ring|ring-offset|divide|accent|caret|fill|stroke|from|via|to|shadow|decoration|placeholder)";
const RAW_COLOUR_CLASS = new RegExp(
  `(?<![\\w-])${COLOUR_UTILITIES}-(?:white|black|${PALETTE_COLOURS}-\\d{2,3})(?![\\w-])`,
  "g",
);
const HEX_COLOUR =
  /(?<![\w&])#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})(?![\w-])/gi;
const FUNCTION_COLOUR = /\b(?:rgba?|hsla?|oklch|oklab)\(/g;

function listScannedFiles(folder: string): string[] {
  return readdirSync(folder, { withFileTypes: true }).flatMap((entry) => {
    const path = join(folder, entry.name);
    if (entry.isDirectory()) {
      return entry.name === GENERATED_FOLDER ? [] : listScannedFiles(path);
    }
    const isScanned =
      SCANNED_EXTENSIONS.some((extension) => entry.name.endsWith(extension)) &&
      !entry.name.endsWith(SKIPPED_SUFFIX);
    return isScanned ? [path] : [];
  });
}

function keepsOwnColours(path: string): boolean {
  const location = relative(SOURCE_ROOT, path);
  return (
    OWN_COLOUR_FILES.some((name) => location.endsWith(name)) ||
    OWN_COLOUR_FOLDERS.some((folder) => location.startsWith(folder))
  );
}

function rawColoursIn(path: string): string[] {
  const text = readFileSync(path, "utf8");
  return [RAW_COLOUR_CLASS, HEX_COLOUR, FUNCTION_COLOUR].flatMap((pattern) =>
    [...text.matchAll(pattern)].map((match) => match[0]),
  );
}

describe("colour tokens", () => {
  test("no component names a raw colour", () => {
    const found = listScannedFiles(SOURCE_ROOT)
      .filter((path) => !keepsOwnColours(path))
      .map((path) => ({
        file: relative(SOURCE_ROOT, path),
        colours: rawColoursIn(path),
      }))
      .filter((entry) => entry.colours.length > 0);
    expect(found).toEqual([]);
  });

  test("the scan sees a raw colour class", () => {
    expect("class='bg-neutral-100 text-white'".match(RAW_COLOUR_CLASS)).toEqual(
      ["bg-neutral-100", "text-white"],
    );
  });

  test("the scan lets a token class pass", () => {
    expect(
      "class='bg-card text-fg hover:bg-pri/85'".match(RAW_COLOUR_CLASS),
    ).toBe(null);
  });
});
