// SPDX-License-Identifier: AGPL-3.0-or-later

import type { AgentPlace, rowActions } from "../../modules/organization";
import type { Desk, Floor } from "./building";

/** The row that `rowActions` takes, so a desk menu and an Organization row menu share one list. */
export type DeskActionRow = Parameters<typeof rowActions>[0];

function placeOf(desk: Desk, floor: Floor): AgentPlace {
  switch (desk.tag) {
    case "CEO":
      return "ceo";
    case "lead":
      return "lead";
    case "temp":
      return "temp";
    default:
      return floor.kind === "team" ? "member" : "none";
  }
}

/**
 * The action row of a desk (0075/D2). An archived agent has no desk, so
 * `archive` is always null.
 */
export function deskActionRow(desk: Desk, floor: Floor): DeskActionRow {
  return {
    kind: "agent",
    agent: desk.agent,
    place: placeOf(desk, floor),
    archive: null,
    hasNoLead: false,
  };
}
