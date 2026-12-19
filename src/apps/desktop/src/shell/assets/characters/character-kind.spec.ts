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
  mascotPictureNameOf,
} from "./character-kind";
import { mascotLookOf } from "./mascot-looks";

const MAX_ART_BYTES = 20 * 1024;
/** The limits of the still pictures (0076/D6): the arch of gemini is the largest. */
const MAX_PICTURE_BYTES = 240 * 1024;
const MAX_PICTURE_SET_BYTES = 800 * 1024;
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

describe("character art (0076/FR-001, SC-005)", () => {
  const PLAIN = "<svg>plain</svg>";

  /** Every source the app ships: each mascot picture, each 0032 art, the placeholder. */
  function allSources(): Record<string, string> {
    const sources: Record<string, string> = { [PLACEHOLDER_KIND]: PLAIN };
    for (const kind of CHARACTER_KINDS) {
      sources[kind] = `<svg>${kind} art</svg>`;
      for (const look of ["chosen", "kind"] as const) {
        for (const isFaded of [false, true]) {
          const name = mascotPictureNameOf(kind, look, isFaded);
          sources[name] = `<svg>${name}</svg>`;
        }
      }
    }
    return sources;
  }

  function without(
    sources: Record<string, string>,
    names: readonly string[],
  ): Record<string, string> {
    return Object.fromEntries(
      Object.entries(sources).filter(([name]) => !names.includes(name)),
    );
  }

  function pictureNamesOf(kind: CharacterKind): string[] {
    return (["chosen", "kind"] as const).flatMap((look) =>
      [false, true].map((isFaded) => mascotPictureNameOf(kind, look, isFaded)),
    );
  }

  test.each(CHARACTER_KINDS)("%s shows its chosen mascot", (kind) => {
    const art = characterArtOf(kind, allSources());
    expect(art).toEqual({
      kind,
      look: "chosen",
      name: `mascots/${kind}`,
      svg: `<svg>mascots/${kind}</svg>`,
    });
  });

  test.each(CHARACTER_KINDS)("a faded %s shows the faded picture", (kind) => {
    expect(characterArtOf(kind, allSources(), true).name).toBe(
      `mascots/${kind}-faded`,
    );
  });

  test.each(CHARACTER_KINDS)(
    "%s falls back to its kind mascot, then the general mascots",
    (kind) => {
      const chosen = mascotPictureNameOf(kind, "chosen", false);
      const sources = without(allSources(), [chosen]);
      expect(characterArtOf(kind, sources).name).toBe(`mascots/${kind}-kind`);
      if (kind === "general") return;
      const noOwnPicture = without(allSources(), pictureNamesOf(kind));
      expect(characterArtOf(kind, noOwnPicture)).toMatchObject({
        kind: "general",
        look: "chosen",
      });
      const generalKindOnly = without(noOwnPicture, ["mascots/general"]);
      expect(characterArtOf(kind, generalKindOnly)).toMatchObject({
        kind: "general",
        look: "kind",
      });
    },
  );

  test.each(CHARACTER_KINDS)(
    "%s with no mascot at all shows its 0032 art, then the placeholder",
    (kind) => {
      const noMascot = without(
        allSources(),
        CHARACTER_KINDS.flatMap(pictureNamesOf),
      );
      expect(characterArtOf(kind, noMascot)).toEqual({
        kind,
        look: "art",
        name: kind,
        svg: `<svg>${kind} art</svg>`,
      });
      expect(characterArtOf(kind, without(noMascot, [kind]))).toEqual({
        kind: PLACEHOLDER_KIND,
        look: "placeholder",
        name: PLACEHOLDER_KIND,
        svg: PLAIN,
      });
    },
  );

  test("a source that is not an SVG is skipped", () => {
    const sources = { ...allSources(), "mascots/claude": "<html>" };
    expect(characterArtOf("claude", sources).name).toBe("mascots/claude-kind");
  });

  test("no source at all gives no art and no error", () => {
    expect(characterArtOf("claude", {})).toEqual({
      kind: PLACEHOLDER_KIND,
      look: "placeholder",
      name: "",
      svg: "",
    });
  });

  test("every name of the chain is a file the app ships", () => {
    const shipped = new Set(
      readdirSync(join(import.meta.dir, "mascots")).map(
        (name) => `mascots/${name.slice(0, -".svg".length)}`,
      ),
    );
    for (const kind of CHARACTER_KINDS) {
      for (const isFaded of [false, true]) {
        const name = mascotPictureNameOf(kind, mascotLookOf(kind), isFaded);
        expect({ name, isShipped: shipped.has(name) }).toEqual({
          name,
          isShipped: true,
        });
      }
    }
  });

  test("no picture uses a color variable, so the icon color does not reach it (0076/D8)", () => {
    for (const name of readdirSync(join(import.meta.dir, "mascots"))) {
      const text = readFileSync(join(import.meta.dir, "mascots", name), "utf8");
      expect({ name, hasVariable: text.includes("var(") }).toEqual({
        name,
        hasVariable: false,
      });
    }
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
