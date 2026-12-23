// SPDX-License-Identifier: AGPL-3.0-or-later

import { shownStatusText, type Agent } from "../../modules/agent";
import {
  teamAgentIds,
  type HierarchyTree,
  type HierarchyTreeTeam,
} from "../../modules/hierarchy";
import type { NeedsYouItem } from "../../modules/needs-you";
import { matchesAgentName, visibleAgents } from "../../modules/panel";

export const NO_TEAM_FLOOR_LABEL = "0 · No team";
/** The CEO floor tops the building, one number above the highest team floor. */
export function ceoFloorLabel(teamCount: number): string {
  return `${teamCount + 1} · CEO office`;
}

export const NO_TEAM_FLOOR_ID = "no-team";
export const CEO_FLOOR_ID = "ceo";
const USER_CREATOR = "user";

export type DeskTag = "CEO" | "lead" | "temp";
export type FloorKind = "ceo" | "team" | "no-team";

/**
 * What a floor says besides its desks, or null. The CEO floor says that the
 * office has no agents, no CEO, or that the CEO is outside the project choice
 * or the search (0032 edge cases); a team floor says it has no members.
 */
export type FloorNote =
  "no-agents" | "no-ceo" | "ceo-outside-choice" | "no-members";

const FLOOR_NOTE_TEXT: Record<FloorNote, string> = {
  "no-agents": "The office has no agents yet.",
  "no-ceo": "The office has no CEO.",
  "ceo-outside-choice": "The CEO is outside the project choice or the search.",
  "no-members": "This team has no members.",
};

/** What a floor's note says, the same in both styles. */
export function floorNoteText(note: FloorNote): string {
  return FLOOR_NOTE_TEXT[note];
}

/** One desk: the plate texts of 0032 and what the view needs to draw it. */
export interface Desk {
  agent: Agent;
  agentId: string;
  /** Plate line 1, the name part. */
  name: string;
  /** Plate line 1, the word after the name, or null. */
  tag: DeskTag | null;
  /** Plate line 2: the full status word. */
  status: string;
  hasNeedsYou: boolean;
}

/**
 * One floor. `lead` is the CEO's desk on the CEO floor and the team lead's
 * desk on a team floor, and null when that desk does not show (no such agent,
 * or it does not match the choice and the search). `others` are the member
 * desks, the temps, or the desks of the No team floor, in the order of the
 * Agents view.
 */
export interface Floor {
  id: string;
  kind: FloorKind;
  /** The floor's number: 1 and up on team floors, 0 on the No team floor. */
  number: number | null;
  label: string;
  /** The team's name on a team floor; null on the CEO and No team floors. */
  teamName: string | null;
  lead: Desk | null;
  others: Desk[];
  note: FloorNote | null;
  /** True on the floor of a team that has no lead yet (0098/FR-003). */
  hasNoLead: boolean;
  needsYouCount: number;
}

export interface Building {
  /** From the top: the CEO floor, the team floors by descending number, the No team floor. */
  floors: Floor[];
  /** True while a search is active and no desk matches it (0005/FR-007). */
  hasNoSearchMatch: boolean;
}

export interface BuildingInput {
  agents: readonly Agent[];
  tree: HierarchyTree;
  /** The project choice as it applies; null is every project. */
  projectChoice: string | null;
  search: string;
  needsYou: readonly NeedsYouItem[];
  /** The agents whose stop request is open: their plate says Stopping, as
   * their Agents row does. */
  stoppingAgentIds?: ReadonlySet<string>;
}

type Placement = { floorId: string; tag: DeskTag | null };

function byCreationThenId(
  first: HierarchyTreeTeam,
  second: HierarchyTreeTeam,
): number {
  return (
    first.created_at - second.created_at || first.id.localeCompare(second.id)
  );
}

/** Where the tree puts each agent that has a role. */
function treePlacements(tree: HierarchyTree): Map<string, Placement> {
  const placements = new Map<string, Placement>();
  if (tree.ceo !== null) {
    placements.set(tree.ceo.id, { floorId: CEO_FLOOR_ID, tag: "CEO" });
  }
  for (const team of tree.teams) {
    if (team.lead !== null) {
      placements.set(team.lead.id, { floorId: team.id, tag: "lead" });
    }
    for (const member of team.members) {
      placements.set(member.id, { floorId: team.id, tag: null });
    }
  }
  return placements;
}

/**
 * A temp sits on the floor of its parent, the agent that created it. A temp
 * made by the user, or whose parent is gone or has no role, sits on the No
 * team floor. A temp of a temp follows the chain; `seen` stops a loop.
 */
function tempFloorId(
  agent: Agent,
  agentsById: ReadonlyMap<string, Agent>,
  placements: ReadonlyMap<string, Placement>,
  seen: Set<string> = new Set(),
): string {
  const creator = agent.temp?.creator ?? USER_CREATOR;
  const parent = agentsById.get(creator);
  if (parent === undefined || seen.has(parent.id)) return NO_TEAM_FLOOR_ID;
  seen.add(agent.id);
  if (parent.temp) return tempFloorId(parent, agentsById, placements, seen);
  return placements.get(parent.id)?.floorId ?? NO_TEAM_FLOOR_ID;
}

function placementOf(
  agent: Agent,
  agentsById: ReadonlyMap<string, Agent>,
  placements: ReadonlyMap<string, Placement>,
): Placement {
  if (agent.temp) {
    return {
      floorId: tempFloorId(agent, agentsById, placements),
      tag: "temp",
    };
  }
  return placements.get(agent.id) ?? { floorId: NO_TEAM_FLOOR_ID, tag: null };
}

function deskOf(
  agent: Agent,
  tag: DeskTag | null,
  needsYouAgentIds: ReadonlySet<string>,
  isStopping: boolean,
): Desk {
  return {
    agent,
    agentId: agent.id,
    name: agent.name,
    tag,
    status: shownStatusText(agent, isStopping),
    hasNeedsYou: needsYouAgentIds.has(agent.id),
  };
}

function isSearchActive(search: string): boolean {
  return search.trim() !== "";
}

function needsYouCountOf(
  desks: readonly Desk[],
  items: readonly NeedsYouItem[],
): number {
  const ids = new Set(desks.map((desk) => desk.agentId));
  return items.filter((item) => ids.has(item.agent_id)).length;
}

function floorOf(
  base: Pick<Floor, "id" | "kind" | "number" | "label" | "teamName" | "note"> &
    Partial<Pick<Floor, "hasNoLead">>,
  lead: Desk | null,
  others: Desk[],
  items: readonly NeedsYouItem[],
): Floor {
  const shown = lead === null ? others : [lead, ...others];
  return {
    hasNoLead: false,
    ...base,
    lead,
    others,
    needsYouCount: needsYouCountOf(shown, items),
  };
}

const FLOOR_NUMBER_PATTERN = /^\d+/;

/** The text on the slab of a floor: its number, its agents, and who needs you. */
export interface FloorCaption {
  /** "Floor 3 · 10 agents". */
  summary: string;
  /** "2 need you", or null while nobody on the floor needs you. */
  needsYou: string | null;
}

export function floorCaption(floor: Floor): FloorCaption {
  const agentCount = (floor.lead === null ? 0 : 1) + floor.others.length;
  const number = FLOOR_NUMBER_PATTERN.exec(floor.label)?.[0] ?? "";
  const agents = `${agentCount} ${agentCount === 1 ? "agent" : "agents"}`;
  return {
    summary: `Floor ${number} · ${agents}`,
    needsYou:
      floor.needsYouCount > 0 ? `${floor.needsYouCount} need you` : null,
  };
}

/**
 * The building of 0032: the CEO floor, the team floors numbered by the
 * creation time of their team (oldest is 1, newest on top, D14), and the No
 * team floor. The CEO floor always shows; any other floor shows only while at
 * least one of its desks matches the project choice and the search, and the
 * floor of a team without agents while the choice has it and no search runs.
 */
export function buildBuilding(input: BuildingInput): Building {
  const {
    agents,
    tree,
    projectChoice,
    search,
    needsYou,
    stoppingAgentIds = new Set<string>(),
  } = input;
  const agentsById = new Map(agents.map((agent) => [agent.id, agent]));
  const placements = treePlacements(tree);
  const needsYouAgentIds = new Set(needsYou.map((item) => item.agent_id));
  const matching = new Set(
    visibleAgents([...agents], projectChoice)
      .filter(
        (agent) => !isSearchActive(search) || matchesAgentName(agent, search),
      )
      .map((agent) => agent.id),
  );

  const desksByFloor = new Map<string, Desk[]>();
  const hasMember = new Set<string>();
  for (const agent of agents) {
    const { floorId, tag } = placementOf(agent, agentsById, placements);
    // A temp works for its floor for a while; it is not a member of the
    // team, so a team of its lead and a temp still says it has no members.
    if (tag === null) hasMember.add(floorId);
    if (!matching.has(agent.id)) continue;
    const desks = desksByFloor.get(floorId) ?? [];
    desks.push(
      deskOf(agent, tag, needsYouAgentIds, stoppingAgentIds.has(agent.id)),
    );
    desksByFloor.set(floorId, desks);
  }

  const takeLead = (floorId: string, leadId: string | null): Desk | null => {
    const desks = desksByFloor.get(floorId) ?? [];
    return desks.find((desk) => desk.agentId === leadId) ?? null;
  };
  const takeOthers = (floorId: string, leadId: string | null): Desk[] =>
    (desksByFloor.get(floorId) ?? []).filter((desk) => desk.agentId !== leadId);

  const ceoId =
    tree.ceo !== null && agentsById.has(tree.ceo.id) ? tree.ceo.id : null;
  const ceoDesk = takeLead(CEO_FLOOR_ID, ceoId);
  const ceoFloor = floorOf(
    {
      id: CEO_FLOOR_ID,
      kind: "ceo",
      number: null,
      label: ceoFloorLabel(tree.teams.length),
      teamName: null,
      note: ceoNote(agents.length, ceoId, ceoDesk),
    },
    ceoDesk,
    takeOthers(CEO_FLOOR_ID, ceoId),
    needsYou,
  );

  const teamFloors = [...tree.teams]
    .sort(byCreationThenId)
    .map((team, index) => ({ team, number: index + 1 }))
    .reverse()
    .flatMap(({ team, number }) => {
      const leadId = team.lead?.id ?? null;
      const lead = takeLead(team.id, leadId);
      const others = takeOthers(team.id, leadId);
      const isShownEmpty =
        teamAgentIds(team).length === 0 &&
        !isSearchActive(search) &&
        (projectChoice === null || team.project_id === projectChoice);
      if (lead === null && others.length === 0 && !isShownEmpty) return [];
      return [
        floorOf(
          {
            id: team.id,
            kind: "team",
            number,
            label: `${number} · ${team.name}`,
            teamName: team.name,
            note: hasMember.has(team.id) ? null : "no-members",
            hasNoLead: team.lead === null,
          },
          lead,
          others,
          needsYou,
        ),
      ];
    });

  const noTeamDesks = desksByFloor.get(NO_TEAM_FLOOR_ID) ?? [];
  const noTeamFloors =
    noTeamDesks.length === 0
      ? []
      : [
          floorOf(
            {
              id: NO_TEAM_FLOOR_ID,
              kind: "no-team",
              number: 0,
              label: NO_TEAM_FLOOR_LABEL,
              teamName: null,
              note: null,
            },
            null,
            noTeamDesks,
            needsYou,
          ),
        ];

  return {
    floors: [ceoFloor, ...teamFloors, ...noTeamFloors],
    hasNoSearchMatch: isSearchActive(search) && matching.size === 0,
  };
}

function ceoNote(
  agentCount: number,
  ceoId: string | null,
  ceoDesk: Desk | null,
): FloorNote | null {
  if (agentCount === 0) return "no-agents";
  if (ceoId === null) return "no-ceo";
  return ceoDesk === null ? "ceo-outside-choice" : null;
}
