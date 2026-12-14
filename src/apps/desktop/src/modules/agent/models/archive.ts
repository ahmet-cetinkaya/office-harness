// SPDX-License-Identifier: AGPL-3.0-or-later

import type { CoreRequestError } from "../../../core/api";
import type { Agent } from "./agent";

/** The role an archived agent had before the archive (0044 data model). */
export type LastRole = "ceo" | "lead" | "member";

/** The place an archived agent comes back to, with the names that the row shows. */
export interface LastPlace {
  role: LastRole | null;
  parent_id: string | null;
  parent_name: string | null;
  team_id: string | null;
  team_name: string | null;
  project_id: string | null;
}

/** When, by whom, and with which agents an agent was archived. */
export interface ArchiveMark {
  /** Unix ms, from the server clock. */
  at: number;
  by: string;
  /** Shared by every agent of one archive set. */
  set_id: string;
  last_place: LastPlace;
}

/** An agent of `agent.list_archived`: status "stopped" and an archive mark. */
export type ArchivedAgent = Agent & { archive: ArchiveMark };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function listOf<Item>(value: unknown): Item[] {
  return Array.isArray(value) ? (value as Item[]) : [];
}

/** The agents of `agent.list_archived`; an entry without an archive mark is left out. */
export function readArchivedAgents(answer: unknown): ArchivedAgent[] {
  return listOf<unknown>(answer)
    .filter(
      (entry): entry is ArchivedAgent =>
        isRecord(entry) && isRecord(entry.archive),
    )
    .map(withLastPlace);
}

/** The place of an archived agent whose place the office could not read. */
const NO_PLACE: LastPlace = {
  role: null,
  parent_id: null,
  parent_name: null,
  team_id: null,
  team_name: null,
  project_id: null,
};

/** The office sends `last_place: null` when it could not read the place. */
function withLastPlace(agent: ArchivedAgent): ArchivedAgent {
  if (isRecord(agent.archive.last_place)) return agent;
  return { ...agent, archive: { ...agent.archive, last_place: NO_PLACE } };
}

/** The agents that an archive question named (0044 contract, "Stale checks"). */
export interface ArchiveExpectation {
  agentIds: string[];
  tempIds: string[];
  teamIds: string[];
}

/** An agent that an archive left with a hold of its own. */
export interface ArchiveKeptHold {
  agent_id: string;
  set_by: string;
  reason: string | null;
}

/** The answer of `agent.archive`. */
export interface ArchiveResult {
  archived: string[];
  endedTemps: string[];
  teams: string[];
  keptHolds: ArchiveKeptHold[];
}

/** Why an agent came back without its last place (0044 contract). */
export type RestoreReason = "lead_not_active" | "team_gone" | "role_taken";

/** One agent that a restore made active again, at the place it now has. */
export interface RestoredAgent {
  agent_id: string;
  role: LastRole | null;
  parent_id: string | null;
  team_id: string | null;
  /** Null when the agent is back at its last place. */
  reason: { code: RestoreReason; text: string } | null;
}

/** The answer of `agent.restore`. */
export interface RestoreResult {
  restored: RestoredAgent[];
  teamId: string | null;
}

function textsOf(value: unknown): string[] {
  return listOf<unknown>(value).filter(
    (entry): entry is string => typeof entry === "string",
  );
}

export function readArchiveResult(answer: unknown): ArchiveResult {
  const fields = isRecord(answer) ? answer : {};
  return {
    archived: textsOf(fields.archived),
    endedTemps: textsOf(fields.ended_temps),
    teams: textsOf(fields.teams),
    keptHolds: listOf<unknown>(fields.kept_holds).filter(
      (entry): entry is ArchiveKeptHold =>
        isRecord(entry) && typeof entry.agent_id === "string",
    ),
  };
}

export function readRestoreResult(answer: unknown): RestoreResult {
  const fields = isRecord(answer) ? answer : {};
  return {
    restored: listOf<unknown>(fields.restored).filter(
      (entry): entry is RestoredAgent =>
        isRecord(entry) && typeof entry.agent_id === "string",
    ),
    teamId: typeof fields.team_id === "string" ? fields.team_id : null,
  };
}

/**
 * The set that the office has now, from the `conflict` of a stale archive or
 * restore: `error.fields` is `{agent_ids, temp_ids, team_ids}` itself. Undefined
 * for a `conflict` without a set, such as "already archived".
 */
export function currentSetOf(
  error: CoreRequestError,
): ArchiveExpectation | undefined {
  const { fields } = error;
  if (error.code !== "conflict" || !isRecord(fields)) return undefined;
  if (!Array.isArray(fields.agent_ids)) return undefined;
  return {
    agentIds: textsOf(fields.agent_ids),
    tempIds: textsOf(fields.temp_ids),
    teamIds: textsOf(fields.team_ids),
  };
}

/** The `reason` of a `refused` answer, or undefined when it names none. */
export function refusalReasonOf(error: CoreRequestError): string | undefined {
  const { fields } = error;
  if (error.code !== "refused" || !isRecord(fields)) return undefined;
  return typeof fields.reason === "string" ? fields.reason : undefined;
}

/** The agents whose stop failed, from a `refused` `stop_failed` answer. */
export function stopFailedIdsOf(error: CoreRequestError): string[] {
  const { fields } = error;
  if (refusalReasonOf(error) !== "stop_failed" || !isRecord(fields)) return [];
  return textsOf(fields.agent_ids);
}
