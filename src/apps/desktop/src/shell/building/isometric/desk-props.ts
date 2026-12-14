// SPDX-License-Identifier: AGPL-3.0-or-later

import { DESK_KINDS, type DeskKind } from "./furniture-kinds";
import { hashText, seededPicker } from "./prop-identity";

/*
 * The desk props of one desk (0064/D1, D4; FR-003). Each side of the laptop
 * holds one desk kind or none, and at least one side holds a prop. Behind and
 * in front of the laptop there is no room for a prop (research R4). The set
 * comes only from the agent id, so it stays the same through a rename, a
 * move, a change of command, a restart, and in every window.
 */

export const DESK_SIDES = ["left", "right"] as const;

export type DeskSide = (typeof DESK_SIDES)[number];

/** One desk prop: its kind and the side of the laptop it stands on. */
export interface DeskProp {
  kind: DeskKind;
  side: DeskSide;
}

/** What one side can hold: no prop, or one of the desk kinds. */
const SIDE_CHOICES: readonly (DeskKind | null)[] = [null, ...DESK_KINDS];
/** Every pair of side choices but the one with both sides empty. */
const SET_COUNT = SIDE_CHOICES.length ** 2 - 1;

/** The desk props of the agent with `agentId`, the left side first. */
export function deskPropSetOf(agentId: string): readonly DeskProp[] {
  const pick = seededPicker(hashText(agentId));
  // 1 to SET_COUNT, so the pair (no prop, no prop) at 0 never comes.
  const pair = 1 + Math.floor(pick() * SET_COUNT);
  const sideChoices = [
    SIDE_CHOICES[Math.floor(pair / SIDE_CHOICES.length)],
    SIDE_CHOICES[pair % SIDE_CHOICES.length],
  ];
  return DESK_SIDES.flatMap((side, index) => {
    const kind = sideChoices[index];
    return kind === null ? [] : [{ kind, side }];
  });
}

/** A text that two desk prop sets share only when no prop differs in kind or side. */
export function deskPropSetKey(set: readonly DeskProp[]): string {
  return DESK_SIDES.map(
    (side) => set.find((prop) => prop.side === side)?.kind ?? "",
  ).join("|");
}
