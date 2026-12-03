// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  eventText,
  waitText,
  type NeedsYouItem,
} from "../../modules/needs-you";
import type { Desk } from "./building";

export const NO_OUTPUT_TEXT = "no output yet";
export const MEMBER_ROLE = "member";
export const NO_TEAM_TEXT = "No team";

/** The facts of one desk, shared by its accessible name and its focus card (0032/FR-002). */
export interface DeskFacts {
  /** The full name of the agent. */
  name: string;
  /** "CEO", "lead", "temp", or "member". */
  role: string;
  /** "team <name>", or "No team". */
  team: string;
  /** The name of the agent's project; null without one. */
  project: string | null;
  status: string;
  /** The latest event and the wait time of its Needs you item; null without an item. */
  needsYou: string | null;
  /** The last output line, or the text that there is none. */
  lastLine: string;
}

function lastLineOf(desk: Desk): string {
  const line = desk.agent.last_line?.trim() ?? "";
  return line === "" ? NO_OUTPUT_TEXT : line;
}

function needsYouText(item: NeedsYouItem, now: number): string {
  return `needs you, ${eventText(item)}, ${waitText(item.first_event_at, now)}`;
}

export function deskFacts(
  desk: Desk,
  teamName: string | null,
  projectName: string | null,
  item: NeedsYouItem | undefined,
  now: number,
): DeskFacts {
  return {
    name: desk.name,
    role: desk.tag ?? MEMBER_ROLE,
    team: teamName === null ? NO_TEAM_TEXT : `team ${teamName}`,
    project: projectName,
    status: desk.status,
    needsYou: item === undefined ? null : needsYouText(item, now),
    lastLine: lastLineOf(desk),
  };
}

/**
 * The accessible name of a desk: every fact as one sentence. The name, the
 * role, and the status come first and in the order of the plate, so that the
 * visible text of the desk is the start of its name (WCAG 2.5.3). The plate
 * shows no role for a member, so that role follows the status.
 */
export function accessibleName(facts: DeskFacts): string {
  const isMember = facts.role === MEMBER_ROLE;
  return [
    facts.name,
    isMember ? null : facts.role,
    facts.status,
    isMember ? facts.role : null,
    facts.team,
    facts.project === null ? null : `project ${facts.project}`,
    facts.needsYou,
    facts.lastLine === NO_OUTPUT_TEXT
      ? facts.lastLine
      : `last output: ${facts.lastLine}`,
  ]
    .filter((part) => part !== null)
    .join(", ");
}
