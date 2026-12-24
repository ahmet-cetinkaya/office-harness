// SPDX-License-Identifier: AGPL-3.0-or-later

import { COMMAND_PRESETS } from "./command-preset";
import { taskAge } from "./task-text";

/** The presets whose program can list its models (`agent.model_list`). */
const LISTING_PRESETS = ["codex", "antigravity", "opencode", "pi"];
const PI = "pi";
const OFFICE_FAILURE = "office";

/** What a form asks for: a fixed preset, never a program or an argument. */
export interface ModelListQuery {
  preset: string;
  /** An existing agent, whose saved variables the program gets too. */
  agentId?: string;
  /** Asks the program again, also when the office has a new list. */
  isRefresh: boolean;
}

/** A model as the Model list shows it. */
export interface OfferedModel {
  name: string;
  label: string | null;
}

export interface ListedModel extends OfferedModel {
  levels: string[];
  defaultLevel: string | null;
}

/** The newest known list, and why the last run gave none. */
export interface ModelListAnswer {
  list: { models: ListedModel[]; readAt: number } | null;
  failure: string | null;
}

/** What one form knows of the list of its program. */
export interface ModelListing extends ModelListAnswer {
  isAsking: boolean;
}

export const NOT_ASKED: ModelListing = {
  list: null,
  failure: null,
  isAsking: false,
};

/** The answer for a request that did not reach the office or was refused. */
export const OFFICE_DID_NOT_ANSWER: ModelListAnswer = {
  list: null,
  failure: OFFICE_FAILURE,
};

/** The preset to ask for the models of a program, or null for none. */
export function listingPresetOf(program: string): string | null {
  const id = COMMAND_PRESETS.find((preset) => preset.program === program)?.id;
  return id !== undefined && LISTING_PRESETS.includes(id) ? id : null;
}

/** The sentence for the last failure, or null. */
export function failureText(
  program: string,
  failure: string | null,
): string | null {
  const signIn = `Sign in to it in your own terminal, then press Refresh.`;
  switch (failure) {
    case null:
      return null;
    case OFFICE_FAILURE:
      return "The office server did not answer.";
    case "not_found":
      return `${program} was not found.`;
    case "not_signed_in":
      return `${program} is not signed in. ${signIn}`;
    case "no_connection":
      return `${program} could not reach its service.`;
    case "timed_out":
      return `${program} took longer than 10 seconds.`;
    case "no_models":
      return program === PI
        ? `${program} lists no model, because it is not signed in to a provider. ${signIn}`
        : `${program} lists no model.`;
    case "unreadable":
      return `The answer of ${program} could not be read.`;
    case "not_hidden":
      return `${program} did not run, because the office could not hide its private files from it. Press Refresh to try again.`;
    default:
      return `${program} ended with an error.`;
  }
}

/** Where a list comes from and how old it is. */
export function listSourceText(
  program: string,
  readAt: number,
  now: number,
): string {
  return `From ${program}, ${taskAge(readAt, now)}`;
}

/** What the listing says now, for the list and for the live region. */
export function listingText(
  program: string,
  { list, failure, isAsking }: ModelListing,
): string {
  if (isAsking) return `Asking ${program} for its models`;
  if (failure !== null) return failureText(program, failure) ?? "";
  if (list === null) return "";
  const count = list.models.length;
  return `${program} lists ${count} ${count === 1 ? "model" : "models"}.`;
}

/** The models whose name or label holds the text, in any letter case. */
export function matchingModels(
  models: readonly OfferedModel[],
  search: string,
): OfferedModel[] {
  const text = search.toLowerCase();
  return models.filter(({ name, label }) =>
    [name, label ?? ""].some((shown) => shown.toLowerCase().includes(text)),
  );
}

/**
 * The levels to offer for a model: its own ones, or those of every listed
 * model while the model is not in the list (0103/FR-005).
 */
export function listedLevels(
  models: readonly ListedModel[],
  modelName: string | null,
): { levels: string[]; defaultLevel: string | null; isOfModel: boolean } {
  const model = models.find(({ name }) => name === modelName);
  if (model !== undefined)
    return {
      levels: model.levels,
      defaultLevel: model.defaultLevel,
      isOfModel: true,
    };
  const levels = new Set(models.flatMap((listed) => listed.levels));
  return { levels: [...levels], defaultLevel: null, isOfModel: false };
}

type Fields = Record<string, unknown>;

function fieldsOf(value: unknown): Fields {
  return typeof value === "object" && value !== null ? (value as Fields) : {};
}

const textOrNull = (value: unknown): string | null =>
  typeof value === "string" ? value : null;

function readModel(value: unknown): ListedModel | null {
  const { name, label, levels, default_level: defaultLevel } = fieldsOf(value);
  if (typeof name !== "string") return null;
  return {
    name,
    label: textOrNull(label),
    levels: Array.isArray(levels)
      ? levels.filter((level) => typeof level === "string")
      : [],
    defaultLevel: textOrNull(defaultLevel),
  };
}

/** Reads the answer of `agent.model_list`. A name shows once. */
export function readModelListAnswer(answer: unknown): ModelListAnswer {
  const { models, read_at: readAt, failure } = fieldsOf(answer);
  const byName = new Map<string, ListedModel>();
  for (const value of Array.isArray(models) ? models : []) {
    const model = readModel(value);
    if (model !== null && !byName.has(model.name))
      byName.set(model.name, model);
  }
  return {
    list:
      typeof readAt === "number"
        ? { models: [...byName.values()], readAt }
        : null,
    failure: textOrNull(failure),
  };
}
