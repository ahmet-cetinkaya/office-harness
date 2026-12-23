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
 * has none (0002/FR-002). A dialog that was opened on a team offers no other
 * one (0040/FR-004). */
export function teamChoices(
  tree: HierarchyTree,
  role: TemplateRole | null,
  openedOnTeamId: string | null,
): TeamChoice[] {
  return tree.teams
    .filter((team) => openedOnTeamId === null || team.id === openedOnTeamId)
    .filter((team) => role !== "lead" || team.lead === null)
    .map((team) => ({ teamId: team.id, name: team.name }));
}

/** Why no team has room for a lead or a member. */
export function noTeamText(
  tree: HierarchyTree,
  openedOnTeamId: string | null,
): string {
  if (openedOnTeamId !== null) {
    const team = tree.teams.find((known) => known.id === openedOnTeamId);
    return team === undefined
      ? "The team is gone."
      : `The team ${team.name} has a lead.`;
  }
  return tree.teams.length > 0
    ? "Every team has a lead."
    : "The office has no team yet.";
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
