// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Agent, ArchivedAgent, Project } from "../../agent";

/** The status words the server sends (0001 FR-014). */
const STATUS_TEXT: Record<string, string> = {
  starting: "starting",
  working: "working",
  waiting_for_input: "waiting for input",
  exited: "exited",
  failed: "failed",
  stopped: "stopped",
  interrupted: "interrupted",
  asleep: "asleep",
};

/** The role words the tree answer carries (FR-001). */
const ROLE_TEXT: Record<string, string> = {
  ceo: "CEO",
  lead: "team lead",
  member: "member",
};

/** The lead text of every refused change to the hierarchy; the office's reason follows it. */
export const HIERARCHY_REFUSAL_LEAD = "The hierarchy did not change.";

/** A status as text. A word that this app does not know is shown as sent. */
export function statusText(status: string): string {
  return STATUS_TEXT[status] ?? status.replaceAll("_", " ");
}

/** A role as text. An agent without a role sits outside the hierarchy. */
export function roleText(role: string | null): string {
  if (role === null) return "no role";
  return ROLE_TEXT[role] ?? role.replaceAll("_", " ");
}

/** One agent as the `hierarchy.tree` answer carries it (contract 0002). */
export interface HierarchyTreeAgent {
  id: string;
  role: string | null;
}

/** One team branch of the `hierarchy.tree` answer. */
export interface HierarchyTreeTeam {
  id: string;
  name: string;
  project_id: string | null;
  /** When the team was made, in milliseconds since the Unix epoch. */
  created_at: number;
  /** Null while the team has no lead yet (0098/FR-003). */
  lead: HierarchyTreeAgent | null;
  members: HierarchyTreeAgent[];
}

/** The whole `hierarchy.tree` answer: the CEO, the teams, and the agents without a role. */
export interface HierarchyTree {
  ceo: HierarchyTreeAgent | null;
  teams: HierarchyTreeTeam[];
  unassigned: HierarchyTreeAgent[];
}

export const EMPTY_TREE: HierarchyTree = {
  ceo: null,
  teams: [],
  unassigned: [],
};

/** One row of the tree as the view shows it. */
export interface HierarchyNode {
  /** Stable key: the agent id, `team:<id>`, or the no-role group's id. */
  id: string;
  title: string;
  meta: string;
  /** The accessible name: title and meta as one spoken line. */
  name: string;
  /** Depth from the top, starting at 1. Indentation only reinforces it. */
  level: number;
  /** Set when the row is an agent; Enter opens it. */
  agentId: string | null;
  /** Whether a branch shows its children. Only a branch with children uses it. */
  expanded: boolean;
  children: HierarchyNode[];
}

/** One visible row, with the branch it sits in. */
export interface FlatNode {
  node: HierarchyNode;
  parentId: string | null;
}

const UNKNOWN_AGENT_NAME = "Unknown agent";
export const UNASSIGNED_GROUP_ID = "unassigned";

function asArray(value: unknown): unknown[] {
  return Array.isArray(value) ? value : [];
}

function readAgent(value: unknown): HierarchyTreeAgent | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  if (typeof fields.id !== "string") return null;
  return {
    id: fields.id,
    role: typeof fields.role === "string" ? fields.role : null,
  };
}

function readTeam(value: unknown): HierarchyTreeTeam | null {
  if (typeof value !== "object" || value === null) return null;
  const fields = value as Record<string, unknown>;
  const lead = readAgent(fields.lead);
  const isLeadUnreadable = lead === null && fields.lead !== null;
  if (
    typeof fields.id !== "string" ||
    typeof fields.name !== "string" ||
    isLeadUnreadable
  ) {
    return null;
  }
  return {
    id: fields.id,
    name: fields.name,
    project_id:
      typeof fields.project_id === "string" ? fields.project_id : null,
    created_at: typeof fields.created_at === "number" ? fields.created_at : 0,
    lead,
    members: asArray(fields.members)
      .map(readAgent)
      .filter((member) => member !== null),
  };
}

/** Reads the tree from the answer. A malformed answer becomes the empty tree, so the view never renders a guess. */
export function readHierarchyTree(answer: unknown): HierarchyTree {
  if (typeof answer !== "object" || answer === null) return EMPTY_TREE;
  const fields = answer as Record<string, unknown>;
  return {
    ceo: readAgent(fields.ceo),
    teams: asArray(fields.teams)
      .map(readTeam)
      .filter((team) => team !== null),
    unassigned: asArray(fields.unassigned)
      .map(readAgent)
      .filter((agent) => agent !== null),
  };
}

/** The agents of a team: its lead first while it has one, then its members. */
export function teamAgentIds(team: HierarchyTreeTeam): string[] {
  return [...(team.lead === null ? [] : [team.lead]), ...team.members].map(
    (agent) => agent.id,
  );
}

/** The parent of a member of this team: its lead, or the CEO while it has
 * none; null for the person (0002/FR-001). */
export function memberParentId(
  tree: HierarchyTree,
  team: HierarchyTreeTeam,
): string | null {
  return team.lead?.id ?? tree.ceo?.id ?? null;
}

/** The branch an agent sits in, as the tree answers it: the team's id, or
 * null at the top (the CEO, the agents without a role). Undefined when the
 * tree does not hold the agent. */
export function branchOfAgent(
  tree: HierarchyTree,
  agentId: string,
): string | null | undefined {
  if (tree.ceo?.id === agentId) return null;
  const team = tree.teams.find((known) =>
    teamAgentIds(known).includes(agentId),
  );
  if (team !== undefined) return team.id;
  return tree.unassigned.some((known) => known.id === agentId)
    ? null
    : undefined;
}

/** The agents below one agent, as the server counts them: the CEO has every
 * lead and member, a lead has its team's members (0002, FR-006). */
export function descendantIdsOf(
  tree: HierarchyTree,
  agentId: string,
): string[] {
  if (tree.ceo?.id === agentId) return tree.teams.flatMap(teamAgentIds);
  const led = tree.teams.find((team) => team.lead?.id === agentId);
  return led === undefined ? [] : led.members.map((member) => member.id);
}

/** The archived agents of one archive set below an archived agent, by last
 * place, as the server counts them for its permanent delete (0044/FR-007). */
export function archivedDescendantIdsOf(
  archivedAgents: readonly ArchivedAgent[],
  agentId: string,
): string[] {
  const root = archivedAgents.find((agent) => agent.id === agentId);
  if (root === undefined) return [];
  const siblings = archivedAgents.filter(
    (agent) => agent.archive.set_id === root.archive.set_id,
  );
  const below: string[] = [];
  const collect = (parentId: string): void => {
    for (const agent of siblings) {
      if (
        agent.archive.last_place.parent_id === parentId &&
        !below.includes(agent.id)
      ) {
        below.push(agent.id);
        collect(agent.id);
      }
    }
  };
  collect(agentId);
  return below;
}

/** What a permanent delete asks about an archived agent: the agents of its set
 * below it, and the name of its archived team while it led one; undefined for
 * an agent that is not archived (0044/FR-007). */
export function archivedSubjectOf(
  archivedAgents: readonly ArchivedAgent[],
  agentId: string,
): { descendantIds: string[]; teamName: string | null } | undefined {
  const subject = archivedAgents.find((agent) => agent.id === agentId);
  if (subject === undefined) return undefined;
  const { last_place: place } = subject.archive;
  return {
    descendantIds: archivedDescendantIdsOf(archivedAgents, agentId),
    teamName: place.role === "lead" ? place.team_name : null,
  };
}

function nodeName(title: string, meta: string): string {
  return meta === "" ? title : `${title}, ${meta}`;
}

/** A count as spoken text: "1 member", "2 members". */
function countText(count: number, word: string): string {
  return count === 1 ? `1 ${word}` : `${count} ${word}s`;
}

function agentNode(
  treeAgent: HierarchyTreeAgent,
  level: number,
  children: HierarchyNode[],
  agents: ReadonlyMap<string, Agent>,
  collapsedIds: ReadonlySet<string>,
): HierarchyNode {
  const known = agents.get(treeAgent.id);
  const role = roleText(treeAgent.role);
  const title = known ? known.name : UNKNOWN_AGENT_NAME;
  const meta = known ? `${role}, ${statusText(known.status)}` : role;
  return {
    id: treeAgent.id,
    title,
    meta,
    name: nodeName(title, meta),
    level,
    agentId: treeAgent.id,
    expanded: !collapsedIds.has(treeAgent.id),
    children,
  };
}

function teamNode(
  team: HierarchyTreeTeam,
  level: number,
  agents: ReadonlyMap<string, Agent>,
  projects: Project[],
  collapsedIds: ReadonlySet<string>,
): HierarchyNode {
  const memberLevel = team.lead === null ? level + 1 : level + 2;
  const members = team.members.map((member) =>
    agentNode(member, memberLevel, [], agents, collapsedIds),
  );
  const projectName = projects.find(
    (project) => project.id === team.project_id,
  )?.name;
  const meta = [
    ...(projectName === undefined ? [] : [`project ${projectName}`]),
    team.members.length === 0
      ? "no members"
      : countText(team.members.length, "member"),
  ].join(", ");
  const title = `Team ${team.name}`;
  const id = `team:${team.id}`;
  return {
    id,
    title,
    meta,
    name: nodeName(title, meta),
    level,
    agentId: null,
    expanded: !collapsedIds.has(id),
    children:
      team.lead === null
        ? members
        : [agentNode(team.lead, level + 1, members, agents, collapsedIds)],
  };
}

function unassignedGroup(
  unassigned: HierarchyTreeAgent[],
  agents: ReadonlyMap<string, Agent>,
  collapsedIds: ReadonlySet<string>,
): HierarchyNode | null {
  if (unassigned.length === 0) return null;
  const title = "Outside the hierarchy";
  const meta = countText(unassigned.length, "agent");
  return {
    id: UNASSIGNED_GROUP_ID,
    title,
    meta,
    name: nodeName(title, meta),
    level: 1,
    agentId: null,
    expanded: !collapsedIds.has(UNASSIGNED_GROUP_ID),
    children: unassigned.map((agent) =>
      agentNode(agent, 2, [], agents, collapsedIds),
    ),
  };
}

/**
 * Builds the rows of the hierarchy view: the CEO with the teams under it (or
 * the teams alone when no CEO exists), then the no-role group. The server's
 * order is kept. Rows the user collapsed stay built; `flattenVisible` hides
 * their children.
 */
export function buildHierarchy(
  tree: HierarchyTree,
  agents: Agent[],
  projects: Project[],
  collapsedIds: ReadonlySet<string>,
): HierarchyNode[] {
  const byId = new Map(agents.map((agent) => [agent.id, agent]));
  const nodes: HierarchyNode[] = [];
  const teamLevel = tree.ceo === null ? 1 : 2;
  const teamNodes = tree.teams.map((team) =>
    teamNode(team, teamLevel, byId, projects, collapsedIds),
  );
  if (tree.ceo !== null) {
    nodes.push(agentNode(tree.ceo, 1, teamNodes, byId, collapsedIds));
  } else {
    nodes.push(...teamNodes);
  }
  const group = unassignedGroup(tree.unassigned, byId, collapsedIds);
  if (group !== null) nodes.push(group);
  return nodes;
}

/** The rows a user can see now, parents first, each with its branch. */
export function flattenVisible(nodes: HierarchyNode[]): FlatNode[] {
  const rows: FlatNode[] = [];
  const walk = (branch: HierarchyNode[], parentId: string | null): void => {
    for (const node of branch) {
      rows.push({ node, parentId });
      if (node.expanded && node.children.length > 0) {
        walk(node.children, node.id);
      }
    }
  };
  walk(nodes, null);
  return rows;
}
