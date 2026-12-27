// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  listStatusText,
  type Agent,
  type ArchiveMark,
  type LastPlace,
} from "../../agent";
import { holdOfAgent, type HoldState } from "../../hold";
import { formatTimestamp } from "$shared/utils";
import {
  NO_TEAM_NAME,
  type AgentPlace,
  type OrganizationRow,
  type PlaceCounts,
} from "./organization-tree";

/** The word an agent row shows after the name; a member and an agent without a role show none (FR-001). */
export const PLACE_MARK: Record<AgentPlace, string | null> = {
  ceo: "CEO",
  lead: "lead",
  member: null,
  temp: "temp",
  none: null,
};

/** The role a member and an agent without a role add to the spoken name only. */
const UNMARKED_ROLE_NAME: Record<AgentPlace, string | null> = {
  ceo: null,
  lead: null,
  member: "member",
  temp: null,
  none: "no role",
};

/** The word before a row's name in its accessible name; the Archived group says "Archived" itself. */
const ROW_KIND_NAME: Record<OrganizationRow["kind"], string | null> = {
  agent: "Agent",
  project: "Project",
  team: "Team",
  no_project: "Group",
  no_team: "Group",
  archived: null,
};

export const ON_HOLD_MARK = "On hold";
/** The status text of an archived agent row, in place of "stopped" (0044/FR-005). */
export const ARCHIVED_STATUS_TEXT = "archived";

/** "6 agents, 4 running, 1 needs you"; a zero part is left out, except the agents. */
export function countsText(counts: PlaceCounts): string {
  return [
    `${counts.agents} ${counts.agents === 1 ? "agent" : "agents"}`,
    ...(counts.running > 0 ? [`${counts.running} running`] : []),
    ...(counts.needsYou > 0 ? [`${counts.needsYou} needs you`] : []),
  ].join(", ");
}

/**
 * The hold mark of an agent row (0007/FR-004): "On hold" for its own hold,
 * "held by <name>" for the nearest agent above it with a hold, else null.
 */
export function holdMark(
  agentId: string,
  holds: HoldState,
  parentOf: (agentId: string) => string | null,
  nameOf: (agentId: string) => string,
): string | null {
  if (holdOfAgent(holds, agentId) !== null) return ON_HOLD_MARK;
  const seen = new Set([agentId]);
  let ancestorId = parentOf(agentId);
  while (ancestorId !== null && !seen.has(ancestorId)) {
    if (holdOfAgent(holds, ancestorId) !== null) {
      return `held by ${nameOf(ancestorId)}`;
    }
    seen.add(ancestorId);
    ancestorId = parentOf(ancestorId);
  }
  return null;
}

/** What an archived agent row says besides its name and status (0044/FR-005). */
export interface ArchivedFacts {
  /** "was in Team web, project: shop"; null for a CEO, which has no place. */
  placeText: string | null;
  /** "archived 12 Dec 2026, 10:00:00", in the date form of the action record. */
  dateText: string;
}

/** The text of an archived agent's last place and own project; null for a CEO. */
export function archivedPlaceText(
  lastPlace: LastPlace,
  ownProjectName: string | null,
): string | null {
  if (lastPlace.role === "ceo") return null;
  const team =
    lastPlace.team_name === null ? NO_TEAM_NAME : `Team ${lastPlace.team_name}`;
  return [
    `was in ${team}`,
    ...(ownProjectName === null ? [] : [`project: ${ownProjectName}`]),
  ].join(", ");
}

export function archivedFactsOf(
  archive: ArchiveMark,
  ownProjectName: string | null,
): ArchivedFacts {
  return {
    placeText: archivedPlaceText(archive.last_place, ownProjectName),
    dateText: `archived ${formatTimestamp(archive.at)}`,
  };
}

/** What an agent row's accessible name says besides the agent itself. */
export interface AgentRowFacts {
  agent: Agent;
  place: AgentPlace;
  isStopping: boolean;
  holdMark: string | null;
  /** The text of the latest event of its Needs you item, or null without an item. */
  needsYouEvent: string | null;
  parentName: string | null;
  /** The agent's own project while it differs from its place. */
  otherProjectName: string | null;
  /** The visible second line, so that the name holds all visible text. */
  secondLine: string | null;
  /** The keep-awake state of a kept-awake CEO as text; null or absent for any other agent (0088). */
  keepAwakeText?: string | null;
  /** Set on an archived agent row; null on an active one. */
  archived: ArchivedFacts | null;
}

/** What the view knows about an agent row beyond the tree. */
export type AgentRowExtras = Omit<AgentRowFacts, "agent" | "place">;

/**
 * An agent row's accessible name (FR-008, MODIFIED 0002/FR-004). It says the
 * visible text first, in the order the row shows it, so the name holds the
 * visible label (WCAG 2.5.3); the role of an unmarked row, the latest event,
 * and the parent follow.
 */
export function agentRowName(facts: AgentRowFacts): string {
  if (facts.archived !== null) return archivedRowName(facts, facts.archived);
  const isNeedsYou = facts.needsYouEvent !== null;
  return [
    facts.agent.name,
    PLACE_MARK[facts.place],
    facts.otherProjectName === null
      ? null
      : `project: ${facts.otherProjectName}`,
    listStatusText(facts.agent, facts.isStopping),
    facts.keepAwakeText ?? null,
    facts.holdMark,
    isNeedsYou ? "needs you" : null,
    facts.secondLine,
    UNMARKED_ROLE_NAME[facts.place],
    isNeedsYou ? `latest event: ${facts.needsYouEvent}` : null,
    facts.parentName === null ? null : `parent ${facts.parentName}`,
  ]
    .filter((part) => part !== null)
    .join(", ");
}

/** An archived agent row's name: the visible text in its order, "archived" as the status (0044/FR-005). */
function archivedRowName(
  facts: AgentRowFacts,
  archived: ArchivedFacts,
): string {
  return [
    facts.agent.name,
    PLACE_MARK[facts.place],
    ARCHIVED_STATUS_TEXT,
    archived.placeText,
    archived.dateText,
    facts.secondLine,
  ]
    .filter((part) => part !== null)
    .join(", ");
}

/** What a team without a lead shows in the place of its lead (0098/FR-003). */
export const NO_LEAD_TEXT = "no lead";

/** A project, team, or group row's accessible name: its kind, name, whether a team has no lead, counts (FR-008), and the memory mark (0101/FR-006). */
export function placeRowName(
  row: OrganizationRow,
  memoryMark: string | null = null,
): string {
  const facts = [
    ...(row.hasNoLead ? [NO_LEAD_TEXT] : []),
    ...(row.counts === null ? [] : [countsText(row.counts)]),
    ...(memoryMark === null ? [] : [memoryMark]),
  ];
  const kind = ROW_KIND_NAME[row.kind];
  return [kind === null ? row.name : `${kind} ${row.name}`, ...facts].join(
    ", ",
  );
}
