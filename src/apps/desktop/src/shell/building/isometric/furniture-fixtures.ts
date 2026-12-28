// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent } from "../../../modules/agent";
import type { HierarchyTreeTeam } from "../../../modules/hierarchy";
import type { NeedsYouItem } from "../../../modules/needs-you";
import { buildBuilding, type Building } from "../building";

/*
 * Test support of 0064: the offices that the furniture specs lay out. A team
 * is a lead and its members, so a team of size 8 has 8 desks.
 */

export interface TeamSeed {
  id: string;
  name?: string;
  /** The lead and the members together; at least 1. */
  size: number;
  /** What the agent ids start with, the team id when absent: two teams may share their agents. */
  agentPrefix?: string;
}

export interface OfficeSeed {
  teams?: readonly TeamSeed[];
  hasCeo?: boolean;
  temps?: number;
  looseAgents?: number;
  search?: string;
  needsYou?: readonly NeedsYouItem[];
}

export function agentOf(id: string, extra: Partial<Agent> = {}): Agent {
  return {
    id,
    name: id,
    command: "sh",
    working_folder: null,
    project_id: null,
    machine_id: "m",
    status: "working",
    created_at: 0,
    last_line: null,
    ...extra,
  };
}

export function idsOf(prefix: string, count: number): string[] {
  return Array.from({ length: count }, (_, index) => `${prefix}${index}`);
}

function agentPrefixOf(team: TeamSeed): string {
  return team.agentPrefix ?? team.id;
}

/** The id of the lead of the team. */
export function leadIdOf(team: TeamSeed): string {
  return `lead-${agentPrefixOf(team)}`;
}

function memberIdsOf(team: TeamSeed): string[] {
  return idsOf(`member-${agentPrefixOf(team)}-`, team.size - 1);
}

function treeTeamOf(team: TeamSeed): HierarchyTreeTeam {
  return {
    id: team.id,
    name: team.name ?? team.id,
    project_id: null,
    created_at: 0,
    lead: { id: leadIdOf(team), role: "lead" },
    members: memberIdsOf(team).map((id) => ({ id, role: "member" })),
  };
}

/** A building of the teams, the CEO and its temps, and the agents without a team. */
export function officeOf(seed: OfficeSeed): Building {
  const { teams = [], hasCeo = false, temps = 0, looseAgents = 0 } = seed;
  const agents = [
    ...(hasCeo ? [agentOf("ceo")] : []),
    ...teams.flatMap((team) =>
      [leadIdOf(team), ...memberIdsOf(team)].map((id) => agentOf(id)),
    ),
    ...idsOf("temp-", temps).map((id) =>
      agentOf(id, { temp: { objective: "job", creator: "ceo" } }),
    ),
    ...idsOf("loose-", looseAgents).map((id) => agentOf(id)),
  ];
  return buildBuilding({
    agents,
    tree: {
      ceo: hasCeo ? { id: "ceo", role: "ceo" } : null,
      teams: teams.map(treeTeamOf),
      unassigned: [],
    },
    projects: [],
    projectChoice: null,
    search: seed.search ?? "",
    needsYou: seed.needsYou ?? [],
  });
}
