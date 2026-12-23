// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent, ArchivedAgent, ArchiveExpectation } from "../../agent";
import { archivedDescendantIdsOf, descendantIdsOf } from "./hierarchy";
import type { HierarchyTree } from "./hierarchy";

/** The agents and team that a restore question names (0044 contract). */
export interface RestoreExpectation {
  agentIds: string[];
  /** Null when no team comes back with the agent. */
  teamId: string | null;
}

/**
 * The temps below the given agents, found through the agent that made each
 * one; a temp's temps count too (0020/FR-005).
 */
function tempIdsBelow(
  agents: readonly Agent[],
  parentIds: readonly string[],
): string[] {
  const parents = new Set(parentIds);
  const tempIds: string[] = [];
  let hasGrown = true;
  while (hasGrown) {
    hasGrown = false;
    for (const agent of agents) {
      const maker = agent.temp?.creator;
      if (
        maker === undefined ||
        tempIds.includes(agent.id) ||
        !parents.has(maker)
      ) {
        continue;
      }
      tempIds.push(agent.id);
      parents.add(agent.id);
      hasGrown = true;
    }
  }
  return tempIds;
}

/**
 * What archiving an agent covers, as the window sees it now: the agent and
 * the agents below it, the temps below them, which end, and the team of each
 * lead among them (0044/FR-001). The office checks it against its own.
 */
export function archiveExpectationOf(
  tree: HierarchyTree,
  agents: readonly Agent[],
  agentId: string,
): ArchiveExpectation {
  const tempIdsSet = new Set(
    agents.filter((agent) => agent.temp != null).map((agent) => agent.id),
  );
  const agentIds = [
    agentId,
    ...descendantIdsOf(tree, agentId).filter((id) => !tempIdsSet.has(id)),
  ];
  return {
    agentIds,
    tempIds: tempIdsBelow(agents, agentIds),
    teamIds: tree.teams
      .filter(({ lead }) => lead !== null && agentIds.includes(lead.id))
      .map((team) => team.id),
  };
}

/**
 * What restoring an archived agent covers: the agents of its archive set
 * below it, and its archived team while it is a lead (0044/FR-006).
 */
export function restoreExpectationOf(
  archivedAgents: readonly ArchivedAgent[],
  agentId: string,
): RestoreExpectation {
  const lastPlace = archivedAgents.find((agent) => agent.id === agentId)
    ?.archive.last_place;
  return {
    agentIds: [agentId, ...archivedDescendantIdsOf(archivedAgents, agentId)],
    teamId: lastPlace?.role === "lead" ? lastPlace.team_id : null,
  };
}

/**
 * The members of a restore that will come back without a role because their
 * team is not active and not restored with them (0044/FR-006). The office
 * decides each place; this is what the question can say before it asks.
 */
export function agentsWithoutActiveTeam(
  archivedAgents: readonly ArchivedAgent[],
  tree: HierarchyTree,
  restoredIds: readonly string[],
): string[] {
  const lastPlaceOf = (agentId: string) =>
    archivedAgents.find((agent) => agent.id === agentId)?.archive.last_place;
  const restoredTeamIds = restoredIds
    .map(lastPlaceOf)
    .filter((place) => place?.role === "lead")
    .map((place) => place?.team_id);
  const activeTeamIds = new Set([
    ...tree.teams.map((team) => team.id),
    ...restoredTeamIds,
  ]);
  return restoredIds.filter((agentId) => {
    const lastPlace = lastPlaceOf(agentId);
    return (
      lastPlace?.role === "member" &&
      !activeTeamIds.has(lastPlace.team_id ?? "")
    );
  });
}
