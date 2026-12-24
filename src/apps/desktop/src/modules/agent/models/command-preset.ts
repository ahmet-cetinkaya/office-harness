// SPDX-License-Identifier: AGPL-3.0-or-later

/** One choice under the Command field (0047/FR-001). */
export interface CommandPreset {
  id: string;
  label: string;
  /** The fixed program of the command, or null for Custom. */
  program: string | null;
}

export const CUSTOM_PRESET: CommandPreset = {
  id: "custom",
  label: "Custom",
  program: null,
};

/** The programs as each CLI's own install guide names them. */
export const COMMAND_PRESETS: readonly CommandPreset[] = [
  { id: "claude", label: "Claude Code", program: "claude" },
  { id: "codex", label: "Codex", program: "codex" },
  { id: "antigravity", label: "Antigravity CLI", program: "agy" },
  { id: "opencode", label: "OpenCode", program: "opencode" },
  { id: "pi", label: "Pi", program: "pi" },
  CUSTOM_PRESET,
];

/** The preset a new agent starts with (0047 A2). */
export const DEFAULT_PRESET = COMMAND_PRESETS[0];

const FIRST_WORD = /^(\S*)\s*([\s\S]*)$/;

function splitFirstWord(command: string): { first: string; rest: string } {
  const [, first = "", rest = ""] = FIRST_WORD.exec(command.trim()) ?? [];
  return { first, rest: rest.trim() };
}

/** The program of a command line: its first word without the folder. */
export function programOf(command: string): string {
  const { first } = splitFirstWord(command);
  return first.split(/[\\/]/).pop() ?? first;
}

const SHELLS: ReadonlySet<string> = new Set([
  "sh",
  "bash",
  "zsh",
  "fish",
  "dash",
  "ash",
  "ksh",
  "csh",
  "tcsh",
  "nu",
  "pwsh",
  "powershell",
  "cmd",
]);

/**
 * Whether the command starts a shell that reads its terminal (0108/FR-001).
 * With a script or a command as an argument it does not.
 */
export function isPlainShell(command: string): boolean {
  const program = programOf(command)
    .toLowerCase()
    .replace(/\.exe$/, "");
  const words = argumentsOf(command).split(/\s+/).filter(Boolean);
  return SHELLS.has(program) && words.every((word) => word.startsWith("-"));
}

export function presetById(id: string): CommandPreset {
  return COMMAND_PRESETS.find((preset) => preset.id === id) ?? CUSTOM_PRESET;
}

/**
 * The preset of a stored command: the one whose program is the first word,
 * or Custom (0047/FR-006). An empty command takes the default preset.
 */
export function presetOfCommand(command: string): CommandPreset {
  const { first } = splitFirstWord(command);
  if (first === "") return DEFAULT_PRESET;
  return (
    COMMAND_PRESETS.find((preset) => preset.program === first) ?? CUSTOM_PRESET
  );
}

/** The text after the first word: what a preset keeps when it is chosen. */
export function argumentsOf(command: string): string {
  return splitFirstWord(command).rest;
}

/**
 * The full command of a preset. Arguments that start with the program again,
 * as a pasted full command does, do not repeat it (0047/FR-003).
 */
export function composeCommand(program: string, argumentsText: string): string {
  const { first, rest } = splitFirstWord(argumentsText);
  const kept = first === program ? rest : argumentsText.trim();
  return kept === "" ? program : `${program} ${kept}`;
}
