// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import {
  CHARACTER_KINDS,
  type CharacterKind,
  PLACEHOLDER_KIND,
  characterArtOf,
  characterKindOf,
} from "./character-kind";

const MAX_ART_BYTES = 20 * 1024;
/** The limits of the still pictures (0076/D6): the arch of gemini is the largest. */
const MAX_PICTURE_BYTES = 240 * 1024;
const MAX_PICTURE_SET_BYTES = 800 * 1024;
const SVG = "<svg></svg>";
/** The fill of the body rectangle, 30 wide, as the isometric spec reads it. */
const BODY_FILL =
  /<g class="body"[\s\S]*?<rect\b[^>]*width="30"[^>]*fill="(#[0-9a-f]{6})"/;

describe("character kind of a command", () => {
  test.each<[string, CharacterKind]>([
    ["claude", "claude"],
    ["/usr/bin/codex", "codex"],
    ["GEMINI", "gemini"],
    ["opencode", "opencode"],
    ["bash", "general"],
    ["", "general"],
  ])("%s is %s", (command, kind) => {
    expect(characterKindOf(command)).toBe(kind);
  });

  test.each<[string, CharacterKind]>([
    ["codex --model m1", "codex"],
    ["/usr/local/bin/claude --resume", "claude"],
    ["  opencode run  ", "opencode"],
    ["bash -c claude", "general"],
  ])("the program of %s, not its arguments, gives %s", (command, kind) => {
    expect(characterKindOf(command)).toBe(kind);
  });

  test.each<[string, CharacterKind]>([
    ["pi --x", "pi"],
    ["/usr/bin/pi", "pi"],
    ["C:\\tools\\pi.cmd --x", "pi"],
    ["PI", "pi"],
    ["pip", "general"],
    ["pi-agent", "general"],
    ["npx pi", "general"],
    ["claude --model x", "claude"],
  ])("the program name of %s gives %s (0053/PB-6)", (command, kind) => {
    expect(characterKindOf(command)).toBe(kind);
  });

  test("a folder that is named like a kind does not count", () => {
    expect(characterKindOf("/opt/claude/run")).toBe("general");
    expect(characterKindOf("/opt/agy/run")).toBe("general");
  });

  test.each([
    "agy",
    "agy --flag",
    "/home/user/.local/bin/agy",
    "AGY",
    "gemini",
  ])("%s shows the kind of gemini (0066/SC-002)", (command) => {
    expect(characterKindOf(command)).toBe("gemini");
  });
});

describe("character art", () => {
  const sources = { claude: SVG, [PLACEHOLDER_KIND]: "<svg>plain</svg>" };

  test("a loaded kind gives its own art", () => {
    expect(characterArtOf("claude", sources)).toEqual({
      kind: "claude",
      svg: SVG,
    });
  });

  test("a kind that did not load gives the placeholder", () => {
    expect(characterArtOf("codex", sources)).toEqual({
      kind: PLACEHOLDER_KIND,
      svg: "<svg>plain</svg>",
    });
  });

  test("a source that is not an SVG gives the placeholder", () => {
    expect(
      characterArtOf("claude", { ...sources, claude: "<html>" }).kind,
    ).toBe(PLACEHOLDER_KIND);
  });

  test("no placeholder gives no art", () => {
    expect(characterArtOf("claude", {}).svg).toBe("");
  });
});

describe("art files", () => {
  const files = readdirSync(import.meta.dir).filter((name) =>
    name.endsWith(".svg"),
  );

  test("there is one file per kind and the placeholder", () => {
    expect(files.map((name) => name.slice(0, -4)).sort()).toEqual(
      [...CHARACTER_KINDS, PLACEHOLDER_KIND].sort(),
    );
  });

  test("the six kinds have six different body colors", () => {
    const bodyColors = CHARACTER_KINDS.map((kind) => {
      const art = readFileSync(join(import.meta.dir, `${kind}.svg`), "utf8");
      return BODY_FILL.exec(art)?.[1];
    });
    expect(bodyColors.every((color) => color !== undefined)).toBe(true);
    expect(new Set(bodyColors).size).toBe(CHARACTER_KINDS.length);
  });

  test.each(files)("%s is small and has no text", (name) => {
    const path = join(import.meta.dir, name);
    expect(statSync(path).size).toBeLessThan(MAX_ART_BYTES);
    expect(readFileSync(path, "utf8")).not.toMatch(/<(text|tspan|image)\b/);
  });
});

describe("mascot pictures (0076/D2)", () => {
  const folder = join(import.meta.dir, "mascots");
  const files = readdirSync(folder).filter((name) => name.endsWith(".svg"));

  test.each(files)("%s is small and has no text", (name) => {
    const path = join(folder, name);
    expect(statSync(path).size).toBeLessThan(MAX_PICTURE_BYTES);
    expect(readFileSync(path, "utf8")).not.toMatch(/<(text|tspan|image)\b/);
  });

  test("the set is small", () => {
    const total = files.reduce(
      (sum, name) => sum + statSync(join(folder, name)).size,
      0,
    );
    expect(total).toBeLessThan(MAX_PICTURE_SET_BYTES);
  });
});
