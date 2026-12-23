// SPDX-License-Identifier: AGPL-3.0-or-later

import type { HierarchyTree } from "../../modules/hierarchy";
import {
  rowActions,
  type PlaceRequest,
  type RowActionId,
} from "../../modules/organization";
import type { Floor } from "./building";

/** The floor menu entries: the shared add actions plus Create CEO. */
export type FloorActionId =
  | Extract<
      RowActionId,
      "new_team" | "new_agent" | "add_lead" | "add_member" | "from_template"
    >
  | "new_ceo";

/** What an action needs to know where to put the new agent or team. */
export interface FloorActionPlace {
  teamId: string | null;
  projectId: string | null;
}

export interface FloorAction {
  id: FloorActionId;
  label: string;
  place: FloorActionPlace;
}

const CREATE_CEO_LABEL = "Create CEO";
const NO_PLACE: FloorActionPlace = { teamId: null, projectId: null };

/** The label of an add action comes from the one list of the row menus. */
function labelOf(id: FloorActionId): string {
  if (id === "new_ceo") return CREATE_CEO_LABEL;
  const rows = [
    { kind: "project", hasNoLead: false },
    { kind: "team", hasNoLead: true },
  ] as const;
  for (const row of rows) {
    const found = rowActions({
      ...row,
      agent: null,
      place: null,
      archive: null,
    }).find((action) => action.id === id);
    if (found !== undefined) return found.label;
  }
  return id;
}

function action(id: FloorActionId, place: FloorActionPlace): FloorAction {
  return { id, label: labelOf(id), place };
}

function inProject(projectId: string | null): FloorActionPlace {
  return { teamId: null, projectId };
}

function teamFloorActions(floor: Floor, tree: HierarchyTree): FloorAction[] {
  const team = tree.teams.find((candidate) => candidate.id === floor.id);
  if (team === undefined) return [];
  const inTeam = { teamId: team.id, projectId: null };
  return [
    ...(team.lead === null ? [action("add_lead", inTeam)] : []),
    action("add_member", inTeam),
    action("from_template", inTeam),
  ];
}

function ceoFloorActions(
  tree: HierarchyTree,
  choice: string | null,
): FloorAction[] {
  const actions = [
    action("new_team", inProject(choice)),
    action("new_agent", inProject(choice)),
  ];
  if (tree.ceo !== null) return actions;
  return [
    ...actions,
    action("from_template", inProject(choice)),
    action("new_ceo", NO_PLACE),
  ];
}

function noTeamFloorActions(choice: string | null): FloorAction[] {
  const newAgent = action("new_agent", inProject(choice));
  if (choice === null) return [newAgent];
  return [newAgent, action("from_template", inProject(choice))];
}

/**
 * The entries of a floor's menu (0075/D5, D6). `choice` is the effective
 * project choice, null for all projects.
 */
export function floorActions(
  floor: Floor,
  tree: HierarchyTree,
  choice: string | null,
): FloorAction[] {
  switch (floor.kind) {
    case "team":
      return teamFloorActions(floor, tree);
    case "ceo":
      return ceoFloorActions(tree, choice);
    case "no-team":
      return noTeamFloorActions(choice);
  }
}

/** The dialog that a picked entry opens, as the Organization header opens it. */
export function floorRequestOf(entry: FloorAction): PlaceRequest {
  const { teamId, projectId } = entry.place;
  switch (entry.id) {
    case "new_ceo":
      return { kind: "new_ceo" };
    case "new_team":
      return { kind: "new_team", projectId };
    case "new_agent":
      return { kind: "new_agent", projectId };
    case "add_lead":
    case "add_member":
      if (teamId === null) throw new Error(`${entry.label} needs a team`);
      return { kind: entry.id, teamId };
    case "from_template":
      return { kind: "from_template", projectId, teamId };
  }
}
