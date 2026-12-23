// SPDX-License-Identifier: AGPL-3.0-or-later

import type { HierarchyTree } from "../../hierarchy";
import type { TemplateRole } from "./template";
import type { DirectPlace } from "../services/template-service";

/** One team the create dialog offers as the place of a lead or a member. */
export interface TeamChoice {
  teamId: string;
  name: string;
}

/** The teams that have room for this role: a lead goes only into a team that
 * has none (0002/FR-002). */
export function teamChoices(
  tree: HierarchyTree,
  role: TemplateRole | null,
): TeamChoice[] {
  return tree.teams
    .filter((team) => role !== "lead" || team.lead === null)
    .map((team) => ({ teamId: team.id, name: team.name }));
}

/** True when a direct creation of this role needs a team to go into (D4). */
export function needsPlace(role: TemplateRole | null): boolean {
  return role === "lead" || role === "member";
}

/**
 * The place a direct creation sends: the team, which gives the parent. The
 * server checks the rest and refuses with its text. A role without a place
 * sends none (D4).
 */
export function directPlaceOf(
  role: TemplateRole | null,
  tree: HierarchyTree,
  teamId: string,
): DirectPlace | null {
  if (!needsPlace(role)) return null;
  const team = tree.teams.find((known) => known.id === teamId);
  return team === undefined ? null : { team_id: team.id };
}
