// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent, Project } from "../../agent";
import {
  memberParentId,
  NO_PROJECT_NAME,
  type HierarchyTree,
  type HierarchyTreeTeam,
} from "../../hierarchy";
import { NO_TEAM_NAME } from "./organization-tree";
import { NO_LEAD_TEXT } from "./row-text";

/** One target of a Move to or lead choice (FR-006). */
export interface PlaceChoice {
  /** A team, project, or agent id; `NO_PLACE` for No team or No project. */
  value: string;
  label: string;
}

export const NO_PLACE = "";

/** Where an agent sits in the tree: its role and its team. An agent that is
 * not the CEO, a lead, or a member has no role and no team. */
export interface AgentPlaceNow {
  role: "ceo" | "lead" | "member" | null;
  teamId: string | null;
}

export function agentPlaceIn(
  tree: HierarchyTree,
  agentId: string,
): AgentPlaceNow {
  if (tree.ceo?.id === agentId) return { role: "ceo", teamId: null };
  for (const team of tree.teams) {
    if (team.lead?.id === agentId) return { role: "lead", teamId: team.id };
    if (team.members.some((member) => member.id === agentId)) {
      return { role: "member", teamId: team.id };
    }
  }
  return { role: null, teamId: null };
}

const byName = (first: { name: string }, second: { name: string }) =>
  first.name.localeCompare(second.name, undefined, { sensitivity: "base" });

function nameOf(agents: readonly Agent[], agentId: string): string {
  return agents.find((agent) => agent.id === agentId)?.name ?? agentId;
}

/** The new parent of an agent that moves to a place. */
function parentText(agents: readonly Agent[], parentId: string | null): string {
  return parentId === null ? "no parent" : `parent ${nameOf(agents, parentId)}`;
}

function noTeamLabel(
  projects: readonly Project[],
  projectId: string | null,
): string {
  const project = projects.find((known) => known.id === projectId);
  return project === undefined
    ? NO_TEAM_NAME
    : `${NO_TEAM_NAME} of project ${project.name}`;
}

/** The targets of Move to on a member or an agent without a role: every
 * team, with the agent's new parent, and the No team group of its own
 * project, without its current place. */
export function agentMoveChoices(
  tree: HierarchyTree,
  agents: readonly Agent[],
  projects: readonly Project[],
  agentId: string,
): PlaceChoice[] {
  const now = agentPlaceIn(tree, agentId);
  const teams = [...tree.teams]
    .filter((team) => team.id !== now.teamId)
    .sort(byName)
    .map((team) => ({
      value: team.id,
      label: `Team ${team.name}, ${parentText(agents, memberParentId(tree, team))}`,
    }));
  if (now.role === null) return teams;
  const projectId = agents.find((agent) => agent.id === agentId)?.project_id;
  return [
    ...teams,
    {
      value: NO_PLACE,
      label: `${noTeamLabel(projects, projectId ?? null)}, ${parentText(agents, null)}`,
    },
  ];
}

/** The targets of Move to on a team: every project and No project, without
 * its current place. */
export function teamMoveChoices(
  team: HierarchyTreeTeam,
  projects: readonly Project[],
): PlaceChoice[] {
  const choices = [...projects].sort(byName).map((project) => ({
    value: project.id,
    label: `Project ${project.name}`,
  }));
  return [...choices, { value: NO_PLACE, label: NO_PROJECT_NAME }].filter(
    (choice) => choice.value !== (team.project_id ?? NO_PLACE),
  );
}

/** The agents that can take the lead of a team: its members and each agent
 * without a role that is not a temp, without the current lead. */
export function leadCandidates(
  tree: HierarchyTree,
  agents: readonly Agent[],
  teamId: string,
): PlaceChoice[] {
  const team = tree.teams.find((known) => known.id === teamId);
  if (team === undefined) return [];
  const memberIds = new Set(team.members.map((member) => member.id));
  return agents
    .filter((agent) => agent.temp == null)
    .filter(
      (agent) =>
        memberIds.has(agent.id) || agentPlaceIn(tree, agent.id).role === null,
    )
    .sort(byName)
    .map((agent) => ({
      value: agent.id,
      label: `${agent.name}, ${memberIds.has(agent.id) ? "member" : "no role"}`,
    }));
}

/** The teams that Make lead offers: the member's own team, or every team
 * for an agent without a role. */
export function leadTeamChoices(
  tree: HierarchyTree,
  agents: readonly Agent[],
  agentId: string,
): PlaceChoice[] {
  const now = agentPlaceIn(tree, agentId);
  return [...tree.teams]
    .filter((team) => now.role === null || team.id === now.teamId)
    .sort(byName)
    .map((team) => ({
      value: team.id,
      label: `Team ${team.name}, ${team.lead === null ? NO_LEAD_TEXT : `lead ${nameOf(agents, team.lead.id)}`}`,
    }));
}
