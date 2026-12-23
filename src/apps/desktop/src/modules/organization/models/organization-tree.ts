// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  isActive,
  type Agent,
  type ArchiveMark,
  type ArchivedAgent,
  type LastRole,
  type Project,
} from "../../agent";
import {
  teamAgentIds,
  type HierarchyTree,
  type HierarchyTreeTeam,
} from "../../hierarchy";
import { matchesAgentName } from "../../panel";

/** The status filter above the tree (FR-002). */
export type StatusFilter = "all" | "running" | "needs_you";

/** A project or a team that is the selected item in place of an agent (FR-003). */
export interface SelectedPlace {
  kind: "project" | "team";
  id: string;
}

export type RowKind =
  "agent" | "project" | "team" | "no_project" | "no_team" | "archived";

/** A group row has no menu and no selection (FR-001, 0044/FR-005). */
export function isGroupKind(kind: RowKind): boolean {
  return kind === "no_project" || kind === "no_team" || kind === "archived";
}

/** What an agent row says about the agent's place (FR-001). */
export type AgentPlace = "ceo" | "lead" | "member" | "temp" | "none";

/** The counts of a project or team row (FR-001, A-7). */
export interface PlaceCounts {
  agents: number;
  running: number;
  needsYou: number;
}

export interface OrganizationRow {
  /** Stable across builds: `agent:<id>`, `archived-agent:<id>`, `project:<id>`, `team:<id>`, `no-project`, `no-team:<project id or none>`, `archived-group`. */
  key: string;
  kind: RowKind;
  /** The agent, project, or team id; null for a group row. */
  id: string | null;
  name: string;
  /** The true depth, from 1. */
  level: number;
  /** The place among the shown rows with the same parent, from 1. */
  position: number;
  setSize: number;
  parentKey: string | null;
  /** True when shown rows sit below it, so it has an expanded state. */
  hasRows: boolean;
  isExpanded: boolean;
  agent: Agent | null;
  place: AgentPlace | null;
  /** The mark of an archived agent row; null on every other row (0044/FR-005). */
  archive: ArchiveMark | null;
  /** A lead or member whose own project differs from its team's project. */
  isCrossProject: boolean;
  /** True on the row of a team that has no lead yet (0098/FR-003). */
  hasNoLead: boolean;
  /** The agent above an agent in the hierarchy (0002/FR-004): a lead's CEO, a member's lead or its CEO, a temp's maker. */
  parentAgentId: string | null;
  needsYou: boolean;
  /** Set on every row that is not an agent row. */
  counts: PlaceCounts | null;
}

export interface OrganizationInput {
  tree: HierarchyTree;
  agents: readonly Agent[];
  /** The archived agents; the tree shows them in the Archived group (0044/FR-005). */
  archivedAgents: readonly ArchivedAgent[];
  projects: readonly Project[];
  needsYouAgentIds: ReadonlySet<string>;
  /** A project id, or null for all projects; a project that is gone counts as all. */
  projectChoice: string | null;
  search: string;
  statusFilter: StatusFilter;
  /** The keys of the rows the person collapsed. */
  collapsedKeys: ReadonlySet<string>;
}

export interface Organization {
  /** The shown rows in tree order. */
  rows: OrganizationRow[];
  /** The agents each filter choice shows with the current search (FR-002). */
  filterCounts: Record<StatusFilter, number>;
  /** True when the search or the filter hides every agent row (FR-002). */
  isNoMatch: boolean;
  /** False while a search or a filter holds every row open, so expanding
   * and collapsing change nothing that stays after it (FR-002, FR-003). */
  isBrowsing: boolean;
}

export const NO_PROJECT_NAME = "No project";
export const NO_TEAM_NAME = "No team";
export const ARCHIVED_NAME = "Archived";
export const ARCHIVED_GROUP_KEY = "archived-group";
/** The rows a new window starts with collapsed: the Archived group (0044/FR-005). */
export const INITIAL_COLLAPSED_KEYS: readonly string[] = [ARCHIVED_GROUP_KEY];
/** The temp creator word for a temp the person made (0020). */
const PERSON_CREATOR = "user";
/** The map key of the temps without a parent. */
const PARENTLESS = "";

interface TreeNode {
  key: string;
  kind: RowKind;
  id: string | null;
  name: string;
  agent: Agent | null;
  place: AgentPlace | null;
  archive: ArchiveMark | null;
  isCrossProject: boolean;
  hasNoLead: boolean;
  parentAgentId: string | null;
  /** A project or team row of the project choice, shown while browsing. */
  isKeptWhileBrowsing: boolean;
  children: TreeNode[];
}

interface ShownNode {
  node: TreeNode;
  counts: PlaceCounts | null;
  children: ShownNode[];
}

interface Rules {
  choice: string | null;
  isBrowsing: boolean;
  matches: (agent: Agent) => boolean;
  /** An archived agent shows only with the status filter All: it is stopped and has no item. */
  matchesArchived: (agent: Agent) => boolean;
  isInChoice: (agent: Agent) => boolean;
  needsYouAgentIds: ReadonlySet<string>;
}

/** Builds the shown rows of the Organization view (FR-001, FR-002, FR-008). */
export function buildOrganization(input: OrganizationInput): Organization {
  const rules = rulesOf(input);
  const shown = treeNodes(input, rules.choice).flatMap((node) => {
    const evaluated = evaluate(node, rules);
    return evaluated === null ? [] : [evaluated];
  });
  const rows: OrganizationRow[] = [];
  flatten(shown, 1, null, rules, input.collapsedKeys, rows);
  const filterCounts = filterCountsOf(input, rules);
  return {
    rows,
    filterCounts,
    isNoMatch: !rules.isBrowsing && !rows.some((row) => row.kind === "agent"),
    isBrowsing: rules.isBrowsing,
  };
}

function rulesOf(input: OrganizationInput): Rules {
  const choice = input.projects.some(
    (project) => project.id === input.projectChoice,
  )
    ? input.projectChoice
    : null;
  const isInChoice = (agent: Agent) =>
    choice === null || agent.project_id === choice;
  const isBrowsing = input.search.trim() === "" && input.statusFilter === "all";
  const meetsFilter = (agent: Agent) =>
    input.statusFilter === "all" ||
    (input.statusFilter === "running" && isActive(agent.status)) ||
    (input.statusFilter === "needs_you" &&
      input.needsYouAgentIds.has(agent.id));
  return {
    choice,
    isBrowsing,
    isInChoice,
    matches: (agent) =>
      isInChoice(agent) &&
      matchesAgentName(agent, input.search) &&
      meetsFilter(agent),
    matchesArchived: (agent) =>
      isInChoice(agent) &&
      matchesAgentName(agent, input.search) &&
      input.statusFilter === "all",
    needsYouAgentIds: input.needsYouAgentIds,
  };
}

function filterCountsOf(
  input: OrganizationInput,
  rules: Rules,
): Record<StatusFilter, number> {
  const searched = input.agents.filter(
    (agent) => rules.isInChoice(agent) && matchesAgentName(agent, input.search),
  );
  return {
    all: searched.length,
    running: searched.filter((agent) => isActive(agent.status)).length,
    needs_you: searched.filter((agent) => input.needsYouAgentIds.has(agent.id))
      .length,
  };
}

/** How an agent row ties to the rows around it. */
interface AgentLink {
  parentAgentId: string | null;
  isCrossProject: boolean;
}

const NO_PARENT: AgentLink = { parentAgentId: null, isCrossProject: false };

/** What the tree builders read: the agents, the temps by parent, the known projects. */
interface Places {
  ceoId: string | null;
  agentsById: ReadonlyMap<string, Agent>;
  tempsByParent: ReadonlyMap<string, Agent[]>;
  projectIds: ReadonlySet<string>;
}

/** The full tree of FR-001, before the search and the filter. */
function treeNodes(
  input: OrganizationInput,
  choice: string | null,
): TreeNode[] {
  const agentsById = new Map(input.agents.map((agent) => [agent.id, agent]));
  const places: Places = {
    ceoId: input.tree.ceo?.id ?? null,
    agentsById,
    tempsByParent: tempsByParentId(input.agents, agentsById),
    projectIds: new Set(input.projects.map((project) => project.id)),
  };
  const teamsByProject = groupBy(
    [...input.tree.teams].sort((a, b) => b.created_at - a.created_at),
    (team) => knownProjectId(team.project_id, places),
  );
  const looseByProject = groupBy(looseAgents(input, places), (agent) =>
    knownProjectId(agent.project_id, places),
  );
  const placeChildren = (projectId: string | null, isKept: boolean) => [
    ...(teamsByProject.get(projectId) ?? []).map((team) =>
      teamNode(team, isKept, places),
    ),
    ...noTeamGroup(projectId, looseByProject.get(projectId) ?? [], places),
  ];
  const ceo =
    input.tree.ceo === null ? null : placedAgent(input.tree.ceo.id, places);
  const projectNodes = [...input.projects]
    .sort(byNameIgnoringCase)
    .map((project) => {
      const isKept = choice === null || project.id === choice;
      return {
        ...baseNode(
          `project:${project.id}`,
          "project",
          project.id,
          project.name,
        ),
        isKeptWhileBrowsing: isKept,
        children: placeChildren(project.id, isKept),
      };
    });
  // A team without agents shows here too, as it does under a project.
  const noProjectChildren = placeChildren(null, choice === null);
  return [
    ...(ceo === null ? [] : [agentNode(ceo, "ceo", places, NO_PARENT)]),
    ...projectNodes,
    ...(noProjectChildren.length === 0
      ? []
      : [
          {
            ...baseNode("no-project", "no_project", null, NO_PROJECT_NAME),
            children: noProjectChildren,
          },
        ]),
    ...archivedGroup(input.archivedAgents),
  ];
}

/** The Archived group, last at level 1, with its agents by name; none while nothing is archived (0044/FR-005). */
function archivedGroup(archivedAgents: readonly ArchivedAgent[]): TreeNode[] {
  if (archivedAgents.length === 0) return [];
  return [
    {
      ...baseNode(ARCHIVED_GROUP_KEY, "archived", null, ARCHIVED_NAME),
      children: [...archivedAgents]
        .sort(byNameIgnoringCase)
        .map(archivedAgentNode),
    },
  ];
}

/** The place that an archived agent's last role gives its row. */
const ARCHIVED_PLACE: Record<LastRole, AgentPlace> = {
  ceo: "ceo",
  lead: "lead",
  member: "member",
};

function archivedAgentNode(agent: ArchivedAgent): TreeNode {
  const { role } = agent.archive.last_place;
  return {
    ...baseNode(`archived-agent:${agent.id}`, "agent", agent.id, agent.name),
    agent,
    place: role === null ? "none" : ARCHIVED_PLACE[role],
    archive: agent.archive,
  };
}

/** An agent row with its temps below it, and their temps in turn. */
function agentNode(
  agent: Agent,
  place: AgentPlace,
  places: Places,
  link: AgentLink,
): TreeNode {
  return {
    ...baseNode(`agent:${agent.id}`, "agent", agent.id, agent.name),
    agent,
    place,
    ...link,
    children: (places.tempsByParent.get(agent.id) ?? []).map((temp) =>
      agentNode(temp, "temp", places, {
        parentAgentId: agent.id,
        isCrossProject: false,
      }),
    ),
  };
}

/** The agent of a tree entry; null for a gone agent or a temp, which nests under its parent. */
function placedAgent(agentId: string, places: Places): Agent | null {
  const agent = places.agentsById.get(agentId);
  return agent === undefined || agent.temp ? null : agent;
}

function teamNode(
  team: HierarchyTreeTeam,
  isKept: boolean,
  places: Places,
): TreeNode {
  const teamAgentNode = (
    agent: Agent,
    place: AgentPlace,
    parentAgentId: string | null,
  ) =>
    agentNode(agent, place, places, {
      parentAgentId,
      isCrossProject: agent.project_id !== team.project_id,
    });
  const lead = team.lead === null ? null : placedAgent(team.lead.id, places);
  const memberParent = team.lead?.id ?? places.ceoId;
  const members = team.members
    .map((member) => placedAgent(member.id, places))
    .filter((member) => member !== null)
    .sort(byCreation);
  return {
    ...baseNode(`team:${team.id}`, "team", team.id, team.name),
    hasNoLead: team.lead === null,
    isKeptWhileBrowsing: isKept,
    children: [
      ...(lead === null ? [] : [teamAgentNode(lead, "lead", places.ceoId)]),
      ...members.map((member) => teamAgentNode(member, "member", memberParent)),
    ],
  };
}

/** The agents of the No team groups: those outside every team, and the temps without a parent. */
function looseAgents(input: OrganizationInput, places: Places): Agent[] {
  const placedAgentIds = new Set([
    ...(input.tree.ceo === null ? [] : [input.tree.ceo.id]),
    ...input.tree.teams.flatMap(teamAgentIds),
  ]);
  return [
    ...input.agents.filter(
      (agent) => !agent.temp && !placedAgentIds.has(agent.id),
    ),
    ...(places.tempsByParent.get(PARENTLESS) ?? []),
  ].sort(byCreation);
}

function noTeamGroup(
  projectId: string | null,
  agents: readonly Agent[],
  places: Places,
): TreeNode[] {
  if (agents.length === 0) return [];
  return [
    {
      ...baseNode(
        `no-team:${projectId ?? "none"}`,
        "no_team",
        null,
        NO_TEAM_NAME,
      ),
      children: agents.map((agent) =>
        agentNode(agent, agent.temp ? "temp" : "none", places, NO_PARENT),
      ),
    },
  ];
}

/** The project id while that project exists; an unknown project counts as none. */
function knownProjectId(
  projectId: string | null,
  places: Places,
): string | null {
  return projectId !== null && places.projectIds.has(projectId)
    ? projectId
    : null;
}

/**
 * The temps under each parent, oldest first. A temp's parent is the agent
 * that made it; a temp the person made, or whose maker is gone or whose
 * makers loop back to it, has no parent and sits under `PARENTLESS`.
 */
function tempsByParentId(
  agents: readonly Agent[],
  agentsById: ReadonlyMap<string, Agent>,
): Map<string, Agent[]> {
  const parentOf = (temp: Agent): string => {
    const creator = temp.temp?.creator ?? PERSON_CREATOR;
    if (!agentsById.has(creator)) return PARENTLESS;
    return isInMakerLoop(temp, agentsById) ? PARENTLESS : creator;
  };
  return groupBy(
    agents.filter((agent) => agent.temp).sort(byCreation),
    parentOf,
  );
}

/** True when following the makers up from a temp comes back to it. */
function isInMakerLoop(
  temp: Agent,
  agentsById: ReadonlyMap<string, Agent>,
): boolean {
  const seen = new Set<string>();
  let maker = agentsById.get(temp.temp?.creator ?? PERSON_CREATOR);
  while (maker?.temp) {
    if (maker.id === temp.id) return true;
    if (seen.has(maker.id)) return false;
    seen.add(maker.id);
    maker = agentsById.get(maker.temp.creator);
  }
  return false;
}

/** Applies the search, the filter, and the counts; null when the row hides. */
function evaluate(node: TreeNode, rules: Rules): ShownNode | null {
  const children = node.children.flatMap((child) => {
    const shown = evaluate(child, rules);
    return shown === null ? [] : [shown];
  });
  const matches = node.archive === null ? rules.matches : rules.matchesArchived;
  const isShown =
    children.length > 0 ||
    (node.agent !== null && matches(node.agent)) ||
    (rules.isBrowsing && node.isKeptWhileBrowsing);
  if (!isShown) return null;
  return {
    node,
    children,
    counts: node.agent === null ? countsOf(node, rules) : null,
  };
}

/** The agents below a row in the project choice, whatever the search and filter (A-7). */
function countsOf(node: TreeNode, rules: Rules): PlaceCounts {
  const counts: PlaceCounts = { agents: 0, running: 0, needsYou: 0 };
  const visit = (child: TreeNode) => {
    if (child.agent !== null && rules.isInChoice(child.agent)) {
      counts.agents += 1;
      if (isActive(child.agent.status)) counts.running += 1;
      if (rules.needsYouAgentIds.has(child.agent.id)) counts.needsYou += 1;
    }
    child.children.forEach(visit);
  };
  node.children.forEach(visit);
  return counts;
}

function flatten(
  siblings: readonly ShownNode[],
  level: number,
  parentKey: string | null,
  rules: Rules,
  collapsedKeys: ReadonlySet<string>,
  rows: OrganizationRow[],
): void {
  siblings.forEach((shown, index) => {
    const { node } = shown;
    const hasRows = shown.children.length > 0;
    const isExpanded =
      hasRows && (!rules.isBrowsing || !collapsedKeys.has(node.key));
    rows.push({
      key: node.key,
      kind: node.kind,
      id: node.id,
      name: node.name,
      level,
      position: index + 1,
      setSize: siblings.length,
      parentKey,
      hasRows,
      isExpanded,
      agent: node.agent,
      place: node.place,
      archive: node.archive,
      isCrossProject: node.isCrossProject,
      hasNoLead: node.hasNoLead,
      parentAgentId: node.parentAgentId,
      needsYou:
        node.agent !== null && rules.needsYouAgentIds.has(node.agent.id),
      counts: shown.counts,
    });
    if (isExpanded) {
      flatten(shown.children, level + 1, node.key, rules, collapsedKeys, rows);
    }
  });
}

function baseNode(
  key: string,
  kind: RowKind,
  id: string | null,
  name: string,
): TreeNode {
  return {
    key,
    kind,
    id,
    name,
    agent: null,
    place: null,
    archive: null,
    isCrossProject: false,
    hasNoLead: false,
    parentAgentId: null,
    isKeptWhileBrowsing: false,
    children: [],
  };
}

function byCreation(a: Agent, b: Agent): number {
  return a.created_at - b.created_at;
}

function byNameIgnoringCase(a: { name: string }, b: { name: string }): number {
  return a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

function groupBy<T, K>(
  items: readonly T[],
  keyOf: (item: T) => K,
): Map<K, T[]> {
  const groups = new Map<K, T[]>();
  for (const item of items) {
    const key = keyOf(item);
    const group = groups.get(key);
    if (group === undefined) groups.set(key, [item]);
    else group.push(item);
  }
  return groups;
}
