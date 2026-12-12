// SPDX-License-Identifier: AGPL-3.0-or-later

/** An agent that a change of place left without a covering hold, and that
 * keeps a hold of its own (0040/FR-006). */
export interface KeptHold {
  agentId: string;
  reason: string | null;
}

/** An agent that a change of place put under a held ancestor. */
export interface CoveredAgent {
  agentId: string;
  holderId: string;
}

/** What a change of place did to the holds: the window names them. */
export interface PlaceChangeResult {
  keptHolds: KeptHold[];
  coveredBy: CoveredAgent[];
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function listOf(value: unknown): Record<string, unknown>[] {
  return Array.isArray(value) ? value.filter(isRecord) : [];
}

/** Reads the answer of `agent.move`, `team.move`, `team.change_lead`, and
 * `team.delete`; an entry without its ids is left out. */
export function readPlaceChange(answer: unknown): PlaceChangeResult {
  const fields = isRecord(answer) ? answer : {};
  return {
    keptHolds: listOf(fields.kept_holds)
      .filter((entry) => typeof entry.agent_id === "string")
      .map((entry) => ({
        agentId: entry.agent_id as string,
        reason: typeof entry.reason === "string" ? entry.reason : null,
      })),
    coveredBy: listOf(fields.covered_by)
      .filter(
        (entry) =>
          typeof entry.agent_id === "string" &&
          typeof entry.holder_id === "string",
      )
      .map((entry) => ({
        agentId: entry.agent_id as string,
        holderId: entry.holder_id as string,
      })),
  };
}
