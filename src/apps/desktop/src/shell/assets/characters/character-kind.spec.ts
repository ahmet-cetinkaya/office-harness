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
const SVG = "<svg></svg>";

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
  ])("%s shows the kind of gemini (0065/SC-002)", (command) => {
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

  test.each(files)("%s is small and has no text", (name) => {
    const path = join(import.meta.dir, name);
    expect(statSync(path).size).toBeLessThan(MAX_ART_BYTES);
    expect(readFileSync(path, "utf8")).not.toMatch(/<(text|tspan|image)\b/);
  });
});
