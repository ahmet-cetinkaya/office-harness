// SPDX-License-Identifier: AGPL-3.0-or-later

import { listStatusText, type Agent } from "../../agent";
import { holdOfAgent, type HoldState } from "../../hold";
import type {
  AgentPlace,
  OrganizationRow,
  PlaceCounts,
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

const ROW_KIND_NAME: Record<OrganizationRow["kind"], string> = {
  agent: "Agent",
  project: "Project",
  team: "Team",
  no_project: "Group",
  no_team: "Group",
};

export const ON_HOLD_MARK = "On hold";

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
  const isNeedsYou = facts.needsYouEvent !== null;
  return [
    facts.agent.name,
    PLACE_MARK[facts.place],
    facts.otherProjectName === null
      ? null
      : `project: ${facts.otherProjectName}`,
    listStatusText(facts.agent, facts.isStopping),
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

/** A project, team, or group row's accessible name: its kind, name, and counts (FR-008). */
export function placeRowName(row: OrganizationRow): string {
  const counts = row.counts === null ? [] : [countsText(row.counts)];
  return [`${ROW_KIND_NAME[row.kind]} ${row.name}`, ...counts].join(", ");
}
