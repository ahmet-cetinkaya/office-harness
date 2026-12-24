// SPDX-License-Identifier: AGPL-3.0-or-later

import { describe, expect, test } from "bun:test";
import {
  argumentsOf,
  COMMAND_PRESETS,
  composeCommand,
  CUSTOM_PRESET,
  DEFAULT_PRESET,
  isPlainShell,
  presetById,
  presetOfCommand,
  programOf,
} from "./command-preset";

describe("command presets", () => {
  test("the presets name each CLI's real program, and Custom has none", () => {
    expect(COMMAND_PRESETS.map((preset) => preset.program)).toEqual([
      "claude",
      "codex",
      "agy",
      "opencode",
      "pi",
      null,
    ]);
    expect(DEFAULT_PRESET.program).toBe("claude");
  });

  test("Antigravity CLI runs agy (0066/SC-001)", () => {
    const preset = presetById("antigravity");
    expect(preset.label).toBe("Antigravity CLI");
    expect(composeCommand(preset.program ?? "", "")).toBe("agy");
  });

  test("Pi sits between OpenCode and Custom and runs pi", () => {
    const labels = COMMAND_PRESETS.map((preset) => preset.label);
    expect(labels.indexOf("Pi")).toBe(labels.indexOf("OpenCode") + 1);
    expect(labels.indexOf(CUSTOM_PRESET.label)).toBe(labels.indexOf("Pi") + 1);
    expect(composeCommand(presetById("pi").program ?? "", "--x")).toBe(
      "pi --x",
    );
    expect(presetOfCommand("pi --x").id).toBe("pi");
  });

  test("an unknown id reads as Custom", () => {
    expect(presetById("codex").program).toBe("codex");
    expect(presetById("nope")).toBe(CUSTOM_PRESET);
  });
});

describe("presetOfCommand", () => {
  test("the first word picks the preset", () => {
    expect(presetOfCommand("codex --model m1").id).toBe("codex");
    expect(presetOfCommand("  opencode  ").id).toBe("opencode");
  });

  test("a first word that only starts like a program is Custom", () => {
    expect(presetOfCommand("claude-dev --x")).toBe(CUSTOM_PRESET);
    expect(presetOfCommand("/usr/bin/claude")).toBe(CUSTOM_PRESET);
    expect(presetOfCommand("npx codex")).toBe(CUSTOM_PRESET);
  });

  test("a gemini command, with no preset of its own, is Custom with the whole command (0066/SC-003)", () => {
    expect(presetOfCommand("gemini --model m1")).toBe(CUSTOM_PRESET);
    expect(presetOfCommand("agy --model m1").id).toBe("antigravity");
  });

  test("a stored aider command, with no preset of its own, is Custom, and a preset chosen for it keeps its arguments", () => {
    expect(presetOfCommand("aider --model m1")).toBe(CUSTOM_PRESET);
    expect(argumentsOf("aider --model m1")).toBe("--model m1");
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
    expect(composeCommand("claude", "codex")).toBe("claude codex");
  });
});

describe("a plain shell (0108/SC-001)", () => {
  test("is a known shell that reads its terminal", () => {
    for (const command of [
      "bash",
      "/bin/zsh -l",
      "PowerShell.exe -NoLogo",
      "fish",
    ]) {
      expect(isPlainShell(command)).toBe(true);
    }
  });

  test("is no other program, and no shell that runs a script or a command", () => {
    for (const command of [
      "claude",
      "my-cli",
      "bash run-agent.sh",
      "bash -c claude",
      "",
    ]) {
      expect(isPlainShell(command)).toBe(false);
    }
  });
});
