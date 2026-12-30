// SPDX-License-Identifier: AGPL-3.0-or-later

import type {
  MeaningOverview,
  ModelProgram,
  ProgramKind,
  UnavailableReason,
} from "./meaning";

export const HELP_TEXT =
  "Helps your agents find entries. Your own search finds by words.";
/** What the person gets, and how it works. */
export const GAIN_TEXT =
  "Your agents also find entries that say the same in other words.";
export const HOW_IT_WORKS_TEXT =
  "A model program that you run turns the entries and the searches of your agents into numbers, and the office compares them. Your own search still finds by words.";
export const NO_PROGRAM_TEXT = "No model program was found on this computer.";
/** The way to a program and its model (0120/FR-010). */
export const PROGRAM_STEPS = [
  'Install Ollama or LM Studio and start it. In LM Studio, also switch on "Start server" in the Developer tab.',
  'Press "Look again". If the program has no model yet, you see here how to get one.',
];
export const OTHER_PROGRAMS_TEXT =
  'Other programs with the common embeddings interface work too. If yours has an address of its own, enter it under "Another computer".';
export const LM_STUDIO_EMPTY_TEXT =
  "LM Studio holds no embedding model. Download one in LM Studio.";
/** The command that gets the suggested model, and its size (0120 contract). */
export const PULL_COMMAND = "ollama pull embeddinggemma-2:270m";
export const PULL_SIZE_TEXT = "about 300 MB";

export const PROGRAM_NAMES: Record<ProgramKind, string> = {
  ollama: "Ollama",
  lm_studio: "LM Studio",
  other: "Model program",
};

const BYTES_PER_MB = 1_000_000;
const BYTES_PER_GB = 1_000_000_000;

/** Shows while the picked address reaches the private network (0120/FR-009). */
export const privateNetworkTexts = (address: string): string[] => [
  `The texts of your memory entries and of your agents' searches go to ${address}. The connection is not encrypted: others in that network can read them.`,
  "They go to whatever computer has this address in the network you are in, so use it only in networks you trust.",
];

/** Where the texts go in short, and what else to know (0120/FR-009). */
export interface TextsNotice {
  short: string;
  details: string[];
}

export function textsNotice({ address, reach }: ModelProgram): TextsNotice {
  if (reach === "private_network") {
    const [short = "", ...details] = privateNetworkTexts(address);
    return { short, details };
  }
  return {
    short:
      "The texts of your memory entries and of your agents' searches go to the model program on this computer.",
    details: [
      "What it does with them is set in that program.",
      "While that program is not running, another program on this computer can take its place and receive these texts.",
    ],
  };
}

/** A size as the model programs tell it, such as "319 MB". */
export const modelSizeText = (bytes: number): string =>
  bytes < BYTES_PER_GB
    ? `${Math.round(bytes / BYTES_PER_MB)} MB`
    : `${(bytes / BYTES_PER_GB).toFixed(1)} GB`;

/** The first of the names and how many more there are. */
function shortListText([first, ...others]: readonly string[]): string {
  return `${first} and ${others.length} ${others.length === 1 ? "other" : "others"}`;
}

/** Only that card knows why, and so what helps (0026/FR-019). */
const SECRETS_CARD_TEXT =
  'The card "Secrets", under Security on this page, says why and what to do.';
const lockedSecretsText = (names: readonly string[]): string =>
  names.length === 1
    ? `The office cannot open the secret ${names[0]}. ${SECRETS_CARD_TEXT}`
    : `The office cannot open the secrets ${shortListText(names)}. ${SECRETS_CARD_TEXT}`;
/** After that step the texts go out again, and the office cannot replace a
 * value that it does not know any more. */
const LOST_SECRET_WARNING =
  "Before you delete or replace a lost secret, make sure that no memory entry holds its old value.";

export const unreachableText = (address: string | null): string =>
  `${address} is not reachable as a model program.`;
export const modelGoneText = (model: string | null): string =>
  `The model program does not offer ${model} any more.`;

const REASON_TEXTS: Record<
  UnavailableReason,
  (overview: MeaningOverview) => string
> = {
  program_unreachable: ({ address }) => unreachableText(address),
  model_unknown: ({ model }) => modelGoneText(model),
  answer_unusable: () =>
    "The model gives no numbers that the office can use. Choose another model.",
  address_public: ({ address }) =>
    `${address} leads to a public address now, which is not supported.`,
  address_unresolved: ({ address }) => `No computer has ${address} now.`,
  confirm_needed: ({ address }) =>
    `${address} leads to another computer now. Choose Change and confirm it again.`,
  secrets_locked: ({ unknown_secrets }) =>
    `${lockedSecretsText(unknown_secrets)} ${LOST_SECRET_WARNING}`,
};

const countText = (count: number) => count.toLocaleString("en-US");

/** The state of the search by meaning as the card says it (0120, States). */
export function stateText(overview: MeaningOverview): string {
  switch (overview.state) {
    case "off":
      return "Off. Agents search by words.";
    case "preparing":
      return `Preparing ${countText(overview.prepared)} of ${countText(overview.total)}. Searches use words until it is done.`;
    case "ready":
      return "Ready";
    case "unavailable":
      return "On, but searching by words";
  }
}

export const reasonText = (overview: MeaningOverview): string | null =>
  overview.reason === null ? null : REASON_TEXTS[overview.reason](overview);

/** The state without its numbers, so that a screen reader hears a change of
 * the state and not each step of the preparing. */
export const spokenStateText = (overview: MeaningOverview): string =>
  overview.state === "preparing"
    ? "Search by meaning: preparing."
    : `Search by meaning: ${[stateText(overview), reasonText(overview)].filter((text) => text !== null).join(". ")}`;

export const failedText = (count: number): string =>
  count === 1
    ? "1 entry could not be prepared. Searches find it by words."
    : `${countText(count)} entries could not be prepared. Searches find them by words.`;
