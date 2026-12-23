// SPDX-License-Identifier: AGPL-3.0-or-later

/** The setting that keeps the setup of the office (0078 D1). */
export const SETUP_STATE_KEY = "setup_state";

export const SETUP_STEPS = [
  "welcome",
  "cli",
  "ceo",
  "project",
  "look",
  "done",
] as const;
export type SetupStep = (typeof SETUP_STEPS)[number];

const STORED_STATUSES = ["in_progress", "skipped", "done"] as const;
export type SetupStatus = "not_started" | (typeof STORED_STATUSES)[number];

/** What the person typed or chose in the steps. */
export interface SetupValues {
  command: string;
  /** The command of the CEO, or empty for the one above (0078/FR-004). */
  ceoCommand: string;
  ceoName: string;
  folder: string;
  startCeo: boolean;
  projectName: string;
  projectFolder: string;
  teamName: string;
}

/** The ids of what the setup made or found, so it makes nothing twice. */
export interface SetupMade {
  ceoId: string | null;
  projectId: string | null;
  teamId: string | null;
}

export interface SetupState {
  status: SetupStatus;
  step: SetupStep;
  values: SetupValues;
  made: SetupMade;
}

export const DEFAULT_CEO_NAME = "CEO";

export function emptySetup(): SetupState {
  return {
    status: "not_started",
    step: "welcome",
    values: {
      command: "",
      ceoCommand: "",
      ceoName: DEFAULT_CEO_NAME,
      folder: "",
      startCeo: true,
      projectName: "",
      projectFolder: "",
      teamName: "",
    },
    made: { ceoId: null, projectId: null, teamId: null },
  };
}

/** The command that the CEO gets: its own one, or the one of the CLI step. */
export function ceoCommandOf({ command, ceoCommand }: SetupValues): string {
  return ceoCommand === "" ? command : ceoCommand;
}

type Fields = Record<string, unknown>;

function isFields(value: unknown): value is Fields {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The defaults, with each stored field that has the type of its default. */
function mergeKnown<Known extends object>(
  defaults: Known,
  stored: unknown,
  isValid: (value: unknown, fallback: unknown) => boolean,
): Known {
  if (!isFields(stored)) return defaults;
  const known = Object.entries(defaults).map(([name, fallback]) => [
    name,
    isValid(stored[name], fallback) ? stored[name] : fallback,
  ]);
  return Object.fromEntries(known) as Known;
}

function parseFields(text: string): Fields | null {
  try {
    const parsed: unknown = JSON.parse(text);
    return isFields(parsed) ? parsed : null;
  } catch {
    return null;
  }
}

/** Reads the stored text; a text that does not parse reads as not started. */
export function readSetupState(text: string): SetupState {
  const empty = emptySetup();
  const stored = parseFields(text);
  const status = STORED_STATUSES.find((word) => word === stored?.state);
  const step = SETUP_STEPS.find((word) => word === stored?.step);
  if (stored === null || status === undefined || step === undefined)
    return empty;
  return {
    status,
    step,
    values: mergeKnown(
      empty.values,
      stored.values,
      (value, fallback) => typeof value === typeof fallback,
    ),
    made: mergeKnown(
      empty.made,
      stored.made,
      (value) => typeof value === "string",
    ),
  };
}

/** The text to store; empty for a setup that is not started. */
export function writeSetupState(state: SetupState): string {
  if (state.status === "not_started") return "";
  const { status, step, values, made } = state;
  return JSON.stringify({ state: status, step, values, made });
}
