// SPDX-License-Identifier: AGPL-3.0-or-later

import type { EnvironmentEntry } from "./agent";
import { argumentsOf, presetOfCommand } from "./command-preset";
import { commandWords } from "./command-words";
import { listedLevels, listingText, type ModelListing } from "./model-list";
import {
  readFlagsChoice,
  readModelChoice,
  type ChosenOption,
  type ModelChoice,
} from "./model-options";

export const PROGRAM_DEFAULT = "Program default";
export const PRESET_CHANGED_TEXT =
  "Model and thinking level are back to Program default.";
const NO_NAME = "The option has no name";
const NO_LEVEL_VALUE = "The option has no value";
const NOT_EVERY_MODEL_NOTE = "Not every model has each level.";
const UNREADABLE = "Not readable";
const UNREADABLE_NOTE =
  "The arguments cannot be read, because a quotation mark is not closed.";

const EFFORT_LEVELS = ["low", "medium", "high", "xhigh", "max"];
/** The levels that a program has for its models, in its own order. */
const LEVELS: Record<string, readonly string[]> = {
  claude: EFFORT_LEVELS,
  agy: ["none", ...EFFORT_LEVELS],
  pi: ["off", "minimal", ...EFFORT_LEVELS],
};

const CODEX = "codex";
const OPENCODE = "opencode";
const OPENCODE_CONFIGURATION = "OPENCODE_CONFIG_CONTENT";
const SERVER_OPTION = "--server";
const OPENCODE_MODEL_NOTE =
  "Sets the model of a new session. A continued session keeps the model it began with. An agent with its own model in OpenCode's settings keeps that one.";
const OPENCODE_LEVEL_NOTE =
  "OpenCode does not list its levels. Type one after the model name, as in provider/model#high.";

/** What the command and the office additions of one form say. */
export interface ModelSettings {
  program: string;
  argumentsText: string;
  /** The flags of the office additions, which the program gets too. */
  flags: readonly string[];
  /** The variables of the office additions. */
  environment: readonly EnvironmentEntry[];
  /** The agent exists already, so a change waits for its next start. */
  isExistingAgent: boolean;
  /** What the form knows of the models of the program. */
  listing: ModelListing;
}

export interface LevelOption {
  level: string;
  isDefault: boolean;
}

/** The levels that the field offers: fixed ones, or those of the list. */
export function levelsOf({
  program,
  argumentsText,
  listing,
}: ModelSettings): LevelOption[] {
  if (!asksForLevels(program))
    return (LEVELS[program] ?? []).map((level) => ({
      level,
      isDefault: false,
    }));
  const model = readModelChoice(program, argumentsText)?.model?.value ?? null;
  const { levels, defaultLevel } = listedLevels(
    listing.list?.models ?? [],
    model,
  );
  return levels.map((level) => ({ level, isDefault: level === defaultLevel }));
}

/** Codex alone tells the levels of each model in its list. */
export function asksForLevels(program: string): boolean {
  return program === CODEX;
}

/** What the closed Model field shows. */
export function modelText(choice: ModelChoice | null): string {
  return choice === null ? UNREADABLE : optionText(choice.model, NO_NAME);
}

/** What the closed Thinking level field shows. */
export function levelText(choice: ModelChoice | null): string {
  return choice === null
    ? UNREADABLE
    : optionText(choice.level, NO_LEVEL_VALUE);
}

function optionText(option: ChosenOption | null, withoutValue: string): string {
  return option === null ? PROGRAM_DEFAULT : (option.value ?? withoutValue);
}

/** The two values of a whole command as text, or null for Custom. */
export function choiceTextsOf(
  command: string,
): { model: string; level: string } | null {
  const { program } = presetOfCommand(command);
  if (program === null) return null;
  const choice = readModelChoice(program, argumentsOf(command));
  return { model: modelText(choice), level: levelText(choice) };
}

/** The texts under the Model field (0103/FR-003, FR-009). */
export function modelNotes(settings: ModelSettings): string[] {
  const { program, argumentsText, flags, isExistingAgent, listing } = settings;
  const choice = readModelChoice(program, argumentsText);
  if (choice === null) return [UNREADABLE_NOTE];
  return [
    ...repeatNotes(choice.model, "model"),
    ...unlistedModelNotes(choice.model?.value ?? null, listing),
    ...(readFlagsChoice(program, flags).model === null
      ? []
      : ["The flags of the office additions set a model too."]),
    ...(choice.model === null ? [] : chosenOpenCodeModelNotes(settings)),
    ...(isExistingAgent ? [nextStartNote(program)] : []),
    ...(program === OPENCODE ? [OPENCODE_MODEL_NOTE] : []),
  ];
}

/** The texts under the Thinking level field (0103/FR-003, FR-005). */
export function levelNotes(settings: ModelSettings): string[] {
  const { program, argumentsText, flags } = settings;
  const choice = readModelChoice(program, argumentsText);
  if (choice === null) return [UNREADABLE_NOTE];
  return [
    ...repeatNotes(choice.level, "thinking level"),
    ...(readFlagsChoice(program, flags).level === null
      ? []
      : ["The flags of the office additions set a thinking level too."]),
    ...unlistedLevelNotes(settings, choice.level?.value ?? null),
    levelSourceNote(settings, choice.model?.value ?? null),
  ];
}

function repeatNotes(option: ChosenOption | null, kind: string): string[] {
  if (option === null || option.count < 2) return [];
  return [
    `The arguments name the ${kind} ${option.count} times. This one counts.`,
  ];
}

function nextStartNote(program: string): string {
  return program === OPENCODE
    ? "Used from the next new session."
    : "Used from the next start, also for a continued session.";
}

function unlistedModelNotes(
  model: string | null,
  { list }: ModelListing,
): string[] {
  const isListed =
    model === null ||
    list === null ||
    list.models.some(({ name }) => name === model);
  return isListed ? [] : [`${model} is not in the list.`];
}

function unlistedLevelNotes(
  settings: ModelSettings,
  level: string | null,
): string[] {
  const isListed =
    level === null ||
    levelsOf(settings).some((option) => option.level === level);
  return isListed || settings.program === OPENCODE
    ? []
    : [`${level} is not in the list.`];
}

function levelSourceNote(
  { program, listing }: ModelSettings,
  model: string | null,
): string {
  if (program === OPENCODE) return OPENCODE_LEVEL_NOTE;
  if (!asksForLevels(program)) return NOT_EVERY_MODEL_NOTE;
  if (listing.list === null) return unknownLevelsNote(program, listing);
  const { levels, isOfModel } = listedLevels(listing.list.models, model);
  if (!isOfModel) return NOT_EVERY_MODEL_NOTE;
  return levels.length === 0
    ? `${model} has no thinking level.`
    : `The levels of ${model}.`;
}

function unknownLevelsNote(program: string, listing: ModelListing): string {
  const state = listingText(program, listing);
  if (listing.isAsking) return `${state}.`;
  return state === ""
    ? `No model list of ${program} is known yet. Open this list to ask ${program} for its levels.`
    : `${state} No model list of ${program} is known, so its levels are not known. Type one in the arguments.`;
}

function chosenOpenCodeModelNotes({
  program,
  argumentsText,
  flags,
  environment,
}: ModelSettings): string[] {
  if (program !== OPENCODE) return [];
  const words = (commandWords(argumentsText) ?? []).map(({ text }) => text);
  const namesServer = [...words, ...flags].some(
    (word) => word === SERVER_OPTION || word.startsWith(`${SERVER_OPTION}=`),
  );
  return [
    ...(namesServer
      ? [`The server named with ${SERVER_OPTION} may ignore the model.`]
      : []),
    ...(environment.some(setsOpenCodeModel)
      ? [
          `Used in place of the model in ${OPENCODE_CONFIGURATION} of the office additions.`,
        ]
      : []),
  ];
}

function setsOpenCodeModel({ name, value }: EnvironmentEntry): boolean {
  if (name !== OPENCODE_CONFIGURATION || value === null) return false;
  try {
    const configuration: unknown = JSON.parse(withoutComments(value));
    return (
      typeof configuration === "object" &&
      configuration !== null &&
      "model" in configuration
    );
  } catch {
    // The start refuses it with a reason of its own (0103/FR-009).
    return false;
  }
}

/** OpenCode allows comments and trailing commas; a string keeps its text. */
function withoutComments(text: string): string {
  const string = String.raw`("(?:\\.|[^"\\])*")`;
  const comment = new RegExp(
    String.raw`${string}|//[^\n]*|/\*[\s\S]*?\*/`,
    "g",
  );
  const trailingComma = new RegExp(String.raw`${string}|,(?=\s*[}\]])`, "g");
  const keepString = (_match: string, kept?: string): string => kept ?? "";
  return text.replace(comment, keepString).replace(trailingComma, keepString);
}
