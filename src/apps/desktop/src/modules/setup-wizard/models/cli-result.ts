// SPDX-License-Identifier: AGPL-3.0-or-later

const OUTCOMES = [
  "signed_in",
  "not_signed_in",
  "cannot_check",
  "not_found",
] as const;
type CliCheckOutcome = (typeof OUTCOMES)[number];

/** The answer of `agent.cli_check` (0078 D3). */
export interface CliCheckResult {
  outcome: CliCheckOutcome;
  program: string;
  /** The sentence of a "not signed in", or the word of a "cannot check". */
  reason: string | null;
}

export interface CliResultText {
  title: string;
  detail: string | null;
}

/** Why no check could tell, by the word of the server (FR-003). */
const CANNOT_CHECK_REASONS: Record<string, string> = {
  no_known_check: "The office knows no sign-in check for this CLI.",
  own_arguments: "The command has its own arguments.",
  sign_in_key_set: "A sign-in key variable is set.",
  timed_out: "The check timed out after 5 seconds.",
  could_not_run: "The check could not run.",
  unclear: "The CLI gave an unclear answer.",
};

export function readCliCheck(answer: unknown): CliCheckResult {
  const { outcome, program, reason } = (answer ?? {}) as Record<
    string,
    unknown
  >;
  return {
    outcome: OUTCOMES.find((word) => word === outcome) ?? "cannot_check",
    program: typeof program === "string" ? program : "",
    reason: typeof reason === "string" ? reason : null,
  };
}

export function cliResultText(result: CliCheckResult): CliResultText {
  switch (result.outcome) {
    case "signed_in":
      return { title: "Found and signed in", detail: null };
    case "not_signed_in":
      return { title: "Found, not signed in", detail: result.reason };
    case "cannot_check":
      return {
        title: "Found, sign-in cannot be checked",
        detail:
          CANNOT_CHECK_REASONS[result.reason ?? ""] ??
          CANNOT_CHECK_REASONS.unclear,
      };
    case "not_found":
      return {
        title: "Not found",
        detail: `The program ${result.program} is not on your path.`,
      };
  }
}

/** Whether Next is on after this result (FR-003). */
export function allowsNext(result: CliCheckResult): boolean {
  return result.outcome === "signed_in" || result.outcome === "cannot_check";
}
