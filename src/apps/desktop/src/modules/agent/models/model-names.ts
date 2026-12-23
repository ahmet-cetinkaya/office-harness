// SPDX-License-Identifier: AGPL-3.0-or-later

import { argumentsOf, programOf } from "./command-preset";
import { readModelChoice } from "./model-options";

const CLAUDE = "claude";

/** The models of Claude Code that the app itself knows (0103 Terms). */
const BUILT_IN_MODELS: readonly string[] = ["fable", "opus", "sonnet", "haiku"];
const BUILT_IN_LIST_DATE = "2026-12-23";

const FORBIDDEN_CHARACTERS = /[\p{White_Space}\p{Cc}"'\\]/u;
/** What a start on Windows refuses in a word of a command. */
const FORBIDDEN_ON_WINDOWS = /[%!&|<>^()]/;

const DASH_PROBLEM = 'A name cannot start with "-".';
const CHARACTER_PROBLEM =
  "A name cannot hold a space, a quotation mark, a backslash, or a control character.";
const WINDOWS_PROBLEM =
  "A start on Windows refuses a name that holds % ! & | < > ^ ( or ).";

/** Why a model name cannot stand in a command as one word, or null. */
export function nameProblem(name: string, isWindows: boolean): string | null {
  if (name.startsWith("-")) return DASH_PROBLEM;
  if (FORBIDDEN_CHARACTERS.test(name)) return CHARACTER_PROBLEM;
  if (isWindows && FORBIDDEN_ON_WINDOWS.test(name)) return WINDOWS_PROBLEM;
  return null;
}

/**
 * The models that the commands of this office name for Claude Code and that
 * the built-in list does not have, each one once (0103/FR-004).
 */
function namesUsedBefore(
  commands: readonly string[],
  isWindows: boolean,
): string[] {
  const names = commands
    .filter((command) => programOf(command) === CLAUDE)
    .map((command) => readModelChoice(CLAUDE, argumentsOf(command))?.model)
    .map((model) => model?.value ?? null)
    .filter((name) => name !== null)
    .filter((name) => !BUILT_IN_MODELS.includes(name))
    .filter((name) => nameProblem(name, isWindows) === null);
  return [...new Set(names)].sort();
}

export interface ModelGroup {
  heading: string;
  names: readonly string[];
}

/** The models that the list offers without asking the program. */
export function modelGroupsOf(
  program: string,
  usedCommands: readonly string[],
  isWindows: boolean,
): ModelGroup[] {
  if (program !== CLAUDE) return [];
  return [
    {
      heading: `Built-in list of ${BUILT_IN_LIST_DATE}`,
      names: BUILT_IN_MODELS,
    },
    {
      heading: "Used in this office",
      names: namesUsedBefore(usedCommands, isWindows),
    },
  ];
}
