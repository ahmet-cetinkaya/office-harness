// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import { modelGroupsOf, nameProblem } from "./model-names";

describe("the models of Claude Code (0103/FR-004)", () => {
  test("the built-in list comes first, then each other used name once", () => {
    const [builtIn, used] = modelGroupsOf(
      "claude",
      [
        "claude --model my-model",
        "claude --x --model=my-model",
        "claude --model opus",
        "/usr/bin/claude --model other",
        "codex -m gpt-5.5",
        "claude",
        'claude --model "my-model',
      ],
      false,
    );
    expect(builtIn).toEqual({
      heading: "Built-in list of 2026-12-23",
      names: ["fable", "opus", "sonnet", "haiku"],
    });
    expect(used).toEqual({
      heading: "Used in this office",
      names: ["my-model", "other"],
    });
  });

  test("a used name that a start would refuse is left out", () => {
    const commands = ['claude --model "a b"', "claude --model a(b)"];
    const usedNames = (isWindows: boolean) =>
      modelGroupsOf("claude", commands, isWindows)[1].names;
    expect(usedNames(false)).toEqual(["a(b)"]);
    expect(usedNames(true)).toEqual([]);
  });

  test("another program has no list without an ask", () => {
    for (const program of ["codex", "agy", "opencode", "pi"])
      expect(modelGroupsOf(program, ["claude --model a"], false)).toEqual([]);
  });
});

describe("a typed name", () => {
  test("every name that programs use is accepted", () => {
    for (const name of ["opus[1m]", "p/m#high", "a:free", "gpt-5.5", "a@b"])
      expect(nameProblem(name, true)).toBeNull();
  });

  test("a name that cannot be one plain word is refused with its reason", () => {
    expect(nameProblem("-m", false)).toContain('start with "-"');
    for (const name of ["a b", "a\u00a0b", 'a"b', "a'b", "a\\b", "a\u0007b"])
      expect(nameProblem(name, false)).toContain("cannot hold a space");
  });

  test("Windows refuses 9 more characters", () => {
    for (const character of "%!&|<>^()") {
      expect(nameProblem(`a${character}b`, false)).toBeNull();
      expect(nameProblem(`a${character}b`, true)).toContain("Windows");
    }
  });
});
