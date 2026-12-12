// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  argumentsOf,
  COMMAND_PRESETS,
  composeCommand,
  CUSTOM_PRESET,
  DEFAULT_PRESET,
  presetById,
  presetOfCommand,
  programOf,
} from "./command-preset";

describe("command presets", () => {
  test("the presets name each CLI's real program, and Custom has none", () => {
    expect(COMMAND_PRESETS.map((preset) => preset.program)).toEqual([
      "claude",
      "codex",
      "gemini",
      "opencode",
      "aider",
      null,
    ]);
    expect(DEFAULT_PRESET.program).toBe("claude");
  });

  test("an unknown id reads as Custom", () => {
    expect(presetById("codex").program).toBe("codex");
    expect(presetById("nope")).toBe(CUSTOM_PRESET);
  });
});

describe("presetOfCommand", () => {
  test("the first word picks the preset", () => {
    expect(presetOfCommand("codex --model m1").id).toBe("codex");
    expect(presetOfCommand("  aider  ").id).toBe("aider");
  });

  test("a first word that only starts like a program is Custom", () => {
    expect(presetOfCommand("claude-dev --x")).toBe(CUSTOM_PRESET);
    expect(presetOfCommand("/usr/bin/claude")).toBe(CUSTOM_PRESET);
    expect(presetOfCommand("npx codex")).toBe(CUSTOM_PRESET);
  });

  test("an empty command takes the default preset", () => {
    expect(presetOfCommand("   ")).toBe(DEFAULT_PRESET);
  });
});

describe("argumentsOf", () => {
  test("keeps the text after the first word", () => {
    expect(argumentsOf("claude --resume  -p 'a b'")).toBe("--resume  -p 'a b'");
    expect(argumentsOf("claude")).toBe("");
    expect(argumentsOf("")).toBe("");
  });
});

describe("programOf", () => {
  test.each([
    ["claude", "claude"],
    ["/usr/bin/codex --yolo", "codex"],
    ["  gemini  ", "gemini"],
    ["C:\\tools\\opencode.exe run", "opencode.exe"],
    ["", ""],
  ])("%s gives %s", (command, program) => {
    expect(programOf(command)).toBe(program);
  });
});

describe("composeCommand", () => {
  test("puts the program before the arguments", () => {
    expect(composeCommand("codex", " --full-auto ")).toBe("codex --full-auto");
    expect(composeCommand("codex", "")).toBe("codex");
  });

  test("a pasted full command does not repeat the program", () => {
    expect(composeCommand("claude", "claude --resume")).toBe("claude --resume");
    expect(composeCommand("claude", "claude")).toBe("claude");
  });

  test("another program's name stays an argument", () => {
    expect(composeCommand("aider", "codex")).toBe("aider codex");
  });
});
