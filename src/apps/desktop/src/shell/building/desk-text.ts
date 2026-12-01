// SPDX-License-Identifier: AGPL-3.0-or-later

import {
  eventText,
  waitText,
  type NeedsYouItem,
} from "../../modules/needs-you";
import type { Desk } from "./building";

export const NO_OUTPUT_TEXT = "no output yet";

/** The facts of one desk, shared by its accessible name and its focus card (0032/FR-002). */
export interface DeskFacts {
  /** The full name of the agent. */
  name: string;
  /** "CEO", "lead", or "temp"; null for any other agent. */
  role: string | null;
  floor: string;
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
  floorLabel: string,
  item: NeedsYouItem | undefined,
  now: number,
): DeskFacts {
  return {
    name: desk.name,
    role: desk.tag,
    floor: `Floor ${floorLabel}`,
    status: desk.status,
    needsYou: item === undefined ? null : needsYouText(item, now),
    lastLine: lastLineOf(desk),
  };
}

/**
 * The accessible name of a desk: every fact as one sentence. The name, the
 * role, and the status come first and in the order of the plate, so that the
 * visible text of the desk is the start of its name (WCAG 2.5.3).
 */
export function accessibleName(facts: DeskFacts): string {
  return [
    facts.name,
    facts.role,
    facts.status,
    facts.floor,
    facts.needsYou,
    facts.lastLine === NO_OUTPUT_TEXT
      ? facts.lastLine
      : `last output: ${facts.lastLine}`,
  ]
    .filter((part) => part !== null)
    .join(", ");
}
