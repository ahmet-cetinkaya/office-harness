// SPDX-License-Identifier: AGPL-3.0-or-later

/** What an address reaches (0120/FR-002). */
export type Reach = "this_computer" | "private_network";

export type ProgramKind = "ollama" | "lm_studio" | "other";

/** Why the agents search by words although the search by meaning is on. */
export type UnavailableReason =
  | "program_unreachable"
  | "model_unknown"
  | "answer_unusable"
  | "address_public"
  | "address_unresolved"
  | "confirm_needed"
  | "secrets_locked";

/** The answer of `memory.meaning.get` (0120 contract). */
export interface MeaningOverview {
  enabled: boolean;
  /** This and the next three are null before the first switch on. */
  address: string | null;
  program: ProgramKind | null;
  model: string | null;
  reach: Reach | null;
  state: "off" | "preparing" | "ready" | "unavailable";
  reason: UnavailableReason | null;
  prepared: number;
  total: number;
  failed: number;
  /** The names of the secrets that the office cannot open; empty for every
   * reason but `secrets_locked`. */
  unknown_secrets: string[];
}

export interface OfferedModel {
  name: string;
  size_bytes: number | null;
}

/** The models without the second mention of a name. */
export const distinctModels = (
  models: readonly OfferedModel[],
): OfferedModel[] =>
  models.filter(
    ({ name }, place) =>
      models.findIndex((other) => other.name === name) === place,
  );

/** A model program that answers at an address. */
export interface ModelProgram {
  address: string;
  program: ProgramKind;
  reach: Reach;
  /** Only the models that can embed. */
  models: OfferedModel[];
}

/** Where the person looks for a model: the programs that the office finds on
 * this computer, or the address that the person enters. */
export type ModelPlace = "here" | "elsewhere";

/** The addresses that the office asks on this computer without being told
 * (0120 contract, `memory.meaning.models`). */
const USUAL_ADDRESSES = ["http://127.0.0.1:11434", "http://127.0.0.1:1234"];

/** Where the dialog shows the program at an address. */
export const placeOf = (address: string): ModelPlace =>
  USUAL_ADDRESSES.includes(address) ? "here" : "elsewhere";

/** One model of one program. */
export interface PickedModel {
  address: string;
  model: string;
}

export const isSamePick = (first: PickedModel | null, second: PickedModel) =>
  first?.address === second.address && first.model === second.model;

/** The only model of these programs, or null when there is a choice or none. */
export function onlyModelOf(
  programs: readonly ModelProgram[],
): PickedModel | null {
  const offered = programs.flatMap(({ address, models }) =>
    distinctModels(models).map(({ name }) => ({ address, model: name })),
  );
  return offered.length === 1 ? (offered[0] ?? null) : null;
}

/** The program of the model that the person picked, or null. */
export const programOf = (
  programs: readonly ModelProgram[],
  picked: PickedModel | null,
): ModelProgram | null =>
  programs.find(
    ({ address, models }) =>
      address === picked?.address &&
      models.some(({ name }) => name === picked.model),
  ) ?? null;
