// SPDX-License-Identifier: AGPL-3.0-or-later

import type { PlaceChangeResult } from "../../hierarchy";

/** The result of a change of place as one text: what was done, then each
 * hold it kept or that now covers an agent (FR-006, US4 scenarios 8, 9). */
export function placeResultText(
  done: string,
  result: PlaceChangeResult,
  nameOf: (agentId: string) => string,
): string {
  const kept = result.keptHolds.map(
    (hold) => `${nameOf(hold.agentId)} keeps a hold of its own.`,
  );
  const covered = result.coveredBy.map(
    (cover) =>
      `The hold on ${nameOf(cover.holderId)} now covers ${nameOf(cover.agentId)}.`,
  );
  return [done, ...kept, ...covered].join(" ");
}
