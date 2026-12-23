// SPDX-License-Identifier: AGPL-3.0-or-later

import { commandWords, type CommandWord } from "./command-words";

const END_OF_OPTIONS = "--";
const SHORT_OPTION_LENGTH = 2;
const CODEX_CONFIG_OPTIONS = ["-c", "--config"];
const CODEX_KEYS: Record<string, OptionKind> = {
  model: "model",
  model_reasoning_effort: "level",
};
const PI_LEVELS = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

export type OptionKind = "model" | "level";

/** The value of the option that counts, or null when it has none. */
export interface ChosenOption {
  value: string | null;
  /** How many options of this kind the arguments hold. */
  count: number;
}

/** What the arguments choose; null leaves the choice to the program. */
export interface ModelChoice {
  model: ChosenOption | null;
  level: ChosenOption | null;
}

/** The spellings of one program (the option table of 0103). */
interface OptionRules {
  modelOptions: string[];
  levelOptions: string[];
  hasConfigValues: boolean;
  /** The text before a new value of each kind; a level in the name has none. */
  written: { model: string; level: string | null };
  levelInName: { separator: string; knownLevels: string[] | null } | null;
}

/** A part of one word: from `from` up to `to`, in characters of its text. */
interface WordPart {
  word: CommandWord;
  from: number;
  to: number;
}

interface FoundOption {
  kind: OptionKind;
  /** A dedicated option wins over another way to set the same. */
  isDedicated: boolean;
  firstWord: number;
  lastWord: number;
  /** Where the value stands, or null when the option has no place for it. */
  value: WordPart | null;
}

const EFFORT_RULES: OptionRules = {
  modelOptions: ["--model"],
  levelOptions: ["--effort"],
  hasConfigValues: false,
  written: { model: "--model ", level: "--effort " },
  levelInName: null,
};

const RULES: Record<string, OptionRules> = {
  claude: EFFORT_RULES,
  agy: EFFORT_RULES,
  codex: {
    modelOptions: ["-m", "--model"],
    levelOptions: [],
    hasConfigValues: true,
    written: { model: "-m ", level: "-c model_reasoning_effort=" },
    levelInName: null,
  },
  opencode: {
    ...EFFORT_RULES,
    levelOptions: [],
    written: { model: "--model ", level: null },
    levelInName: { separator: "#", knownLevels: null },
  },
  pi: {
    ...EFFORT_RULES,
    levelOptions: ["--thinking"],
    written: { model: "--model ", level: "--thinking " },
    levelInName: { separator: ":", knownLevels: PI_LEVELS },
  },
};

/**
 * The model and the level that the arguments choose (0103/FR-003), or null
 * when the arguments cannot be read as a command.
 */
export function readModelChoice(
  program: string,
  argumentsText: string,
): ModelChoice | null {
  const words = commandWords(argumentsText);
  return words === null ? null : choiceOf(program, words);
}

/** As `readModelChoice`, for arguments that are separate words already. */
export function readFlagsChoice(
  program: string,
  flags: readonly string[],
): ModelChoice {
  const words = flags.map((text) => ({
    text,
    start: 0,
    end: 0,
    positions: [],
  }));
  return choiceOf(program, words);
}

function choiceOf(program: string, words: CommandWord[]): ModelChoice {
  const rules = RULES[program];
  if (rules === undefined) return { model: null, level: null };
  const found = findOptions(rules, words);
  const model = chosen(found, "model");
  const level = chosen(found, "level");
  const parts = nameAndLevel(rules, countingOption(found, "model"));
  if (model === null || parts === null) return { model, level };
  return {
    model: { ...model, value: textOf(parts.name) },
    level: {
      value: level === null ? textOf(parts.level) : level.value,
      count: 1 + (level?.count ?? 0),
    },
  };
}

/**
 * The arguments with `model` in place of the model they choose, or without a
 * model option for null (0103/FR-002).
 */
export function withModel(
  program: string,
  argumentsText: string,
  model: string | null,
): string {
  const rules = RULES[program];
  const single = withoutOptions(
    program,
    argumentsText,
    "model",
    model !== null,
  );
  const words = commandWords(single);
  if (rules === undefined || words === null || model === null) return single;
  const option = countingOption(findOptions(rules, words), "model");
  if (option === null)
    return insertFirst(single, words, program, rules.written.model + model);
  const parts = nameAndLevel(rules, option);
  const isWholeName = parts === null || splitName(rules, model) !== null;
  if (isWholeName) return replaceValue(single, words, option, model);
  return replacePart(single, parts.name, model);
}

/** As `withModel`, for the thinking level. */
export function withLevel(
  program: string,
  argumentsText: string,
  level: string | null,
): string {
  const rules = RULES[program];
  if (rules === undefined) return argumentsText;
  const single = withoutOptions(
    program,
    argumentsText,
    "level",
    level !== null,
  );
  const words = commandWords(single);
  if (words === null) return single;
  const found = findOptions(rules, words);
  const option = countingOption(found, "level");
  const model = countingOption(found, "model");
  const parts = nameAndLevel(rules, model);
  if (parts !== null && (option !== null || level === null)) {
    // A model option that names only a level is empty without it.
    const isOnlyLevel = textOf(parts.name) === null;
    const rest = isOnlyLevel
      ? withModel(program, single, null)
      : withoutLevelInName(single, parts);
    return withLevel(program, rest, level);
  }
  if (level === null) return single;
  if (option !== null) return replaceValue(single, words, option, level);
  if (parts !== null) return replacePart(single, parts.level, level);
  if (rules.written.level === null)
    return appendLevelToName(single, rules, model, level);
  const written = rules.written.level + level;
  return isFirstOption(words, model, program)
    ? insertAfter(single, words[model.lastWord], written)
    : insertFirst(single, words, program, written);
}

/** The arguments without every model and level option. */
export function withoutModelChoice(
  program: string,
  argumentsText: string,
): string {
  return withModel(program, withLevel(program, argumentsText, null), null);
}

/**
 * The arguments without the options of `kind`; `keepsCounting` leaves the one
 * that counts.
 */
function withoutOptions(
  program: string,
  argumentsText: string,
  kind: OptionKind,
  keepsCounting: boolean,
): string {
  const rules = RULES[program];
  const words = commandWords(argumentsText);
  if (rules === undefined || words === null) return argumentsText;
  const found = findOptions(rules, words);
  const kept = keepsCounting ? countingOption(found, kind) : null;
  const extra = found.find((option) => option.kind === kind && option !== kept);
  if (extra === undefined) return argumentsText;
  const shorter = removeWords(argumentsText, words, extra, found);
  return withoutOptions(program, shorter, kind, keepsCounting);
}

function findOptions(rules: OptionRules, words: CommandWord[]): FoundOption[] {
  const found: FoundOption[] = [];
  let index = 0;
  while (index < words.length && words[index].text !== END_OF_OPTIONS) {
    const option =
      dedicatedOption(rules, words, index) ?? configOption(rules, words, index);
    if (option === null) {
      index += 1;
      continue;
    }
    index = option.lastWord + 1;
    if (option.kind !== null) found.push({ ...option, kind: option.kind });
  }
  return found;
}

function dedicatedOption(
  rules: OptionRules,
  words: CommandWord[],
  index: number,
): FoundOption | null {
  const word = words[index];
  const kinds: [OptionKind, string[]][] = [
    ["model", rules.modelOptions],
    ["level", rules.levelOptions],
  ];
  for (const [kind, names] of kinds) {
    const base = { kind, isDedicated: true, firstWord: index };
    if (names.includes(word.text)) {
      const next = words.at(index + 1);
      // The next word is no value when it starts another option.
      if (next === undefined || next.text.startsWith("-"))
        return { ...base, lastWord: index, value: null };
      return { ...base, lastWord: index + 1, value: wholeWord(next) };
    }
    const from = attachedValueStart(names, word.text);
    if (from !== null) {
      const value = { word, from, to: word.text.length };
      return { ...base, lastWord: index, value };
    }
  }
  return null;
}

/**
 * The `key=value` of a configuration option. Its kind is null for a key that
 * chooses neither the model nor the level.
 */
function configOption(
  rules: OptionRules,
  words: CommandWord[],
  index: number,
): (Omit<FoundOption, "kind"> & { kind: OptionKind | null }) | null {
  if (!rules.hasConfigValues) return null;
  const isSeparate = CODEX_CONFIG_OPTIONS.includes(words[index].text);
  const lastWord = isSeparate ? index + 1 : index;
  const word = words.at(lastWord);
  const start = isSeparate
    ? 0
    : attachedValueStart(CODEX_CONFIG_OPTIONS, words[index].text);
  if (word === undefined || start === null) return null;
  const equals = word.text.indexOf("=", start);
  const key = equals < 0 ? "" : word.text.slice(start, equals).trim();
  return {
    kind: Object.hasOwn(CODEX_KEYS, key) ? CODEX_KEYS[key] : null,
    isDedicated: false,
    firstWord: index,
    lastWord,
    value: withoutQuotes({ word, from: equals + 1, to: word.text.length }),
  };
}

/** Where a value in the same word starts: `--name=value`, `-xvalue`. */
function attachedValueStart(names: string[], text: string): number | null {
  for (const name of names) {
    if (!text.startsWith(name) || text === name) continue;
    if (text[name.length] === "=") return name.length + 1;
    if (name.length === SHORT_OPTION_LENGTH) return name.length;
  }
  return null;
}

/** The part without the spaces around it and without a pair of quotation marks. */
function withoutQuotes({ word, from, to }: WordPart): WordPart {
  const raw = word.text.slice(from, to);
  const value = raw.trim();
  const start = from + (raw.length - raw.trimStart().length);
  const isQuoted =
    value.length > 1 &&
    (value.startsWith('"') || value.startsWith("'")) &&
    value.endsWith(value[0]);
  const margin = isQuoted ? 1 : 0;
  return {
    word,
    from: start + margin,
    to: start + value.length - margin,
  };
}

function wholeWord(word: CommandWord): WordPart {
  return { word, from: 0, to: word.text.length };
}

/** The last dedicated option, or else the last one. */
function countingOption(
  found: FoundOption[],
  kind: OptionKind,
): FoundOption | null {
  const ofKind = found.filter((option) => option.kind === kind);
  const dedicated = ofKind.filter((option) => option.isDedicated);
  return dedicated.at(-1) ?? ofKind.at(-1) ?? null;
}

function chosen(found: FoundOption[], kind: OptionKind): ChosenOption | null {
  const option = countingOption(found, kind);
  if (option === null) return null;
  return {
    value: textOf(option.value),
    count: found.filter((other) => other.kind === kind).length,
  };
}

function textOf(part: WordPart | null): string | null {
  if (part === null || part.from >= part.to) return null;
  return part.word.text.slice(part.from, part.to);
}

/** Where the separator of a level stands in a model name, or null. */
function splitName(rules: OptionRules, name: string): number | null {
  if (rules.levelInName === null) return null;
  const { separator, knownLevels } = rules.levelInName;
  const index = name.lastIndexOf(separator);
  if (index < 0) return null;
  const isLevel = knownLevels?.includes(name.slice(index + 1)) ?? true;
  return isLevel ? index : null;
}

function nameAndLevel(
  rules: OptionRules,
  model: FoundOption | null,
): { name: WordPart; level: WordPart } | null {
  const part = model?.value ?? null;
  if (part === null) return null;
  const index = splitName(rules, part.word.text.slice(part.from, part.to));
  if (index === null) return null;
  const separator = part.from + index;
  return {
    name: { ...part, to: separator },
    level: { ...part, from: separator + 1 },
  };
}

/** Where a character of a word starts in the typed text. */
function positionOf({ word }: WordPart, index: number): number {
  if (index < word.positions.length) return word.positions[index];
  const last = word.positions.at(-1);
  return last === undefined ? word.start : last + 1;
}

function replacePart(typed: string, part: WordPart, text: string): string {
  // A word that is only a pair of quotation marks holds no place inside.
  if (part.word.text === "") return replaceWord(typed, part.word, text);
  const start = positionOf(part, part.from);
  const end =
    part.to > part.from ? part.word.positions[part.to - 1] + 1 : start;
  const changed = typed.slice(0, start) + text + typed.slice(end);
  if (commandWords(changed) !== null) return changed;
  // A quotation mark opened inside the old value, so the word is written anew.
  const { text: old } = part.word;
  const plain = old.slice(0, part.from) + text + old.slice(part.to);
  return replaceWord(typed, part.word, plain);
}

function replaceWord(
  typed: string,
  { start, end }: CommandWord,
  text: string,
): string {
  return typed.slice(0, start) + text + typed.slice(end);
}

function replaceValue(
  typed: string,
  words: CommandWord[],
  option: FoundOption,
  text: string,
): string {
  return option.value === null
    ? insertAfter(typed, words[option.lastWord], text)
    : replacePart(typed, option.value, text);
}

function withoutLevelInName(
  typed: string,
  { level }: { level: WordPart },
): string {
  return replacePart(typed, { ...level, from: level.from - 1 }, "");
}

/** A level that is a part of the name needs a name. */
function appendLevelToName(
  typed: string,
  { levelInName }: OptionRules,
  model: FoundOption | null,
  level: string,
): string {
  const name = model?.value ?? null;
  if (levelInName === null || name === null || textOf(name) === null)
    return typed;
  const end = { ...name, from: name.to };
  return replacePart(typed, end, levelInName.separator + level);
}

/**
 * Leaves one space between the words on both sides of the option. An option
 * without a value before it gets a `=`, or it would take the next word.
 */
function removeWords(
  typed: string,
  words: CommandWord[],
  { firstWord, lastWord }: FoundOption,
  found: FoundOption[],
): string {
  const next = words.at(lastWord + 1);
  const isOpen = found.some(
    (option) => option.value === null && option.lastWord === firstWord - 1,
  );
  const takesNext = isOpen && next !== undefined && !next.text.startsWith("-");
  const before =
    typed.slice(0, words[firstWord - 1]?.end ?? 0) + (takesNext ? "=" : "");
  const after = next === undefined ? "" : typed.slice(next.start);
  return [before, after].filter((text) => text !== "").join(" ");
}

function insertAfter(typed: string, word: CommandWord, text: string): string {
  return `${typed.slice(0, word.end)} ${text}${typed.slice(word.end)}`;
}

/** The first word is the program again in a pasted command (0047/FR-003). */
function hasProgramFirst(words: CommandWord[], program: string): boolean {
  return words.at(0)?.text === program;
}

function insertFirst(
  typed: string,
  words: CommandWord[],
  program: string,
  text: string,
): string {
  if (hasProgramFirst(words, program))
    return insertAfter(typed, words[0], text);
  return typed.trim() === "" ? text : `${text} ${typed.trimStart()}`;
}

function isFirstOption(
  words: CommandWord[],
  option: FoundOption | null,
  program: string,
): option is FoundOption {
  const first = hasProgramFirst(words, program) ? 1 : 0;
  return option?.firstWord === first;
}
